//! Accepted inbound provider events: the de-duplication table and the replay window.
//! The route that calls these lives in the server crate (slice F2b); the retention
//! numbers are defaults here and become settings in F2c.
//! Design: docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md.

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

/// Stores an event on the caller's transaction (so the job written beside it commits with it).
/// A repeat of the same (provider, event id) is a duplicate and changes nothing.
pub async fn record(
    tx: &mut SqliteConnection,
    id: &str,
    provider: &str,
    event_id: &str,
    now: DateTime<Utc>,
    body: &str,
) -> sqlx::Result<Recorded> {
    let done = sqlx::query(
        "INSERT INTO inbound_event (id, provider, event_id, received_at, body)
         VALUES (?, ?, ?, ?, ?) ON CONFLICT (provider, event_id) DO NOTHING",
    )
    .bind(id)
    .bind(provider)
    .bind(event_id)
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

/// The stored raw body; `None` for an unknown id, and empty once the sweep has emptied it.
pub async fn body(pool: &SqlitePool, id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT body FROM inbound_event WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

/// Records the outcome of the work done for an event. Only a `new` event changes, so a retried or
/// racing job cannot overwrite a final state; `false` for an unknown id or an event already
/// `done` or `failed`.
pub async fn set_status(pool: &SqlitePool, id: &str, status: Status) -> sqlx::Result<bool> {
    Ok(
        sqlx::query("UPDATE inbound_event SET status = ? WHERE id = ? AND status = 'new'")
            .bind(status.as_str())
            .bind(id)
            .execute(pool)
            .await?
            .rows_affected()
            == 1,
    )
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
