//! Jobs: a schedule plus a command. The kernel keeps one `job_state` row per
//! declared job and offers one pass, [`Jobs::run_due`], for a server task to
//! call. A job runs as the system actor holding exactly its declared
//! permissions, through the command registry, so policy and the command's own
//! event log apply as for any caller.
//!
//! A run writes no event of its own: the state row is bookkeeping, like outbox
//! delivery. A job is due at most once per pass however long the site was
//! stopped, and a restart does not re-run a job that is not yet due.
//! Logs carry a job's name and numbers only, never a string from its output.

use crate::auth::Actor;
use crate::clock::{Clock, to_db};
use crate::command::{Autonomy, Command, CommandError, Commands};
use crate::ctx::Ctx;
use crate::eventlog::{self, NewEvent};
use crate::ids::IdGen;
use anyhow::{Context, bail};
use async_trait::async_trait;
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

pub(crate) mod once;
mod progress;
pub use once::{Once, at, cancel_key};
pub use progress::{Flow, Stop, StopInput, progress};

const MAX_WAIT_SECS: i64 = 60;

/// A lane is one dispatcher: jobs in a lane run one at a time, and a slow job
/// in one lane does not delay another lane's jobs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lane {
    Default,
    Network,
    Heavy,
}

impl Lane {
    pub const ALL: [Lane; 3] = [Lane::Default, Lane::Network, Lane::Heavy];

    pub fn as_str(self) -> &'static str {
        match self {
            Lane::Default => "default",
            Lane::Network => "network",
            Lane::Heavy => "heavy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobDecl {
    /// 1 to 64 of `a-z`, `0-9`, `_`, `.`; unique across the site.
    pub name: &'static str,
    /// Run with the input `{}`.
    pub command: &'static str,
    pub every: Duration,
    pub perms: &'static [&'static str],
    pub lane: Lane,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, sqlx::FromRow)]
pub struct JobState {
    pub name: String,
    pub module: String,
    pub command: String,
    pub every_secs: i64,
    pub next_due_at: String,
    pub last_started_at: Option<String>,
    pub last_finished_at: Option<String>,
    /// "ok", "skipped", "panicked", or a `CommandError::code()`.
    pub last_outcome: Option<String>,
    pub failures: i64,
    pub paused: bool,
    /// "default", "network" or "heavy".
    pub lane: String,
}

#[derive(Clone)]
pub struct Jobs {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGen>,
    commands: Arc<Commands>,
    /// By job name: the declaring module, the declaration, its interval in seconds.
    decls: Arc<BTreeMap<String, (String, JobDecl, i64)>>,
}

fn well_formed(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.'))
}

/// The longest interval a job may declare.
const MAX_EVERY_SECS: u64 = 366 * 24 * 3600;

/// A row as the due rules read it.
type Row = (String, String, i64);

impl Jobs {
    /// Checks the declarations (names well-formed and unique, `every` from one
    /// second to 366 days, each command registered). Touches no table: a
    /// one-shot CLI command holds a `Jobs` too, and only the server's start
    /// calls [`Jobs::sync`].
    pub fn new(
        pool: SqlitePool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGen>,
        commands: Arc<Commands>,
        decls: Vec<(String, JobDecl)>,
    ) -> anyhow::Result<Jobs> {
        let mut by_name = BTreeMap::new();
        for (module, d) in decls {
            if !well_formed(d.name) {
                bail!("job name {:?} must be 1 to 64 of a-z, 0-9, _ and .", d.name);
            }
            if d.every < Duration::from_secs(1) || d.every.as_secs() > MAX_EVERY_SECS {
                bail!("job {}: every must be from one second to 366 days", d.name);
            }
            if commands.input_schema(d.command).is_none() {
                bail!("job {}: command {} is not registered", d.name, d.command);
            }
            let every = i64::try_from(d.every.as_secs()).context("job interval too long")?;
            if by_name
                .insert(d.name.to_owned(), (module, d, every))
                .is_some()
            {
                bail!("job {} is declared twice", d.name);
            }
        }
        Ok(Jobs {
            pool,
            clock,
            ids,
            commands,
            decls: Arc::new(by_name),
        })
    }

