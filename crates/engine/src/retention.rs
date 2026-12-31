//! The engine's retention sweep (issue #834, founder decision F-2a): a
//! finished run, chat or not, is removed with its steps and the approvals
//! that belong to it once it has been finished for as long as a chat message
//! is kept. A run that is queued, running, parked or waiting is never
//! removed, and neither is one with an approval still pending.
//!
//! A chat run that read a document, or came after one, stays while its
//! conversation has a message: its mark (ids only, no text) is what files
//! later turns' proposals as untrusted.
//!
//! What stays: `engine_spend` (money, no text; the budgets read it), pinned
//! configs, and in `engine_run_key` the key of a workflow run, so that the
//! same key still starts nothing.
//!
//! Cut-off chat turns are handled by [`crate::Assistant::sweep`].

use chrono::{DateTime, Duration, Utc};
use karb_core::clock::to_db;
use karb_core::retention::AGENT_MESSAGE_DAYS;
use sqlx::SqlitePool;

/// Runs removed in one write transaction.
const BATCH: i64 = 500;

/// What one sweep did. Counts only, so it can be logged as it is.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Swept {
    /// Finished runs removed.
    pub runs: u64,
    /// Their journal steps.
    pub steps: u64,
    /// Their decided approvals.
    pub approvals: u64,
    /// Cut-off chat turns whose settle step was finished.
    pub chats_finished: u64,
    /// Cut-off chat turns that were failed, which clears their text.
    pub chats_failed: u64,
    /// Old chat runs whose input is no JSON. They stay: nobody can say whether
    /// one had a document.
    pub unreadable: u64,
}

impl Swept {
    /// Something was due and nothing of it went.
    pub fn failed(&self) -> bool {
        self.unreadable > 0 && self.runs == 0
    }
}

/// Counts the old chat runs nobody can read, and names each in the log.
async fn unreadable(pool: &SqlitePool, cutoff: &str) -> anyhow::Result<u64> {
    let ids = crate::store::run::unreadable_chats(pool, cutoff).await?;
    for run_id in &ids {
        tracing::warn!(
            run_id,
            "input is no JSON: left out of the engine's retention sweep"
        );
    }
    Ok(ids.len() as u64)
}

/// Removes the records of runs that finished more than
/// [`AGENT_MESSAGE_DAYS`] before `now`.
pub async fn sweep_records(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<Swept> {
    let cutoff = to_db(now - Duration::days(AGENT_MESSAGE_DAYS));
    let mut swept = Swept::default();
    loop {
        let mut tx = karb_core::db::begin_write_in(pool).await?;
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT r.id FROM engine_run r
             WHERE r.status IN ('done', 'failed', 'cancelled', 'over_budget')
               AND r.updated_at < ?1
               AND NOT EXISTS (SELECT 1 FROM proposal p
                               WHERE p.origin = 'engine' AND p.status = 'pending'
                                 AND substr(p.key, 1, length(r.id) + 1) = r.id || ':')
               AND NOT EXISTS (SELECT 1 FROM engine_approval a
                               WHERE a.run_id = r.id AND a.status = 'pending')
               AND NOT (r.kind = 'chat' AND CASE WHEN NOT json_valid(r.input) THEN 1 ELSE
                            (json_extract(r.input, '$.document') IS NOT NULL
                             OR json_extract(r.input, '$.after_document') = 1)
                        AND (EXISTS (SELECT 1 FROM agent_message m
                                     WHERE m.conversation_id
                                         = json_extract(r.input, '$.conversation_id'))
                             OR EXISTS (SELECT 1 FROM changeset c
                                        WHERE c.status = 'proposed'
                                          AND c.conversation_id
                                              = json_extract(r.input, '$.conversation_id')))
                        END)
             LIMIT ?2",
        )
        .bind(&cutoff)
        .bind(BATCH)
        .fetch_all(&mut *tx)
        .await?;
        if ids.is_empty() {
            drop(tx);
            swept.unreadable = unreadable(pool, &cutoff).await?;
            return Ok(swept);
        }
        let set = serde_json::to_string(&ids)?;
        sqlx::query(
            "INSERT OR IGNORE INTO engine_run_key (workflow, start_key, run_id)
             SELECT workflow, start_key, id FROM engine_run
             WHERE id IN (SELECT value FROM json_each(?))
               AND workflow IS NOT NULL AND start_key IS NOT NULL",
        )
        .bind(&set)
        .execute(&mut *tx)
        .await?;
        swept.steps +=
            sqlx::query("DELETE FROM engine_step WHERE run_id IN (SELECT value FROM json_each(?))")
                .bind(&set)
                .execute(&mut *tx)
                .await?
                .rows_affected();
        // The key of an engine proposal is `<run id>:<step_no>`. Only decided
        // ones are left here: a pending one kept its run above.
        swept.approvals += sqlx::query(
            "DELETE FROM proposal
             WHERE origin = 'engine' AND status != 'pending'
               AND substr(key, 1, instr(key, ':') - 1) IN (SELECT value FROM json_each(?))",
        )
        .bind(&set)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        swept.approvals += sqlx::query(
            "DELETE FROM engine_approval WHERE run_id IN (SELECT value FROM json_each(?))",
        )
        .bind(&set)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        sqlx::query(
            "DELETE FROM engine_chat_turn WHERE run_id IN (SELECT value FROM json_each(?))",
        )
        .bind(&set)
        .execute(&mut *tx)
        .await?;
        swept.runs +=
            sqlx::query("DELETE FROM engine_run WHERE id IN (SELECT value FROM json_each(?))")
                .bind(&set)
                .execute(&mut *tx)
                .await?
                .rows_affected();
        tx.commit().await?;
    }
}
