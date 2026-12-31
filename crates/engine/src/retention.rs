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

use crate::store::run::due;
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

/// Removes the records of runs that finished more than
/// [`AGENT_MESSAGE_DAYS`] before `now`.
pub async fn sweep_records(pool: &SqlitePool, now: DateTime<Utc>) -> anyhow::Result<Swept> {
    let cutoff = to_db(now - Duration::days(AGENT_MESSAGE_DAYS));
    let mut swept = Swept::default();
    loop {
        let mut tx = karb_core::db::begin_write_in(pool).await?;
        let ids = due(&mut tx, &cutoff, BATCH, false).await?;
        if ids.is_empty() {
            for run_id in due(&mut tx, &cutoff, -1, true).await? {
                tracing::warn!(
                    run_id,
                    "input is no JSON: left out of the engine's retention sweep"
                );
                swept.unreadable += 1;
            }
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
