//! Progress and stop for run-once jobs. A long command reports through
//! [`progress`], which renews the job's lease and tells it to stop once a
//! person asked for that (`job.stop`) or the job is no longer running. Progress writes no event (it
//! would flood the log): the row is the record.

use super::once::LEASE_SECS;
use crate::clock::to_db;
use crate::command::{Autonomy, Command, CommandError};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use anyhow::bail;
use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const MAX_STEP: usize = 64;
/// Jobs whose last write time is remembered before old entries are dropped.
const MAX_TRACKED: usize = 1024;

/// What a running command does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
    Go,
    /// Return soon: a person asked the job to stop, or the job's row says it
    /// is no longer running (it was closed or removed meanwhile). After a
    /// person's ask the job ends cancelled only if the command returns an
    /// error; an `Ok` return records it done with the outcome `ok_after_stop`.
    Stop,
}

/// When each job's progress was last written, in memory: the once-a-second
/// limit needs no table, and a restart only allows one early write.
static LAST_WRITE: LazyLock<Mutex<HashMap<String, DateTime<Utc>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn step_ok(s: &str) -> bool {
    s.len() <= MAX_STEP
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'))
}

/// Reports progress from inside a running run-once command (found through
/// `ctx.cause`, `once:<id>`), and returns [`Flow::Stop`] once a person has
/// asked the job to stop, or once the job is no longer running. Writes at most
/// once a second per job and renews the job's lease; a call in between still
/// reads the row. Outside a run-once job it does nothing and returns
/// [`Flow::Go`]. On [`Flow::Stop`] after a person's ask, return an error to
/// end the job cancelled; returning `Ok` records it done with the outcome
/// `ok_after_stop`. When the job is no longer running, the return is not
/// recorded: the row keeps what it already says.
///
/// `step` is at most 64 bytes of `a-z`, `0-9`, `_`, `.`, `-` (a stage name).
/// Only the characters are checked, so digits are possible: never put a phone
/// number or any other identifier of a person in it; it is shown in
/// `job.list`.
pub async fn progress(
    pool: &SqlitePool,
    ctx: &Ctx,
    done: u64,
    total: Option<u64>,
    step: &str,
) -> anyhow::Result<Flow> {
    if !step_ok(step) {
        bail!("a progress step is at most {MAX_STEP} bytes of a-z, 0-9, _, ., -");
    }
    let Some(id) = ctx.cause.as_deref().and_then(|c| c.strip_prefix("once:")) else {
        return Ok(Flow::Go);
    };
    let now = ctx.clock.now();
    let write = {
        let mut last = LAST_WRITE.lock().unwrap_or_else(|p| p.into_inner());
        let write = last
            .get(id)
            .is_none_or(|t| now < *t || now - *t >= ChronoDuration::seconds(1));
        if write {
            if last.len() >= MAX_TRACKED {
                last.retain(|_, t| now - *t < ChronoDuration::seconds(60));
            }
            last.insert(id.to_owned(), now);
        }
        write
    };
    let stop: Option<i64> = if write {
        sqlx::query_scalar(
            "UPDATE job_once SET progress = ?1, lease_until = ?2
             WHERE id = ?3 AND status = 'running' RETURNING stop_requested",
        )
        .bind(json!({ "done": done, "total": total, "step": step }).to_string())
        .bind(to_db(now + ChronoDuration::seconds(LEASE_SECS)))
        .bind(id)
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT stop_requested FROM job_once WHERE id = ? AND status = 'running'",
        )
        .bind(id)
        .fetch_optional(pool)
        .await?
    };
    match stop {
        Some(0) => Ok(Flow::Go),
        Some(_) => {
            LAST_WRITE
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .remove(id);
            Ok(Flow::Stop)
        }
        // No running row: the job ended or was removed while its command
        // worked. The last write time stays, so a command that calls again
        // only reads.
        None => Ok(Flow::Stop),
    }
}

/// `job.stop`: asks a run-once job to stop. Owner only.
pub struct Stop {
    pool: SqlitePool,
}

impl Stop {
    pub fn new(pool: SqlitePool) -> Stop {
        Stop { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StopInput {
    pub id: String,
}

#[async_trait]
impl Command for Stop {
    const NAME: &'static str = "job.stop";
    const DESCRIPTION: &'static str =
        "Stop a run-once job: a waiting one is cancelled, a running one is asked to stop.";
    const PERMISSION: &'static str = "job:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StopInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: StopInput) -> Result<Value, CommandError> {
        let db = |e: sqlx::Error| CommandError::Other(e.into());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
        let found: Option<(String, String, String, String)> =
            sqlx::query_as("SELECT module, key, command, status FROM job_once WHERE id = ?")
                .bind(&input.id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(db)?;
        let Some((module, key, command, status)) = found else {
            return Err(CommandError::NotFound(format!("job {}", input.id)));
        };
        let (event, now_status) = match status.as_str() {
            "pending" => {
                sqlx::query(
                    "UPDATE job_once SET status = 'cancelled', finished_at = ?,
                     last_outcome = 'stopped' WHERE id = ?",
                )
                .bind(to_db(ctx.clock.now()))
                .bind(&input.id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
                ("job_once.cancelled", "cancelled")
            }
            "running" => {
                sqlx::query("UPDATE job_once SET stop_requested = 1 WHERE id = ?")
                    .bind(&input.id)
                    .execute(&mut *tx)
                    .await
                    .map_err(db)?;
                ("job_once.stop_requested", "running")
            }
            other => {
                return Err(CommandError::Invalid(crate::command::FieldErrors::root(
                    "job.finished",
                    format!("the job already finished ({other})"),
                )));
            }
        };
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "job_once",
                entity_id: &input.id,
                event,
                before: None,
                after: Some(json!({
                    "module": module, "key": key, "command": command, "status": now_status
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({ "id": input.id, "status": now_status }))
    }
}
