//! Run-once jobs: a command to run once at a set time, written on the
//! caller's own transaction so the job exists exactly when the caller's change
//! commits. The lane passes take due rows after the every-N jobs of the lane.
//!
//! A claim leases the row for ten minutes; a run cut short by a restart is
//! taken again once the lease has lapsed, as a new attempt (S3a-4), so a
//! command run this way must be safe to run twice. A failed run is retried
//! after 30 s, 2 min, 10 min and 1 h until its attempts are used (S3a-3).
//! Events and logs carry the id, module, key, command, lane and outcome only,
//! never the input.

use super::{Jobs, Lane};
use crate::auth::Actor;
use crate::clock::to_db;
use crate::command::CommandError;
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use anyhow::bail;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde_json::{Value, json};
use sqlx::SqliteConnection;

const MAX_NAME: usize = 128;
/// Due rows one pass takes at most.
const BATCH: i64 = 20;
pub(super) const LEASE_SECS: i64 = 600;
/// The wait after a failed attempt 1, 2, 3, 4 (S3a-3).
const BACKOFF_SECS: [i64; 4] = [30, 120, 600, 3600];

/// A command to run once at a set time; see [`at`].
///
/// The command must be safe to run twice: a run cut short by a restart runs
/// again after its lease. It can tell its runs of one job apart from others by
/// its cause, `once:<id>`, which stays the same for every attempt of a job.
pub struct Once<'a> {
    /// 1 to 128 of `a-z`, `0-9`, `_`, `.`, `:`, `-`; unique per module while a
    /// job with it is pending or running. Names an entity by id. Only the
    /// characters are checked, so digits are possible: never put a phone
    /// number, a name or any other identifier of a person in it; keys are
    /// logged and shown in `job.list`.
    pub key: &'a str,
    pub command: &'a str,
    pub input: &'a Value,
    /// Code literals, as `JobDecl::perms`: 1 to 8 of `group:action`, each part
    /// `a-z`, `0-9`, `_`, `.`; no wildcard.
    pub perms: &'static [&'static str],
    pub at: DateTime<Utc>,
    pub lane: Lane,
    /// 1 to 5; 5 unless the caller asks for fewer (S3a-3).
    pub attempts: u8,
}

const MAX_PERMS: usize = 8;

fn name_ok(s: &str) -> bool {
    !s.is_empty() && s.len() <= MAX_NAME
}

fn key_ok(s: &str) -> bool {
    name_ok(s)
        && s.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b':' | b'-'))
}

/// Exactly `group:action`, both parts non-empty of `a-z`, `0-9`, `_`, `.`.
fn perm_ok(p: &str) -> bool {
    let part = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.'))
    };
    p.split_once(':').is_some_and(|(g, a)| part(g) && part(a))
}

/// 1 to [`MAX_PERMS`] permissions, each [`perm_ok`].
pub(crate) fn perms_ok<S: AsRef<str>>(perms: &[S]) -> bool {
    (1..=MAX_PERMS).contains(&perms.len()) && perms.iter().all(|p| perm_ok(p.as_ref()))
}

/// The event's `after`: names and the time, never the input.
fn shown(module: &str, key: &str, command: &str, lane: &str, run_at: &str) -> Value {
    json!({ "module": module, "key": key, "command": command, "lane": lane, "run_at": run_at })
}

