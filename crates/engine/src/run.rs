//! The run store: `engine_run` rows with fenced leases.
//!
//! A claim bumps `lease_token`; `renew` and `set_status` succeed only while
//! the token still matches, so a worker whose lease expired and was
//! reclaimed can no longer change the run.

use crate::config::EngineConfig;
use anyhow::Context;
use chrono::{DateTime, Duration, Utc};
use karb_core::agent::ASSISTANT_ORIGIN;
use karb_core::clock::{Clock, to_db};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use serde_json::Value;
use sqlx::{Row, SqlitePool, sqlite::SqliteRow};
use std::sync::Arc;

/// The default lease length, `budgets.run_lease_secs`'s default.
const DEFAULT_LEASE_SECS: u32 = 60;
/// `engine_run.kind` of a workflow or agent run: what the tick claims.
pub const RUN_KIND: &str = "run";
/// `engine_run.kind` of a chat turn: worked inline by the request that
/// started it, never by the tick.
pub const CHAT_KIND: &str = "chat";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RunId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunStatus {
    Queued,
    Running,
    Parked,
    Waiting,
    Done,
    Failed,
    Cancelled,
    OverBudget,
}

impl RunStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            RunStatus::Queued => "queued",
            RunStatus::Running => "running",
            RunStatus::Parked => "parked",
            RunStatus::Waiting => "waiting",
            RunStatus::Done => "done",
            RunStatus::Failed => "failed",
            RunStatus::Cancelled => "cancelled",
            RunStatus::OverBudget => "over_budget",
        }
    }

    pub fn parse(s: &str) -> anyhow::Result<RunStatus> {
        Ok(match s {
            "queued" => RunStatus::Queued,
            "running" => RunStatus::Running,
            "parked" => RunStatus::Parked,
            "waiting" => RunStatus::Waiting,
            "done" => RunStatus::Done,
            "failed" => RunStatus::Failed,
            "cancelled" => RunStatus::Cancelled,
            "over_budget" => RunStatus::OverBudget,
            other => anyhow::bail!("unknown run status {other:?}"),
        })
    }
}

pub struct NewRun {
    pub role: String,
    pub pack: String,
    pub config_hash: String,
    pub code_version: String,
    pub input: Value,
    pub max_turns: u32,
    pub budget_usd_micros: i64,
}

/// A run a workflow starts.
pub struct Started<'a> {
    pub run: NewRun,
    /// The config `run.config_hash` names. It is pinned with the run, in
    /// the same transaction, so the run always finds the steps it started
    /// with.
    pub config: &'a EngineConfig,
    /// The person the run acts for (`users.id`): the workflow's owner.
    pub owner_sub: String,
    pub workflow: String,
    /// At most one run exists per workflow and key. `None` always starts one.
    pub key: Option<String>,
}

/// A chat run, started already claimed by the request that works it.
pub struct StartedChat<'a> {
    pub run: NewRun,
    /// The config `run.config_hash` names, pinned with the run.
    pub config: &'a EngineConfig,
    /// The person the run acts for (`users.id`).
    pub owner_sub: String,
    /// At most one live or finished chat run exists per key, over all
    /// owners, so the caller scopes it. `None` always starts one.
    pub key: Option<String>,
}

/// What [`RunStore::start_claimed`] found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Claim {
    /// A new run, held by the caller.
    New(Lease),
    /// The key's run finished.
    Done(RunId),
    /// The key's run is held by another worker.
    InProgress,
    /// The key's run was cut off and its lease ran out: now the caller's.
    Resume(Lease),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lease {
    pub run_id: RunId,
    pub worker: String,
    pub token: i64,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, PartialEq)]
pub struct RunRow {
    pub id: RunId,
    pub role: String,
    pub pack: String,
    pub config_hash: String,
    pub code_version: String,
    pub status: RunStatus,
    pub input: Value,
    pub wake_at: Option<DateTime<Utc>>,
    pub parked_on: Option<String>,
    pub lease_worker: Option<String>,
    pub lease_token: i64,
    pub lease_expires_at: Option<DateTime<Utc>>,
    pub max_turns: i64,
    pub budget_usd_micros: i64,
    pub spent_usd_micros: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The person the run acts for (`users.id`); `None` for a run created
    /// with no owner.
    pub owner_sub: Option<String>,
    /// The workflow that started the run, when one did.
    pub workflow: Option<String>,
    pub start_key: Option<String>,
    /// [`RUN_KIND`] or [`CHAT_KIND`].
    pub kind: String,
}

