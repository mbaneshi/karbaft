use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::{clock, ids};
use anyhow::{Context, anyhow};
use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::Rng;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock};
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
    /// still knows this owner never signed in (#355).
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

fn hash_password(password: &str) -> anyhow::Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|h| h.to_string())
        .map_err(|e| anyhow!("hashing password: {e}"))
}

fn verify_password(password: &str, phc: &str) -> bool {
    PasswordHash::new(phc)
        .map(|h| {
            Argon2::default()
                .verify_password(password.as_bytes(), &h)
                .is_ok()
        })
        .unwrap_or(false)
}

/// Verified against when the username is unknown, so timing doesn't leak existence.
fn dummy_hash() -> &'static str {
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| hash_password("dummy-password").expect("hash dummy password"))
}

pub(crate) fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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

/// Bounds concurrent Argon2 work (each call takes ~19 MiB and a core).
/// Owned state, one per site: cloning shares the same permits.
#[derive(Clone)]
pub struct PasswordGate {
    permits: Arc<Semaphore>,
    wait: Duration,
}

impl PasswordGate {
    pub fn new(permits: usize, wait: Duration) -> PasswordGate {
        PasswordGate {
            permits: Arc::new(Semaphore::new(permits)),
            wait,
        }
    }

    /// `min(4, available cores)` slots, waiting up to 2 s for one.
    pub fn standard() -> PasswordGate {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        PasswordGate::new(cores.min(4), Duration::from_secs(2))
    }

    /// The underlying semaphore, so tests can hold permits.
    pub fn semaphore(&self) -> Arc<Semaphore> {
        self.permits.clone()
    }

    /// The stored form of `password`, hashed within the gate.
    pub(crate) async fn hash(&self, password: String) -> Result<String, AuthError> {
        Ok(self.run(move || hash_password(&password)).await??)
    }

    async fn run<T, F>(&self, f: F) -> Result<T, AuthError>
    where
        T: Send + 'static,
        F: FnOnce() -> T + Send + 'static,
    {
        let permit = tokio::time::timeout(self.wait, self.permits.clone().acquire_owned())
            .await
            .map_err(|_| AuthError::Busy)?
            .map_err(|e| AuthError::Other(e.into()))?;
        tokio::task::spawn_blocking(move || {
            let out = f();
            drop(permit);
            out
        })
        .await
        .map_err(|e| AuthError::Other(e.into()))
    }

    pub async fn create_user(
        &self,
        pool: &SqlitePool,
        username: &str,
        password: &str,
        role: &str,
    ) -> Result<User, AuthError> {
        let password = password.to_owned();
        let phc = self.run(move || hash_password(&password)).await??;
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
        let phc = row
            .as_ref()
            .map_or_else(|| dummy_hash().to_owned(), |(_, h)| h.clone());
        let password = password.to_owned();
        let ok = self.run(move || verify_password(&password, &phc)).await?;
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
        let phc = phc.unwrap_or_else(|| dummy_hash().to_owned());
        let password = password.to_owned();
        Ok(self.run(move || verify_password(&password, &phc)).await? && known)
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
        let (cur, old) = (current.to_owned(), phc.clone());
        if !self.run(move || verify_password(&cur, &old)).await? {
            return Err(AuthError::WrongPassword);
        }
        let (n, old) = (new.to_owned(), phc);
        if self.run(move || verify_password(&n, &old)).await? {
            return Err(AuthError::WeakPassword(
                "the new password must differ from the current one".into(),
            ));
        }
        let n = new.to_owned();
        let new_phc = self.run(move || hash_password(&n)).await??;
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
    let phc = hash_password(new)?;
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

/// Unbounded convenience for the CLI and tests (one call, one process);
/// the server goes through its shared [`PasswordGate`].
pub async fn create_user(
    pool: &SqlitePool,
    username: &str,
    password: &str,
    role: &str,
) -> anyhow::Result<User> {
    let gate = PasswordGate::new(1, Duration::from_secs(60));
    gate.create_user(pool, username, password, role)
        .await
        .map_err(|e| anyhow!(e))
}

pub async fn login(pool: &SqlitePool, username: &str, password: &str) -> Result<String, AuthError> {
    PasswordGate::new(1, Duration::from_secs(60))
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
    let (links, used): (i64, i64) =
        sqlx::query_as("SELECT COUNT(*), COUNT(redeemed_at) FROM setup_link WHERE user_id = ?")
            .bind(&user_id)
            .fetch_one(&mut *tx)
            .await?;
    // A way in: a password someone set (every path records the event), or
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
    if used > 0 || has_way_in {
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

/// Sets the password of the link's user, marks the link used and ends the
/// user's sessions and chat links, in one transaction; returns the username.
/// Unknown or used: `InvalidCredentials`; expired: `Expired`; a weak password
/// leaves the link usable. A used or expired link stays as a row, so
/// [`reissue_setup_link`] can tell an owner who signed in from one who
/// never did.
pub async fn redeem_setup_link(
    pool: &SqlitePool,
    token: &str,
    new_password: &str,
) -> Result<String, AuthError> {
    check_new_password(new_password)?;
    let hash = token_hash(token);
    let row: Option<(String, String, String)> = sqlx::query_as(
        "SELECT s.user_id, s.expires_at, u.username FROM setup_link s \
         JOIN users u ON u.id = s.user_id \
         WHERE s.token_hash = ? AND u.active = 1 AND s.redeemed_at IS NULL",
    )
    .bind(&hash)
    .fetch_optional(pool)
    .await?;
    let (user_id, expires_at, username) = row.ok_or(AuthError::InvalidCredentials)?;
    let now = clock::to_db(clock::now_utc());
    if expires_at <= now {
        return Err(AuthError::Expired);
    }
    // Argon2 runs only for a live token, so a guess costs one hash lookup.
    let n = new_password.to_owned();
    let phc = PasswordGate::new(1, Duration::from_secs(60))
        .run(move || hash_password(&n))
        .await??;
    let mut tx = crate::db::begin_write_in(pool).await?;
    // One use: only the request that marks the row sets the password.
    let used = sqlx::query(
        "UPDATE setup_link SET redeemed_at = ? WHERE token_hash = ? AND redeemed_at IS NULL",
    )
    .bind(&now)
    .bind(&hash);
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
    tx.commit().await?;
    Ok(username)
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
