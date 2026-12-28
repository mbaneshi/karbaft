use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::{clock, ids};
use anyhow::{Context, anyhow};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::Rng;
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use tokio::sync::Semaphore;

const SESSION_DAYS: i64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorKind {
    Human,
    Agent,
    /// The kernel itself (e.g. boot reconciliation); never loaded from a user row.
    System,
    /// An anonymous member of the public (e.g. a contact form); never loaded
    /// from a session, holds only the `<type>:intake` permissions it is given.
    Visitor,
}

impl ActorKind {
    /// Fails closed: an unknown value is an error, never silently a human.
    fn from_db(s: &str) -> anyhow::Result<ActorKind> {
        match s {
            "human" => Ok(ActorKind::Human),
            "agent" => Ok(ActorKind::Agent),
            other => Err(anyhow!("unknown actor kind {other:?}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Actor {
    pub sub: String,
    pub username: String,
    pub perms: Vec<String>,
    pub kind: ActorKind,
}

pub type User = Actor;

impl Actor {
    /// The kernel acting on its own, with no permissions: only for writes
    /// the kernel makes outside any command (it is never run through policy).
    pub fn system() -> Actor {
        Actor {
            sub: "system".to_owned(),
            username: "system".to_owned(),
            perms: Vec::new(),
            kind: ActorKind::System,
        }
    }

    /// The kernel running a declared job: the system actor holding exactly `perms`.
    pub fn job(perms: &[&str]) -> Actor {
        Actor {
            perms: perms.iter().map(|p| (*p).to_owned()).collect(),
            ..Actor::system()
        }
    }

    /// An anonymous public caller holding exactly `perms` (normally
    /// `ModuleRegistry::intake_perms`).
    pub fn visitor(perms: Vec<String>) -> Actor {
        Actor {
            sub: "visitor".to_owned(),
            username: "visitor".to_owned(),
            perms,
            kind: ActorKind::Visitor,
        }
    }

    /// The AI agent acting for `user` (ruling S2-R7): the user's permissions
    /// minus any `changeset:*` grant, so an agent never decides its own
    /// changesets. `*:*` is kept; the `changeset.*` commands are `Never` for
    /// agents and simulation refuses them anyway.
    pub fn agent_for(user: &Actor) -> Actor {
        Actor {
            sub: format!("agent:{}", user.sub),
            username: format!("agent:{}", user.username),
            perms: user
                .perms
                .iter()
                .filter(|p| !p.starts_with("changeset:"))
                .cloned()
                .collect(),
            kind: ActorKind::Agent,
        }
    }

    /// The agent a run acts as, in one role, for the person who switched its
    /// workflow on. It holds each permission in `allowed` that `owner` holds,
    /// as an exact string, and nothing else: never a wildcard, and never a
    /// `changeset:` or `proposal:` grant, the kernel's two grants to decide.
    pub fn agent_in_role(owner: &Actor, role: &str, allowed: &[String]) -> Actor {
        let ceiling = Actor::agent_for(owner);
        let mut perms: Vec<String> = allowed
            .iter()
            .filter(|p| {
                !p.contains('*')
                    && !p.starts_with("changeset:")
                    && !p.starts_with("proposal:")
                    && ceiling.can(p)
            })
            .cloned()
            .collect();
        perms.sort();
        perms.dedup();
        Actor {
            sub: format!("agent:{role}"),
            username: format!("agent:{role}"),
            perms,
            kind: ActorKind::Agent,
        }
    }

    /// `*:*` matches everything, `group:*` matches any action in that group,
    /// anything else must match exactly.
    pub fn can(&self, perm: &str) -> bool {
        self.perms.iter().any(|p| {
            p == "*:*"
                || p == perm
                || p.strip_suffix(":*")
                    .is_some_and(|group| perm.split_once(':').is_some_and(|(g, _)| g == group))
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("invalid credentials")]
    InvalidCredentials,
    /// Every password-hashing slot stayed busy past the wait limit.
    #[error("too many concurrent password checks")]
    Busy,
    /// The current password given for a change is not the user's.
    #[error("current password is wrong")]
    WrongPassword,
    /// A new password that fails [`check_new_password`].
    #[error("{0}")]
    WeakPassword(String),
    /// A one-time setup link past its expiry. The row stays, so the site
    /// can still send this owner a new one (#355).
    #[error("the link has expired")]
    Expired,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// Why [`reissue_setup_link`] issued nothing.
#[derive(Debug, thiserror::Error)]
pub enum ReissueError {
    #[error("no such user")]
    NoUser,
    /// The user was not created with a setup link: there is nothing to
    /// send again.
    #[error("the user has no setup link")]
    NoLink,
    /// The user can already sign in, by a password or by a phone code.
    /// Another link would be a password reset, which this is not.
    #[error("the user can already sign in")]
    Active,
    /// A switched-off account cannot redeem a link, so none is printed.
    #[error("the account is switched off; switch it on, then ask for the link again")]
    SwitchedOff,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for ReissueError {
    fn from(e: sqlx::Error) -> Self {
        ReissueError::Other(e.into())
    }
}

impl From<sqlx::Error> for AuthError {
    fn from(e: sqlx::Error) -> Self {
        AuthError::Other(e.into())
    }
}

/// Verified against when the username is unknown, so an unknown account waits
/// and works like a known one. A hash at the current Argon2 parameters.
const DUMMY_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$s0kmfBVPQ+A24FcusNUTXA$fuR4Hy4aduz0zhJBNj/hEVAOsyM0WmZKNRvoDV+AUAI";

/// The only code that runs Argon2 (about 19 MiB and a core per call). Its
/// functions are private: the way in is a turn at a [`PasswordGate`].
mod kdf {
    use super::{AuthError, Ordering, PasswordGate};
    use anyhow::anyhow;
    use argon2::{
        Argon2,
        password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
    };

    impl PasswordGate {
        pub(crate) async fn hash(&self, password: &str) -> Result<String, AuthError> {
            let password = password.to_owned();
            let phc = self
                .run(move || {
                    Argon2::default()
                        .hash_password(password.as_bytes())
                        .map(|h| h.to_string())
                        .map_err(|e| anyhow!("hashing password: {e}"))
                })
                .await??;
            Ok(phc)
        }

        pub(super) async fn verify(&self, password: &str, phc: &str) -> Result<bool, AuthError> {
            let (password, phc) = (password.to_owned(), phc.to_owned());
            self.run(move || {
                PasswordHash::new(&phc).is_ok_and(|h| {
                    Argon2::default()
                        .verify_password(password.as_bytes(), &h)
                        .is_ok()
                })
            })
            .await
        }

        /// Runs `f` off the async threads once a slot is free. Giving up while
        /// waiting leaves the queue; the slot travels with `f`, so a caller
        /// that goes away does not free it while `f` still runs.
        async fn run<T, F>(&self, f: F) -> Result<T, AuthError>
        where
            T: Send + 'static,
            F: FnOnce() -> T + Send + 'static,
        {
            let slots = self.slots.clone();
            let permit = tokio::time::timeout(self.wait, self.semaphore().acquire_owned())
                .await
                .map_err(|_| AuthError::Busy)?
                .map_err(|e| AuthError::Other(e.into()))?;
            tokio::task::spawn_blocking(move || {
                let running = slots.running.fetch_add(1, Ordering::SeqCst) + 1;
                slots.peak.fetch_max(running, Ordering::SeqCst);
                let out = f();
                slots.running.fetch_sub(1, Ordering::SeqCst);
                drop(permit);
                out
            })
            .await
            .map_err(|e| AuthError::Other(e.into()))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// An unknown account must cost what a known one costs.
        #[test]
        fn the_dummy_hash_has_the_current_parameters() {
            let dummy = PasswordHash::new(super::super::DUMMY_HASH).expect("parses");
            let fresh = Argon2::default()
                .hash_password(super::super::new_token().as_bytes())
                .expect("hashes")
                .to_string();
            let fresh = PasswordHash::new(&fresh).expect("parses");
            assert_eq!(dummy.algorithm, fresh.algorithm);
            assert_eq!(dummy.version, fresh.version);
            assert_eq!(dummy.params, fresh.params);
            assert_eq!(dummy.hash.map(|h| h.len()), fresh.hash.map(|h| h.len()));
        }
    }
}

pub(crate) fn token_hash(token: &str) -> String {
    crate::hash::sha256_hex(token.as_bytes())
}

pub(crate) fn new_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// The shortest new password accepted, in characters (H0-10).
pub const MIN_PASSWORD_CHARS: usize = 8;

/// The rule for a new password: at least [`MIN_PASSWORD_CHARS`]
/// characters and not only spaces.
pub fn check_new_password(password: &str) -> Result<(), AuthError> {
    if password.trim().is_empty() || password.chars().count() < MIN_PASSWORD_CHARS {
        return Err(AuthError::WeakPassword(format!(
            "a password needs at least {MIN_PASSWORD_CHARS} characters"
        )));
    }
    Ok(())
}

/// Password checks and hashes that run at once; the rest wait their turn.
pub const PASSWORD_SLOTS: usize = 2;

/// How long a request waits for its turn before it is told to try again.
const REQUEST_WAIT: Duration = Duration::from_secs(2);

/// How long the command line waits: there is no client to hold up.
const COMMAND_WAIT: Duration = Duration::from_secs(60);

struct Slots {
    permits: Arc<Semaphore>,
    running: AtomicUsize,
    peak: AtomicUsize,
}

impl Slots {
    fn new(n: usize) -> Arc<Slots> {
        Arc::new(Slots {
            permits: Arc::new(Semaphore::new(n)),
            running: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        })
    }
}

/// The one set of slots of this process.
static SHARED: LazyLock<Arc<Slots>> = LazyLock::new(|| Slots::new(PASSWORD_SLOTS));

/// The queue in front of Argon2, which only [`kdf`] runs. Waiters are served
/// in arrival order; one that waits too long gets [`AuthError::Busy`].
#[derive(Clone)]
pub struct PasswordGate {
    slots: Arc<Slots>,
    wait: Duration,
}

impl PasswordGate {
    /// A gate with its own slots, never more than [`PASSWORD_SLOTS`], so a
    /// test can hold or count them. Product code uses [`Self::standard`].
    pub fn new(slots: usize, wait: Duration) -> PasswordGate {
        PasswordGate {
            slots: Slots::new(slots.min(PASSWORD_SLOTS)),
            wait,
        }
    }

    /// The process's shared slots, with the wait of a request.
    pub fn standard() -> PasswordGate {
        PasswordGate {
            slots: SHARED.clone(),
            wait: REQUEST_WAIT,
        }
    }

    /// The process's shared slots, with the wait of the command line.
    fn command() -> PasswordGate {
        PasswordGate {
            slots: SHARED.clone(),
            wait: COMMAND_WAIT,
        }
    }

    /// The underlying semaphore, so tests can hold permits.
    pub fn semaphore(&self) -> Arc<Semaphore> {
        self.slots.permits.clone()
    }

    /// The most Argon2 calls that ever ran at once on these slots.
    pub fn peak(&self) -> usize {
        self.slots.peak.load(Ordering::SeqCst)
    }

    pub async fn create_user(
        &self,
        pool: &SqlitePool,
        username: &str,
        password: &str,
        role: &str,
    ) -> Result<User, AuthError> {
        let phc = self.hash(password).await?;
        Ok(insert_user(pool, username, &phc, role).await?)
    }

    pub async fn login(
        &self,
        pool: &SqlitePool,
        username: &str,
        password: &str,
    ) -> Result<String, AuthError> {
        let row: Option<(String, String)> =
            sqlx::query_as("SELECT id, password_hash FROM users WHERE username = ? AND active = 1")
                .bind(username)
                .fetch_optional(pool)
                .await?;
        let phc = row.as_ref().map_or(DUMMY_HASH, |(_, h)| h);
        let ok = self.verify(password, phc).await?;
        let Some((user_id, _)) = row.filter(|_| ok) else {
            return Err(AuthError::InvalidCredentials);
        };
        let mut conn = pool.acquire().await?;
        Ok(start_session(&mut conn, &user_id, clock::now_utc()).await?)
    }

    /// Whether `password` is `user_id`'s (false for an unknown user, after
    /// the same Argon2 work): the second factor of an operator's code
    /// sign-in (#192).
    pub async fn check_password(
        &self,
        pool: &SqlitePool,
        user_id: &str,
        password: &str,
    ) -> Result<bool, AuthError> {
        let phc: Option<String> =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ? AND active = 1")
                .bind(user_id)
                .fetch_optional(pool)
                .await?;
        let known = phc.is_some();
        let ok = self
            .verify(password, phc.as_deref().unwrap_or(DUMMY_HASH))
            .await?;
        Ok(ok && known)
    }
}

/// A new session for `user_id` from `now`; returns its token (only the
/// hash is stored).
pub(crate) async fn start_session(
    conn: &mut sqlx::SqliteConnection,
    user_id: &str,
    now: chrono::DateTime<chrono::Utc>,
) -> anyhow::Result<String> {
    let token = new_token();
    let made = sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, created_at, expires_at)
         SELECT ?, id, ?, ? FROM users WHERE id = ? AND active = 1",
    )
    .bind(token_hash(&token))
    .bind(clock::to_db(now))
    .bind(clock::to_db(now + chrono::Duration::days(SESSION_DAYS)))
    .bind(user_id)
    .execute(conn)
    .await?;
    anyhow::ensure!(
        made.rows_affected() == 1,
        "no session for a user who is off"
    );
    Ok(token)
}

impl PasswordGate {
    /// Changes `user_id`'s password after checking `current`, then ends
    /// every session of the user except `keep_token` (the caller's own)
    /// and every chat link of the user, in the same transaction.
    /// Returns how many sessions were ended.
    pub async fn change_password(
        &self,
        pool: &SqlitePool,
        user_id: &str,
        current: &str,
        new: &str,
        keep_token: &str,
    ) -> Result<u64, AuthError> {
        check_new_password(new)?;
        let phc: Option<String> =
            sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?")
                .bind(user_id)
                .fetch_optional(pool)
                .await?;
        let phc = phc.ok_or(AuthError::InvalidCredentials)?;
        if !self.verify(current, &phc).await? {
            return Err(AuthError::WrongPassword);
        }
        if self.verify(new, &phc).await? {
            return Err(AuthError::WeakPassword(
                "the new password must differ from the current one".into(),
            ));
        }
        let new_phc = self.hash(new).await?;
        let mut tx = crate::db::begin_write_in(pool).await?;
        sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
            .bind(&new_phc)
            .bind(user_id)
            .execute(&mut *tx)
            .await?;
        let ended = sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
            .bind(user_id)
            .bind(token_hash(keep_token))
            .execute(&mut *tx)
            .await?
            .rows_affected();
        crate::bot_link::revoke_all_in(&mut tx, user_id).await?;
        let actor = Actor {
            sub: user_id.to_owned(),
            username: String::new(),
            perms: Vec::new(),
            kind: ActorKind::Human,
        };
        password_event(&mut tx, &Ctx::system(actor), user_id).await?;
        tx.commit().await?;
        Ok(ended)
    }
}

/// Ends every session of `user_id` except `keep_token`, and every chat
/// link of the user, in one transaction; returns how many sessions ended.
pub async fn revoke_other_sessions(
    pool: &SqlitePool,
    user_id: &str,
    keep_token: &str,
) -> anyhow::Result<u64> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let ended = sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash != ?")
        .bind(user_id)
        .bind(token_hash(keep_token))
        .execute(&mut *tx)
        .await?
        .rows_affected();
    crate::bot_link::revoke_all_in(&mut tx, user_id).await?;
    tx.commit().await?;
    Ok(ended)
}

/// The CLI reset (H0-10): sets `username`'s password without the old one
/// and ends **all** of that user's sessions and chat links. Returns how many were ended.
pub async fn set_password(pool: &SqlitePool, username: &str, new: &str) -> anyhow::Result<u64> {
    check_new_password(new).map_err(|e| anyhow!(e))?;
    let phc = PasswordGate::command().hash(new).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let id: Option<String> = sqlx::query_scalar("SELECT id FROM users WHERE username = ?")
        .bind(username)
        .fetch_optional(&mut *tx)
        .await?;
    let id = id.ok_or_else(|| anyhow!("no user named {username}"))?;
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(&phc)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let ended = sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(&id)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    crate::bot_link::revoke_all_in(&mut tx, &id).await?;
    password_event(&mut tx, &Ctx::system(Actor::system()), &id).await?;
    tx.commit().await?;
    Ok(ended)
}

/// `user.password_changed` on the transaction that changed it (K1); the
/// event carries the field name only, never the hash.
async fn password_event(
    tx: &mut sqlx::SqliteConnection,
    ctx: &Ctx,
    user_id: &str,
) -> anyhow::Result<()> {
    eventlog::append(
        tx,
        ctx,
        None,
        NewEvent {
            entity_type: "user",
            entity_id: user_id,
            event: "user.password_changed",
            before: None,
            after: None,
            changed: Some(vec!["password".to_owned()]),
        },
    )
    .await?;
    Ok(())
}

async fn insert_user(
    pool: &SqlitePool,
    username: &str,
    phc: &str,
    role: &str,
) -> anyhow::Result<User> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let role_row: Option<(String, String)> =
        sqlx::query_as("SELECT id, perms FROM roles WHERE name = ?")
            .bind(role)
            .fetch_optional(&mut *tx)
            .await?;
    let (role_id, perms) = role_row.ok_or_else(|| anyhow!("unknown role: {role}"))?;
    let perms: Vec<String> = serde_json::from_str(&perms).context("parsing role perms")?;
    let id = ids::new_id();
    sqlx::query("INSERT INTO users (id, username, password_hash, created_at) VALUES (?, ?, ?, ?)")
        .bind(&id)
        .bind(username)
        .bind(phc)
        .bind(clock::to_db(clock::now_utc()))
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)")
        .bind(&id)
        .bind(&role_id)
        .execute(&mut *tx)
        .await?;
    // K1: the user and its audit event commit together. The username may be
    // personal (K6), so the event names only the role.
    eventlog::append(
        &mut tx,
        &Ctx::system(Actor::system()),
        None,
        NewEvent {
            entity_type: "user",
            entity_id: &id,
            event: "user.created",
            before: None,
            after: Some(json!({ "role": role })),
            changed: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(User {
        sub: id,
        username: username.to_owned(),
        perms,
        kind: ActorKind::Human,
    })
}

/// For the CLI and tests: the same shared slots, with a longer wait.
pub async fn create_user(
    pool: &SqlitePool,
    username: &str,
    password: &str,
    role: &str,
) -> anyhow::Result<User> {
    PasswordGate::command()
        .create_user(pool, username, password, role)
        .await
        .map_err(|e| anyhow!(e))
}

pub async fn login(pool: &SqlitePool, username: &str, password: &str) -> Result<String, AuthError> {
    PasswordGate::command()
        .login(pool, username, password)
        .await
}

/// A one-time setup link for `user_id` (#201): returns the token, stores only
/// its hash. It sets the user's password once, before `ttl` runs out.
pub async fn issue_setup_link(
    pool: &SqlitePool,
    user_id: &str,
    ttl: Duration,
) -> anyhow::Result<String> {
    let token = new_token();
    let expires = clock::now_utc() + chrono::Duration::from_std(ttl)?;
    sqlx::query("INSERT INTO setup_link (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(token_hash(&token))
        .bind(user_id)
        .bind(clock::to_db(expires))
        .execute(pool)
        .await?;
    Ok(token)
}

/// Replaces the unused setup link of `username` with a new one (#355): the
/// old token stops working, the new one is returned and only its hash is
/// stored. A setup link is for an owner who has no way in yet (one whose
/// link SMS never arrived): once the user can sign in, by a password however
/// it was set or by a phone code, no new link is made
/// ([`ReissueError::Active`]). Refused too for a switched-off user
/// ([`ReissueError::SwitchedOff`]) and for a user who never had a link. The event log gets `user.setup_link_reissued`
/// without the token.
pub async fn reissue_setup_link(
    pool: &SqlitePool,
    username: &str,
    ttl: Duration,
) -> Result<String, ReissueError> {
    let expires = clock::now_utc() + chrono::Duration::from_std(ttl).map_err(|e| anyhow!(e))?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    let (user_id, active): (String, bool) =
        sqlx::query_as("SELECT id, active FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(ReissueError::NoUser)?;
    if !active {
        return Err(ReissueError::SwitchedOff);
    }
    let links: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM setup_link WHERE user_id = ?")
        .bind(&user_id)
        .fetch_one(&mut *tx)
        .await?;
    // A way in: a password someone set (every path records the event, and a
    // used link is one such path, in this program and in older ones), or
    // a phone that takes a sign-in code. Nothing trims the event log today;
    // whoever adds trimming must keep `user.password_changed`, or this
    // would offer a new link to an owner who already has a password.
    let has_way_in: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE id = ?1 AND phone IS NOT NULL)
             OR EXISTS (SELECT 1 FROM event_log WHERE entity_type = 'user'
                        AND entity_id = ?1 AND event = 'user.password_changed')",
    )
    .bind(&user_id)
    .fetch_one(&mut *tx)
    .await?;
    if has_way_in {
        return Err(ReissueError::Active);
    }
    if links == 0 {
        return Err(ReissueError::NoLink);
    }
    sqlx::query("DELETE FROM setup_link WHERE user_id = ?")
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    let token = new_token();
    sqlx::query("INSERT INTO setup_link (token_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(token_hash(&token))
        .bind(&user_id)
        .bind(clock::to_db(expires))
        .execute(&mut *tx)
        .await?;
    eventlog::append(
        &mut tx,
        &Ctx::system(Actor::system()),
        None,
        NewEvent {
            entity_type: "user",
            entity_id: &user_id,
            event: "user.setup_link_reissued",
            before: None,
            after: None,
            changed: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(token)
}

/// Sets the password of the link's user, then removes the link and ends the
/// user's sessions and chat links, in one transaction; returns the username.
/// Unknown or used: `InvalidCredentials`; expired: `Expired`; a weak password
/// or `Busy` leaves the link usable. An expired link stays as a row, so that
/// [`reissue_setup_link`] can replace it.
pub async fn redeem_setup_link(
    pool: &SqlitePool,
    token: &str,
    new_password: &str,
) -> Result<String, AuthError> {
    let gate = PasswordGate::command();
    let (username, _) = redeem(&gate, pool, token, new_password, false).await?;
    Ok(username)
}

impl PasswordGate {
    /// [`redeem_setup_link`] that also signs the user in, in the same
    /// transaction: one turn in the queue covers both. Returns the username
    /// and the session token.
    pub async fn redeem_setup_link_and_sign_in(
        &self,
        pool: &SqlitePool,
        token: &str,
        new_password: &str,
    ) -> Result<(String, String), AuthError> {
        let (username, session) = redeem(self, pool, token, new_password, true).await?;
        let session = session.context("the sign-in made no session")?;
        Ok((username, session))
    }
}

async fn redeem(
    gate: &PasswordGate,
    pool: &SqlitePool,
    token: &str,
    new_password: &str,
    sign_in: bool,
) -> Result<(String, Option<String>), AuthError> {
    check_new_password(new_password)?;
    let hash = token_hash(token);
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT s.user_id, s.expires_at, u.username FROM setup_link s \
         JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = ? AND u.active = 1",
    )
    .bind(&hash)
    .fetch_optional(pool)
    .await?;
    let (user_id, expires_at, username) = row.ok_or(AuthError::InvalidCredentials)?;
    if expires_at <= clock::to_db(clock::now_utc()) {
        return Err(AuthError::Expired);
    }
    // Argon2 runs only for a live token, so a guess costs one hash lookup.
    let phc = gate.hash(new_password).await?;
    let mut tx = crate::db::begin_write_in(pool).await?;
    // One use: only the request that removes the row sets the password.
    let used = sqlx::query("DELETE FROM setup_link WHERE token_hash = ?").bind(&hash);
    if used.execute(&mut *tx).await?.rows_affected() == 0 {
        return Err(AuthError::InvalidCredentials);
    }
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(&phc)
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    crate::bot_link::revoke_all_in(&mut tx, &user_id).await?;
    password_event(&mut tx, &Ctx::system(Actor::system()), &user_id).await?;
    let session = if sign_in {
        Some(start_session(&mut tx, &user_id, clock::now_utc()).await?)
    } else {
        None
    };
    tx.commit().await?;
    Ok((username, session))
}

pub async fn session_user(pool: &SqlitePool, token: &str) -> anyhow::Result<Option<User>> {
    let user_id: Option<String> =
        sqlx::query_scalar("SELECT user_id FROM sessions WHERE token_hash = ? AND expires_at > ?")
            .bind(token_hash(token))
            .bind(clock::to_db(clock::now_utc()))
            .fetch_optional(pool)
            .await?;
    match user_id {
        Some(id) => user_by_id(pool, &id).await,
        None => Ok(None),
    }
}

/// The user `id` (= its `sub`) with the permissions of its current roles,
/// read fresh on every call; `None` when there is no such user or the user
/// is switched off, so nothing can act for them.
pub async fn user_by_id(pool: &SqlitePool, id: &str) -> anyhow::Result<Option<User>> {
    let row: Option<(String, String, String)> =
        sqlx::query_as("SELECT id, username, kind FROM users WHERE id = ? AND active = 1")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    let Some((sub, username, kind)) = row else {
        return Ok(None);
    };
    let role_perms: Vec<String> = sqlx::query_scalar(
        "SELECT r.perms FROM user_roles ur JOIN roles r ON r.id = ur.role_id WHERE ur.user_id = ?",
    )
    .bind(&sub)
    .fetch_all(pool)
    .await?;
    let mut perms: Vec<String> = Vec::new();
    for raw in role_perms {
        let list: Vec<String> = serde_json::from_str(&raw).context("parsing role perms")?;
        for p in list {
            if !perms.contains(&p) {
                perms.push(p);
            }
        }
    }
    Ok(Some(User {
        sub,
        username,
        perms,
        kind: ActorKind::from_db(&kind)?,
    }))
}

pub async fn logout(pool: &SqlitePool, token: &str) -> anyhow::Result<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
        .bind(token_hash(token))
        .execute(pool)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Actor, ActorKind};

    #[test]
    fn agent_for_drops_changeset_grants_and_keeps_the_rest() {
        let user = Actor {
            sub: "u1".into(),
            username: "owner".into(),
            perms: vec![
                "page:*".into(),
                "changeset:approve".into(),
                "changeset:*".into(),
                "settings:read".into(),
            ],
            kind: ActorKind::Human,
        };
        let a = Actor::agent_for(&user);
        assert_eq!(a.kind, ActorKind::Agent);
        assert_eq!(a.sub, "agent:u1");
        assert_eq!(a.perms, vec!["page:*", "settings:read"]);
        assert!(!a.can("changeset:approve"));

        let owner = Actor {
            perms: vec!["*:*".into()],
            ..user
        };
        assert_eq!(Actor::agent_for(&owner).perms, vec!["*:*"]);
    }

    #[test]
    fn unknown_actor_kind_fails_closed() {
        assert_eq!(ActorKind::from_db("agent").unwrap(), ActorKind::Agent);
        assert_eq!(ActorKind::from_db("human").unwrap(), ActorKind::Human);
        assert!(ActorKind::from_db("root").is_err());
        assert!(ActorKind::from_db("visitor").is_err());
        assert!(ActorKind::from_db("system").is_err());
    }
}
