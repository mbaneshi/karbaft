//! The engine's own alerts, as the event log keeps them.

use sqlx::SqliteConnection;

/// Whether an event of `entity` with the id `key` was logged at `since` or
/// later. Asked inside the write that would log the next one.
pub(crate) async fn recorded_since(
    tx: &mut SqliteConnection,
    entity: &str,
    key: &str,
    since: &str,
) -> sqlx::Result<bool> {
    let found: Option<i64> = sqlx::query_scalar(
        "SELECT 1 FROM event_log WHERE entity_type = ?1 AND entity_id = ?2 AND at >= ?3 LIMIT 1",
    )
    .bind(entity)
    .bind(key)
    .bind(since)
    .fetch_optional(tx)
    .await?;
    Ok(found.is_some())
}
