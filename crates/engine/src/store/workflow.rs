//! `engine_workflow`, which workflows are on.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// Why here: a workflow's switch, written with its event in one transaction.
pub(crate) async fn switch_on(
    db: impl SqliteExecutor<'_>,
    name: &str,
    owner_sub: &str,
    at: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_workflow (name, enabled, owner_sub, set_at) VALUES (?, 1, ?, ?)
                 ON CONFLICT (name) DO UPDATE SET enabled = 1, owner_sub = excluded.owner_sub,
                                                  set_at = excluded.set_at",
    )
    .bind(name)
    .bind(owner_sub)
    .bind(at)
    .execute(db)
    .await
}

/// Why here: as `switch_on`.
pub(crate) async fn switch_off(
    db: impl SqliteExecutor<'_>,
    at: &str,
    name: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("UPDATE engine_workflow SET enabled = 0, set_at = ? WHERE name = ?")
        .bind(at)
        .bind(name)
        .execute(db)
        .await
}