/// Schedules `once` on the caller's transaction and returns the job id. While
/// a job of `module` with the same key is pending or running, returns that
/// job's id and writes nothing.
///
/// Call it inside the write (`BEGIN IMMEDIATE`) transaction of the change
/// that asks for the job, so the job is committed exactly with it. The
/// command must be safe to run twice; its cause `once:<id>` is stable across
/// attempts and can serve to deduplicate. The key must hold no personal data.
pub async fn at(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    module: &str,
    once: Once<'_>,
) -> anyhow::Result<String> {
    if !name_ok(module) || !name_ok(once.command) {
        bail!("a run-once job needs a module and command of 1 to 128 bytes");
    }
    if !key_ok(once.key) {
        bail!("a run-once job key is 1 to 128 of a-z, 0-9, _, ., :, -");
    }
    if !(1..=5).contains(&once.attempts) {
        bail!("a run-once job has 1 to 5 attempts");
    }
    if !perms_ok(once.perms) {
        bail!("a run-once job holds 1 to {MAX_PERMS} permissions of group:action, no wildcard");
    }
    let id = ctx.ids.new_id();
    let run_at = to_db(once.at);
    let lane = once.lane.as_str();
    // OR IGNORE: a live job with the same key wins (the partial unique
    // index), even on a connection that is not in a write transaction.
    let inserted = sqlx::query(
        "INSERT OR IGNORE INTO job_once (id, module, key, command, input, perms, lane, status,
                                         run_at, max_attempts, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, 'pending', ?, ?, ?)",
    )
    .bind(&id)
    .bind(module)
    .bind(once.key)
    .bind(once.command)
    .bind(once.input.to_string())
    .bind(json!(once.perms).to_string())
    .bind(lane)
    .bind(&run_at)
    .bind(i64::from(once.attempts))
    .bind(to_db(ctx.clock.now()))
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if inserted != 1 {
        let live: Option<String> = sqlx::query_scalar(
            "SELECT id FROM job_once
             WHERE module = ? AND key = ? AND status IN ('pending','running')",
        )
        .bind(module)
        .bind(once.key)
        .fetch_optional(&mut *conn)
        .await?;
        return live.ok_or_else(|| anyhow::anyhow!("run-once job not written"));
    }
    eventlog::append(
        conn,
        ctx,
        None,
        NewEvent {
            entity_type: "job_once",
            entity_id: &id,
            event: "job_once.scheduled",
            before: None,
            after: Some(shown(module, once.key, once.command, lane, &run_at)),
            changed: None,
        },
    )
    .await?;
    Ok(id)
}

/// Cancels the pending job of `module` with `key`, on the caller's
/// transaction. Returns whether there was one. A running job is left alone.
pub async fn cancel_key(
    conn: &mut SqliteConnection,
    ctx: &Ctx,
    module: &str,
    key: &str,
) -> anyhow::Result<bool> {
    let found: Option<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, command, lane, run_at FROM job_once
         WHERE module = ? AND key = ? AND status = 'pending'",
    )
    .bind(module)
    .bind(key)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((id, command, lane, run_at)) = found else {
        return Ok(false);
    };
    let n = sqlx::query(
        "UPDATE job_once SET status = 'cancelled', finished_at = ?
         WHERE id = ? AND status = 'pending'",
    )
    .bind(to_db(ctx.clock.now()))
    .bind(&id)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if n != 1 {
        return Ok(false);
    }
    eventlog::append(
        conn,
        ctx,
        None,
        NewEvent {
            entity_type: "job_once",
            entity_id: &id,
            event: "job_once.cancelled",
            before: None,
            after: Some(shown(module, key, &command, &lane, &run_at)),
            changed: None,
        },
    )
    .await?;
    Ok(true)
}

/// A due row: id, module, key, command, input, perms, status, attempts,
/// max_attempts, lease_until, stop_requested.
type Due = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
    i64,
    Option<String>,
    i64,
);