/// Never the input or the key: a chat run's input holds what a person wrote.
impl std::fmt::Debug for RunRow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RunRow")
            .field("id", &self.id)
            .field("kind", &self.kind)
            .field("role", &self.role)
            .field("status", &self.status)
            .field("lease_token", &self.lease_token)
            .finish_non_exhaustive()
    }
}

fn parse_time(s: &str) -> anyhow::Result<DateTime<Utc>> {
    Ok(DateTime::parse_from_rfc3339(s)
        .with_context(|| format!("bad stored time {s:?}"))?
        .with_timezone(&Utc))
}

fn opt_time(s: Option<String>) -> anyhow::Result<Option<DateTime<Utc>>> {
    s.as_deref().map(parse_time).transpose()
}

/// Reads whole runs; the argument is what follows the table's name. The columns
/// are named: with `*`, a connection that knows the table from before a schema
/// step added columns fails on its first read.
macro_rules! select_runs {
    ($rest:literal) => {
        concat!(
            "SELECT id, role, pack, config_hash, code_version, status, input, wake_at,
                    parked_on, lease_worker, lease_token, lease_expires_at, max_turns,
                    budget_usd_micros, spent_usd_micros, created_at, updated_at,
                    owner_sub, workflow, start_key, kind
             FROM engine_run ",
            $rest
        )
    };
}

fn row_of(r: &SqliteRow) -> anyhow::Result<RunRow> {
    Ok(RunRow {
        id: RunId(r.try_get("id")?),
        role: r.try_get("role")?,
        pack: r.try_get("pack")?,
        config_hash: r.try_get("config_hash")?,
        code_version: r.try_get("code_version")?,
        status: RunStatus::parse(&r.try_get::<String, _>("status")?)?,
        input: serde_json::from_str(&r.try_get::<String, _>("input")?)?,
        wake_at: opt_time(r.try_get("wake_at")?)?,
        parked_on: r.try_get("parked_on")?,
        lease_worker: r.try_get("lease_worker")?,
        lease_token: r.try_get("lease_token")?,
        lease_expires_at: opt_time(r.try_get("lease_expires_at")?)?,
        max_turns: r.try_get("max_turns")?,
        budget_usd_micros: r.try_get("budget_usd_micros")?,
        spent_usd_micros: r.try_get("spent_usd_micros")?,
        created_at: parse_time(&r.try_get::<String, _>("created_at")?)?,
        updated_at: parse_time(&r.try_get::<String, _>("updated_at")?)?,
        owner_sub: r.try_get("owner_sub")?,
        workflow: r.try_get("workflow")?,
        start_key: r.try_get("start_key")?,
        kind: r.try_get("kind")?,
    })
}

#[derive(Clone)]
pub struct RunStore {
    pub(crate) pool: SqlitePool,
    pub(crate) clock: Arc<dyn Clock>,
    lease_secs: u32,
}

impl RunStore {
    /// A store whose leases last 60 seconds.
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> RunStore {
        RunStore {
            pool,
            clock,
            lease_secs: DEFAULT_LEASE_SECS,
        }
    }

    /// Sets how long a claim or a renew holds a run (`budgets.run_lease_secs`).
    pub fn with_lease_secs(self, secs: u32) -> RunStore {
        RunStore {
            lease_secs: secs,
            ..self
        }
    }

    fn lease(&self) -> Duration {
        Duration::seconds(i64::from(self.lease_secs))
    }

    /// Inserts a `queued` run and records `engine_run.created` (no values).
    pub async fn create(&self, ctx: &Ctx, r: NewRun) -> anyhow::Result<RunId> {
        let id = ctx.ids.new_id();
        let now = to_db(self.clock.now());
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        sqlx::query(
            "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, 'queued', ?, ?, ?, 0, ?, ?)",
        )
        .bind(&id)
        .bind(&r.role)
        .bind(&r.pack)
        .bind(&r.config_hash)
        .bind(&r.code_version)
        .bind(r.input.to_string())
        .bind(i64::from(r.max_turns))
        .bind(r.budget_usd_micros)
        .bind(&now)
        .bind(&now)
        .execute(&mut *tx)
        .await
        .context("inserting engine_run")?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_run",
                entity_id: &id,
                event: "engine_run.created",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(RunId(id))
    }

