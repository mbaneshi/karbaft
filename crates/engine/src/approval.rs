//! Content-bound human approvals for R3 tool calls. The approval pins a hash
//! of the exact tool and input. The approver executes: an approved command
//! runs at decision time, as the approving human, never as the agent.
//! Events carry names, ids and hashes only, never the input or summary.

use crate::control::Control;
use crate::journal::{Provenance, effect_key, input_hash};
use crate::park::{ApprovalLookup, ApprovalStatus};
use crate::run::RunId;
use async_trait::async_trait;
use chrono::Duration;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::{Row as _, SqliteConnection, SqlitePool};
use std::sync::{Arc, OnceLock};
use tokio::sync::Mutex;

mod decide;

use decide::Bound;

#[derive(Debug, thiserror::Error)]
pub enum ApprovalError {
    #[error("too many approvals are waiting for a decision")]
    QueueFull,
}

fn content_hash(tool: &str, input: &Value) -> String {
    input_hash(&json!({"tool": tool, "input": input}))
}

/// What settling an approval needs to know of it.
struct Settling<'a> {
    id: &'a str,
    tool: &'a str,
    run_id: &'a str,
    content_hash: &'a str,
    step_no: Option<i64>,
    /// The command the settling happens under, named on its event: the
    /// decide command for a decision, none for an expiry.
    command: Option<&'static str>,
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
    /// Shared by every clone, like the lock below.
    registry: Arc<OnceLock<Bound>>,
    /// Serializes decisions in this process, so no approved command runs twice.
    /// It is in-process only: the design assumes one server process per
    /// database. With two processes on one database, each has its own lock,
    /// so two simultaneous approvals of the same row could both pass the
    /// "effect applied" check and both run the same approved command.
    decide_lock: Arc<Mutex<()>>,
    /// The kill switches an approval must pass before its command runs.
    /// Shared by every clone, like the registry.
    control: Arc<OnceLock<Control>>,
}

impl ApprovalStore {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>, max_pending: u32) -> ApprovalStore {
        ApprovalStore {
            pool,
            clock,
            max_pending,
            ttl: Duration::hours(DEFAULT_TTL_HOURS),
            registry: Arc::new(OnceLock::new()),
            decide_lock: Arc::new(Mutex::new(())),
            control: Arc::new(OnceLock::new()),
        }
    }

    /// How long a pending approval waits for a decision before it expires.
    pub fn with_ttl(mut self, ttl: Duration) -> ApprovalStore {
        self.ttl = ttl;
        self
    }

    /// Attaches the kill switches: while one covers an approval's run, it
    /// cannot be approved (it can still be rejected). A store without one
    /// does not check. Clones of this store, earlier ones included, share
    /// it. Panics when called twice: a wiring bug, caught at startup.
    pub fn with_control(self, control: Control) -> ApprovalStore {
        let fresh = self.control.set(control).is_ok();
        assert!(fresh, "approvals given a control twice");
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

    /// Settles a pending approval that is past its expiry and returns its
    /// status afterwards. It waits for any decision in flight, so an approval
    /// never expires while its command runs. When the step's effect already
    /// happened (the approver's command committed, the mark did not), the
    /// approval is settled as `approved` with a null result; otherwise it is
    /// marked `expired`. An approval that is not due changes nothing.
    /// `status` cannot do this: it reads, and has no `Ctx`.
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ApprovalStatus> {
        let _one_at_a_time = self.decide_lock.lock().await;
        self.expire_due(ctx, id).await
    }

    /// `expire`, for a caller that already holds the decision lock.
    async fn expire_due(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ApprovalStatus> {
        let now = to_db(self.clock.now());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let due: Option<(String, String, String, Option<i64>)> = sqlx::query_as(
            "SELECT tool, run_id, content_hash, step_no FROM engine_approval
             WHERE id = ? AND status = 'pending'
               AND expires_at IS NOT NULL AND expires_at <= ?",
        )
        .bind(id)
        .bind(&now)
        .fetch_optional(&mut *tx)
        .await?;
        let Some((tool, run_id, hash, step_no)) = due else {
            tx.commit().await?;
            return self.status(id).await;
        };
        let applied = self
            .settle_if_applied(
                &mut tx,
                ctx,
                Settling {
                    id,
                    tool: &tool,
                    run_id: &run_id,
                    content_hash: &hash,
                    step_no,
                    command: None,
                },
            )
            .await?;
        if applied {
            tx.commit().await?;
            return Ok(ApprovalStatus::Approved);
        }
        sqlx::query("UPDATE engine_approval SET status = 'expired' WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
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
        Ok(ApprovalStatus::Expired)
    }

    /// Settles a pending approval as `approved`, with a null result, when its
    /// step's effect already happened (the approver's command committed, the
    /// mark did not), and returns whether it did. The decider recorded is the
    /// actor of the effect's own event: the person whose approval ran the
    /// command, whoever settles it. Takes no lock: every caller already holds
    /// the decision lock. The one place this settling is written; expiry, a
    /// late rejection and a repeated approval all use it.
    async fn settle_if_applied(
        &self,
        conn: &mut SqliteConnection,
        ctx: &Ctx,
        a: Settling<'_>,
    ) -> anyhow::Result<bool> {
        let Some(step_no) = a.step_no else {
            return Ok(false);
        };
        // Every event under one effect key comes from one command run, so
        // they share an actor; the first is taken.
        let ran_by: Option<Option<String>> =
            sqlx::query_scalar("SELECT actor FROM event_log WHERE cause = ? ORDER BY seq LIMIT 1")
                .bind(effect_key(&RunId(a.run_id.to_owned()), step_no))
                .fetch_optional(&mut *conn)
                .await?;
        let Some(ran_by) = ran_by else {
            return Ok(false);
        };
        let updated = sqlx::query(
            "UPDATE engine_approval
             SET status = 'approved', result = 'null', decided_at = ?, decided_by = ?
             WHERE id = ? AND status = 'pending'",
        )
        .bind(to_db(self.clock.now()))
        .bind(&ran_by)
        .bind(a.id)
        .execute(&mut *conn)
        .await?
        .rows_affected();
        if updated == 0 {
            return Ok(false);
        }
        eventlog::append(
            conn,
            ctx,
            a.command,
            NewEvent {
                entity_type: "engine_approval",
                entity_id: a.id,
                event: "engine_approval.decided",
                before: None,
                after: Some(json!({
                    "tool": a.tool, "run_id": a.run_id, "content_hash": a.content_hash,
                    "status": "approved", "decided_by": ran_by,
                })),
                changed: None,
            },
        )
        .await?;
        Ok(true)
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
        self.0.decide(ctx, &input.id, input.approve).await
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
