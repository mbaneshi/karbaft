//! `engine_control`, the engine's switches.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// Why here: a switch of the engine, written with its event in one transaction.
pub(crate) async fn set(
    db: impl SqliteExecutor<'_>,
    key: &str,
    value: i64,
    by: &str,
    at: String,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_control (key, value, set_by, set_at) VALUES (?, ?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET
               value = excluded.value, set_by = excluded.set_by, set_at = excluded.set_at",
    )
    .bind(key)
    .bind(value)
    .bind(by)
    .bind(at)
    .execute(db)
    .await
}
