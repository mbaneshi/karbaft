//! Chat link: a signed-in user asks for a short one-time code, an external
//! chat client redeems it with an opaque `external_ref` and receives a
//! bearer token that acts as that user (callers scope what it may do).
//!
//! Codes and tokens are credentials: only their [`auth::token_hash`] is
//! stored, and neither appears in any error or `Debug` output. A link ends
//! on explicit revoke, expiry (30 days, no renewal), user deletion, a
//! password change or reset, and "sign out of all other devices"; ordinary
//! logout and session expiry leave it alone.

use crate::auth::{self, User};
use crate::clock::{Clock, now_utc, to_db};
use crate::ids;
use chrono::Duration;
use rand::RngExt;
use serde::Serialize;
use sqlx::{SqliteConnection, SqlitePool};

const CODE_TTL_MINUTES: i64 = 10;
const LINK_TTL_DAYS: i64 = 30;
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
pub async fn issue_code(
    pool: &SqlitePool,
    clock: &dyn Clock,
    user_sub: &str,
    site_prefix: &str,
) -> anyhow::Result<IssuedCode> {
    let n = rand::rng().random_range(0..1_000_000u32);
    let code = format!("{site_prefix}-{n:06}");
    let expires_at = to_db(clock.now() + Duration::minutes(CODE_TTL_MINUTES));
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    sqlx::query("DELETE FROM chat_link_code WHERE user_id = ? AND used_at IS NULL")
        .bind(user_sub)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO chat_link_code (code_hash, user_id, expires_at) VALUES (?, ?, ?)")
        .bind(auth::token_hash(&code))
        .bind(user_sub)
        .bind(&expires_at)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(IssuedCode { code, expires_at })
}

/// Redeems `code` (surrounding whitespace ignored) for `external_ref`.
/// In one transaction: burns the code, revokes the user's active link and
/// any active link of `external_ref`, and creates the new link.
pub async fn redeem(
    pool: &SqlitePool,
    clock: &dyn Clock,
    code: &str,
    external_ref: &str,
) -> Result<Redeemed, LinkError> {
    if external_ref.trim().is_empty() || external_ref.chars().count() > MAX_EXTERNAL_REF_CHARS {
        return Err(LinkError::InvalidRef);
    }
    let now = to_db(clock.now());
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let user_id: Option<String> = sqlx::query_scalar(
        "UPDATE chat_link_code SET used_at = ? \
         WHERE code_hash = ? AND used_at IS NULL AND expires_at > ? RETURNING user_id",
    )
    .bind(&now)
    .bind(auth::token_hash(code.trim()))
    .bind(&now)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(user_id) = user_id else {
        return Err(LinkError::InvalidCode);
    };
    sqlx::query(
        "UPDATE chat_link SET revoked_at = ? \
         WHERE revoked_at IS NULL AND (user_id = ? OR external_ref = ?)",
    )
    .bind(&now)
    .bind(&user_id)
    .bind(external_ref)
    .execute(&mut *tx)
    .await?;
    let token = auth::new_token();
    let link_id = ids::new_id();
    let expires_at = to_db(clock.now() + Duration::days(LINK_TTL_DAYS));
    sqlx::query(
        "INSERT INTO chat_link (id, user_id, external_ref, token_hash, created_at, expires_at) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&link_id)
    .bind(&user_id)
    .bind(external_ref)
    .bind(auth::token_hash(&token))
    .bind(&now)
    .bind(&expires_at)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Redeemed {
        token,
        link_id,
        expires_at,
    })
}

/// The active link behind `token` and its user with current permissions,
/// recording the use. Unknown, expired, revoked or user gone: `None`.
pub async fn resolve(
    pool: &SqlitePool,
    clock: &dyn Clock,
    token: &str,
) -> anyhow::Result<Option<(String, User)>> {
    let now = to_db(clock.now());
    let row: Option<(String, String)> = sqlx::query_as(
        "SELECT id, user_id FROM chat_link \
         WHERE token_hash = ? AND revoked_at IS NULL AND expires_at > ?",
    )
    .bind(auth::token_hash(token))
    .bind(&now)
    .fetch_optional(pool)
    .await?;
    let Some((link_id, user_id)) = row else {
        return Ok(None);
    };
    let Some(user) = auth::user_by_id(pool, &user_id).await? else {
        return Ok(None);
    };
    sqlx::query("UPDATE chat_link SET last_used_at = ? WHERE id = ?")
        .bind(&now)
        .bind(&link_id)
        .execute(pool)
        .await?;
    Ok(Some((link_id, user)))
}

/// `user_sub`'s active (unrevoked) links, newest first.
pub async fn list(pool: &SqlitePool, user_sub: &str) -> anyhow::Result<Vec<LinkInfo>> {
    Ok(sqlx::query_as(
        "SELECT id, external_ref, created_at, expires_at, last_used_at FROM chat_link \
         WHERE user_id = ? AND revoked_at IS NULL ORDER BY created_at DESC, id DESC",
    )
    .bind(user_sub)
    .fetch_all(pool)
    .await?)
}

/// Revokes `link_id` if it is an active link of `user_sub`; true if it was.
pub async fn revoke(pool: &SqlitePool, user_sub: &str, link_id: &str) -> anyhow::Result<bool> {
    let n = sqlx::query(
        "UPDATE chat_link SET revoked_at = ? WHERE id = ? AND user_id = ? AND revoked_at IS NULL",
    )
    .bind(to_db(now_utc()))
    .bind(link_id)
    .bind(user_sub)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(n > 0)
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
