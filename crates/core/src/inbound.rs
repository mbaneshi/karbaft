//! Accepted inbound provider events: the de-duplication table and the replay window.
//! The route that calls these lives in the server crate (slice F2b); the retention
//! numbers are defaults here and become settings in F2c.
//! Design: docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md.

use crate::capability::inbound::Verified;
use crate::clock::to_db;
use chrono::{DateTime, Duration, Utc};
use sqlx::{SqliteConnection, SqlitePool};

/// The raw body is kept this long, so a failed job can be retried; then it is emptied.
pub const BODY_DAYS: i64 = 7;
/// The row is kept this long, so its (provider, event id) key outlives the replay window and the
/// retry horizon.
pub const ROW_DAYS: i64 = 30;
/// A provider timestamp older than this is a replay.
pub const REPLAY_PAST_MINUTES: i64 = 5;
/// A provider timestamp further ahead than this is a clock fault or a forgery.
pub const REPLAY_FUTURE_MINUTES: i64 = 1;

/// The longest event id the table keeps, in bytes.
pub const MAX_EVENT_ID_BYTES: usize = 256;
/// The longest account name the table keeps, in bytes.
pub const MAX_ACCOUNT_BYTES: usize = 128;
/// The largest raw body the table keeps, in bytes.
pub const MAX_BODY_BYTES: usize = 1024 * 1024;

/// Whether a provider's timestamp is fresh enough to accept at `now`.
pub fn within_replay_window(now: DateTime<Utc>, timestamp: DateTime<Utc>) -> bool {
    timestamp >= now - Duration::minutes(REPLAY_PAST_MINUTES)
        && timestamp <= now + Duration::minutes(REPLAY_FUTURE_MINUTES)
}

/// What recording an event did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    /// A new event, stored under this id.
    New(String),
    /// The provider sent this event before; nothing was stored.
    Duplicate,
    /// The event id, account or body is over its limit; nothing was stored.
    Rejected(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    New,
    Done,
    Failed,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::New => "new",
            Status::Done => "done",
            Status::Failed => "failed",
        }
    }
}

/// Stores a verified event on the caller's transaction (so the job written beside it commits with
/// it). The key is (provider, account, event id): two bots or two pages on one site never collide.
/// A repeat of the same key is a duplicate and changes nothing. An id, account or body over its
/// limit is rejected and stored nowhere.
pub async fn record(
    tx: &mut SqliteConnection,
    id: &str,
    provider: &str,
    verified: &Verified,
    now: DateTime<Utc>,
    body: &str,
) -> sqlx::Result<Recorded> {
    if verified.event_id.len() > MAX_EVENT_ID_BYTES {
        return Ok(Recorded::Rejected("event id too long"));
    }
    if verified.account.len() > MAX_ACCOUNT_BYTES {
        return Ok(Recorded::Rejected("account too long"));
    }
    if body.len() > MAX_BODY_BYTES {
        return Ok(Recorded::Rejected("body too large"));
    }
    let done = sqlx::query(
        "INSERT INTO inbound_event (id, provider, account, event_id, received_at, body)
         VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT (provider, account, event_id) DO NOTHING",
    )
    .bind(id)
    .bind(provider)
    .bind(&verified.account)
    .bind(&verified.event_id)
    .bind(to_db(now))
    .bind(body)
    .execute(&mut *tx)
    .await?;
    Ok(if done.rows_affected() == 1 {
        Recorded::New(id.to_owned())
    } else {
        Recorded::Duplicate
    })
}

/// The stored raw body; `None` for an unknown id, and empty once the sweep has emptied it. Takes
/// the caller's connection, so a job reads it on the transaction it works in.
pub async fn body(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT body FROM inbound_event WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// Records the outcome of the work done for an event, on the caller's transaction so a job's
/// effect and its "done" commit together. A `new` event may become `done` or `failed`; a `failed`
/// one may still become `done` (its body is kept for a retry); a `done` one never changes. `false`
/// for an unknown id or a change that is not allowed.
pub async fn set_status(
    conn: &mut SqliteConnection,
    id: &str,
    status: Status,
) -> sqlx::Result<bool> {
    Ok(sqlx::query(
        "UPDATE inbound_event SET status = ?1
         WHERE id = ?2 AND (status = 'new' OR (status = 'failed' AND ?1 = 'done'))",
    )
    .bind(status.as_str())
    .bind(id)
    .execute(&mut *conn)
    .await?
    .rows_affected()
        == 1)
}

/// What one sweep removed.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Swept {
    pub bodies: u64,
    pub rows: u64,
}

/// Empties bodies older than [`BODY_DAYS`] and deletes rows older than [`ROW_DAYS`].
pub async fn sweep(pool: &SqlitePool, now: DateTime<Utc>) -> sqlx::Result<Swept> {
    let bodies =
        sqlx::query("UPDATE inbound_event SET body = '' WHERE body != '' AND received_at < ?")
            .bind(to_db(now - Duration::days(BODY_DAYS)))
            .execute(pool)
            .await?
            .rows_affected();
    let rows = sqlx::query("DELETE FROM inbound_event WHERE received_at < ?")
        .bind(to_db(now - Duration::days(ROW_DAYS)))
        .execute(pool)
        .await?
        .rows_affected();
    Ok(Swept { bodies, rows })
}
