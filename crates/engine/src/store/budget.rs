//! The spend, the alerts sent and the raised caps.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// Why here: the engine's account of money spent; no person edits a row.
pub(crate) async fn spend(
    db: impl SqliteExecutor<'_>,
    run_id: &str,
    role: &str,
    usd_micros: i64,
    rial: Option<i64>,
    at: String,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_spend (run_id, role, usd_micros, rial, at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(run_id)
    .bind(role)
    .bind(usd_micros)
    .bind(rial)
    .bind(at)
    .execute(db)
    .await
}

/// Why here: so that one threshold warns once.
pub(crate) async fn mark_alert(
    db: impl SqliteExecutor<'_>,
    window: &str,
    kind: &str,
    threshold: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT OR IGNORE INTO engine_alert_sent (\"window\", kind, threshold)
                     VALUES (?, ?, ?)",
    )
    .bind(window)
    .bind(kind)
    .bind(threshold)
    .execute(db)
    .await
}

/// Why here: nobody was told, so the next check warns again.
pub(crate) async fn unmark_alert(
    db: impl SqliteExecutor<'_>,
    window: &str,
    kind: &str,
    threshold: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("DELETE FROM engine_alert_sent WHERE \"window\" = ? AND kind = ? AND threshold = ?")
        .bind(window)
        .bind(kind)
        .bind(threshold)
        .execute(db)
        .await
}

/// Why here: written with its event in the caller's transaction.
pub(crate) async fn raise_cap(
    db: impl SqliteExecutor<'_>,
    scope: &str,
    day: &str,
    usd_micros: i64,
    by: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_cap_raise (role_or_global, day, usd_micros, by)
             VALUES (?, ?, ?, ?)",
    )
    .bind(scope)
    .bind(day)
    .bind(usd_micros)
    .bind(by)
    .execute(db)
    .await
}
