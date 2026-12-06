//! The single path for every action, by a person or an AI agent:
//! typed Command -> Policy -> autonomy gate -> execute (which writes the event log and emits events).

use crate::auth::ActorKind;
use crate::ctx::Ctx;
use crate::policy::{Decision, Policy};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// What an **agent** actor may do with a command. Humans holding the
/// permission always run it directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Autonomy {
    Auto,
    Ask,
    Never,
}

/// Validation failures keyed by JSON pointer (`""` for the root): English
/// messages for developers, and the failing JSON-Schema keyword (or
/// `invalid`) for machines. Derefs to the messages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldErrors {
    pub messages: BTreeMap<String, String>,
    pub codes: BTreeMap<String, String>,
}

impl FieldErrors {
    pub fn root(code: &str, message: String) -> FieldErrors {
        let mut e = FieldErrors::default();
        e.insert(String::new(), code.to_owned(), message);
        e
    }

    /// Keeps the first error seen for a pointer.
    pub fn insert(&mut self, pointer: String, code: String, message: String) {
        if !self.messages.contains_key(&pointer) {
            self.codes.insert(pointer.clone(), code);
            self.messages.insert(pointer, message);
        }
    }
}

impl std::ops::Deref for FieldErrors {
    type Target = BTreeMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.messages
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("forbidden: {reason}")]
    Forbidden { reason: String },
    #[error("needs approval")]
    NeedsApproval,
    #[error("version conflict (current {current})")]
    Conflict { current: i64 },
    #[error("invalid input: {0:?}")]
    Invalid(FieldErrors),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("unknown settings group")]
    UnknownGroup,
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl CommandError {
    /// Stable, machine-readable; part of the public API contract.
    pub fn code(&self) -> &'static str {
        match self {
            CommandError::Forbidden { .. } => "auth.forbidden",
            CommandError::NeedsApproval => "command.needs_approval",
            CommandError::Conflict { .. } => "settings.conflict",
            CommandError::Invalid(_) => "validation.failed",
            CommandError::NotFound(_) => "command.not_found",
            CommandError::UnknownGroup => "settings.unknown_group",
            CommandError::Other(_) => "internal",
        }
    }
}

#[async_trait]
pub trait Command: Send + Sync {
    const NAME: &'static str;
    const PERMISSION: &'static str;
    const AUTONOMY: Autonomy;
    type Input: DeserializeOwned + JsonSchema + Send;
    type Output: Serialize + Send;

    async fn execute(&self, ctx: &Ctx, input: Self::Input) -> Result<Self::Output, CommandError>;
}

/// Object-safe erasure of `Command`, so heterogeneous commands share a registry.
#[async_trait]
trait DynCommand: Send + Sync {
    fn name(&self) -> &'static str;
    fn permission(&self) -> &'static str;
    fn autonomy(&self) -> Autonomy;
    fn input_schema(&self) -> Value;
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError>;
}

#[async_trait]
impl<C: Command + 'static> DynCommand for C {
    fn name(&self) -> &'static str {
        C::NAME
    }
    fn permission(&self) -> &'static str {
        C::PERMISSION
    }
    fn autonomy(&self) -> Autonomy {
        C::AUTONOMY
    }
    fn input_schema(&self) -> Value {
        serde_json::to_value(schemars::schema_for!(C::Input)).expect("schema serializes")
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let input: C::Input = serde_json::from_value(input).map_err(|e| {
            CommandError::Invalid(FieldErrors::root(
                "invalid",
                format!("input does not match the command's schema: {e}"),
            ))
        })?;
        let out = self.execute(ctx, input).await?;
        serde_json::to_value(out).map_err(|e| CommandError::Other(e.into()))
    }
}

pub struct Commands {
    policy: Arc<dyn Policy>,
    by_name: HashMap<&'static str, Box<dyn DynCommand>>,
}

impl Commands {
    pub fn new(policy: Arc<dyn Policy>) -> Commands {
        Commands {
            policy,
            by_name: HashMap::new(),
        }
    }

    /// Panics on a duplicate name: a wiring bug, caught at startup.
    pub fn register<C: Command + 'static>(&mut self, cmd: C) {
        let previous = self.by_name.insert(C::NAME, Box::new(cmd));
        assert!(previous.is_none(), "duplicate command: {}", C::NAME);
    }

    /// Order is fixed: not-found, policy, agent autonomy, input, execute.
    /// Policy runs before deserialization so an unauthorised caller learns
    /// nothing about the input shape.
    pub async fn run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Value, CommandError> {
        let cmd = self
            .by_name
            .get(name)
            .ok_or_else(|| CommandError::NotFound(name.to_owned()))?;
        if let Decision::Deny { reason } = self.policy.check(&ctx.actor, cmd.permission()) {
            return Err(CommandError::Forbidden { reason });
        }
        if ctx.actor.kind == ActorKind::Agent {
            match cmd.autonomy() {
                Autonomy::Auto => {}
                Autonomy::Ask => return Err(CommandError::NeedsApproval),
                Autonomy::Never => {
                    return Err(CommandError::Forbidden {
                        reason: format!("agents may not run {name}"),
                    });
                }
            }
        }
        cmd.run(ctx, input).await
    }

    /// `[{ name, permission, autonomy, input_schema }]`, sorted by name.
    pub fn list(&self) -> Value {
        let mut cmds: Vec<&dyn DynCommand> = self.by_name.values().map(|c| c.as_ref()).collect();
        cmds.sort_by_key(|c| c.name());
        Value::Array(
            cmds.into_iter()
                .map(|c| {
                    json!({
                        "name": c.name(),
                        "permission": c.permission(),
                        "autonomy": c.autonomy(),
                        "input_schema": c.input_schema(),
                    })
                })
                .collect(),
        )
    }
}