    /// Writes a state row for each new job, due now, updates the interval of
    /// the others, and removes rows of jobs no longer declared.
    pub async fn sync(&self) -> anyhow::Result<()> {
        let now = to_db(self.clock.now());
        let mut tx = crate::db::begin_write_in(&self.pool).await?;
        for (name, (module, d, every)) in self.decls.iter() {
            sqlx::query(
                "INSERT INTO job_state (name, module, command, every_secs, next_due_at, lane)
                 VALUES (?, ?, ?, ?, ?, ?)
                 ON CONFLICT(name) DO UPDATE SET
                   module = excluded.module, command = excluded.command,
                   every_secs = excluded.every_secs, lane = excluded.lane",
            )
            .bind(name)
            .bind(module)
            .bind(d.command)
            .bind(every)
            .bind(&now)
            .bind(d.lane.as_str())
            .execute(&mut *tx)
            .await?;
        }
        let stored: Vec<String> = sqlx::query_scalar("SELECT name FROM job_state")
            .fetch_all(&mut *tx)
            .await?;
        for name in stored.iter().filter(|n| !self.decls.contains_key(*n)) {
            sqlx::query("DELETE FROM job_state WHERE name = ?")
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// The unpaused, declared jobs' rows of one lane, by name.
    async fn live_rows(&self, lane: Lane) -> anyhow::Result<Vec<Row>> {
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT name, next_due_at, every_secs FROM job_state
             WHERE paused = 0 AND lane = ? ORDER BY name",
        )
        .bind(lane.as_str())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows
            .into_iter()
            .filter(|(n, ..)| self.decls.contains_key(n))
            .collect())
    }

    /// A row is due once its time has passed, and also when its time is more
    /// than one interval ahead: a claim never sets it further than that, so
    /// the clock was stepped back or the interval shortened.
    fn is_due(&self, next: &str, every: i64) -> anyhow::Result<bool> {
        let now = self.clock.now();
        let at = DateTime::parse_from_rfc3339(next)?.with_timezone(&Utc);
        Ok(at <= now || at > now + ChronoDuration::seconds(every))
    }

    /// Runs every due, unpaused job once, lane by lane, and returns how many ran.
    pub async fn run_due(&self) -> anyhow::Result<usize> {
        let mut ran = 0;
        for lane in Lane::ALL {
            ran += self.run_due_in(lane).await?;
        }
        Ok(ran)
    }

    /// Runs one lane's due, unpaused jobs once, one after another, then its
    /// due run-once jobs, and returns how many ran. The server runs one of
    /// these per lane, side by side.
    pub async fn run_due_in(&self, lane: Lane) -> anyhow::Result<usize> {
        match self.run_every_due(lane).await? {
            (ran, false) => Ok(ran + self.run_once_due(lane).await?),
            // The runtime is shutting down: claim nothing more.
            (ran, true) => Ok(ran),
        }
    }

    /// The every-N half of a pass: how many ran, and whether a run was
    /// cancelled by the runtime shutting down.
    async fn run_every_due(&self, lane: Lane) -> anyhow::Result<(usize, bool)> {
        let mut due = Vec::new();
        for (name, was_due, every) in self.live_rows(lane).await? {
            if self.is_due(&was_due, every)? {
                due.push((name, was_due));
            }
        }
        let mut ran = 0;
        for (name, was_due) in due {
            let Some((_, decl, every)) = self.decls.get(&name) else {
                continue;
            };
            let started = self.clock.now();
            // Claim first: a second pass that saw the same row finds it moved.
            // The previous outcome goes too, so a run still going, or cut short
            // by a restart, does not show the last run's result.
            let claimed = sqlx::query(
                "UPDATE job_state SET last_started_at = ?1, next_due_at = ?2,
                 last_outcome = NULL
                 WHERE name = ?3 AND next_due_at = ?4 AND paused = 0",
            )
            .bind(to_db(started))
            .bind(to_db(started + ChronoDuration::seconds(*every)))
            .bind(&name)
            .bind(&was_due)
            .execute(&self.pool)
            .await?
            .rows_affected();
            if claimed != 1 {
                continue;
            }
            ran += 1;
            let ctx = Ctx {
                actor: Actor::job(decl.perms),
                clock: self.clock.clone(),
                ids: self.ids.clone(),
                cause: Some(format!("job:{name}")),
                lang: None,
            };
            let commands = self.commands.clone();
            let command = decl.command;
            let handle = tokio::spawn(async move { commands.run(&ctx, command, json!({})).await });
            let (outcome, output) = match handle.await {
                Ok(Ok(out)) => ("ok".to_owned(), Some(out)),
                Ok(Err(
                    CommandError::NotFound(_)
                    | CommandError::ModuleDisabled
                    | CommandError::ModuleUnknown,
                )) => ("skipped".to_owned(), None),
                Ok(Err(e)) => (e.code().to_owned(), None),
                // Cancelled by a runtime shutting down: not a failure of the job.
                Err(e) if e.is_cancelled() => return Ok((ran, true)),
                Err(_) => ("panicked".to_owned(), None),
            };
            let good = outcome == "ok" || outcome == "skipped";
            let written = sqlx::query(
                "UPDATE job_state SET last_finished_at = ?, last_outcome = ?,
                 failures = CASE WHEN ? THEN 0 ELSE failures + 1 END WHERE name = ?",
            )
            .bind(to_db(self.clock.now()))
            .bind(&outcome)
            .bind(good)
            .bind(&name)
            .execute(&self.pool)
            .await;
            if written.is_err() {
                tracing::warn!(job = %name, "result not recorded");
                continue;
            }
            match output {
                Some(out) => {
                    let n = counts(&out);
                    if n.values().any(|v| v.as_f64().is_some_and(|x| x > 0.0)) {
                        let numbers = Value::Object(n).to_string();
                        tracing::info!(job = %name, counts = %numbers, "job ran");
                    }
                }
                None if !good => tracing::warn!(job = %name, outcome = %outcome, "job failed"),
                None => {}
            }
        }
        Ok((ran, false))
    }

