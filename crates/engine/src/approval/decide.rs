//! The decision path: an approved command runs at decision time, as the
//! approving human, under the step's effect key.

use super::{ApprovalStore, DecideApproval, Settling};
use crate::config::RiskTier;
use crate::control::ControlDecision;
use crate::identity::tool_autonomy;
use crate::journal::effect_key;
use crate::park::ApprovalStatus;
use crate::run::RunId;
use karb_core::auth::ActorKind;
use karb_core::clock::to_db;
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use serde_json::{Value, json};
use sqlx::Row as _;
use std::collections::BTreeMap;
use std::sync::{Arc, Weak};

/// Error codes of a refused decision.
const DECIDED: &str = "approval.decided";
const EXPIRED: &str = "approval.expired";
const STALE: &str = "approval.stale";
const LEGACY: &str = "approval.legacy";
const HELD: &str = "approval.held";

fn refused(code: &str, message: String) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message))
}

/// The registry approved commands run through, and each command's autonomy.
pub(super) struct Bound {
    commands: Weak<Commands>,
    autonomy: BTreeMap<String, Autonomy>,
}

/// A pending approval being decided.
struct Deciding {
    id: String,
    run_id: String,
    tool: String,
    input: Value,
    content_hash: String,
    step_no: Option<i64>,
}

impl ApprovalStore {
    /// Late-binds the registry approved commands run through, and records
    /// each command's kernel autonomy. Panics when called twice: a wiring
    /// bug, caught at startup. Clones of this store share the binding.
    pub fn bind(&self, commands: &Arc<Commands>) {
        let fresh = self
            .registry
            .set(Bound {
                commands: Arc::downgrade(commands),
                autonomy: tool_autonomy(commands),
            })
            .is_ok();
        assert!(fresh, "approvals bound to commands twice");
    }

