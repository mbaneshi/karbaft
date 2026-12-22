//! The assistant's part of the retention sweep: chat turns that were cut off
//! and nobody takes up again, and then the records of old finished runs.

use super::turn::{Assistant, Ended};
use crate::retention::{Swept, sweep_records};
use crate::run::{RunRow, RunStatus};
use chrono::Duration;
use serde_json::Value;

/// How long a cut-off turn is left for its message to be delivered again,
/// which takes it up where it stopped.
const RESUME_MINUTES: i64 = 60;
/// A cut-off turn that filed something and still cannot be finished after
/// this long is failed, so that its text does not stay for ever. No client
/// delivers a message again this late.
const GIVE_UP_DAYS: i64 = 7;

impl Assistant {
    /// Ends the chat runs that were cut off and then removes the records of
    /// old finished runs. A run whose lease is held is never touched. One run
    /// that cannot be handled does not stop the others.
    pub async fn sweep(&self) -> anyhow::Result<Swept> {
        let now = self.inner.clock.now();
        let runs = &self.inner.runs;
        let (mut finished, mut failed) = (0, 0);
        // A message with a key may be delivered again. After a long stop its
        // sender gets the same hour from the start of this process.
        let settled_in = now >= self.inner.booted + Duration::minutes(RESUME_MINUTES);
        let lapsed = runs
            .lapsed_chats(now - Duration::minutes(RESUME_MINUTES))
            .await
            .unwrap_or_else(|e| {
                tracing::warn!(error = %e, "cut-off chat turns not listed");
                Vec::new()
            });
        for run in lapsed {
            if run.start_key.is_some() && !settled_in {
                continue;
            }
            match self.sweep_one(&run).await {
                Ok(Ended::Finished) => finished += 1,
                Ok(Ended::Failed) => failed += 1,
                Ok(Ended::Left) => {}
                Err(e) => {
                    tracing::warn!(run_id = run.id.0, error = %e, "cut-off chat turn not swept");
                }
            }
        }
        let mut swept = sweep_records(self.inner.pool(), now).await?;
        swept.chats_finished = finished;
        swept.chats_failed = failed;
        Ok(swept)
    }

    async fn sweep_one(&self, run: &RunRow) -> anyhow::Result<Ended> {
        let conversation_id = run.input.get("conversation_id").and_then(Value::as_str);
        let _one_at_a_time = self
            .inner
            .locks
            .lock(conversation_id.unwrap_or_default())
            .await;
        let ended = self.end_one(&run.id).await?;
        let old = run.created_at <= self.inner.clock.now() - Duration::days(GIVE_UP_DAYS);
        if ended != Ended::Left || !old {
            return Ok(ended);
        }
        // Still running and not held: its settle step failed again.
        let Some(lease) = self.inner.runs.claim_cut_off(&run.id, "sweep").await? else {
            return Ok(Ended::Left);
        };
        let gone = self
            .inner
            .runs
            .set_status(&lease, RunStatus::Failed, None, None)
            .await?;
        Ok(if gone { Ended::Failed } else { Ended::Left })
    }
}
