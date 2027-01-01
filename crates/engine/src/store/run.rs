//! `engine_run` and what belongs to a run.

use crate::run::NewRun;
use sqlx::sqlite::{SqliteQueryResult, SqliteRow};
use sqlx::{SqliteConnection, SqliteExecutor};

/// A chat run, already claimed by the request that works it.
/// Why here: a run's journal, written under a lease that may end at any moment.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn insert_chat(
    db: impl SqliteExecutor<'_>,
    id: &str,
    r: &NewRun,
    now: &str,
    owner_sub: &str,
    key: Option<&str>,
    worker: &str,
    expires: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at, owner_sub, start_key, kind,
                                     lease_worker, lease_token, lease_expires_at)
             VALUES (?, ?, ?, ?, ?, 'running', ?, ?, ?, 0, ?, ?, ?, ?, 'chat', ?, 1, ?)",
    )
    .bind(id)
    .bind(&r.role)
    .bind(&r.pack)
    .bind(&r.config_hash)
    .bind(&r.code_version)
    .bind(r.input.to_string())
    .bind(i64::from(r.max_turns))
    .bind(r.budget_usd_micros)
    .bind(now)
    .bind(now)
    .bind(owner_sub)
    .bind(key)
    .bind(worker)
    .bind(expires)
    .execute(db)
    .await
}

/// A queued run that a workflow starts.
/// Why here: with its own event in the same transaction.
pub(crate) async fn insert_started(
    db: impl SqliteExecutor<'_>,
    id: &str,
    r: &NewRun,
    now: &str,
    owner_sub: &str,
    workflow: &str,
    key: Option<&str>,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at, owner_sub, workflow, start_key)
             VALUES (?, ?, ?, ?, ?, 'queued', ?, ?, ?, 0, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(&r.role)
    .bind(&r.pack)
    .bind(&r.config_hash)
    .bind(&r.code_version)
    .bind(r.input.to_string())
    .bind(i64::from(r.max_turns))
    .bind(r.budget_usd_micros)
    .bind(now)
    .bind(now)
    .bind(owner_sub)
    .bind(workflow)
    .bind(key)
    .execute(db)
    .await
}

/// A queued run.
/// Why here: with its own event in the same transaction.
pub(crate) async fn insert_queued(
    db: impl SqliteExecutor<'_>,
    id: &str,
    r: &NewRun,
    now: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, 'queued', ?, ?, ?, 0, ?, ?)",
    )
    .bind(id)
    .bind(&r.role)
    .bind(&r.pack)
    .bind(&r.config_hash)
    .bind(&r.code_version)
    .bind(r.input.to_string())
    .bind(i64::from(r.max_turns))
    .bind(r.budget_usd_micros)
    .bind(now)
    .bind(now)
    .execute(db)
    .await
}

/// Takes a lapsed chat run; gives the new token.
/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn take_over(
    db: impl SqliteExecutor<'_>,
    worker: &str,
    expires: &str,
    now: &str,
    id: &str,
) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "UPDATE engine_run
                     SET lease_worker = ?1, lease_token = lease_token + 1,
                         lease_expires_at = ?2, updated_at = ?3
                     WHERE id = ?4
                     RETURNING lease_token",
    )
    .bind(worker)
    .bind(expires)
    .bind(now)
    .bind(id)
    .fetch_one(db)
    .await
}

