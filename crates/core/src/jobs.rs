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

const MAX_WAIT_SECS: i64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobDecl {
    /// 1 to 64 of `a-z`, `0-9`, `_`, `.`; unique across the site.
    pub name: &'static str,
    /// Run with the input `{}`.
    pub command: &'static str,
    pub every: Duration,
    pub perms: &'static [&'static str],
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
}

#[derive(Clone)]
pub struct Jobs {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGen>,
    commands: Arc<Commands>,
    decls: Arc<BTreeMap<String, JobDecl>>,
}

fn well_formed(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.'))
}

impl Jobs {
    /// Checks the declarations (names well-formed and unique, `every` at least one second,
    /// each command registered), writes a state row for each new job, due now, and
    /// removes rows of jobs no longer declared.
    pub async fn boot(
        pool: SqlitePool,
        clock: Arc<dyn Clock>,
        ids: Arc<dyn IdGen>,
        commands: Arc<Commands>,
        decls: Vec<(String, JobDecl)>,
    ) -> anyhow::Result<Jobs> {
        let mut by_name = BTreeMap::new();
        for (_, d) in &decls {
            if !well_formed(d.name) {
                bail!("job name {:?} must be 1 to 64 of a-z, 0-9, _ and .", d.name);
            }
            if d.every < Duration::from_secs(1) {
                bail!("job {}: every must be at least one second", d.name);
            }
            if commands.input_schema(d.command).is_none() {
                bail!("job {}: command {} is not registered", d.name, d.command);
            }
            if by_name.insert(d.name.to_owned(), *d).is_some() {
                bail!("job {} is declared twice", d.name);
            }
        }
        let now = to_db(clock.now());
        let mut tx = pool.begin().await?;
        for (module, d) in &decls {
            let every = i64::try_from(d.every.as_secs()).context("job interval too long")?;
            sqlx::query(
                "INSERT INTO job_state (name, module, command, every_secs, next_due_at)
                 VALUES (?, ?, ?, ?, ?)
                 ON CONFLICT(name) DO UPDATE SET
                   module = excluded.module, command = excluded.command,
                   every_secs = excluded.every_secs",
            )
            .bind(d.name)
            .bind(module)
            .bind(d.command)
            .bind(every)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        }
        let stored: Vec<String> = sqlx::query_scalar("SELECT name FROM job_state")
            .fetch_all(&mut *tx)
            .await?;
        for name in stored.iter().filter(|n| !by_name.contains_key(*n)) {
            sqlx::query("DELETE FROM job_state WHERE name = ?")
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(Jobs {
            pool,
            clock,
            ids,
            commands,
            decls: Arc::new(by_name),
        })
    }

    /// Runs every due, unpaused job once and returns how many ran.
    pub async fn run_due(&self) -> anyhow::Result<usize> {
        let due: Vec<(String, String)> = sqlx::query_as(
            "SELECT name, next_due_at FROM job_state
             WHERE paused = 0 AND next_due_at <= ? ORDER BY name",
        )
        .bind(to_db(self.clock.now()))
        .fetch_all(&self.pool)
        .await?;
        let mut ran = 0;
        for (name, was_due) in due {
            let Some(decl) = self.decls.get(&name) else {
                continue;
            };
            let started = self.clock.now();
            // Claim first: a second pass that saw the same row finds it moved.
            let claimed = sqlx::query(
                "UPDATE job_state SET last_started_at = ?1, next_due_at = ?2
                 WHERE name = ?3 AND next_due_at = ?4 AND paused = 0",
            )
            .bind(to_db(started))
            .bind(to_db(started + ChronoDuration::seconds(every_secs(decl))))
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
                Err(_) => ("panicked".to_owned(), None),
            };
            let good = outcome == "ok" || outcome == "skipped";
            sqlx::query(
                "UPDATE job_state SET last_finished_at = ?, last_outcome = ?,
                 failures = CASE WHEN ? THEN 0 ELSE failures + 1 END WHERE name = ?",
            )
            .bind(to_db(self.clock.now()))
            .bind(&outcome)
            .bind(good)
            .bind(&name)
            .execute(&self.pool)
            .await?;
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
        Ok(ran)
    }

    /// Time until the nearest unpaused job is due: at least 1 second, at most 60.
    pub async fn next_wait(&self) -> anyhow::Result<std::time::Duration> {
        let next: Option<String> =
            sqlx::query_scalar("SELECT MIN(next_due_at) FROM job_state WHERE paused = 0")
                .fetch_one(&self.pool)
                .await?;
        let secs = match next {
            Some(t) => {
                let due = DateTime::parse_from_rfc3339(&t)?.with_timezone(&Utc);
                let ms = (due - self.clock.now()).num_milliseconds();
                ((ms + 999) / 1000).clamp(1, MAX_WAIT_SECS)
            }
            None => MAX_WAIT_SECS,
        };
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
         last_finished_at, last_outcome, failures, paused FROM job_state ORDER BY name",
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
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await.map_err(db)?;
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

/// `job.list`: the state of every job. Owner only.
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

    async fn execute(&self, _ctx: &Ctx, _input: ListInput) -> Result<Value, CommandError> {
        let items = list_states(&self.pool).await?;
        Ok(json!({ "items": items }))
    }
}

fn every_secs(d: &JobDecl) -> i64 {
    i64::try_from(d.every.as_secs()).unwrap_or(i64::MAX / 4)
}

/// The top-level numbers of a command's output, for the log. Strings, booleans,
/// arrays and objects are dropped.
pub fn counts(output: &Value) -> Map<String, Value> {
    match output {
        Value::Object(m) => m
            .iter()
            .filter(|(_, v)| v.is_number())
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        _ => Map::new(),
    }
}