    /// Inserts a `queued` run for a workflow and records `engine_run.created`
    /// (no values). When a run of this workflow with this key exists, nothing
    /// is written and that run's id comes back with `false`.
    pub async fn start(&self, ctx: &Ctx, s: Started<'_>) -> anyhow::Result<(RunId, bool)> {
        let id = ctx.ids.new_id();
        let now = to_db(self.clock.now());
        let r = s.run;
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        if let Some(key) = &s.key {
            let existing: Option<String> = sqlx::query_scalar(
                "SELECT id FROM engine_run WHERE workflow = ?1 AND start_key = ?2
                 UNION ALL
                 SELECT run_id FROM engine_run_key WHERE workflow = ?1 AND start_key = ?2
                 LIMIT 1",
            )
            .bind(&s.workflow)
            .bind(key)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(existing) = existing {
                return Ok((RunId(existing), false));
            }
        }
        // First write wins, as `ConfigStore::pin`.
        sqlx::query(
            "INSERT OR IGNORE INTO engine_config_version (hash, body, loaded_at) VALUES (?, ?, ?)",
        )
        .bind(&r.config_hash)
        .bind(serde_json::to_string(s.config)?)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at, owner_sub, workflow, start_key)
             VALUES (?, ?, ?, ?, ?, 'queued', ?, ?, ?, 0, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&r.role)
        .bind(&r.pack)
        .bind(&r.config_hash)
        .bind(&r.code_version)
        .bind(r.input.to_string())
        .bind(i64::from(r.max_turns))
        .bind(r.budget_usd_micros)
        .bind(&now)
        .bind(&now)
        .bind(&s.owner_sub)
        .bind(&s.workflow)
        .bind(&s.key)
        .execute(&mut *tx)
        .await
        .context("inserting engine_run")?;
        eventlog::append(
            &mut tx,
            ctx,
            Some("engine.run.start"),
            NewEvent {
                entity_type: "engine_run",
                entity_id: &id,
                event: "engine_run.created",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok((RunId(id), true))
    }

    /// Creates a chat run already `running` and leased to `worker`, with
    /// `engine_run.created` (no values). When the key already has a run,
    /// nothing is created: see [`Claim`].
    pub async fn start_claimed(
        &self,
        ctx: &Ctx,
        s: StartedChat<'_>,
        worker: &str,
    ) -> anyhow::Result<Claim> {
        let at = self.clock.now();
        let expires_at = at + self.lease();
        let (now, exp) = (to_db(at), to_db(expires_at));
        let r = s.run;
        let lease = |run_id: String, token: i64| Lease {
            run_id: RunId(run_id),
            worker: worker.to_owned(),
            token,
            expires_at,
        };
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        if let Some(key) = &s.key {
            let existing = sqlx::query(
                "SELECT id, status, lease_expires_at FROM engine_run
                 WHERE kind = 'chat' AND start_key = ?",
            )
            .bind(key)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(row) = existing {
                let id: String = row.try_get("id")?;
                let status: String = row.try_get("status")?;
                if status == RunStatus::Done.as_str() {
                    return Ok(Claim::Done(RunId(id)));
                }
                let lapsed = opt_time(row.try_get("lease_expires_at")?)?.is_some_and(|t| t <= at);
                if status != RunStatus::Running.as_str() || !lapsed {
                    return Ok(Claim::InProgress);
                }
                let token: i64 = sqlx::query_scalar(
                    "UPDATE engine_run
                     SET lease_worker = ?1, lease_token = lease_token + 1,
                         lease_expires_at = ?2, updated_at = ?3
                     WHERE id = ?4
                     RETURNING lease_token",
                )
                .bind(worker)
                .bind(&exp)
                .bind(&now)
                .bind(&id)
                .fetch_one(&mut *tx)
                .await?;
                tx.commit().await?;
                return Ok(Claim::Resume(lease(id, token)));
            }
        }
        let id = ctx.ids.new_id();
        // First write wins, as `ConfigStore::pin`.
        sqlx::query(
            "INSERT OR IGNORE INTO engine_config_version (hash, body, loaded_at) VALUES (?, ?, ?)",
        )
        .bind(&r.config_hash)
        .bind(serde_json::to_string(s.config)?)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO engine_run (id, role, pack, config_hash, code_version, status, input,
                                     max_turns, budget_usd_micros, spent_usd_micros,
                                     created_at, updated_at, owner_sub, start_key, kind,
                                     lease_worker, lease_token, lease_expires_at)
             VALUES (?, ?, ?, ?, ?, 'running', ?, ?, ?, 0, ?, ?, ?, ?, 'chat', ?, 1, ?)",
        )
        .bind(&id)
        .bind(&r.role)
        .bind(&r.pack)
        .bind(&r.config_hash)
        .bind(&r.code_version)
        .bind(r.input.to_string())
        .bind(i64::from(r.max_turns))
        .bind(r.budget_usd_micros)
        .bind(&now)
        .bind(&now)
        .bind(&s.owner_sub)
        .bind(&s.key)
        .bind(worker)
        .bind(&exp)
        .execute(&mut *tx)
        .await
        .context("inserting engine_run")?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_run",
                entity_id: &id,
                event: "engine_run.created",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(Claim::New(lease(id, 1)))
    }

