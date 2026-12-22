//! Who a messenger may write to (messenger v2, slice F3; design:
//! docs/superpowers/specs/2026-12-21-foreign-adapter-contracts.md). One row per messenger and
//! chat records that the person opted in, how, when they last wrote, and whether they withdrew.
//! [`send`] checks it before anything leaves: a provider that needs an opt-in gets none to a
//! stranger, and a provider with a reply window gets free text only inside it. A send goes to the
//! provider named, never to a fallback: a chat id from one messenger means nothing on another.

use crate::capability::messenger::{Message, MessengerProvider, MessengerSender};
use crate::capability::sms::CapabilityError;
use crate::clock::to_db;
use chrono::{DateTime, Duration, Utc};
use sqlx::{SqliteConnection, SqlitePool};
use std::fmt;

/// A row is deleted this long after the person's last message.
pub const KEEP_DAYS: i64 = 365;

#[derive(Debug)]
pub enum SendError {
    NoProvider,
    /// The person never opted in, or withdrew.
    NotOptedIn,
    /// The reply window is closed and the message has no template.
    NeedsTemplate,
    Provider(CapabilityError),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SendError::NoProvider => write!(f, "no such messenger"),
            SendError::NotOptedIn => write!(f, "the person has not opted in"),
            SendError::NeedsTemplate => {
                write!(f, "the reply window is closed: a template is needed")
            }
            SendError::Provider(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for SendError {}

/// The person wrote to us: records the time, and creates the row (an opt-in by `how`) if there is
/// none. A withdrawal is not undone by this; only [`opt_in`] does that.
pub async fn record_inbound(
    tx: &mut SqliteConnection,
    provider: &str,
    chat_id: &str,
    user_id: &str,
    how: &str,
    at: DateTime<Utc>,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO messenger_optin (provider, chat_id, user_id, opted_in_at, how, last_inbound_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?4)
         ON CONFLICT (provider, chat_id) DO UPDATE SET last_inbound_at = excluded.last_inbound_at",
    )
    .bind(provider)
    .bind(chat_id)
    .bind(user_id)
    .bind(to_db(at))
    .bind(how)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// An explicit agreement (for example `/start` or a "yes"): opens the row and clears a withdrawal.
pub async fn opt_in(
    tx: &mut SqliteConnection,
    provider: &str,
    chat_id: &str,
    user_id: &str,
    how: &str,
    at: DateTime<Utc>,
) -> sqlx::Result<()> {
    record_inbound(&mut *tx, provider, chat_id, user_id, how, at).await?;
    sqlx::query(
        "UPDATE messenger_optin SET revoked_at = NULL, how = ?3, opted_in_at = ?4
         WHERE provider = ?1 AND chat_id = ?2 AND revoked_at IS NOT NULL",
    )
    .bind(provider)
    .bind(chat_id)
    .bind(how)
    .bind(to_db(at))
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// The person withdrew. `false` when there is no row.
pub async fn revoke(
    pool: &SqlitePool,
    provider: &str,
    chat_id: &str,
    at: DateTime<Utc>,
) -> sqlx::Result<bool> {
    Ok(
        sqlx::query("UPDATE messenger_optin SET revoked_at = ? WHERE provider = ? AND chat_id = ?")
            .bind(to_db(at))
            .bind(provider)
            .bind(chat_id)
            .execute(pool)
            .await?
            .rows_affected()
            == 1,
    )
}

/// Whether `m` may go to `chat_id` at `now` through `p`.
pub async fn gate(
    pool: &SqlitePool,
    p: &dyn MessengerProvider,
    chat_id: &str,
    m: &Message,
    now: DateTime<Utc>,
) -> Result<(), SendError> {
    let row: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT last_inbound_at, revoked_at FROM messenger_optin WHERE provider = ? AND chat_id = ?",
    )
    .bind(p.id())
    .bind(chat_id)
    .fetch_optional(pool)
    .await
    .map_err(|e| SendError::Provider(CapabilityError::Other(e.into())))?;
    let (needs_opt_in, window) = (p.requires_opt_in(), p.reply_window_hours());
    if !needs_opt_in && window.is_none() {
        return Ok(());
    }
    let live = row.as_ref().filter(|(_, revoked)| revoked.is_none());
    if needs_opt_in && live.is_none() {
        return Err(SendError::NotOptedIn);
    }
    if let Some(hours) = window {
        let open = live
            .and_then(|(last, _)| DateTime::parse_from_rfc3339(last).ok())
            .is_some_and(|last| now <= last.to_utc() + Duration::hours(i64::from(hours)));
        if !open && m.template.is_none() {
            return Err(SendError::NeedsTemplate);
        }
    }
    Ok(())
}

/// Sends `m` through the provider named `provider_id` after the gate, and no other provider.
pub async fn send(
    pool: &SqlitePool,
    senders: &MessengerSender,
    provider_id: &str,
    chat_id: &str,
    m: &Message,
    now: DateTime<Utc>,
) -> Result<String, SendError> {
    let p = senders.provider(provider_id).ok_or(SendError::NoProvider)?;
    gate(pool, p.as_ref(), chat_id, m, now).await?;
    p.send_message(chat_id, m)
        .await
        .map_err(SendError::Provider)
}

/// Deletes the rows past [`KEEP_DAYS`]; returns how many.
pub async fn sweep(pool: &SqlitePool, now: DateTime<Utc>) -> sqlx::Result<u64> {
    Ok(
        sqlx::query("DELETE FROM messenger_optin WHERE last_inbound_at < ?")
            .bind(to_db(now - Duration::days(KEEP_DAYS)))
            .execute(pool)
            .await?
            .rows_affected(),
    )
}