impl Jobs {
    /// Runs one lane's due run-once jobs, oldest first, at most [`BATCH`],
    /// and returns how many ran.
    pub(crate) async fn run_once_due(&self, lane: Lane) -> anyhow::Result<usize> {
        let now = to_db(self.clock.now());
        let due: Vec<Due> = sqlx::query_as(
            "SELECT id, module, key, command, input, perms, status, attempts, max_attempts,
                    lease_until, stop_requested
             FROM job_once
             WHERE lane = ?1 AND ((status = 'pending' AND run_at <= ?2)
                               OR (status = 'running' AND lease_until <= ?2))
             ORDER BY run_at, id LIMIT ?3",
        )
        .bind(lane.as_str())
        .bind(&now)
        .bind(BATCH)
        .fetch_all(&self.pool)
        .await?;
        let mut ran = 0;
        for (id, module, key, command, input, perms, status, attempts, max, lease, stop) in due {
            let log = |outcome: &str| {
                tracing::warn!(job_once = %id, module = %module, key = %key, command = %command,
                    lane = lane.as_str(), outcome = %outcome, "run-once job not done");
            };
            // A run cut short after a stop was asked for is cancelled, never
            // run again.
            if status == "running" && stop == 1 {
                let n = sqlx::query(
                    "UPDATE job_once SET status = 'cancelled', finished_at = ?1, lease_until = NULL,
                     last_outcome = 'stopped'
                     WHERE id = ?2 AND status = 'running' AND lease_until = ?3 AND attempts = ?4",
                )
                .bind(&now)
                .bind(&id)
                .bind(&lease)
                .bind(attempts)
                .execute(&self.pool)
                .await?
                .rows_affected();
                if n == 1 {
                    log("stopped");
                }
                continue;
            }
            // A run cut short with no attempt left ends here.
            if status == "running" && attempts >= max {
                let n = sqlx::query(
                    "UPDATE job_once SET status = 'failed', finished_at = ?1, lease_until = NULL,
                     last_outcome = 'interrupted'
                     WHERE id = ?2 AND status = 'running' AND lease_until = ?3 AND attempts = ?4",
                )
                .bind(&now)
                .bind(&id)
                .bind(&lease)
                .bind(attempts)
                .execute(&self.pool)
                .await?
                .rows_affected();
                if n == 1 {
                    log("interrupted");
                }
                continue;
            }
            // Claim: a second pass that read the same row finds it moved.
            let claimed = sqlx::query(
                "UPDATE job_once SET status = 'running', lease_until = ?1, attempts = attempts + 1
                 WHERE id = ?2 AND status = ?3 AND attempts = ?4
                   AND (status <> 'running' OR lease_until = ?5)",
            )
            .bind(to_db(
                self.clock.now() + ChronoDuration::seconds(LEASE_SECS),
            ))
            .bind(&id)
            .bind(&status)
            .bind(attempts)
            .bind(&lease)
            .execute(&self.pool)
            .await?
            .rows_affected();
            if claimed != 1 {
                continue;
            }
            ran += 1;
            let attempt = attempts + 1;
            let outcome = match (
                serde_json::from_str::<Vec<String>>(&perms),
                serde_json::from_str::<Value>(&input),
            ) {
                // The stored list is held to the rule `at` applies; a row
                // that breaks it is not run.
                (Ok(perms), Ok(input)) if perms_ok(&perms) => {
                    let perms: Vec<&str> = perms.iter().map(String::as_str).collect();
                    let ctx = Ctx {
                        actor: Actor::job(&perms),
                        clock: self.clock.clone(),
                        ids: self.ids.clone(),
                        cause: Some(format!("once:{id}")),
                        lang: None,
                    };
                    let commands = self.commands.clone();
                    let name = command.clone();
                    let handle =
                        tokio::spawn(async move { commands.run(&ctx, &name, input).await });
                    match handle.await {
                        Ok(Ok(_)) => "ok",
                        Ok(Err(
                            CommandError::NotFound(_)
                            | CommandError::ModuleDisabled
                            | CommandError::ModuleUnknown,
                        )) => "skipped",
                        Ok(Err(e)) => e.code(),
                        // Cancelled by a runtime shutting down: the lease lapses
                        // and the next start runs it again.
                        Err(e) if e.is_cancelled() => return Ok(ran),
                        Err(_) => "panicked",
                    }
                }
                _ => "skipped",
            };
            let finished = self.clock.now();
            // Skipped and forbidden runs would end the same way again.
            let retry = !matches!(outcome, "ok" | "skipped" | "auth.forbidden") && attempt < max;
            let (status, run_at, finished_at) = match outcome {
                "ok" => ("done", None, Some(to_db(finished))),
                _ if retry => {
                    let i = usize::try_from(attempt - 1).unwrap_or(0).min(3);
                    let next = finished + ChronoDuration::seconds(BACKOFF_SECS[i]);
                    ("pending", Some(to_db(next)), None)
                }
                _ => ("failed", None, Some(to_db(finished))),
            };
            // A stop asked for while the command ran ends the job cancelled
            // and not retried, unless the command finished its work anyway:
            // then the job is done and the row says the stop came late.
            let written = sqlx::query_scalar::<_, String>(
                "UPDATE job_once SET
                   status = CASE WHEN stop_requested = 1 AND ?4 <> 'ok' THEN 'cancelled' ELSE ?1 END,
                   run_at = CASE WHEN stop_requested = 1 AND ?4 <> 'ok' THEN run_at
                                 ELSE COALESCE(?2, run_at) END,
                   finished_at = CASE WHEN stop_requested = 1 AND ?4 <> 'ok' THEN ?7 ELSE ?3 END,
                   last_outcome = CASE WHEN stop_requested = 1 THEN
                                         CASE WHEN ?4 = 'ok' THEN 'ok_after_stop' ELSE 'stopped' END
                                       ELSE ?4 END,
                   lease_until = NULL
                 WHERE id = ?5 AND status = 'running' AND attempts = ?6
                 RETURNING last_outcome",
            )
            .bind(status)
            .bind(run_at)
            .bind(finished_at)
            .bind(outcome)
            .bind(&id)
            .bind(attempt)
            .bind(to_db(finished))
            .fetch_optional(&self.pool)
            .await;
            let outcome = match &written {
                Ok(Some(o)) if o == "stopped" => "stopped",
                Ok(Some(o)) if o == "ok_after_stop" => "ok_after_stop",
                _ => outcome,
            };
            match written.map(|r| u64::from(r.is_some())) {
                Err(_) => tracing::warn!(job_once = %id, "result not recorded"),
                // The row moved while the command ran (its lease lapsed and
                // another pass took it): this run's result is not recorded.
                Ok(0) => tracing::warn!(job_once = %id, outcome, "result not recorded: row moved"),
                Ok(_) if matches!(outcome, "ok" | "ok_after_stop") => {
                    tracing::info!(job_once = %id, module = %module, key = %key,
                        command = %command, lane = lane.as_str(), outcome, "run-once job ran");
                }
                Ok(_) => log(outcome),
            }
        }
        Ok(ran)
    }