    /// Claims up to `limit` runs that are `queued` or `running` with an
    /// expired lease (waking `waiting` runs is the scheduler's job). Each
    /// claim bumps `lease_token` and holds the run for the store's lease length.
    /// Chat runs are never claimed here: their own request works them.
    pub async fn claim_due(&self, worker: &str, limit: i64) -> anyhow::Result<Vec<Lease>> {
        let now = self.clock.now();
        let (now_s, exp) = (to_db(now), to_db(now + self.lease()));
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let rows = sqlx::query(
            "UPDATE engine_run
             SET status = 'running', lease_worker = ?1, lease_token = lease_token + 1,
                 lease_expires_at = ?2, updated_at = ?3
             WHERE id IN (
                 SELECT id FROM engine_run
                 WHERE kind = 'run'
                   AND (status = 'queued' OR (status = 'running' AND lease_expires_at <= ?3))
                 ORDER BY created_at, id LIMIT ?4)
             RETURNING id, lease_token",
        )
        .bind(worker)
        .bind(&exp)
        .bind(&now_s)
        .bind(limit)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let expires_at = now + self.lease();
        rows.iter()
            .map(|r| {
                Ok(Lease {
                    run_id: RunId(r.try_get("id")?),
                    worker: worker.to_owned(),
                    token: r.try_get("lease_token")?,
                    expires_at,
                })
            })
            .collect()
    }

    /// Extends the lease by the store's lease length; false when the token no longer matches.
    pub async fn renew(&self, l: &Lease) -> anyhow::Result<bool> {
        let now = self.clock.now();
        let res = sqlx::query(
            "UPDATE engine_run SET lease_expires_at = ?, updated_at = ?
             WHERE id = ? AND lease_token = ? AND status = 'running'",
        )
        .bind(to_db(now + self.lease()))
        .bind(to_db(now))
        .bind(&l.run_id.0)
        .bind(l.token)
        .execute(&self.pool)
        .await?;
        Ok(res.rows_affected() == 1)
    }

    /// Runs `work` while renewing `l` three times per lease length, so the
    /// run is not taken for cut off however long one step lasts.
    pub(crate) async fn keep_leased<T>(&self, l: &Lease, work: impl Future<Output = T>) -> T {
        let every = std::time::Duration::from_millis(u64::from(self.lease_secs.max(1)) * 333);
        tokio::select! {
            out = work => out,
            () = async {
                loop {
                    tokio::time::sleep(every).await;
                    if let Err(e) = self.renew(l).await {
                        tracing::warn!(run_id = l.run_id.0, error = %e, "lease not renewed");
                    }
                }
            } => unreachable!("the renewal loop never ends"),
        }
    }

