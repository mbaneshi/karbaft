//! `engine_config_version`, the pinned configs.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// First write wins: pinning a hash that exists is a no-op.
/// Why here: the engine's pinned configs; no person edits one.
pub(crate) async fn pin(
    db: impl SqliteExecutor<'_>,
    hash: &str,
    body: String,
    loaded_at: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT OR IGNORE INTO engine_config_version (hash, body, loaded_at) VALUES (?, ?, ?)",
    )
    .bind(hash)
    .bind(body)
    .bind(loaded_at)
    .execute(db)
    .await
}
