//! The latest time the site has seen, as its database tells it.

use sqlx::SqlitePool;

/// Of the latest event and the latest start of a period. A renewal's start is
/// left out: it is the end of the period before it, and may be still to come.
pub(crate) async fn latest(pool: &SqlitePool) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "SELECT MAX(at) FROM (
           SELECT MAX(at) AS at FROM event_log
           UNION ALL
           SELECT MAX(starts_at) FROM site_entitlement e
           WHERE NOT EXISTS (SELECT 1 FROM site_entitlement b
             WHERE b.feature = e.feature AND b.id < e.id AND b.expires_at = e.starts_at))",
    )
    .fetch_one(pool)
    .await
}
