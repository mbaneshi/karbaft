//! The engine's side of approvals. The store, the decision and its events are
//! the kernel's (`karb_core::proposal`); this adapter files a run's tool step
//! as a proposal under origin `engine` and reads it back, and `EngineGuard`
//! holds the two checks that are the engine's business.

use crate::config::RiskTier;
use crate::control::{Control, ControlDecision};
use crate::journal::{Provenance, effect_key};
use crate::park::{ApprovalLookup, ApprovalStatus};
use crate::run::RunId;
use async_trait::async_trait;
use chrono::Duration;
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::proposal::{ApproveGuard, NewProposal, Proposal, ProposalError, Proposals, refused};
use serde_json::Value;
use sqlx::SqlitePool;

/// The origin the engine files its proposals under.
const ORIGIN: &str = "engine";
/// The default wait for a decision; `budgets.approval_ttl_hours` overrides it.
const DEFAULT_TTL_HOURS: i64 = 24;

#[derive(Debug, thiserror::Error)]
pub enum ApprovalError {
    #[error("too many approvals are waiting for a decision")]
    QueueFull,
}

#[derive(Clone)]
pub struct ApprovalStore {
    proposals: Proposals,
    ttl: Duration,
}

impl ApprovalStore {
    pub fn new(proposals: Proposals) -> ApprovalStore {
        ApprovalStore {
            proposals,
            ttl: Duration::hours(DEFAULT_TTL_HOURS),
        }
    }

    /// How long a pending approval waits for a decision before it expires.
    pub fn with_ttl(mut self, ttl: Duration) -> ApprovalStore {
        self.ttl = ttl;
        self
    }

    /// Queues an approval for a run's tool step and returns its id.
    /// Idempotent while pending. A full queue is `ApprovalError::QueueFull`.
    #[allow(clippy::too_many_arguments)] // the signature the approval flow is specified with
    pub async fn request(
        &self,
        ctx: &Ctx,
        run: &RunId,
        step_no: i64,
        tool: &str,
        input: &Value,
        summary: &str,
        provenance: Provenance,
    ) -> anyhow::Result<String> {
        let key = format!("{}:{step_no}", run.0);
        let effect = effect_key(run, step_no);
        let new = NewProposal {
            origin: ORIGIN,
            key: &key,
            command: tool,
            input,
            summary,
            provenance,
            effect_key: Some(&effect),
            ttl: Some(self.ttl),
        };
        self.proposals.propose(ctx, new).await.map_err(|e| {
            match e.downcast_ref::<ProposalError>() {
                Some(ProposalError::QueueFull) => ApprovalError::QueueFull.into(),
                None => e,
            }
        })
    }

    pub async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus> {
        self.proposals.status(id).await
    }

    /// Settles a pending approval that is past its expiry and returns its
    /// status afterwards (see `Proposals::expire`).
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ApprovalStatus> {
        self.proposals.expire(ctx, id).await
    }

    pub async fn check_unchanged(
        &self,
        id: &str,
        tool: &str,
        input: &Value,
    ) -> anyhow::Result<bool> {
        self.proposals.check_unchanged(id, tool, input).await
    }

    pub async fn result(&self, id: &str) -> anyhow::Result<Option<Value>> {
        self.proposals.result(id).await
    }
}

#[async_trait]
impl ApprovalLookup for ApprovalStore {
    async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus> {
        self.proposals.status(id).await
    }
}

/// What an engine approval must pass before its command runs: the run is
/// still parked on it, and no kill switch covers the run's role.
pub struct EngineGuard {
    pool: SqlitePool,
    control: Control,
}

impl EngineGuard {
    pub fn new(pool: SqlitePool, control: Control) -> EngineGuard {
        EngineGuard { pool, control }
    }
}

#[async_trait]
impl ApproveGuard for EngineGuard {
    async fn may_approve(&self, p: &Proposal) -> Result<(), CommandError> {
        let id = &p.id;
        let stale = || {
            refused(
                "approval.stale",
                format!("approval {id}: its run no longer waits on it"),
            )
        };
        let (run_id, _step) = p.key.rsplit_once(':').ok_or_else(stale)?;
        let run: Option<(String, Option<String>, String)> =
            sqlx::query_as("SELECT status, parked_on, role FROM engine_run WHERE id = ?")
                .bind(run_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(anyhow::Error::from)?;
        let parked_here = format!("approval:{id}");
        let role = match run {
            Some((s, on, role)) if s == "parked" && on.as_deref() == Some(&parked_here) => role,
            _ => return Err(stale()),
        };
        // An emergency stop stops approved actions too. Every approval-gated
        // action is at least R3 in effect. The message names the switch only.
        if let ControlDecision::Stop { reason } = self.control.check(&role, RiskTier::R3).await? {
            return Err(refused("approval.held", reason));
        }
        Ok(())
    }
}
