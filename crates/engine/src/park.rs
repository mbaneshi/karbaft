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
}

#[async_trait]
pub trait ApprovalLookup: Send + Sync {
    async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TickReport {
    pub woken: usize,
    pub resumed: usize,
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
    /// `parked_on` is kept so the runner can read the decision.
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
        let mut resumed = 0;
        for row in parked {
            let id: String = row.try_get("id")?;
            let on: String = row.try_get("parked_on")?;
            let Some(approval_id) = on.strip_prefix("approval:") else {
                continue;
            };
            if self.approvals.status(approval_id).await? == ApprovalStatus::Pending {
                continue;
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
        Ok(TickReport { woken, resumed })
    }
}
