//! The decision path: an approved command runs at decision time, as the
//! approving human, under the proposal's effect key.

use super::{Proposal, ProposalStatus, Proposals};
use crate::auth::ActorKind;
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{Row as _, SqliteConnection};
use std::sync::{Arc, Weak};

/// Error codes of a refused decision. They keep the engine's names: the
/// dashboard and the engine's tests already speak them.
pub const DECIDED: &str = "approval.decided";
pub const EXPIRED: &str = "approval.expired";

/// A refusal with one root-level code, for guards to build their own.
pub fn refused(code: &str, message: String) -> CommandError {
    CommandError::Invalid(FieldErrors::root(code, message))
}

/// What one origin checks before its proposals may be approved (the engine:
/// its run still waits on it, no kill switch covers it).
#[async_trait]
pub trait ApproveGuard: Send + Sync {
    /// Called under the decision lock, after the row was loaded as pending and before its command
    /// runs. An `Err` refuses the approval. A rejection is never guarded.
    async fn may_approve(&self, p: &Proposal) -> Result<(), CommandError>;
}

/// A pending proposal being decided.
struct Deciding {
    proposal: Proposal,
    effect_key: String,
}

/// Who ran the command under an effect key: the actor of its first event.
/// The store's own events (`entity_type = 'proposal'`) are not the effect,
/// whatever cause they were written under. `event_log_cause` serves it.
const RAN_BY: &str = "SELECT actor FROM event_log
     WHERE cause = ? AND entity_type != 'proposal' ORDER BY seq LIMIT 1";

/// How a settling is logged: the decide command for a decision, none for an expiry.
const DECIDE_COMMAND: Option<&str> = Some(DecideProposal::NAME);

impl Proposals {
    /// Late-binds the registry approved commands run through. Panics when
    /// called twice: a wiring bug, caught at startup. Clones share the binding.
    pub fn bind(&self, commands: &Arc<Commands>) {
        let fresh = self.commands.set(Arc::downgrade(commands)).is_ok();
        assert!(fresh, "proposals bound to commands twice");
    }

    /// Sets what proposals of `origin` must pass before they are approved.
    /// Panics on a second guard for one origin: a wiring bug.
    pub fn guard(&self, origin: &str, guard: Arc<dyn ApproveGuard>) {
        let previous = self
            .guards
            .lock()
            .expect("guards lock")
            .insert(origin.to_owned(), guard);
        assert!(previous.is_none(), "two guards for origin {origin}");
    }

    /// Registers `proposal.decide` and `proposal.sweep`.
    pub fn register_commands(&self, commands: &mut Commands) {
        commands.register(DecideProposal(self.clone()));
        self.register_sweep(commands);
    }

