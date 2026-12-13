//! Park, wake and resume: the scheduler moves `waiting` runs whose
//! `wake_at` has passed, and `parked` runs whose approval is decided, back
//! to `queued`. It is not a lease holder, so every transition is a guarded
//! UPDATE that can only match the row in the expected state.

use crate::run::RunStore;
use async_trait::async_trait;
use karb_core::clock::{Clock, to_db};
use sqlx::Row;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    /// Nobody decided in time; the run is re-queued to fail the step.
    Expired,
}

/// Looks up an approval's decision. An unknown id should be an `Err`.
/// The scheduler queues a run on any status but Pending (decided, or expired);
/// the runner reads the decision from the approval store.
#[async_trait]
pub trait ApprovalLookup: Send + Sync {
    async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TickReport {
    pub woken: usize,
    pub resumed: usize,
    /// Parked runs whose approval lookup failed this tick (skipped, retried next tick).
    pub errors: usize,
}

pub struct Scheduler {
    runs: RunStore,
    approvals: Arc<dyn ApprovalLookup>,
    clock: Arc<dyn Clock>,
}

impl Scheduler {
    pub fn new(
        runs: RunStore,
        approvals: Arc<dyn ApprovalLookup>,
        clock: Arc<dyn Clock>,
    ) -> Scheduler {
        Scheduler {
            runs,
            approvals,
            clock,
        }
    }

    /// One pass: wake due timers, then resume runs whose approval is decided.
    /// `parked_on` is kept so the runner can read the decision. Any decided
    /// status (Approved or Rejected) queues the run. A failing lookup is
    /// logged and counted in `errors`; it never aborts the tick.
    pub async fn tick(&self) -> anyhow::Result<TickReport> {
        let now = to_db(self.clock.now());
        let woken = sqlx::query(
            "UPDATE engine_run SET status = 'queued', wake_at = NULL, updated_at = ?1
             WHERE status = 'waiting' AND wake_at IS NOT NULL AND wake_at <= ?1",
        )
        .bind(&now)
        .execute(&self.runs.pool)
        .await?
        .rows_affected() as usize;

        let parked = sqlx::query(
            "SELECT id, parked_on FROM engine_run
             WHERE status = 'parked' AND parked_on LIKE 'approval:%'",
        )
        .fetch_all(&self.runs.pool)
        .await?;
        let (mut resumed, mut errors) = (0, 0);
        for row in parked {
            let id: String = row.try_get("id")?;
            let on: String = row.try_get("parked_on")?;
            let Some(approval_id) = on.strip_prefix("approval:") else {
                continue;
            };
            match self.approvals.status(approval_id).await {
                Ok(ApprovalStatus::Pending) => continue,
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(run_id = %id, error = %e, "approval lookup failed");
                    errors += 1;
                    continue;
                }
            }
            let res = sqlx::query(
                "UPDATE engine_run SET status = 'queued', updated_at = ?1
                 WHERE id = ?2 AND status = 'parked' AND parked_on = ?3",
            )
            .bind(&now)
            .bind(&id)
            .bind(&on)
            .execute(&self.runs.pool)
            .await?;
            resumed += res.rows_affected() as usize;
        }
        Ok(TickReport {
            woken,
            resumed,
            errors,
        })
    }
}
