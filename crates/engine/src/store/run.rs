//! `engine_run`: what the retention sweep asks beside its own statement.

use sqlx::SqlitePool;

/// The chat runs that finished before `cutoff` and whose input is no JSON.
pub(crate) async fn unreadable_chats(pool: &SqlitePool, cutoff: &str) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT id FROM engine_run
         WHERE status IN ('done', 'failed', 'cancelled', 'over_budget')
           AND updated_at < ? AND kind = 'chat' AND NOT json_valid(input)",
    )
    .bind(cutoff)
    .fetch_all(pool)
    .await
}
