//! Three-level emergency stop, flipped by a human: pause one role, pause all
//! agents, or hold everything that would send outside the company (R3 and
//! above). The runner calls `check` before every step, and the approval
//! store before an approved command runs.
//!
//! Limit, stated plainly: sends queued directly in core's outbox by
//! non-engine code are not held in phase A. Holding them needs a core change,
//! which is deferred and recorded in the PR description.

use crate::config::RiskTier;
use async_trait::async_trait;
use karb_core::auth::ActorKind;
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

const PAUSE_AGENTS: &str = "pause_agents";
const HOLD_OUTBOX: &str = "hold_outbox";
/// Not a stop: whether the chat assistant runs on the engine (issue #834).
const ASSISTANT: &str = "assistant";
/// Not a stop: whether a document may be attached to a question.
const DOCUMENTS: &str = "assistant_documents";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ControlDecision {
    Go,
    /// `reason` names the switch that stopped the step.
    Stop {
        reason: String,
    },
}

#[derive(Clone)]
pub struct Control {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl Control {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> Control {
        Control { pool, clock }
    }

    /// Human actors only. Setting a switch to its current value is not an error.
    pub async fn pause_role(&self, ctx: &Ctx, role: &str, on: bool) -> Result<(), CommandError> {
        self.set(ctx, &format!("pause_role:{role}"), on).await
    }

    pub async fn pause_agents(&self, ctx: &Ctx, on: bool) -> Result<(), CommandError> {
        self.set(ctx, PAUSE_AGENTS, on).await
    }

    pub async fn hold_outbox(&self, ctx: &Ctx, on: bool) -> Result<(), CommandError> {
        self.set(ctx, HOLD_OUTBOX, on).await
    }

    /// Whether this site's chat runs on the engine. Off until set.
    pub async fn set_assistant(&self, ctx: &Ctx, on: bool) -> Result<(), CommandError> {
        self.set(ctx, ASSISTANT, on).await
    }

    pub async fn assistant_on(&self) -> anyhow::Result<bool> {
        self.is_on(ASSISTANT).await
    }

    /// Whether a document may be attached to a question. Off until set, and
    /// of no effect while chat is not on the engine.
    pub async fn set_documents(&self, ctx: &Ctx, on: bool) -> Result<(), CommandError> {
        self.set(ctx, DOCUMENTS, on).await
    }

    pub async fn documents_on(&self) -> anyhow::Result<bool> {
        self.is_on(DOCUMENTS).await
    }

    async fn set(&self, ctx: &Ctx, key: &str, on: bool) -> Result<(), CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a human may flip a control switch".into(),
            });
        }
        let value = i64::from(on);
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at) VALUES (?, ?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET
               value = excluded.value, set_by = excluded.set_by, set_at = excluded.set_at",
        )
        .bind(key)
        .bind(value)
        .bind(&ctx.actor.sub)
        .bind(to_db(self.clock.now()))
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_control",
                entity_id: key,
                event: "engine_control.set",
                before: None,
                after: Some(json!({"key": key, "value": value, "set_by": ctx.actor.sub})),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }

    async fn is_on(&self, key: &str) -> anyhow::Result<bool> {
        let v: Option<i64> = sqlx::query_scalar("SELECT value FROM engine_control WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(v == Some(1))
    }

    /// Precedence: all agents, then this role, then the outbox hold (R3+).
    /// A missing row means the switch is off.
    pub async fn check(&self, role: &str, tier: RiskTier) -> anyhow::Result<ControlDecision> {
        if self.is_on(PAUSE_AGENTS).await? {
            return Ok(stop(PAUSE_AGENTS));
        }
        let role_key = format!("pause_role:{role}");
        if self.is_on(&role_key).await? {
            return Ok(stop(&role_key));
        }
        if tier >= RiskTier::R3 && self.is_on(HOLD_OUTBOX).await? {
            return Ok(stop(HOLD_OUTBOX));
        }
        Ok(ControlDecision::Go)
    }
}

fn stop(switch: &str) -> ControlDecision {
    ControlDecision::Stop {
        reason: format!("stopped by control switch {switch}"),
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct PauseRoleInput {
    pub role: String,
    pub on: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct SwitchInput {
    pub on: bool,
}

struct PauseRole(Control);

#[async_trait]
impl Command for PauseRole {
    const NAME: &'static str = "engine.pause_role";
    const DESCRIPTION: &'static str = "Pauses or resumes every step of one agent role.";
    const PERMISSION: &'static str = "engine:control";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = PauseRoleInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: PauseRoleInput) -> Result<Value, CommandError> {
        self.0.pause_role(ctx, &input.role, input.on).await?;
        Ok(json!({"role": input.role, "paused": input.on}))
    }
}

struct PauseAgents(Control);

#[async_trait]
impl Command for PauseAgents {
    const NAME: &'static str = "engine.pause_agents";
    const DESCRIPTION: &'static str = "Pauses or resumes every agent role.";
    const PERMISSION: &'static str = "engine:control";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SwitchInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SwitchInput) -> Result<Value, CommandError> {
        self.0.pause_agents(ctx, input.on).await?;
        Ok(json!({"paused": input.on}))
    }
}

struct HoldOutbox(Control);

#[async_trait]
impl Command for HoldOutbox {
    const NAME: &'static str = "engine.hold_outbox";
    const DESCRIPTION: &'static str =
        "Holds or releases every engine step that would send outside the company (R3 and above).";
    const PERMISSION: &'static str = "engine:control";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SwitchInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SwitchInput) -> Result<Value, CommandError> {
        self.0.hold_outbox(ctx, input.on).await?;
        Ok(json!({"held": input.on}))
    }
}

struct SetAssistant(Control);

#[async_trait]
impl Command for SetAssistant {
    const NAME: &'static str = "engine.assistant.set";
    const DESCRIPTION: &'static str =
        "Turns this site's chat assistant on the engine on or off. Off uses the earlier path.";
    const PERMISSION: &'static str = "engine:control";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SwitchInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SwitchInput) -> Result<Value, CommandError> {
        self.0.set_assistant(ctx, input.on).await?;
        Ok(json!({"on": input.on}))
    }
}

struct SetDocuments(Control);

#[async_trait]
impl Command for SetDocuments {
    const NAME: &'static str = "engine.documents.set";
    const DESCRIPTION: &'static str =
        "Lets a document be attached to a question in this site's chat, or stops it.";
    const PERMISSION: &'static str = "engine:control";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SwitchInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SwitchInput) -> Result<Value, CommandError> {
        self.0.set_documents(ctx, input.on).await?;
        Ok(json!({"on": input.on}))
    }
}

/// Registers `engine.pause_role`, `engine.pause_agents`, `engine.hold_outbox`
/// `engine.assistant.set` and `engine.documents.set`.
pub fn register_control_commands(commands: &mut Commands, control: Control) {
    commands.register(PauseRole(control.clone()));
    commands.register(PauseAgents(control.clone()));
    commands.register(HoldOutbox(control.clone()));
    commands.register(SetAssistant(control.clone()));
    commands.register(SetDocuments(control));
}
