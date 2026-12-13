//! The step journal: one `engine_step` row per model call, tool call, wait or
//! handoff, written under the run's lease fence. A resumed run replays the
//! journal instead of repeating work; tool effects are exactly-once through
//! `event_log.cause` (kernel invariant K1).

use crate::run::{Lease, RunId};
use anyhow::Context;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{Row, SqlitePool};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepKind {
    Model,
    Tool,
    Wait,
    Handoff,
}

impl StepKind {
    pub fn as_str(self) -> &'static str {
        match self {
            StepKind::Model => "model",
            StepKind::Tool => "tool",
            StepKind::Wait => "wait",
            StepKind::Handoff => "handoff",
        }
    }

    pub fn parse(s: &str) -> anyhow::Result<StepKind> {
        Ok(match s {
            "model" => StepKind::Model,
            "tool" => StepKind::Tool,
            "wait" => StepKind::Wait,
            "handoff" => StepKind::Handoff,
            other => anyhow::bail!("unknown step kind {other:?}"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Provenance {
    Trusted,
    Internal,
    Untrusted,
}

impl Provenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Provenance::Trusted => "trusted",
            Provenance::Internal => "internal",
            Provenance::Untrusted => "untrusted",
        }
    }

    pub fn parse(s: &str) -> anyhow::Result<Provenance> {
        Ok(match s {
            "trusted" => Provenance::Trusted,
            "internal" => Provenance::Internal,
            "untrusted" => Provenance::Untrusted,
            other => anyhow::bail!("unknown provenance {other:?}"),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepStatus {
    Started,
    Done,
    Failed,
}

impl StepStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            StepStatus::Started => "started",
            StepStatus::Done => "done",
            StepStatus::Failed => "failed",
        }
    }

    pub fn parse(s: &str) -> anyhow::Result<StepStatus> {
        Ok(match s {
            "started" => StepStatus::Started,
            "done" => StepStatus::Done,
            "failed" => StepStatus::Failed,
            other => anyhow::bail!("unknown step status {other:?}"),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepRecord {
    pub run_id: RunId,
    pub step_no: i64,
    pub kind: StepKind,
    pub input_hash: String,
    pub provenance: Provenance,
    pub output: Option<Value>,
    pub status: StepStatus,
    pub cost_usd_micros: i64,
    /// OTel GenAI fields, policy decision, approver. Never prompt or reply text.
    pub attrs: Value,
}

/// Canonical JSON: object keys sorted at every depth, no whitespace.
fn canonical(v: &Value, out: &mut String) {
    match v {
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String(k.clone()).to_string());
                out.push(':');
                canonical(&m[k], out);
            }
            out.push('}');
        }
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(x, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

pub(crate) fn input_hash(v: &Value) -> String {
    let mut s = String::new();
    canonical(v, &mut s);
    Sha256::digest(s.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[derive(Clone)]
pub struct Journal {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl Journal {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Journal {
        Journal { pool, clock }
    }

    /// Starts a step and returns its number. Fenced like `RunStore::renew`:
    /// errors unless the lease token matches and the run is `running`. When
    /// the last step is still `started` with the same input hash (a crash
    /// before `finish`), that step's number is returned instead (resume).
    pub async fn begin(
        &self,
        l: &Lease,
        kind: StepKind,
        input: &Value,
        prov: Provenance,
    ) -> anyhow::Result<i64> {
        let hash = input_hash(input);
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let fenced = sqlx::query(
            "SELECT 1 FROM engine_run WHERE id = ? AND lease_token = ? AND status = 'running'",
        )
        .bind(&l.run_id.0)
        .bind(l.token)
        .fetch_optional(&mut *tx)
        .await?;
        anyhow::ensure!(fenced.is_some(), "lease is no longer held for this run");
        let last = sqlx::query(
            "SELECT step_no, kind, input_hash, status FROM engine_step
             WHERE run_id = ? ORDER BY step_no DESC LIMIT 1",
        )
        .bind(&l.run_id.0)
        .fetch_optional(&mut *tx)
        .await?;
        let mut next = 1;
        if let Some(r) = last {
            let no: i64 = r.try_get("step_no")?;
            if r.try_get::<String, _>("status")? == "started"
                && r.try_get::<String, _>("kind")? == kind.as_str()
                && r.try_get::<String, _>("input_hash")? == hash
            {
                tx.commit().await?;
                return Ok(no);
            }
            next = no + 1;
        }
        sqlx::query(
            "INSERT INTO engine_step (run_id, step_no, kind, input_hash, provenance, status, started_at)
             VALUES (?, ?, ?, ?, ?, 'started', ?)",
        )
        .bind(&l.run_id.0)
        .bind(next)
        .bind(kind.as_str())
        .bind(&hash)
        .bind(prov.as_str())
        .bind(to_db(self.clock.now()))
        .execute(&mut *tx)
        .await
        .context("inserting engine_step")?;
        tx.commit().await?;
        Ok(next)
    }

    /// Completes a `started` step; false when the lease is stale or the step
    /// is not `started` (so a second finish is a no-op).
    pub async fn finish(
        &self,
        l: &Lease,
        step_no: i64,
        output: Value,
        cost_usd_micros: i64,
        attrs: Value,
    ) -> anyhow::Result<bool> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let res = sqlx::query(
            "UPDATE engine_step
             SET status = 'done', output = ?1, cost_usd_micros = ?2, attrs = ?3, finished_at = ?4
             WHERE run_id = ?5 AND step_no = ?6 AND status = 'started'
               AND EXISTS (SELECT 1 FROM engine_run
                           WHERE id = ?5 AND lease_token = ?7 AND status = 'running')",
        )
        .bind(output.to_string())
        .bind(cost_usd_micros)
        .bind(attrs.to_string())
        .bind(to_db(self.clock.now()))
        .bind(&l.run_id.0)
        .bind(step_no)
        .bind(l.token)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(res.rows_affected() == 1)
    }

    /// Marks a `started` step `failed`, recording `error_kind` as the
    /// `error.type` attribute. Fenced like `finish`: false when the lease is
    /// stale or the step is not `started`.
    pub async fn fail(&self, l: &Lease, step_no: i64, error_kind: &str) -> anyhow::Result<bool> {
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        let res = sqlx::query(
            "UPDATE engine_step
             SET status = 'failed', attrs = ?1, finished_at = ?2
             WHERE run_id = ?3 AND step_no = ?4 AND status = 'started'
               AND EXISTS (SELECT 1 FROM engine_run
                           WHERE id = ?3 AND lease_token = ?5 AND status = 'running')",
        )
        .bind(serde_json::json!({ "error.type": error_kind }).to_string())
        .bind(to_db(self.clock.now()))
        .bind(&l.run_id.0)
        .bind(step_no)
        .bind(l.token)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(res.rows_affected() == 1)
    }

    pub async fn steps(&self, id: &RunId) -> anyhow::Result<Vec<StepRecord>> {
        let rows = sqlx::query("SELECT * FROM engine_step WHERE run_id = ? ORDER BY step_no")
            .bind(&id.0)
            .fetch_all(&self.pool)
            .await?;
        rows.iter()
            .map(|r| {
                Ok(StepRecord {
                    run_id: RunId(r.try_get("run_id")?),
                    step_no: r.try_get("step_no")?,
                    kind: StepKind::parse(&r.try_get::<String, _>("kind")?)?,
                    input_hash: r.try_get("input_hash")?,
                    provenance: Provenance::parse(&r.try_get::<String, _>("provenance")?)?,
                    output: r
                        .try_get::<Option<String>, _>("output")?
                        .map(|s| serde_json::from_str(&s))
                        .transpose()?,
                    status: StepStatus::parse(&r.try_get::<String, _>("status")?)?,
                    cost_usd_micros: r.try_get("cost_usd_micros")?,
                    attrs: serde_json::from_str(&r.try_get::<String, _>("attrs")?)?,
                })
            })
            .collect()
    }
}

/// The idempotency key of a step's effect. Derived only from run id and step
/// number, never from model output (untrusted input must not pick keys).
pub fn effect_key(run: &RunId, step_no: i64) -> String {
    format!("engine:{}:{}", run.0, step_no)
}

/// True once a command committed with `cause = key` (K1: its event_log row
/// is written in the same transaction as the effect).
pub async fn effect_applied(pool: &SqlitePool, key: &str) -> anyhow::Result<bool> {
    Ok(
        sqlx::query("SELECT 1 FROM event_log WHERE cause = ? LIMIT 1")
            .bind(key)
            .fetch_optional(pool)
            .await?
            .is_some(),
    )
}

#[derive(Debug)]
pub enum ToolOutcome {
    Ran(Value),
    AlreadyApplied,
}

/// Runs command `name` as the effect of step `step_no`, with
/// `cause = effect_key(run, step_no)` (derived here, never caller-supplied).
/// Skips the run when that effect already committed. A read that logs
/// nothing simply runs again. A read that writes an audit event (such as
/// `knowledge.search`) does leave an event under the key: if it crashes after
/// its commit, the resumed step counts it as already done and does not run it
/// again, so its output is lost and the model is told only that it was done.
/// `pool` is needed for the applied and fence checks (neither `Commands` nor
/// `Ctx` carries one).
///
/// The lease fence is re-checked immediately before the command runs; a lost
/// lease returns `Forbidden("lease lost")` without running it.
///
/// Residual window: the fence check and the command's commit are not one
/// transaction (`event_log.cause` has no unique index; core migrations are
/// frozen). A holder that stalls longer than the lease (`budgets.run_lease_secs`,
/// 60 s by default) between the fence check and the commit can still
/// duplicate an effect; the fence makes that require a stall longer than the
/// lease.
pub async fn run_tool(
    pool: &SqlitePool,
    cmds: &Commands,
    base: &Ctx,
    lease: &Lease,
    step_no: i64,
    name: &str,
    input: Value,
) -> Result<ToolOutcome, CommandError> {
    let key = effect_key(&lease.run_id, step_no);
    if effect_applied(pool, &key).await? {
        return Ok(ToolOutcome::AlreadyApplied);
    }
    let held = sqlx::query(
        "SELECT 1 FROM engine_run WHERE id = ? AND lease_token = ? AND status = 'running'",
    )
    .bind(&lease.run_id.0)
    .bind(lease.token)
    .fetch_optional(pool)
    .await
    .map_err(anyhow::Error::from)?
    .is_some();
    if !held {
        return Err(CommandError::Forbidden {
            reason: "lease lost".into(),
        });
    }
    let mut ctx = base.clone();
    ctx.cause = Some(key);
    cmds.run(&ctx, name, input).await.map(ToolOutcome::Ran)
}