/// Claims the runs that are due.
/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn claim_due(
    db: impl SqliteExecutor<'_>,
    worker: &str,
    expires: &str,
    now: &str,
    limit: i64,
) -> sqlx::Result<Vec<SqliteRow>> {
    sqlx::query(
        "UPDATE engine_run
             SET status = 'running', lease_worker = ?1, lease_token = lease_token + 1,
                 lease_expires_at = ?2, updated_at = ?3
             WHERE id IN (
                 SELECT id FROM engine_run
                 WHERE kind = 'run'
                   AND (status = 'queued' OR (status = 'running' AND lease_expires_at <= ?3))
                 ORDER BY created_at, id LIMIT ?4)
             RETURNING id, lease_token",
    )
    .bind(worker)
    .bind(expires)
    .bind(now)
    .bind(limit)
    .fetch_all(db)
    .await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn renew(
    db: impl SqliteExecutor<'_>,
    expires: String,
    now: String,
    id: &str,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run SET lease_expires_at = ?, updated_at = ?
             WHERE id = ? AND lease_token = ? AND status = 'running'",
    )
    .bind(expires)
    .bind(now)
    .bind(id)
    .bind(token)
    .execute(db)
    .await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn release(
    db: impl SqliteExecutor<'_>,
    now: String,
    id: &str,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run SET lease_expires_at = ?
             WHERE id = ? AND lease_token = ? AND status = 'running'",
    )
    .bind(now)
    .bind(id)
    .bind(token)
    .execute(db)
    .await
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn claim_cut_off(
    db: impl SqliteExecutor<'_>,
    worker: &str,
    expires: String,
    now: String,
    id: &str,
) -> sqlx::Result<Option<i64>> {
    sqlx::query_scalar(
        "UPDATE engine_run
             SET lease_worker = ?1, lease_token = lease_token + 1,
                 lease_expires_at = ?2, updated_at = ?3
             WHERE id = ?4 AND kind = 'chat' AND status = 'running' AND lease_expires_at <= ?3
             RETURNING lease_token",
    )
    .bind(worker)
    .bind(expires)
    .bind(now)
    .bind(id)
    .fetch_optional(db)
    .await
}

/// Once: the last message the chat run sees.
/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn set_history_seq(
    db: impl SqliteExecutor<'_>,
    id: &str,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run
             SET input = json_set(input, '$.history_seq',
                 (SELECT COALESCE(MAX(seq), 0) FROM agent_message
                  WHERE conversation_id = json_extract(engine_run.input, '$.conversation_id')),
                 '$.after_document',
                 (SELECT EXISTS (SELECT 1 FROM engine_run e
                  WHERE e.kind = 'chat' AND e.id != engine_run.id
                    AND e.owner_sub = engine_run.owner_sub
                    AND json_extract(e.input, '$.conversation_id')
                        = json_extract(engine_run.input, '$.conversation_id')
                    AND (json_extract(e.input, '$.document') IS NOT NULL
                         OR json_extract(e.input, '$.after_document') = 1))))
             WHERE id = ? AND lease_token = ? AND kind = 'chat'
               AND json_extract(input, '$.history_seq') IS NULL",
    )
    .bind(id)
    .bind(token)
    .execute(db)
    .await
}

/// Moves a running run while the token matches.
/// Why here: a run's journal, written under a lease that may end at any moment.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn set_status(
    db: impl SqliteExecutor<'_>,
    status: &str,
    wake_at: Option<String>,
    parked_on: Option<&str>,
    now: String,
    released: bool,
    id: &str,
    token: i64,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run
             SET status = ?1, wake_at = ?2, parked_on = ?3, updated_at = ?4,
                 lease_worker = CASE WHEN ?5 THEN NULL ELSE lease_worker END,
                 lease_expires_at = CASE WHEN ?5 THEN NULL ELSE lease_expires_at END,
                 start_key = CASE
                     WHEN kind = 'chat' AND ?1 IN ('failed', 'cancelled', 'over_budget') THEN NULL
                     ELSE start_key END
             WHERE id = ?6 AND lease_token = ?7 AND status = 'running'",
    )
    .bind(status)
    .bind(wake_at)
    .bind(parked_on)
    .bind(now)
    .bind(released)
    .bind(id)
    .bind(token)
    .execute(db)
    .await
}

/// A chat run's input once its words are gone: the keys the program reads a
/// row by, and no other. One not listed here does not outlast the run; one not
/// on the row is not added (`json_patch` drops a null).
macro_rules! emptied_chat_input {
    () => {
        "json_patch('{}', json_object(
             'text', '',
             'conversation_id', json_extract(input, '$.conversation_id'),
             'history_seq', json_extract(input, '$.history_seq'),
             'after_document', json_extract(input, '$.after_document'),
             'document', json_extract(input, '$.document'),
             'turn_ref', json_extract(input, '$.turn_ref'),
             'views', json_extract(input, '$.views')))"
    };
}

/// Why here: a run's journal, written under a lease that may end at any moment.
pub(crate) async fn clear_chat_text(
    db: impl SqliteExecutor<'_>,
    id: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(concat!(
        "UPDATE engine_run SET input = ",
        emptied_chat_input!(),
        " WHERE id = ? AND kind = 'chat'",
    ))
    .bind(id)
    .execute(db)
    .await
}

/// Cancels one run of a person who is switched off.
/// Why here: with its own event in the same transaction.
pub(crate) async fn cancel_owned(
    db: impl SqliteExecutor<'_>,
    id: &str,
    now: &str,
    origin: &str,
    proposed: bool,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(concat!(
        "UPDATE engine_run
                 SET status = 'cancelled', wake_at = NULL, parked_on = NULL, updated_at = ?2,
                     lease_worker = NULL, lease_expires_at = NULL,
                     lease_token = lease_token + 1,
                     input = CASE WHEN kind = 'chat' THEN ",
        emptied_chat_input!(),
        " ELSE input END,
                     start_key = CASE
                         WHEN kind = 'chat'
                          AND NOT EXISTS (SELECT 1 FROM engine_step
                                          WHERE run_id = ?1 AND kind = 'handoff')
                          AND NOT EXISTS (SELECT 1 FROM engine_chat_turn WHERE run_id = ?1)
                          AND NOT ?4
                          AND NOT EXISTS (SELECT 1 FROM proposal
                                          WHERE origin = ?3
                                            AND substr(key, 1, length(?1 || ':')) = ?1 || ':')
                         THEN NULL ELSE start_key END
                 WHERE id = ?1",
    ))
    .bind(id)
    .bind(now)
    .bind(origin)
    .bind(proposed)
    .execute(db)
    .await
}

