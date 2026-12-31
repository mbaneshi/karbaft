//! `engine_step`, a run's journal.

use sqlx::SqliteExecutor;
use sqlx::sqlite::SqliteQueryResult;

/// What a chat run's steps gave.
/// Why here: the text of a conversation is cleared with the end of the run, in the same transaction.
pub(crate) async fn clear_chat_outputs(
    db: impl SqliteExecutor<'_>,
    run_id: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_step SET output = NULL
                 WHERE run_id = ?1
                   AND EXISTS (SELECT 1 FROM engine_run WHERE id = ?1 AND kind = 'chat')",
    )
    .bind(run_id)
    .execute(db)
    .await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn begin(
    db: impl SqliteExecutor<'_>,
    run_id: &str,
    step_no: i64,
    kind: &str,
    input_hash: &str,
    provenance: &str,
    at: String,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, status, started_at)
             VALUES (?, ?, ?, ?, ?, 'started', ?)").bind(run_id).bind(step_no).bind(kind).bind(input_hash).bind(provenance).bind(at).execute(db).await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn finish(
    db: impl SqliteExecutor<'_>,
    output: String,
    cost: i64,
    attrs: String,
    at: String,
    run_id: &str,
    step_no: i64,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_step
             SET status = 'done', output = ?1, cost_usd_micros = ?2, attrs = ?3, finished_at = ?4
             WHERE run_id = ?5 AND step_no = ?6 AND status = 'started'
               AND EXISTS (SELECT 1 FROM engine_run
                           WHERE id = ?5 AND lease_token = ?7 AND status = 'running')",
    )
    .bind(output)
    .bind(cost)
    .bind(attrs)
    .bind(at)
    .bind(run_id)
    .bind(step_no)
    .bind(token)
    .execute(db)
    .await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn fail(
    db: impl SqliteExecutor<'_>,
    attrs: String,
    at: String,
    run_id: &str,
    step_no: i64,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_step
             SET status = 'failed', attrs = ?1, finished_at = ?2
             WHERE run_id = ?3 AND step_no = ?4 AND status = 'started'
               AND EXISTS (SELECT 1 FROM engine_run
                           WHERE id = ?3 AND lease_token = ?5 AND status = 'running')",
    )
    .bind(attrs)
    .bind(at)
    .bind(run_id)
    .bind(step_no)
    .bind(token)
    .execute(db)
    .await
}

/// Why here: the engine's own retention, in the sweep's one transaction.
pub(crate) async fn delete(
    db: impl SqliteExecutor<'_>,
    run_ids: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("DELETE FROM engine_step WHERE run_id IN (SELECT value FROM json_each(?))")
        .bind(run_ids)
        .execute(db)
        .await
}