    /// Ends the lease now, leaving the run `running`: the next request for
    /// it takes it up at once.
    pub(crate) async fn release(&self, l: &Lease) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE engine_run SET lease_expires_at = ?
             WHERE id = ? AND lease_token = ? AND status = 'running'",
        )
        .bind(to_db(self.clock.now()))
        .bind(&l.run_id.0)
        .bind(l.token)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// The chat run holding `key`, and whether its lease has run out while
    /// it was `running`. A failed run holds no key.
    pub(crate) async fn chat_by_key(&self, key: &str) -> anyhow::Result<Option<(RunRow, bool)>> {
        let row = sqlx::query(select_runs!("WHERE kind = 'chat' AND start_key = ?"))
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        let now = self.clock.now();
        row.as_ref()
            .map(|r| {
                let run = row_of(r)?;
                let lapsed = run.status == RunStatus::Running
                    && run.lease_expires_at.is_some_and(|t| t <= now);
                Ok((run, lapsed))
            })
            .transpose()
    }

    /// The chat runs of `conversation_id` with no key (no client will send
    /// their message again) that were cut off.
    pub(crate) async fn cut_off_chats(&self, conversation_id: &str) -> anyhow::Result<Vec<RunId>> {
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM engine_run
             WHERE kind = 'chat' AND status = 'running' AND start_key IS NULL
               AND lease_expires_at <= ? AND json_extract(input, '$.conversation_id') = ?
             ORDER BY created_at, id",
        )
        .bind(to_db(self.clock.now()))
        .bind(conversation_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(ids.into_iter().map(RunId).collect())
    }

    /// Every chat run still `running` whose lease ran out at or before
    /// `lapsed_by`, oldest first.
    pub(crate) async fn lapsed_chats(
        &self,
        lapsed_by: DateTime<Utc>,
    ) -> anyhow::Result<Vec<RunRow>> {
        let rows = sqlx::query(select_runs!(
            "WHERE kind = 'chat' AND status = 'running' AND lease_expires_at <= ?
             ORDER BY created_at, id"
        ))
        .bind(to_db(lapsed_by))
        .fetch_all(&self.pool)
        .await?;
        // One row that cannot be read does not hide the others.
        Ok(rows
            .iter()
            .filter_map(|r| {
                row_of(r)
                    .inspect_err(|e| tracing::warn!(error = %e, "cut-off chat run not read"))
                    .ok()
            })
            .collect())
    }

    /// Claims one cut-off chat run; `None` when it is no longer cut off.
    pub(crate) async fn claim_cut_off(
        &self,
        id: &RunId,
        worker: &str,
    ) -> anyhow::Result<Option<Lease>> {
        let now = self.clock.now();
        let expires_at = now + self.lease();
        let token: Option<i64> = sqlx::query_scalar(
            "UPDATE engine_run
             SET lease_worker = ?1, lease_token = lease_token + 1,
                 lease_expires_at = ?2, updated_at = ?3
             WHERE id = ?4 AND kind = 'chat' AND status = 'running' AND lease_expires_at <= ?3
             RETURNING lease_token",
        )
        .bind(worker)
        .bind(to_db(expires_at))
        .bind(to_db(now))
        .bind(&id.0)
        .fetch_optional(&self.pool)
        .await?;
        Ok(token.map(|token| Lease {
            run_id: id.clone(),
            worker: worker.to_owned(),
            token,
            expires_at,
        }))
    }

    /// Records, once, the last stored message of the chat run's conversation
    /// that it sees (`input.history_seq`), so a resumed run rebuilds the same
    /// context. Call it with the conversation's lock held.
    pub(crate) async fn set_history_seq(&self, l: &Lease) -> anyhow::Result<()> {
        sqlx::query(
            "UPDATE engine_run
             SET input = json_set(input, '$.history_seq',
                 (SELECT COALESCE(MAX(seq), 0) FROM agent_message
                  WHERE conversation_id = json_extract(engine_run.input, '$.conversation_id')),
                 '$.after_document',
                 (SELECT EXISTS (SELECT 1 FROM engine_run e
                  WHERE e.kind = 'chat' AND e.id != engine_run.id
                    AND e.owner_sub = engine_run.owner_sub
                    AND json_extract(e.input, '$.conversation_id')
                        = json_extract(engine_run.input, '$.conversation_id')
                    AND (json_extract(e.input, '$.document') IS NOT NULL
                         OR json_extract(e.input, '$.after_document') = 1))))
             WHERE id = ? AND lease_token = ? AND kind = 'chat'
               AND json_extract(input, '$.history_seq') IS NULL",
        )
        .bind(&l.run_id.0)
        .bind(l.token)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Moves the run to `s` while the lease token matches (the fence); false
    /// otherwise. Leaving `running` releases the lease but keeps its token.
    /// A chat run that ends without finishing frees its key, and a chat run
    /// that ends for any reason loses its text in the same transaction: what
    /// the person wrote and every step's output. Hashes, statuses, costs and
    /// attributes stay.
    pub async fn set_status(
        &self,
        l: &Lease,
        s: RunStatus,
        wake_at: Option<DateTime<Utc>>,
        parked_on: Option<&str>,
    ) -> anyhow::Result<bool> {
        let released = s != RunStatus::Running;
        let ended = matches!(
            s,
            RunStatus::Done | RunStatus::Failed | RunStatus::Cancelled | RunStatus::OverBudget
        );
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let res = sqlx::query(
            "UPDATE engine_run
             SET status = ?1, wake_at = ?2, parked_on = ?3, updated_at = ?4,
                 lease_worker = CASE WHEN ?5 THEN NULL ELSE lease_worker END,
                 lease_expires_at = CASE WHEN ?5 THEN NULL ELSE lease_expires_at END,
                 start_key = CASE
                     WHEN kind = 'chat' AND ?1 IN ('failed', 'cancelled', 'over_budget') THEN NULL
                     ELSE start_key END
             WHERE id = ?6 AND lease_token = ?7 AND status = 'running'",
        )
        .bind(s.as_str())
        .bind(wake_at.map(to_db))
        .bind(parked_on)
        .bind(to_db(self.clock.now()))
        .bind(released)
        .bind(&l.run_id.0)
        .bind(l.token)
        .execute(&mut *tx)
        .await?;
        let moved = res.rows_affected() == 1;
        if moved && ended {
            sqlx::query(
                "UPDATE engine_run SET input = json_replace(input, '$.text', '')
                 WHERE id = ? AND kind = 'chat'",
            )
            .bind(&l.run_id.0)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE engine_step SET output = NULL
                 WHERE run_id = ?1
                   AND EXISTS (SELECT 1 FROM engine_run WHERE id = ?1 AND kind = 'chat')",
            )
            .bind(&l.run_id.0)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(moved)
    }

    /// Ends every unfinished run of `owner_sub`, for a person who is
    /// switched off or removed: each becomes `cancelled` and its lease token
    /// moves on, so a worker still on it cannot finish a step or write history.
    /// One already filing may still file, so a run whose settle step began
    /// keeps its key and is never filed twice. A chat run
    /// loses its text in the same transaction and frees its key, unless it
    /// had filed something. An approval such a run waits on can no longer be
    /// approved, since no run waits on it. Files nothing and calls no model.
    /// Returns how many runs it ended; safe to call again.
    pub async fn end_owned_by(&self, ctx: &Ctx, owner_sub: &str) -> anyhow::Result<u64> {
        let now = to_db(self.clock.now());
        let mut tx = karb_core::db::begin_write_in(&self.pool).await?;
        let ids: Vec<String> = sqlx::query_scalar(
            "SELECT id FROM engine_run
             WHERE owner_sub = ? AND status IN ('queued', 'running', 'parked', 'waiting')
             ORDER BY created_at, id",
        )
        .bind(owner_sub)
        .fetch_all(&mut *tx)
        .await?;
        for id in &ids {
            sqlx::query(
                "UPDATE engine_run
                 SET status = 'cancelled', wake_at = NULL, parked_on = NULL, updated_at = ?2,
                     lease_worker = NULL, lease_expires_at = NULL,
                     lease_token = lease_token + 1,
                     input = CASE WHEN kind = 'chat'
                         THEN json_replace(input, '$.text', '') ELSE input END,
                     start_key = CASE
                         WHEN kind = 'chat'
                          AND NOT EXISTS (SELECT 1 FROM engine_step
                                          WHERE run_id = ?1 AND kind = 'handoff')
                          AND NOT EXISTS (SELECT 1 FROM engine_chat_turn WHERE run_id = ?1)
                          AND NOT EXISTS (SELECT 1 FROM event_log
                                          WHERE substr(cause, 1, length('engine:' || ?1 || ':'))
                                                = 'engine:' || ?1 || ':'
                                            AND event = 'changeset.proposed')
                          AND NOT EXISTS (SELECT 1 FROM proposal
                                          WHERE origin = ?3
                                            AND substr(key, 1, length(?1 || ':')) = ?1 || ':')
                         THEN NULL ELSE start_key END
                 WHERE id = ?1",
            )
            .bind(id)
            .bind(&now)
            .bind(ASSISTANT_ORIGIN)
            .execute(&mut *tx)
            .await?;
            sqlx::query(
                "UPDATE engine_step SET output = NULL
                 WHERE run_id = ?1
                   AND EXISTS (SELECT 1 FROM engine_run WHERE id = ?1 AND kind = 'chat')",
            )
            .bind(id)
            .execute(&mut *tx)
            .await?;
            eventlog::append(
                &mut tx,
                ctx,
                None,
                NewEvent {
                    entity_type: "engine_run",
                    entity_id: id,
                    event: "engine_run.cancelled",
                    before: None,
                    after: None,
                    changed: None,
                },
            )
            .await?;
        }
        tx.commit().await?;
        Ok(ids.len() as u64)
    }

    pub async fn get(&self, id: &RunId) -> anyhow::Result<Option<RunRow>> {
        let row = sqlx::query(select_runs!("WHERE id = ?"))
            .bind(&id.0)
            .fetch_optional(&self.pool)
            .await?;
        row.as_ref().map(row_of).transpose()
    }
}
