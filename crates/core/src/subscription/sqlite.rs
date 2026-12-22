//! Every query of the subscription bookmarks: the SQLite adapter. Each
//! function joins the caller's transaction.

use sqlx::SqliteConnection;

/// An event as a subscription reads it: seq, entity type, entity id, time.
pub(super) type EventRow = (i64, String, String, String);

/// The last `seq` of the event log, 0 when it is empty.
pub(super) async fn tip_in(conn: &mut SqliteConnection) -> sqlx::Result<i64> {
    sqlx::query_scalar("SELECT COALESCE(MAX(seq), 0) FROM event_log")
        .fetch_one(conn)
        .await
}

/// Every stored bookmark as `(name, seq)`.
pub(super) async fn bookmarks_in(conn: &mut SqliteConnection) -> sqlx::Result<Vec<(String, i64)>> {
    sqlx::query_as("SELECT name, seq FROM subscription_bookmark ORDER BY name")
        .fetch_all(conn)
        .await
}

pub(super) async fn start_in(
    conn: &mut SqliteConnection,
    name: &str,
    module: &str,
    seq: i64,
    now: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO subscription_bookmark (name, module, seq, started_at) VALUES (?, ?, ?, ?)",
    )
    .bind(name)
    .bind(module)
    .bind(seq)
    .bind(now)
    .execute(conn)
    .await
    .map(drop)
}

pub(super) async fn advance_in(
    conn: &mut SqliteConnection,
    name: &str,
    seq: i64,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE subscription_bookmark SET seq = ? WHERE name = ?")
        .bind(seq)
        .bind(name)
        .execute(conn)
        .await
        .map(drop)
}

pub(super) async fn forget_in(conn: &mut SqliteConnection, name: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM subscription_bookmark WHERE name = ?")
        .bind(name)
        .execute(conn)
        .await
        .map(drop)
}

/// The events named `event` after `after` and up to `tip`, oldest first, at
/// most `limit`.
pub(super) async fn events_in(
    conn: &mut SqliteConnection,
    event: &str,
    after: i64,
    tip: i64,
    limit: i64,
) -> sqlx::Result<Vec<EventRow>> {
    sqlx::query_as(
        "SELECT seq, entity_type, entity_id, at FROM event_log
         WHERE seq > ? AND seq <= ? AND event = ? ORDER BY seq LIMIT ?",
    )
    .bind(after)
    .bind(tip)
    .bind(event)
    .bind(limit)
    .fetch_all(conn)
    .await
}
