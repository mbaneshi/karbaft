//! Content-bound human approvals for R3 tool calls. The approval pins a hash
//! of the exact tool and input; the runner re-checks it before executing.
//! Events carry names, ids and hashes only, never the input or summary.

use crate::journal::{Provenance, input_hash};
use crate::park::{ApprovalLookup, ApprovalStatus};
use crate::run::RunId;
use async_trait::async_trait;
use chrono::Duration;
use karb_core::auth::ActorKind;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{Row, SqlitePool};
use std::sync::Arc;

#[derive(Debug, thiserror::Error)]
pub enum ApprovalError {
    #[error("too many approvals are waiting for a decision")]
    QueueFull,
}

fn content_hash(tool: &str, input: &Value) -> String {
    input_hash(&json!({"tool": tool, "input": input}))
}

/// The default wait for a decision; `budgets.approval_ttl_hours` overrides it.
const DEFAULT_TTL_HOURS: i64 = 24;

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

#[derive(Clone)]
pub struct ApprovalStore {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    max_pending: u32,
    ttl: Duration,
}

impl ApprovalStore {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>, max_pending: u32) -> ApprovalStore {
        ApprovalStore {
            pool,
            clock,
            max_pending,
            ttl: Duration::hours(DEFAULT_TTL_HOURS),
        }
    }

    /// How long a pending approval waits for a decision before it expires.
    pub fn with_ttl(mut self, ttl: Duration) -> ApprovalStore {
        self.ttl = ttl;
        self
    }

    /// Queues an approval and returns its id. Idempotent while pending: the
    /// same run asking for the same content at the same step again (a crash before it parked)
    /// gets the pending approval's id, and nothing new is written. The
    /// lookup, the cap check and the insert share one write transaction, so
    /// neither can be raced past.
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
        let hash = content_hash(tool, input);
        let now = self.clock.now();
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let existing: Option<String> = sqlx::query_scalar(
            "SELECT id FROM engine_approval
             WHERE run_id = ? AND step_no = ? AND content_hash = ? AND status = 'pending'
             ORDER BY requested_at, id LIMIT 1",
        )
        .bind(&run.0)
        .bind(step_no)
        .bind(&hash)
        .fetch_optional(&mut *tx)
        .await?;
        if let Some(id) = existing {
            tx.commit().await?;
            return Ok(id);
        }
        let id = ctx.ids.new_id();
        let pending: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM engine_approval WHERE status = 'pending'")
                .fetch_one(&mut *tx)
                .await?;
        if pending >= i64::from(self.max_pending) {
            return Err(ApprovalError::QueueFull.into());
        }
        sqlx::query(
            "INSERT INTO engine_approval
             (id, run_id, step_no, tool, input, content_hash, summary, provenance, status,
              requested_at, expires_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'pending', ?, ?)",
        )
        .bind(&id)
        .bind(&run.0)
        .bind(step_no)
        .bind(tool)
        .bind(serde_json::to_string(input)?)
        .bind(&hash)
        .bind(summary)
        .bind(provenance.as_str())
        .bind(to_db(now))
        .bind(to_db(now + self.ttl))
        .execute(&mut *tx)
        .await?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_approval",
                entity_id: &id,
                event: "engine_approval.requested",
                before: None,
                after: Some(json!({
                    "tool": tool, "run_id": run.0, "content_hash": hash, "status": "pending",
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    /// Human actors only. Deciding twice, or an unknown id, changes nothing.
    pub async fn decide(&self, ctx: &Ctx, id: &str, approve: bool) -> Result<(), CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a human may decide an approval".into(),
            });
        }
        let status = if approve { "approved" } else { "rejected" };
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let updated = sqlx::query(
            "UPDATE engine_approval SET status = ?, decided_at = ?, decided_by = ?
             WHERE id = ? AND status = 'pending'",
        )
        .bind(status)
        .bind(to_db(self.clock.now()))
        .bind(&ctx.actor.sub)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if updated == 0 {
            let exists = sqlx::query("SELECT 1 FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(anyhow::Error::from)?
                .is_some();
            return Err(if exists {
                CommandError::Other(anyhow::anyhow!("approval {id} is already decided"))
            } else {
                CommandError::NotFound(format!("approval {id}"))
            });
        }
        let row =
            sqlx::query("SELECT tool, run_id, content_hash FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await
                .map_err(anyhow::Error::from)?;
        let (tool, run_id, hash): (String, String, String) = (
            row.try_get("tool").map_err(anyhow::Error::from)?,
            row.try_get("run_id").map_err(anyhow::Error::from)?,
            row.try_get("content_hash").map_err(anyhow::Error::from)?,
        );
        eventlog::append(
            &mut tx,
            ctx,
            Some(DecideApproval::NAME),
            NewEvent {
                entity_type: "engine_approval",
                entity_id: id,
                event: "engine_approval.decided",
                before: None,
                after: Some(json!({
                    "tool": tool, "run_id": run_id, "content_hash": hash,
                    "status": status, "decided_by": ctx.actor.sub,
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }

    pub async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus> {
        let row: Option<(String, Option<String>)> =
            sqlx::query_as("SELECT status, expires_at FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        let now = to_db(self.clock.now());
        match row.as_ref().map(|(s, e)| (s.as_str(), e.as_deref())) {
            Some(("pending", Some(expires_at))) if expires_at <= now.as_str() => {
                Ok(ApprovalStatus::Expired)
            }
            Some(("pending", _)) => Ok(ApprovalStatus::Pending),
            Some(("expired", _)) => Ok(ApprovalStatus::Expired),
            Some(("approved", _)) => Ok(ApprovalStatus::Approved),
            Some(("rejected", _)) => Ok(ApprovalStatus::Rejected),
            Some((other, _)) => anyhow::bail!("unknown approval status {other:?}"),
            None => anyhow::bail!("unknown approval {id}"),
        }
    }

    /// Marks a pending approval that is past its expiry as `expired` and
    /// logs it. Calling it again, or on an approval that is not due, changes
    /// nothing. `status` cannot do this: it reads, and has no `Ctx`.
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let updated = sqlx::query(
            "UPDATE engine_approval SET status = 'expired'
             WHERE id = ? AND status = 'pending'
               AND expires_at IS NOT NULL AND expires_at <= ?",
        )
        .bind(id)
        .bind(to_db(self.clock.now()))
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if updated == 0 {
            tx.commit().await?;
            return Ok(());
        }
        let row =
            sqlx::query("SELECT tool, run_id, content_hash FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let (tool, run_id, hash): (String, String, String) = (
            row.try_get("tool")?,
            row.try_get("run_id")?,
            row.try_get("content_hash")?,
        );
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_approval",
                entity_id: id,
                event: "engine_approval.expired",
                before: None,
                after: Some(json!({
                    "tool": tool, "run_id": run_id, "content_hash": hash, "status": "expired",
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// True when `tool` and `input` are exactly what was approved.
    pub async fn check_unchanged(
        &self,
        id: &str,
        tool: &str,
        input: &Value,
    ) -> anyhow::Result<bool> {
        let stored: Option<String> =
            sqlx::query_scalar("SELECT content_hash FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        let stored = stored.ok_or_else(|| anyhow::anyhow!("unknown approval {id}"))?;
        Ok(stored == content_hash(tool, input))
    }

    /// Pending approvals that have not expired, oldest first.
    pub async fn pending(&self) -> anyhow::Result<Vec<PendingApproval>> {
        sqlx::query(
            "SELECT id, run_id, tool, input, content_hash, summary, provenance, requested_at,
                    step_no, expires_at
             FROM engine_approval
             WHERE status = 'pending' AND (expires_at IS NULL OR expires_at > ?)
             ORDER BY requested_at, id",
        )
        .bind(to_db(self.clock.now()))
        .fetch_all(&self.pool)
        .await?
        .iter()
        .map(|r| {
            Ok(PendingApproval {
                id: r.try_get("id")?,
                run_id: r.try_get("run_id")?,
                tool: r.try_get("tool")?,
                input: serde_json::from_str(&r.try_get::<String, _>("input")?)?,
                content_hash: r.try_get("content_hash")?,
                summary: r.try_get("summary")?,
                provenance: r.try_get("provenance")?,
                requested_at: r.try_get("requested_at")?,
                step_no: r.try_get("step_no")?,
                expires_at: r.try_get("expires_at")?,
            })
        })
        .collect()
    }
}

#[async_trait]
impl ApprovalLookup for ApprovalStore {
    async fn status(&self, id: &str) -> anyhow::Result<ApprovalStatus> {
        ApprovalStore::status(self, id).await
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct DecideInput {
    pub id: String,
    pub approve: bool,
}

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
        self.0.decide(ctx, &input.id, input.approve).await?;
        Ok(json!({"id": input.id, "approved": input.approve}))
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
        let pending = self.0.pending().await?;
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
                entity_type: "engine_approval",
                entity_id: "pending",
                event: "engine_approval.listed",
                before: None,
                after: Some(json!({"count": pending.len()})),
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