    /// Human actors only, one decision at a time. A rejection runs nothing,
    /// and cannot overwrite an action that already happened (`reject`).
    /// An approval runs the command as the approver, with the proposal's
    /// effect key as its cause, then marks the row; a failed command changes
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
        // proposal is settled as its first approver, before any guard, so
        // neither a guard nor this decider is put on an action that already
        // happened.
        if self.settle_applied(ctx, &row).await? {
            return Ok(json!({"id": id, "status": "approved", "result": Value::Null}));
        }
        let guard = self
            .guards
            .lock()
            .expect("guards lock")
            .get(&row.proposal.origin)
            .cloned();
        if let Some(guard) = guard {
            guard.may_approve(&row.proposal).await?;
        }
        let commands = self.registry()?;
        let command = &row.proposal.command;
        match commands.autonomy(command) {
            None => return Err(CommandError::NotFound(command.clone())),
            Some(Autonomy::Never) => {
                return Err(CommandError::Forbidden {
                    reason: format!("{command} never runs through an approval"),
                });
            }
            Some(_) => {}
        }
        let as_approver = Ctx {
            cause: Some(row.effect_key.clone()),
            ..ctx.clone()
        };
        // Approved: past the door, which would ask this person again.
        let approved = commands.authorize(&as_approver, command)?;
        let input = row.proposal.input.clone();
        let seen = approved.dry_run(&as_approver, input.clone());
        if approved.asks() && seen.await?.is_none() {
            return Err(CommandError::NoPreview);
        }
        let result = approved.run(&as_approver, input).await?;
        self.mark(ctx, &row, "approved", Some(&result)).await
    }

    pub(super) fn registry(&self) -> anyhow::Result<Arc<Commands>> {
        let bound: &Weak<Commands> = self
            .commands
            .get()
            .ok_or_else(|| anyhow::anyhow!("proposals are not bound to a command registry"))?;
        bound
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("the proposals' command registry is gone"))
    }

    /// Settles a pending proposal that is past its expiry and returns its
    /// status afterwards. It waits for any decision in flight, so a proposal
    /// never expires while its command runs. When the effect already
    /// happened (the approver's command committed, the mark did not), the
    /// proposal is settled as `approved` with a null result; otherwise it is
    /// marked `expired`. A proposal that is not due changes nothing.
    /// `status` cannot do this: it reads, and has no `Ctx`.
    pub async fn expire(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ProposalStatus> {
        let _one_at_a_time = self.decide_lock.lock().await;
        self.expire_due(ctx, id).await
    }

    /// `expire`, for a caller that already holds the decision lock.
    async fn expire_due(&self, ctx: &Ctx, id: &str) -> anyhow::Result<ProposalStatus> {
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        let settled = self.expire_in(&mut tx, ctx, id).await?;
        tx.commit().await?;
        match settled {
            Some(status) => Ok(status),
            None => self.status(id).await,
        }
    }

    /// Settles the proposal `id` on a transaction the caller owns, when it is
    /// pending and past its expiry: `Some(Approved)` when its effect already
    /// happened, `Some(Expired)` otherwise; `None` when it is not due and
    /// nothing was written. Takes no lock and does not commit: the caller
    /// holds the decision lock, and commits. It reads only NOT NULL columns
    /// and parses no stored JSON, so a row cannot fail it on its own.
    pub(super) async fn expire_in(
        &self,
        conn: &mut SqliteConnection,
        ctx: &Ctx,
        id: &str,
    ) -> anyhow::Result<Option<ProposalStatus>> {
        let now = to_db(self.clock.now());
        let due = sqlx::query(
            "SELECT id, origin, key, command, content_hash, effect_key FROM proposal
             WHERE id = ? AND status = 'pending' AND expires_at <= ?",
        )
        .bind(id)
        .bind(&now)
        .fetch_optional(&mut *conn)
        .await?;
        let Some(due) = due else {
            return Ok(None);
        };
        let (origin, key, command, hash, effect_key): (String, String, String, String, String) = (
            due.try_get("origin")?,
            due.try_get("key")?,
            due.try_get("command")?,
            due.try_get("content_hash")?,
            due.try_get("effect_key")?,
        );
        let applied = self
            .settle_if_applied(
                &mut *conn,
                ctx,
                Settling {
                    id,
                    origin: &origin,
                    key: &key,
                    command: &command,
                    content_hash: &hash,
                    effect_key: &effect_key,
                    logged_under: None,
                },
            )
            .await?;
        if applied {
            return Ok(Some(ProposalStatus::Approved));
        }
        sqlx::query("UPDATE proposal SET status = 'expired' WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;
        eventlog::append(
            conn,
            ctx,
            None,
            NewEvent {
                entity_type: "proposal",
                entity_id: id,
                event: "proposal.expired",
                before: None,
                after: Some(json!({
                    "command": command, "origin": origin, "key": key,
                    "content_hash": hash, "status": "expired",
                })),
                changed: None,
            },
        )
        .await?;
        Ok(Some(ProposalStatus::Expired))
    }

    /// Settles a pending proposal as `approved`, with a null result, when its
    /// effect already happened (the approver's command committed, the mark
    /// did not), and returns whether it did. The decider recorded is the
    /// actor of the effect's own event: the person whose approval ran the
    /// command, whoever settles it. Takes no lock: every caller already holds
    /// the decision lock. The one place this settling is written; expiry, a
    /// late rejection and a repeated approval all use it.
    async fn settle_if_applied(
        &self,
        conn: &mut SqliteConnection,
        ctx: &Ctx,
        s: Settling<'_>,
    ) -> anyhow::Result<bool> {
        // Every event under one effect key comes from one command run, so
        // they share an actor; the first is taken.
        let ran_by: Option<Option<String>> = sqlx::query_scalar(RAN_BY)
            .bind(s.effect_key)
            .fetch_optional(&mut *conn)
            .await?;
        let Some(ran_by) = ran_by else {
            return Ok(false);
        };
        let updated = sqlx::query(
            "UPDATE proposal
             SET status = 'approved', result = 'null', decided_at = ?, decided_by = ?
             WHERE id = ? AND status = 'pending'",
        )
        .bind(to_db(self.clock.now()))
        .bind(&ran_by)
        .bind(s.id)
        .execute(&mut *conn)
        .await?
        .rows_affected();
        if updated == 0 {
            return Ok(false);
        }
        eventlog::append(
            conn,
            ctx,
            s.logged_under,
            NewEvent {
                entity_type: "proposal",
                entity_id: s.id,
                event: "proposal.decided",
                before: None,
                after: Some(json!({
                    "command": s.command, "origin": s.origin, "key": s.key,
                    "content_hash": s.content_hash, "status": "approved",
                    "decided_by": ran_by,
                })),
                changed: None,
            },
        )
        .await?;
        Ok(true)
    }

    /// Settles the row as approved, as the approver whose command ran, when
    /// the effect already happened; returns whether it did.
    async fn settle_applied(&self, ctx: &Ctx, row: &Deciding) -> Result<bool, CommandError> {
        let p = &row.proposal;
        let mut tx = crate::db::begin_write_in(&self.pool)
            .await
            .map_err(anyhow::Error::from)?;
        let settled = self
            .settle_if_applied(
                &mut tx,
                ctx,
                Settling {
                    id: &p.id,
                    origin: &p.origin,
                    key: &p.key,
                    command: &p.command,
                    content_hash: &p.content_hash,
                    effect_key: &row.effect_key,
                    logged_under: DECIDE_COMMAND,
                },
            )
            .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(settled)
    }

    /// Marks the row `rejected`, unless the effect already happened (an
    /// approval's command committed, its mark did not): then the row is
    /// settled as approved, as its approver, and the caller is told it was
    /// already decided. A rejection never overwrites an action that ran.
    async fn reject(&self, ctx: &Ctx, row: &Deciding) -> Result<Value, CommandError> {
        if self.settle_applied(ctx, row).await? {
            return Err(refused(
                DECIDED,
                format!("approval {} is already decided", row.proposal.id),
            ));
        }
        self.mark(ctx, row, "rejected", None).await
    }

    /// The row, if it can still be decided. A due row is settled here: it
    /// expires, or, when its effect already happened, it is approved.
    async fn load_pending(&self, ctx: &Ctx, id: &str) -> Result<Deciding, CommandError> {
        let row = sqlx::query(
            "SELECT id, origin, key, command, input, content_hash, summary, provenance,
                    effect_key, proposed_by, status, created_at, expires_at
             FROM proposal WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(anyhow::Error::from)?
        .ok_or_else(|| CommandError::NotFound(format!("approval {id}")))?;
        let status: String = row.try_get("status").map_err(anyhow::Error::from)?;
        if status != "pending" {
            return Err(refused(
                DECIDED,
                format!("approval {id} is already decided"),
            ));
        }
        let expires_at: String = row.try_get("expires_at").map_err(anyhow::Error::from)?;
        if expires_at <= to_db(self.clock.now()) {
            return Err(match self.expire_due(ctx, id).await? {
                ProposalStatus::Expired => refused(EXPIRED, format!("approval {id} has expired")),
                _ => refused(DECIDED, format!("approval {id} is already decided")),
            });
        }
        // A pending row has its input and summary; a later job blanks them
        // only once the row is settled.
        let input: Option<String> = row.try_get("input").map_err(anyhow::Error::from)?;
        let input = input.ok_or_else(|| anyhow::anyhow!("pending proposal {id} has no input"))?;
        let get = |col: &str| row.try_get::<String, _>(col).map_err(anyhow::Error::from);
        Ok(Deciding {
            effect_key: get("effect_key")?,
            proposal: Proposal {
                id: get("id")?,
                origin: get("origin")?,
                key: get("key")?,
                command: get("command")?,
                input: serde_json::from_str(&input).map_err(anyhow::Error::from)?,
                content_hash: get("content_hash")?,
                summary: row
                    .try_get::<Option<String>, _>("summary")
                    .map_err(anyhow::Error::from)?
                    .unwrap_or_default(),
                provenance: get("provenance")?,
                proposed_by: get("proposed_by")?,
                created_at: get("created_at")?,
                expires_at,
            },
        })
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
        let p = &row.proposal;
        let mut response = json!({"id": p.id, "status": status});
        if let Some(r) = result {
            response["result"] = r.clone();
        }
        let result = result.map(Value::to_string);
        let mut tx = crate::db::begin_write_in(&self.pool)
            .await
            .map_err(anyhow::Error::from)?;
        let updated = sqlx::query(
            "UPDATE proposal SET status = ?, result = ?, decided_at = ?, decided_by = ?
             WHERE id = ? AND status = 'pending'",
        )
        .bind(status)
        .bind(result)
        .bind(to_db(self.clock.now()))
        .bind(&ctx.actor.sub)
        .bind(&p.id)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?
        .rows_affected();
        if updated == 0 {
            tx.rollback().await.map_err(anyhow::Error::from)?;
            return self.settled_elsewhere(&p.id).await;
        }
        eventlog::append(
            &mut tx,
            ctx,
            DECIDE_COMMAND,
            NewEvent {
                entity_type: "proposal",
                entity_id: &p.id,
                event: "proposal.decided",
                before: None,
                after: Some(json!({
                    "command": p.command, "origin": p.origin, "key": p.key,
                    "content_hash": p.content_hash, "status": status,
                    "decided_by": ctx.actor.sub,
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
        let status: Option<String> = sqlx::query_scalar("SELECT status FROM proposal WHERE id = ?")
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
}

/// What settling a proposal needs to know of it.
struct Settling<'a> {
    id: &'a str,
    origin: &'a str,
    key: &'a str,
    command: &'a str,
    content_hash: &'a str,
    effect_key: &'a str,
    /// The command the settling happens under, named on its event.
    logged_under: Option<&'static str>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DecideInput {
    pub id: String,
    pub approve: bool,
}

pub(super) struct DecideProposal(Proposals);

#[async_trait]
impl Command for DecideProposal {
    const NAME: &'static str = "proposal.decide";
    const DESCRIPTION: &'static str = "Approves or rejects a pending proposal.";
    const PERMISSION: &'static str = "proposal:decide";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = DecideInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: DecideInput) -> Result<Value, CommandError> {
        self.0.decide(ctx, &input.id, input.approve).await
    }
}

#[cfg(test)]
mod tests {
    use super::RAN_BY;

    #[tokio::test]
    async fn the_settle_query_uses_the_cause_index() {
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(dir.path()).await.unwrap();
        let rows: Vec<(i64, i64, i64, String)> =
            sqlx::query_as(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {RAN_BY}")))
                .bind("k")
                .fetch_all(&pool)
                .await
                .unwrap();
        let detail: Vec<&str> = rows.iter().map(|r| r.3.as_str()).collect();
        assert!(
            detail
                .iter()
                .any(|d| d.contains("USING INDEX event_log_cause")),
            "{detail:?}"
        );
        assert!(
            !detail.iter().any(|d| d.contains("TEMP B-TREE")),
            "{detail:?}"
        );
    }
}
