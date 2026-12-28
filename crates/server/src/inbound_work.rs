//! What happens to an accepted inbound event (slice F2c; design:
//! docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md): the route stores it and
//! writes a run-once job in the same transaction ([`JobSink`]); the job runs `inbound.process`,
//! which reads the stored body with the provider's parser and hands each thing that happened to
//! the handler for its kind.
//!
//! The command is safe to run twice: an event that is no longer `new` is left alone. A handler
//! error is retried by the job system (30 s, 2 min, 10 min, 1 h); on the last attempt, or when the
//! body cannot be read at all, the event is marked `failed` and shows in the failure view.

use crate::hooks::{EventSink, Inbound as Hooks};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use karb_core::auth::Actor;
use karb_core::capability::inbound::Inbound;
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError};
use karb_core::ctx::Ctx;
use karb_core::ids::IdGen;
use karb_core::inbound::{self, Status};
use karb_core::jobs::{Lane, Once, at as schedule};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{SqliteConnection, SqlitePool};
use std::sync::Arc;

pub const MODULE: &str = "inbound";
pub const COMMAND: &str = "inbound.process";
const PERMS: &[&str] = &["inbound:system"];
const ATTEMPTS: u8 = 5;

/// Where an event came from: the stored row, the provider and account that sent it, and its place
/// in the delivery (a provider may batch several events in one request).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    pub row_id: String,
    pub provider: String,
    pub account: String,
    pub index: usize,
}

/// What to do with one kind of event.
///
/// A handler may be called twice for the same `(delivery.row_id, delivery.index)`: a retry runs
/// the whole delivery again, including the events that had already succeeded. It must make its
/// effect once, for example by keying what it writes on that pair.
#[async_trait]
pub trait InboundHandler: Send + Sync {
    async fn handle(&self, ctx: &Ctx, delivery: &Delivery, event: &Inbound) -> anyhow::Result<()>;
}

/// Writes the processing job on the transaction that stores the event.
pub struct JobSink {
    clock: Arc<dyn Clock>,
    ids: Arc<dyn IdGen>,
}

impl JobSink {
    pub fn new(clock: Arc<dyn Clock>, ids: Arc<dyn IdGen>) -> JobSink {
        JobSink { clock, ids }
    }
}

#[async_trait]
impl EventSink for JobSink {
    async fn accepted(
        &self,
        tx: &mut SqliteConnection,
        id: &str,
        _provider: &str,
        _event_id: &str,
        at: DateTime<Utc>,
    ) -> anyhow::Result<()> {
        let ctx = Ctx {
            lang: None,
            actor: Actor::job(&[]),
            clock: self.clock.clone(),
            ids: self.ids.clone(),
            cause: Some("inbound.hook".to_owned()),
        };
        // The key is the event's own id: no personal data, and one live job per event.
        let key = format!("ev:{id}");
        schedule(
            tx,
            &ctx,
            MODULE,
            Once {
                key: &key,
                command: COMMAND,
                input: &json!({ "id": id }),
                perms: PERMS,
                at,
                lane: Lane::Default,
                attempts: ATTEMPTS,
            },
        )
        .await?;
        Ok(())
    }
}

/// `inbound.process`: reads event `id` and runs its handlers.
pub struct Process {
    pool: SqlitePool,
    hooks: Arc<Hooks>,
}

impl Process {
    pub fn new(pool: SqlitePool, hooks: Arc<Hooks>) -> Process {
        Process { pool, hooks }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessInput {
    pub id: String,
}

enum Outcome {
    Done(usize),
    /// Retrying cannot help: the body is gone or unreadable, or the provider is not enabled.
    Permanent(&'static str),
    /// A handler failed; the job system retries.
    Retry(anyhow::Error),
}

impl Process {
    async fn work(
        &self,
        ctx: &Ctx,
        row_id: &str,
        provider: &str,
        account: &str,
        body: &str,
    ) -> Outcome {
        if body.is_empty() {
            return Outcome::Permanent("the body is no longer kept");
        }
        let Some(p) = self.hooks.provider(provider) else {
            return Outcome::Permanent("the provider is not enabled");
        };
        let Ok(events) = p.parse(body.as_bytes()) else {
            return Outcome::Permanent("the body cannot be read");
        };
        for (index, event) in events.iter().enumerate() {
            match self.hooks.handler(&event.kind) {
                Some(h) => {
                    let delivery = Delivery {
                        row_id: row_id.to_owned(),
                        provider: provider.to_owned(),
                        account: account.to_owned(),
                        index,
                    };
                    if let Err(e) = h.handle(ctx, &delivery, event).await {
                        return Outcome::Retry(e);
                    }
                }
                None => self.hooks.count(provider, "unhandled"),
            }
        }
        Outcome::Done(events.len())
    }

    /// Whether this run is the job's last attempt (its cause is `once:<job id>`).
    async fn last_attempt(&self, ctx: &Ctx) -> bool {
        let Some(job) = ctx.cause.as_deref().and_then(|c| c.strip_prefix("once:")) else {
            return false;
        };
        sqlx::query_as::<_, (i64, i64)>("SELECT attempts, max_attempts FROM job_once WHERE id = ?")
            .bind(job)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten()
            .is_some_and(|(done, max)| done >= max)
    }
}

#[async_trait]
impl Command for Process {
    const NAME: &'static str = COMMAND;
    const DESCRIPTION: &'static str = "Process one accepted inbound event.";
    const PERMISSION: &'static str = "inbound:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ProcessInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: ProcessInput) -> Result<Value, CommandError> {
        let row: Option<(String, String, String, String)> = sqlx::query_as(
            "SELECT provider, status, body, account FROM inbound_event WHERE id = ?",
        )
        .bind(&input.id)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| CommandError::Other(e.into()))?;
        let Some((provider, status, body, account)) = row else {
            return Ok(json!({ "processed": 0, "why": "gone" }));
        };
        // A done event is final; a failed one is tried again when its job is run again, and a
        // success then replaces the failure.
        if status == "done" {
            return Ok(json!({ "processed": 0, "why": status }));
        }
        let row_id = input.id.as_str();
        let set = |s| async move {
            let mut conn = self
                .pool
                .acquire()
                .await
                .map_err(|e| CommandError::Other(e.into()))?;
            inbound::set_status(&mut conn, row_id, s)
                .await
                .map_err(|e| CommandError::Other(e.into()))
        };
        match self.work(ctx, row_id, &provider, &account, &body).await {
            Outcome::Done(n) => {
                set(Status::Done).await?;
                self.hooks.count(&provider, "processed");
                Ok(json!({ "processed": n }))
            }
            Outcome::Permanent(why) => {
                set(Status::Failed).await?;
                self.hooks.count(&provider, "failed");
                Ok(json!({ "processed": 0, "why": why }))
            }
            Outcome::Retry(e) => {
                if self.last_attempt(ctx).await {
                    set(Status::Failed).await?;
                    self.hooks.count(&provider, "failed");
                }
                Err(CommandError::Other(e))
            }
        }
    }
}

/// Processing stored provider events.
pub(crate) fn register_commands(
    commands: &mut karb_core::command::Commands,
    pool: &sqlx::SqlitePool,
    inbound: &std::sync::Arc<Hooks>,
) {
    commands.register(Process::new(pool.clone(), inbound.clone()));
}
