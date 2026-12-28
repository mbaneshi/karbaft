//! Chat link: a signed-in user asks for a short one-time code, an external
//! chat client redeems it with an opaque `external_ref` and receives a
//! bearer token that acts as that user (callers scope what it may do).
//!
//! Codes and tokens are credentials: only their [`crate::hash::sha256_hex`] is
//! stored, and neither appears in any error or `Debug` output. A link ends
//! on explicit revoke, expiry (30 days without use: each use slides the
//! expiry to 30 days from then, written at most about once a day), user
//! deletion, a password change or reset, and "sign out of all other
//! devices"; ordinary logout and session expiry leave it alone.

use crate::auth::{self, Actor, ActorKind, User};
use crate::clock::{Clock, now_utc, to_db};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::ids;
use chrono::{DateTime, Duration, Utc};
use rand::RngExt;
use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};

/// FD-11: agent chats, and the chat links that carry them, are kept 90 days.
pub const AGENT_MESSAGE_DAYS: i64 = 90;

const CODE_TTL_MINUTES: i64 = 10;
const LINK_TTL_DAYS: i64 = 30;
/// A use renews the expiry only when fewer than this many days remain, so
/// an active link costs at most about one extra write a day.
const LINK_RENEW_BELOW_DAYS: i64 = 29;
/// Fresh numbers tried when a new code collides with a live one.
const CODE_ATTEMPTS: usize = 5;
/// Used or expired codes are kept this long, then swept.
pub const CODE_KEEP_DAYS: i64 = 1;
/// The longest `external_ref` accepted, in characters.
pub const MAX_EXTERNAL_REF_CHARS: usize = 128;

/// A freshly issued code. `code` is shown to its user once.
pub struct IssuedCode {
    pub code: String,
    pub expires_at: String,
}

impl std::fmt::Debug for IssuedCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IssuedCode")
            .field("code", &"<redacted>")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// The result of a redeem. `token` is returned here and nowhere else.
pub struct Redeemed {
    pub token: String,
    pub link_id: String,
    pub expires_at: String,
}

impl std::fmt::Debug for Redeemed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Redeemed")
            .field("token", &"<redacted>")
            .field("link_id", &self.link_id)
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

