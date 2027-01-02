//! `engine_schema_version`.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// Why here: the engine's own tables say which shape they have.
pub(crate) async fn set_version(
    db: impl SqliteExecutor<'_>,
    version: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("UPDATE engine_schema_version SET version = ?")
        .bind(version)
        .execute(db)
        .await
}

/// Why here: the first row of the engine's own shape number, which is
/// `schema::BASELINE` (`tests/schema.rs` is red when the two differ).
pub(crate) async fn seed_version(db: impl SqliteExecutor<'_>) -> sqlx::Result<SqliteQueryResult> {
    sqlx::raw_sql(
        "INSERT INTO engine_schema_version (version)
         SELECT 6 WHERE NOT EXISTS (SELECT 1 FROM engine_schema_version)",
    )
    .execute(db)
    .await
}