    /// Human actors only, one decision at a time. A rejection runs nothing,
    /// and cannot overwrite an action that already happened (`reject`).
    /// An approval runs the command as the approver, with the step's effect
    /// key as its cause, then marks the row; a failed command changes
    /// nothing. Returns `{"id", "status"}`, plus `"result"` when approved.
    pub async fn decide(&self, ctx: &Ctx, id: &str, approve: bool) -> Result<Value, CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a human may decide an approval".into(),
            });
        }
        let _one_at_a_time = self.decide_lock.lock().await;
        let row = self.load_pending(ctx, id).await?;
        if !approve {
            return self.reject(ctx, &row).await;
        }
        // A crash after the command committed and before the mark: the
        // approval is settled as its first approver, before any guard, so
        // neither a kill switch nor this decider is put on an action that
        // already happened.
        if self.settle_applied(ctx, &row).await? {
            return Ok(json!({"id": row.id, "status": "approved", "result": Value::Null}));
        }
        let (commands, key) = self.guard_approve(&row).await?;
        let as_approver = Ctx {
            cause: Some(key),
            ..ctx.clone()
        };
        let result = commands
            .run(&as_approver, &row.tool, row.input.clone())
            .await?;
        self.mark(ctx, &row, "approved", Some(&result)).await
    }

    /// Settles the row as approved, as the approver whose command ran, when
    /// the step's effect already happened (its command committed, its mark
    /// did not); returns whether it did.
    async fn settle_applied(&self, ctx: &Ctx, row: &Deciding) -> Result<bool, CommandError> {
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let settled = self
            .settle_if_applied(
                &mut tx,
                ctx,
                Settling {
                    id: &row.id,
                    tool: &row.tool,
                    run_id: &row.run_id,
                    content_hash: &row.content_hash,
                    step_no: row.step_no,
                    command: Some(DecideApproval::NAME),
                },
            )
            .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(settled)
    }

    /// Marks the row `rejected`, unless the step's effect already happened
    /// (an approval's command committed, its mark did not): then the row is
    /// settled as approved, as its approver, and the caller is told it was
    /// already decided. A rejection never overwrites an action that ran.
    async fn reject(&self, ctx: &Ctx, row: &Deciding) -> Result<Value, CommandError> {
        if self.settle_applied(ctx, row).await? {
            return Err(refused(
                DECIDED,
                format!("approval {} is already decided", row.id),
            ));
        }
        self.mark(ctx, row, "rejected", None).await
    }

    /// The row, if it can still be decided. A due row is settled here: it
    /// expires, or, when its effect already happened, it is approved.
    async fn load_pending(&self, ctx: &Ctx, id: &str) -> Result<Deciding, CommandError> {
        let row = sqlx::query(
            "SELECT run_id, tool, input, content_hash, status, step_no, expires_at
             FROM engine_approval WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(anyhow::Error::from)?
        .ok_or_else(|| CommandError::NotFound(format!("approval {id}")))?;
        let get = |col: &str| row.try_get::<Option<String>, _>(col);
        let status = get("status").map_err(anyhow::Error::from)?;
        if status.as_deref() != Some("pending") {
            return Err(refused(
                DECIDED,
                format!("approval {id} is already decided"),
            ));
        }
        let expires_at = get("expires_at").map_err(anyhow::Error::from)?;
        if expires_at.is_some_and(|e| e <= to_db(self.clock.now())) {
            return Err(match self.expire_due(ctx, id).await? {
                ApprovalStatus::Expired => refused(EXPIRED, format!("approval {id} has expired")),
                _ => refused(DECIDED, format!("approval {id} is already decided")),
            });
        }
        let input: String = row.try_get("input").map_err(anyhow::Error::from)?;
        Ok(Deciding {
            id: id.to_owned(),
            run_id: row.try_get("run_id").map_err(anyhow::Error::from)?,
            tool: row.try_get("tool").map_err(anyhow::Error::from)?,
            input: serde_json::from_str(&input).map_err(anyhow::Error::from)?,
            content_hash: row.try_get("content_hash").map_err(anyhow::Error::from)?,
            step_no: row.try_get("step_no").map_err(anyhow::Error::from)?,
        })
    }

    /// The checks before an approved command runs (the run is parked on this
    /// approval, no kill switch covers it, the command may be approved);
    /// returns the registry and the step's effect key.
    async fn guard_approve(&self, row: &Deciding) -> Result<(Arc<Commands>, String), CommandError> {
        let id = &row.id;
        let step_no = row.step_no.ok_or_else(|| {
            refused(
                LEGACY,
                format!("approval {id} has no step; it can only be rejected"),
            )
        })?;
        let run: Option<(String, Option<String>, String)> =
            sqlx::query_as("SELECT status, parked_on, role FROM engine_run WHERE id = ?")
                .bind(&row.run_id)
                .fetch_optional(&self.pool)
                .await
                .map_err(anyhow::Error::from)?;
        let parked_here = format!("approval:{id}");
        let role = match run {
            Some((s, on, role)) if s == "parked" && on.as_deref() == Some(&parked_here) => role,
            _ => {
                return Err(refused(
                    STALE,
                    format!("approval {id}: its run no longer waits on it"),
                ));
            }
        };
        // An emergency stop stops approved actions too. Every approval-gated
        // action is at least R3 in effect. The message names the switch only.
        if let Some(control) = self.control.get()
            && let ControlDecision::Stop { reason } = control.check(&role, RiskTier::R3).await?
        {
            return Err(refused(HELD, reason));
        }
        let bound = self
            .registry
            .get()
            .ok_or_else(|| anyhow::anyhow!("approvals are not bound to a command registry"))?;
        let commands = bound
            .commands
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("the approvals' command registry is gone"))?;
        match bound.autonomy.get(&row.tool) {
            None => return Err(CommandError::NotFound(row.tool.clone())),
            Some(Autonomy::Never) => {
                return Err(CommandError::Forbidden {
                    reason: format!("{} never runs through an approval", row.tool),
                });
            }
            Some(_) => {}
        }
        Ok((commands, effect_key(&RunId(row.run_id.clone()), step_no)))
    }

    /// Records the decision and its event in one transaction, while the row
    /// is still pending, and returns `{"id", "status"}` plus `"result"` when
    /// one is given. The event holds no input and no result. When the row
    /// was settled elsewhere in the meantime, reports what is true instead.
    async fn mark(
        &self,
        ctx: &Ctx,
        row: &Deciding,
        status: &str,
        result: Option<&Value>,
    ) -> Result<Value, CommandError> {
        let mut response = json!({"id": row.id, "status": status});
        if let Some(r) = result {
            response["result"] = r.clone();
        }
        let result = result.map(Value::to_string);
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        let updated = sqlx::query(
            "UPDATE engine_approval SET status = ?, result = ?, decided_at = ?, decided_by = ?
             WHERE id = ? AND status = 'pending'",
        )
        .bind(status)
        .bind(result)
        .bind(to_db(self.clock.now()))
        .bind(&ctx.actor.sub)
        .bind(&row.id)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if updated == 0 {
            tx.rollback().await.map_err(anyhow::Error::from)?;
            return self.settled_elsewhere(&row.id).await;
        }
        eventlog::append(
            &mut tx,
            ctx,
            Some(DecideApproval::NAME),
            NewEvent {
                entity_type: "engine_approval",
                entity_id: &row.id,
                event: "engine_approval.decided",
                before: None,
                after: Some(json!({
                    "tool": row.tool, "run_id": row.run_id, "content_hash": row.content_hash,
                    "status": status, "decided_by": ctx.actor.sub,
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(response)
    }

    /// What a decision reports when its row was settled by someone else
    /// while its command ran.
    async fn settled_elsewhere(&self, id: &str) -> Result<Value, CommandError> {
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await
                .map_err(anyhow::Error::from)?;
        match status.as_deref() {
            Some("approved") => {
                let result = self.result(id).await?.unwrap_or(Value::Null);
                Ok(json!({"id": id, "status": "approved", "result": result}))
            }
            Some("expired") => Err(refused(EXPIRED, format!("approval {id} has expired"))),
            _ => Err(refused(
                DECIDED,
                format!("approval {id} is already decided"),
            )),
        }
    }

    /// The stored output of an approved command: `Some(null)` when the
    /// effect had already been applied; `None` when nothing is stored.
    pub async fn result(&self, id: &str) -> anyhow::Result<Option<Value>> {
        let stored: Option<Option<String>> =
            sqlx::query_scalar("SELECT result FROM engine_approval WHERE id = ?")
                .bind(id)
                .fetch_optional(&self.pool)
                .await?;
        stored
            .flatten()
            .map(|r| serde_json::from_str(&r))
            .transpose()
            .map_err(Into::into)
    }
}