    /// Milliseconds until the lane's next run-once job is due (a pending
    /// `run_at` or a running job's `lease_until`), if it has one.
    pub(super) async fn once_wait_ms(&self, lane: Lane) -> anyhow::Result<Option<i64>> {
        let next: Option<String> = sqlx::query_scalar(
            "SELECT MIN(t) FROM (
               SELECT MIN(run_at) AS t FROM job_once WHERE lane = ?1 AND status = 'pending'
               UNION ALL
               SELECT MIN(lease_until) FROM job_once WHERE lane = ?1 AND status = 'running')",
        )
        .bind(lane.as_str())
        .fetch_one(&self.pool)
        .await?;
        let Some(next) = next else {
            return Ok(None);
        };
        let at = DateTime::parse_from_rfc3339(&next)?.with_timezone(&Utc);
        Ok(Some((at - self.clock.now()).num_milliseconds().max(0)))
    }
}

/// How many jobs `job.list` shows: those running or waiting, and those ended
/// in the last 24 hours. Each kind has its own limit.
const LIST_ACTIVE: i64 = 300;
const LIST_ENDED: i64 = 200;

/// The run-once jobs to show: pending, running, or finished within the last
/// 24 hours; running first, then pending by `run_at`, then finished newest
/// first, so a backlog cannot push an active job out. Never the input or the permissions.
pub(super) async fn list_recent(
    pool: &sqlx::SqlitePool,
    now: DateTime<Utc>,
) -> anyhow::Result<Vec<Value>> {
    type R = (
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        i64,
        Option<String>,
        Option<String>,
    );
    // Two questions with a limit each, so neither kind can push the other
    // out of view: what is at work or waiting, then what ended lately.
    let mut rows: Vec<R> = sqlx::query_as(
        "SELECT id, module, key, command, lane, status, run_at, attempts, progress, last_outcome
         FROM job_once
         WHERE status IN ('pending','running')
         ORDER BY CASE status WHEN 'running' THEN 0 ELSE 1 END, run_at, id
         LIMIT ?",
    )
    .bind(LIST_ACTIVE)
    .fetch_all(pool)
    .await?;
    let ended: Vec<R> = sqlx::query_as(
        "SELECT id, module, key, command, lane, status, run_at, attempts, progress, last_outcome
         FROM job_once
         WHERE status NOT IN ('pending','running') AND finished_at > ?
         ORDER BY finished_at DESC, id DESC
         LIMIT ?",
    )
    .bind(to_db(now - ChronoDuration::hours(24)))
    .bind(LIST_ENDED)
    .fetch_all(pool)
    .await?;
    rows.extend(ended);
    Ok(rows
        .into_iter()
        .map(
            |(id, module, key, command, lane, status, run_at, attempts, progress, outcome)| {
                json!({
                    "id": id, "module": module, "key": key, "command": command, "lane": lane,
                    "status": status, "run_at": run_at, "attempts": attempts,
                    "progress": progress.and_then(|p| serde_json::from_str::<Value>(&p).ok()),
                    "last_outcome": outcome,
                })
            },
        )
        .collect())
}