/// An active link as its owner sees it; never carries the token or its hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, sqlx::FromRow)]
pub struct LinkInfo {
    pub id: String,
    pub external_ref: String,
    pub created_at: String,
    pub expires_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum LinkError {
    /// Unknown, expired or already used: deliberately not distinguished.
    #[error("invalid or expired code")]
    InvalidCode,
    /// `external_ref` is blank or longer than [`MAX_EXTERNAL_REF_CHARS`].
    #[error("invalid external_ref")]
    InvalidRef,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl From<sqlx::Error> for LinkError {
    fn from(e: sqlx::Error) -> Self {
        LinkError::Other(e.into())
    }
}

/// Issues `<site_prefix>-<6 digits>` for `user_sub` (= `users.id`), valid
/// for 10 minutes. Any earlier unused code of that user stops working.
/// `site_prefix` must be non-empty ASCII letters and digits.
pub async fn issue_code(
    pool: &SqlitePool,
    clock: &dyn Clock,
    user_sub: &str,
    site_prefix: &str,
) -> anyhow::Result<IssuedCode> {
    anyhow::ensure!(
        !site_prefix.is_empty() && site_prefix.chars().all(|c| c.is_ascii_alphanumeric()),
        "site prefix must be ASCII letters and digits"
    );
    let now = clock.now();
    let expires_at = to_db(now + Duration::minutes(CODE_TTL_MINUTES));
    let mut tx = crate::db::begin_write_in(pool).await?;
    sqlx::query("DELETE FROM chat_link_code WHERE user_id = ? AND used_at IS NULL")
        .bind(user_sub)
        .execute(&mut *tx)
        .await?;
    for _ in 0..CODE_ATTEMPTS {
        let n = rand::rng().random_range(0..1_000_000u32);
        let code = format!("{site_prefix}-{n:06}");
        if insert_code(&mut tx, &code, user_sub, now, &expires_at).await? {
            tx.commit().await?;
            return Ok(IssuedCode { code, expires_at });
        }
    }
    anyhow::bail!("no free link code after {CODE_ATTEMPTS} attempts")
}

/// Stores `code`'s hash for `user_sub`, first dropping a used or expired
/// row with the same hash. False when a live code already holds it.
async fn insert_code(
    conn: &mut SqliteConnection,
    code: &str,
    user_sub: &str,
    now: DateTime<Utc>,
    expires_at: &str,
) -> anyhow::Result<bool> {
    let hash = crate::hash::sha256_hex(code.as_bytes());
    sqlx::query(
        "DELETE FROM chat_link_code \
         WHERE code_hash = ? AND (used_at IS NOT NULL OR expires_at <= ?)",
    )
    .bind(&hash)
    .bind(to_db(now))
    .execute(&mut *conn)
    .await?;
    let n = sqlx::query(
        "INSERT INTO chat_link_code (code_hash, user_id, expires_at) VALUES (?, ?, ?) \
         ON CONFLICT (code_hash) DO NOTHING",
    )
    .bind(&hash)
    .bind(user_sub)
    .bind(expires_at)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    Ok(n == 1)
}

/// Redeems `code` for `external_ref` (surrounding whitespace ignored on
/// both; the trimmed ref is stored).
/// In one transaction: burns the code, revokes the user's active link and
/// any active link of `external_ref`, and creates the new link.
pub async fn redeem(
    pool: &SqlitePool,
    clock: &dyn Clock,
    code: &str,
    external_ref: &str,
) -> Result<Redeemed, LinkError> {
    let external_ref = external_ref.trim();
    if external_ref.is_empty() || external_ref.chars().count() > MAX_EXTERNAL_REF_CHARS {
        return Err(LinkError::InvalidRef);
    }
    let now = to_db(clock.now());
    let mut tx = crate::db::begin_write_in(pool).await?;
    let user_id: Option<String> = sqlx::query_scalar(
        "UPDATE chat_link_code SET used_at = ? \
         WHERE code_hash = ? AND used_at IS NULL AND expires_at > ? RETURNING user_id",
    )
    .bind(&now)
    .bind(crate::hash::sha256_hex(code.trim().as_bytes()))
    .bind(&now)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user_id else {
        return Err(LinkError::InvalidCode);
    };
    let mut replaced: Vec<(String, String)> = sqlx::query_as(
        "UPDATE chat_link SET revoked_at = ? \
         WHERE revoked_at IS NULL AND (user_id = ? OR external_ref = ?) \
         RETURNING id, user_id",
    )
    .bind(&now)
    .bind(&user_id)
    .bind(external_ref)
    .fetch_all(&mut *tx)
    .await?;
    replaced.sort();
    for (old_id, owner) in &replaced {
        link_event(
            &mut tx,
            &owner_ctx(owner),
            owner,
            "user.chat_unlinked",
            old_id,
        )
        .await?;
    }
    let secret = crate::hash::Secret::generate();
    let link_id = ids::new_id();
    let expires_at = to_db(clock.now() + Duration::days(LINK_TTL_DAYS));
    sqlx::query(
        "INSERT INTO chat_link (id, user_id, external_ref, token_hash, created_at, expires_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&link_id)
    .bind(&user_id)
    .bind(external_ref)
    .bind(&secret.hash)
    .bind(&now)
    .bind(&expires_at)
    .execute(&mut *tx)
    .await?;
    let ctx = Ctx::system(Actor::system());
    link_event(&mut tx, &ctx, &user_id, "user.chat_linked", &link_id).await?;
    tx.commit().await?;
    Ok(Redeemed {
        token: secret.text,
        link_id,
        expires_at,
    })
}

/// The active link behind `token` and its user with current permissions,
/// recording the use and, when fewer than `LINK_RENEW_BELOW_DAYS` remain,
/// sliding the expiry to `LINK_TTL_DAYS` from now (same statement, valid
/// links only). Unknown, expired, revoked or user gone: `None`.
pub async fn resolve(
    pool: &SqlitePool,
    clock: &dyn Clock,
    token: &str,
) -> anyhow::Result<Option<(String, User)>> {
    let at = clock.now();
    let now = to_db(at);
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT id, user_id FROM chat_link \
         WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(crate::hash::Secret::hash_of(token))
    .bind(&now)
    .fetch_optional(pool)
    .await?;
    let Some((link_id, user_id)) = row else {
        return Ok(None);
    };
    let Some(user) = auth::user_by_id(pool, &user_id).await? else {
        return Ok(None);
    };
    // Re-checks validity so a link revoked or expired since the SELECT is
    // neither renewed nor used.
    let used = sqlx::query(
        "UPDATE chat_link SET last_used_at = ?, \
         expires_at = CASE WHEN expires_at < ? THEN ? ELSE expires_at END \
         WHERE id = ? AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(&now)
    .bind(to_db(at + Duration::days(LINK_RENEW_BELOW_DAYS)))
    .bind(to_db(at + Duration::days(LINK_TTL_DAYS)))
    .bind(&link_id)
    .bind(&now)
    .execute(pool)
    .await?
    .rows_affected();
    if used == 0 {
        return Ok(None);
    }
    Ok(Some((link_id, user)))
}

/// `user_sub`'s active (unrevoked, unexpired) links, newest first.
pub async fn list(
    pool: &SqlitePool,
    clock: &dyn Clock,
    user_sub: &str,
) -> anyhow::Result<Vec<LinkInfo>> {
    Ok(sqlx::query_as(
        "SELECT id, external_ref, created_at, expires_at, last_used_at FROM chat_link \
         WHERE user_id = ? AND revoked_at IS NULL AND expires_at > ? \
         ORDER BY created_at DESC, id DESC",
    )
    .bind(user_sub)
    .bind(to_db(clock.now()))
    .fetch_all(pool)
    .await?)
}

/// Revokes `link_id` if it is an active link of `user_sub`; true if it was.
/// Appends `user.chat_unlinked` (actor: that user) in the same transaction.
pub async fn revoke(pool: &SqlitePool, user_sub: &str, link_id: &str) -> anyhow::Result<bool> {
    let mut tx = crate::db::begin_write_in(pool).await?;
    let n = sqlx::query(
        "UPDATE chat_link SET revoked_at = ? WHERE id = ? AND user_id = ? AND revoked_at IS NULL",
    )
    .bind(to_db(now_utc()))
    .bind(link_id)
    .bind(user_sub)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if n == 0 {
        return Ok(false);
    }
    link_event(
        &mut tx,
        &owner_ctx(user_sub),
        user_sub,
        "user.chat_unlinked",
        link_id,
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// The link's owner as the actor of its `user.chat_unlinked` event. The
/// event log records the actor's sub and kind only.
fn owner_ctx(user_sub: &str) -> Ctx {
    Ctx::system(Actor {
        sub: user_sub.to_owned(),
        username: String::new(),
        perms: Vec::new(),
        kind: ActorKind::Human,
    })
}

/// A link event on the user (K1): the payload is the link id only, never
/// the token, the code or `external_ref`.
async fn link_event(
    tx: &mut SqliteConnection,
    ctx: &Ctx,
    user_id: &str,
    event: &str,
    link_id: &str,
) -> anyhow::Result<()> {
    eventlog::append(
        tx,
        ctx,
        None,
        NewEvent {
            entity_type: "user",
            entity_id: user_id,
            event,
            before: None,
            after: Some(serde_json::json!({ "link_id": link_id })),
            changed: None,
        },
    )
    .await?;
    Ok(())
}

/// Revokes every active link of `user_sub`; returns how many.
pub async fn revoke_all_for_user(pool: &SqlitePool, user_sub: &str) -> anyhow::Result<u64> {
    let mut conn = pool.acquire().await?;
    revoke_all_in(&mut conn, user_sub).await
}

/// [`revoke_all_for_user`] on a caller's connection or transaction, so a
/// password change and the revocation commit together.
pub(crate) async fn revoke_all_in(
    conn: &mut SqliteConnection,
    user_sub: &str,
) -> anyhow::Result<u64> {
    Ok(
        sqlx::query("UPDATE chat_link SET revoked_at = ? WHERE user_id = ? AND revoked_at IS NULL")
            .bind(to_db(now_utc()))
            .bind(user_sub)
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// What one chat-link retention pass removed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Swept {
    /// Codes used or expired more than [`CODE_KEEP_DAYS`] ago.
    pub codes: u64,
    /// Links revoked or expired more than
    /// [`AGENT_MESSAGE_DAYS`] ago (`external_ref` is
    /// personal data).
    pub links: u64,
}

/// Retention (H0-4) for codes and ended links.
pub async fn sweep(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<Swept> {
    let code_cutoff = to_db(now - Duration::days(CODE_KEEP_DAYS));
    let link_cutoff = to_db(now - Duration::days(AGENT_MESSAGE_DAYS));
    Ok(Swept {
        codes: sqlx::query("DELETE FROM chat_link_code WHERE used_at < ? OR expires_at < ?")
            .bind(&code_cutoff)
            .bind(&code_cutoff)
            .execute(pool)
            .await?
            .rows_affected(),
        links: sqlx::query("DELETE FROM chat_link WHERE revoked_at < ? OR expires_at < ?")
            .bind(&link_cutoff)
            .bind(&link_cutoff)
            .execute(pool)
            .await?
            .rows_affected(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{auth, db};

    #[tokio::test]
    async fn insert_code_replaces_a_stale_row_but_not_a_live_one() {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(dir.path()).await.unwrap();
        let sub = auth::create_user(&pool, "owner", "pw-123456", "admin")
            .await
            .unwrap()
            .sub;
        let now = crate::clock::now_utc();
        let later = to_db(now + Duration::minutes(10));
        let plant = |used: Option<String>, expires: String| {
            let pool = pool.clone();
            let sub = sub.clone();
            async move {
                sqlx::query("DELETE FROM chat_link_code")
                    .execute(&pool)
                    .await
                    .unwrap();
                sqlx::query(
                    "INSERT INTO chat_link_code (code_hash, user_id, expires_at, used_at) \
                     VALUES (?, ?, ?, ?)",
                )
                .bind(crate::hash::sha256_hex(b"site-123456"))
                .bind(&sub)
                .bind(expires)
                .bind(used)
                .execute(&pool)
                .await
                .unwrap();
            }
        };
        let try_insert = || async {
            let mut conn = pool.acquire().await.unwrap();
            insert_code(&mut conn, "site-123456", &sub, now, &later)
                .await
                .unwrap()
        };

        // Used, then expired: both make way for the new code.
        plant(Some(to_db(now)), later.clone()).await;
        assert!(try_insert().await);
        plant(None, to_db(now - Duration::minutes(1))).await;
        assert!(try_insert().await);
        // Live: the caller must try another number.
        plant(None, later.clone()).await;
        assert!(!try_insert().await);
        let used: Option<String> = sqlx::query_scalar("SELECT used_at FROM chat_link_code")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(used, None);
    }
}
