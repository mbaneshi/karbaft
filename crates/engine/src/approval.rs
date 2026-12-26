//! The engine's side of approvals. The store, the decision and its events are
//! the kernel's (`karb_core::proposal`); this adapter files a run's tool step
//! as a proposal under origin `engine` and reads it back, and `EngineGuard`
//! holds the two checks that are the engine's business.

use crate::config::RiskTier;
use crate::control::{Control, ControlDecision};
use crate::journal::{Provenance, effect_cause};
use crate::park::{ApprovalLookup, ApprovalStatus};
use crate::run::RunId;
use async_trait::async_trait;
use chrono::Duration;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::proposal::{
    ApproveGuard, DEFAULT_TTL_HOURS, NewProposal, Proposal, ProposalError, Proposals, refused,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;

/// The origin the engine files its proposals under.
const ORIGIN: &str = "engine";

#[derive(Debug, thiserror::Error)]
pub enum ApprovalError {
    #[error("too many approvals are waiting for a decision")]
    QueueFull,
}

#[derive(Clone)]
pub struct ApprovalStore {
    proposals: Proposals,
    /// For the list command's audit event and the cause of an approved step.
    pool: SqlitePool,
    ttl: Duration,
}

impl ApprovalStore {
    pub fn new(proposals: Proposals, pool: SqlitePool) -> ApprovalStore {
        ApprovalStore {
            proposals,
            pool,
            // The kernel's default wait; `budgets.approval_ttl_hours` overrides it.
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
        let effect = effect_cause(&self.pool, run, step_no).await?;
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
        type Row = (
            String,
            Option<String>,
            String,
            Option<String>,
            Option<String>,
        );
        let run: Option<Row> = sqlx::query_as(
            "SELECT r.status, r.parked_on, r.role, r.workflow,
                    (SELECT w.owner_sub FROM engine_workflow w
                     WHERE w.name = r.workflow AND w.enabled = 1
                       AND w.owner_sub = r.owner_sub
                       AND EXISTS (SELECT 1 FROM users u
                                   WHERE u.id = r.owner_sub AND u.active = 1))
             FROM engine_run r WHERE r.id = ?",
        )
        .bind(run_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(anyhow::Error::from)?;
        let parked_here = format!("approval:{id}");
        let role = match run {
            Some((s, on, role, workflow, lends))
                if s == "parked" && on.as_deref() == Some(&parked_here) =>
            {
                // A workflow that was turned off, taken by another person,
                // or whose owner is gone no longer acts: its waiting
                // approvals cannot be approved (they can be rejected).
                if workflow.is_some() && lends.is_none() {
                    return Err(refused(
                        "engine.workflow.off",
                        format!("approval {id}: its workflow is off or has another owner"),
                    ));
                }
                role
            }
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

/// An engine approval waiting for a decision, as `engine.approval.list`
/// shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PendingApproval {
    pub id: String,
    pub run_id: String,
    pub tool: String,
    pub input: Value,
    pub content_hash: String,
    pub summary: String,
    pub provenance: String,
    pub requested_at: String,
    pub step_no: Option<i64>,
    pub expires_at: Option<String>,
}

impl From<Proposal> for PendingApproval {
    fn from(p: Proposal) -> PendingApproval {
        // The key is `<run id>:<step_no>`; split at the last colon.
        let (run_id, step_no) = match p.key.rsplit_once(':') {
            Some((run, step)) => (run.to_owned(), step.parse().ok()),
            None => (p.key.clone(), None),
        };
        PendingApproval {
            id: p.id,
            run_id,
            tool: p.command,
            input: p.input,
            content_hash: p.content_hash,
            summary: p.summary,
            provenance: p.provenance,
            requested_at: p.created_at,
            step_no,
            expires_at: Some(p.expires_at),
        }
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct DecideInput {
    pub id: String,
    pub approve: bool,
}

/// `engine.approval.decide`: an alias of `proposal.decide` for proposals the
/// engine filed, so a role that holds only `engine:approve` keeps working.
struct DecideApproval(ApprovalStore);

#[async_trait]
impl Command for DecideApproval {
    const NAME: &'static str = "engine.approval.decide";
    const DESCRIPTION: &'static str = "Approves or rejects a pending agent action.";
    const PERMISSION: &'static str = "engine:approve";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DecideInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DecideInput) -> Result<Value, CommandError> {
        // Another origin's proposal, or none, is not found here: this
        // permission does not reach the assistant's proposals.
        let origin = self.0.proposals.origin(&input.id).await?;
        if origin.as_deref() != Some(ORIGIN) {
            return Err(CommandError::NotFound(format!("approval {}", input.id)));
        }
        self.0.proposals.decide(ctx, &input.id, input.approve).await
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct ListInput {}

struct ListApprovals(ApprovalStore);

#[async_trait]
impl Command for ListApprovals {
    const NAME: &'static str = "engine.approval.list";
    const DESCRIPTION: &'static str =
        "Lists pending agent actions awaiting approval, oldest first.";
    const PERMISSION: &'static str = "engine:approve";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Vec<PendingApproval>;

    /// Like `knowledge.search`, a read that logs that it read (K1: every
    /// command is audited); the event holds only the count.
    async fn execute(
        &self,
        ctx: &Ctx,
        _input: ListInput,
    ) -> Result<Vec<PendingApproval>, CommandError> {
        let pending: Vec<PendingApproval> = self
            .0
            .proposals
            .pending(Some(ORIGIN))
            .await?
            .into_iter()
            .map(PendingApproval::from)
            .collect();
        let mut tx = self
            .0
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "proposal",
                entity_id: "pending",
                event: "proposal.listed",
                before: None,
                after: Some(json!({"count": pending.len(), "origin": ORIGIN})),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(pending)
    }
}

/// Registers `engine.approval.decide` and `engine.approval.list`.
pub fn register_approval_commands(commands: &mut Commands, store: ApprovalStore) {
    commands.register(DecideApproval(store.clone()));
    commands.register(ListApprovals(store));
}
