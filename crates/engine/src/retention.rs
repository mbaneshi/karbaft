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
use karb_core::proposal::Proposals;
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
               AND NOT (r.kind = 'chat'
                        AND (json_extract(r.input, '$.document') IS NOT NULL
                             OR json_extract(r.input, '$.after_document') = 1)
                        AND (EXISTS (SELECT 1 FROM agent_message m
                                     WHERE m.conversation_id
                                         = json_extract(r.input, '$.conversation_id'))
                             OR EXISTS (SELECT 1 FROM changeset c
                                        WHERE c.status = 'proposed'
                                          AND c.conversation_id
                                              = json_extract(r.input, '$.conversation_id'))))
             LIMIT ?2",
        )
        .bind(&cutoff)
        .bind(BATCH)
        .fetch_all(&mut *tx)
        .await?;
        if ids.is_empty() {
            return Ok(swept);
        }
        let set = serde_json::to_string(&ids)?;
        crate::store::run::keep_keys(&mut *tx, &set).await?;
        swept.steps += crate::store::journal::delete(&mut *tx, &set)
            .await?
            .rows_affected();
        // The key of an engine proposal is `<run id>:<step_no>`. Only decided
        // ones are left here: a pending one kept its run above.
        let prefixes: Vec<String> = ids.iter().map(|id| format!("{id}:")).collect();
        swept.approvals += Proposals::forget_decided(&mut tx, "engine", &prefixes).await?;
        swept.approvals += crate::store::run::delete_approvals(&mut *tx, &set)
            .await?
            .rows_affected();
        crate::store::chat::delete_turns(&mut *tx, &set).await?;
        swept.runs += crate::store::run::delete(&mut *tx, &set)
            .await?
            .rows_affected();
        tx.commit().await?;
    }
}