/// Why here: the engine's own scheduler step; only the program changes the state, without an event.
pub(crate) async fn wake_due(
    db: impl SqliteExecutor<'_>,
    now: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run SET status = 'queued', wake_at = NULL, updated_at = ?1
             WHERE status = 'waiting' AND wake_at IS NOT NULL AND wake_at <= ?1",
    )
    .bind(now)
    .execute(db)
    .await
}

/// Why here: the engine's own scheduler step; only the program changes the state, without an event.
pub(crate) async fn queue_decided(
    db: impl SqliteExecutor<'_>,
    now: &str,
    id: &str,
    parked_on: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run SET status = 'queued', updated_at = ?1
                 WHERE id = ?2 AND status = 'parked' AND parked_on = ?3",
    )
    .bind(now)
    .bind(id)
    .bind(parked_on)
    .execute(db)
    .await
}

/// Why here: with the row of the spending in one transaction.
pub(crate) async fn add_spent(
    db: impl SqliteExecutor<'_>,
    usd_micros: i64,
    now: String,
    id: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "UPDATE engine_run SET spent_usd_micros = spent_usd_micros + ?, updated_at = ?
             WHERE id = ?",
    )
    .bind(usd_micros)
    .bind(now)
    .bind(id)
    .execute(db)
    .await
}

/// So a swept workflow run's key still starts nothing.
/// Why here: the engine's own retention, in the sweep's one transaction.
pub(crate) async fn keep_keys(
    db: impl SqliteExecutor<'_>,
    ids: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query(
        "INSERT OR IGNORE INTO engine_run_key (workflow, start_key, run_id)
             SELECT workflow, start_key, id FROM engine_run
             WHERE id IN (SELECT value FROM json_each(?))
               AND workflow IS NOT NULL AND start_key IS NOT NULL",
    )
    .bind(ids)
    .execute(db)
    .await
}

/// Why here: the engine's own retention, in the sweep's one transaction.
pub(crate) async fn delete_approvals(
    db: impl SqliteExecutor<'_>,
    run_ids: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("DELETE FROM engine_approval WHERE run_id IN (SELECT value FROM json_each(?))")
        .bind(run_ids)
        .execute(db)
        .await
}

/// Why here: the engine's own retention, in the sweep's one transaction.
pub(crate) async fn delete(
    db: impl SqliteExecutor<'_>,
    ids: &str,
) -> sqlx::Result<SqliteQueryResult> {
    sqlx::query("DELETE FROM engine_run WHERE id IN (SELECT value FROM json_each(?))")
        .bind(ids)
        .execute(db)
        .await
}

/// The runs that finished before `cutoff` and may go, at most `limit` of them
/// (-1: all). With `unreadable` the others that are due: chat runs whose input
/// is no JSON, of which nobody can say whether they had a document. The input
/// is read in a CASE: SQLite promises no order for AND.
pub(crate) async fn due(
    tx: &mut SqliteConnection,
    cutoff: &str,
    limit: i64,
    unreadable: bool,
) -> sqlx::Result<Vec<String>> {
    sqlx::query_scalar(
        "SELECT r.id FROM engine_run r
         WHERE r.status IN ('done', 'failed', 'cancelled', 'over_budget')
           AND r.updated_at < ?1
           AND NOT EXISTS (SELECT 1 FROM proposal p
                           WHERE p.origin = 'engine' AND p.status = 'pending'
                             AND substr(p.key, 1, length(r.id) + 1) = r.id || ':')
           AND NOT EXISTS (SELECT 1 FROM engine_approval a
                           WHERE a.run_id = r.id AND a.status = 'pending')
           AND CASE WHEN r.kind != 'chat' THEN NOT ?3
                    WHEN NOT json_valid(r.input) THEN ?3
                    ELSE NOT ?3 AND NOT (
                        (json_extract(r.input, '$.document') IS NOT NULL
                         OR json_extract(r.input, '$.after_document') = 1)
                        AND (EXISTS (SELECT 1 FROM agent_message m
                                     WHERE m.conversation_id
                                         = json_extract(r.input, '$.conversation_id'))
                             OR EXISTS (SELECT 1 FROM changeset c
                                        WHERE c.status = 'proposed'
                                          AND c.conversation_id
                                              = json_extract(r.input, '$.conversation_id'))))
               END
         LIMIT ?2",
    )
    .bind(cutoff)
    .bind(limit)
    .bind(unreadable)
    .fetch_all(tx)
    .await
}