    /// Time until the nearest unpaused job of any lane is due.
    pub async fn next_wait(&self) -> anyhow::Result<std::time::Duration> {
        let mut wait = Duration::from_secs(MAX_WAIT_SECS.unsigned_abs());
        for lane in Lane::ALL {
            wait = wait.min(self.next_wait_in(lane).await?);
        }
        Ok(wait)
    }

    /// Time until the nearest unpaused or run-once job of one lane is due: at
    /// least 1 second, at most 60.
    pub async fn next_wait_in(&self, lane: Lane) -> anyhow::Result<std::time::Duration> {
        let now = self.clock.now();
        let mut secs = MAX_WAIT_SECS;
        if let Some(ms) = self.once_wait_ms(lane).await? {
            secs = ((ms + 999) / 1000).clamp(1, MAX_WAIT_SECS);
        }
        for (_, next, every) in self.live_rows(lane).await? {
            let ms = if self.is_due(&next, every)? {
                0
            } else {
                (DateTime::parse_from_rfc3339(&next)?.with_timezone(&Utc) - now).num_milliseconds()
            };
            secs = secs.min(((ms + 999) / 1000).clamp(1, MAX_WAIT_SECS));
        }
        Ok(Duration::from_secs(secs.unsigned_abs()))
    }

    pub async fn states(&self) -> anyhow::Result<Vec<JobState>> {
        list_states(&self.pool).await
    }
}

/// Every job's state, by name. Shared by [`Jobs::states`] and `job.list`.
pub async fn list_states(pool: &SqlitePool) -> anyhow::Result<Vec<JobState>> {
    Ok(sqlx::query_as(
        "SELECT name, module, command, every_secs, next_due_at, last_started_at,
         last_finished_at, last_outcome, failures, paused, lane FROM job_state ORDER BY name",
    )
    .fetch_all(pool)
    .await?)
}

/// `job.pause`: stops a job from running, or lets it run again. Owner only.
pub struct Pause {
    pool: SqlitePool,
}

impl Pause {
    pub fn new(pool: SqlitePool) -> Pause {
        Pause { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PauseInput {
    pub name: String,
    pub on: bool,
}

#[async_trait]
impl Command for Pause {
    const NAME: &'static str = "job.pause";
    const DESCRIPTION: &'static str = "Pause a job so it stops running, or resume it.";
    const PERMISSION: &'static str = "job:manage";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PauseInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PauseInput) -> Result<Value, CommandError> {
        let db = |e: sqlx::Error| CommandError::Other(e.into());
        let mut tx = crate::db::begin_write_in(&self.pool).await.map_err(db)?;
        let found = sqlx::query("UPDATE job_state SET paused = ? WHERE name = ?")
            .bind(input.on)
            .bind(&input.name)
            .execute(&mut *tx)
            .await
            .map_err(db)?
            .rows_affected();
        if found != 1 {
            return Err(CommandError::NotFound(format!("job {}", input.name)));
        }
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "job",
                entity_id: &input.name,
                event: if input.on {
                    "job.paused"
                } else {
                    "job.resumed"
                },
                before: None,
                after: None,
                changed: Some(vec!["paused".to_owned()]),
            },
        )
        .await?;
        tx.commit().await.map_err(db)?;
        Ok(json!({ "name": input.name, "paused": input.on }))
    }
}

/// `job.list`: the state of every job, as `items`, and the run-once jobs that
/// are pending, running or finished in the last 24 hours, as `once`, without
/// their input. Active and finished run-once jobs have a limit each. Owner only.
pub struct List {
    pool: SqlitePool,
}

impl List {
    pub fn new(pool: SqlitePool) -> List {
        List { pool }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListInput {}

#[async_trait]
impl Command for List {
    const NAME: &'static str = "job.list";
    const DESCRIPTION: &'static str = "List the site's jobs with when they last ran and how.";
    const PERMISSION: &'static str = "job:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: ListInput) -> Result<Value, CommandError> {
        let items = list_states(&self.pool).await?;
        let once = once::list_recent(&self.pool, ctx.clock.now()).await?;
        Ok(json!({ "items": items, "once": once }))
    }
}

/// The top-level numbers of a command's output, for the log. Strings, booleans,
/// arrays and objects are dropped, and so is a key outside `a-z`, `0-9`, `_`.
pub fn counts(output: &Value) -> Map<String, Value> {
    match output {
        Value::Object(m) => m
            .iter()
            .filter(|(k, v)| v.is_number() && key_ok(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        _ => Map::new(),
    }
}

/// A key that is safe to log: `a-z`, `0-9` and `_`.
fn key_ok(k: &str) -> bool {
    !k.is_empty()
        && k.bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_'))
}
