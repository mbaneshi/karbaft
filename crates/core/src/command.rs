//! The single path for every action, by a person or an AI agent:
//! typed Command -> Policy -> autonomy gate -> execute. The pipeline itself
//! writes no event: each command writes its own event-log rows inside its
//! transaction, and the kernel-invariant test K1 checks that every command does.

use crate::auth::{Actor, ActorKind};
use crate::ctx::Ctx;
use crate::policy::{Decision, Policy};
use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// What an **agent** actor may do with a command; a **visitor** may run
/// only `Auto` commands. Humans holding the permission always run it directly.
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
    #[error("entity not found")]
    EntityNotFound,
    #[error("entity version conflict (current {current})")]
    EntityConflict { current: i64 },
    /// A delete of a row that `count` rows of `by` still point at (`x-ref`).
    #[error("referenced by {count} {by} row(s) through {field}")]
    EntityReferenced {
        by: String,
        field: String,
        count: i64,
    },
    #[error("module is disabled")]
    ModuleDisabled,
    /// A module that is off because what was paid for it has ended.
    #[error("subscription ended")]
    SubscriptionEnded,
    #[error("unknown module")]
    ModuleUnknown,
    #[error("missing capability: {0}")]
    CapabilityMissing(String),
    /// A module that is sold on this site, with no entitlement for it.
    #[error("not entitled: {0}")]
    EntitlementMissing(String),
    #[error("changeset not found")]
    ChangesetNotFound,
    #[error("changeset already decided")]
    ChangesetDecided,
    #[error("a page changed after the changeset was proposed")]
    ChangesetStale,
    /// The payment gateway could not open a payment (C4).
    #[error("payment gateway unavailable")]
    PaymentUnavailable,
    /// One op of an approved changeset failed, so none was applied. The
    /// code is the op's own.
    #[error("operation {op} ({command}) failed, nothing was applied: {source}")]
    ChangesetOp {
        op: usize,
        command: String,
        source: Box<CommandError>,
    },
    /// No turn at the database's write lock within the wait limit
    /// (`db::begin_write`): nothing was done, the same request can be sent
    /// again.
    #[error("the server is busy; try again")]
    Busy,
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
            CommandError::EntityNotFound => "entity.not_found",
            CommandError::EntityConflict { .. } => "entity.conflict",
            CommandError::EntityReferenced { .. } => "entity.referenced",
            CommandError::ModuleDisabled => "module.disabled",
            CommandError::SubscriptionEnded => "subscription.ended",
            CommandError::ModuleUnknown => "module.unknown",
            CommandError::CapabilityMissing(_) => "capability.missing",
            CommandError::EntitlementMissing(_) => "entitlement.missing",
            CommandError::ChangesetNotFound => "changeset.not_found",
            CommandError::ChangesetDecided => "changeset.decided",
            CommandError::ChangesetStale => "changeset.stale",
            CommandError::PaymentUnavailable => "payment.unavailable",
            CommandError::ChangesetOp { source, .. } => source.code(),
            CommandError::Busy => "server.busy",
            CommandError::Other(_) => "internal",
        }
    }
}

#[async_trait]
pub trait Command: Send + Sync {
    const NAME: &'static str;
    /// English, one line, for agents.
    const DESCRIPTION: &'static str;
    const PERMISSION: &'static str;
    const AUTONOMY: Autonomy;
    /// An anonymous visitor may run this command when it holds the
    /// permission. The reviewed list lives in
    /// `crates/server/tests/h0_safety.rs` (`VISITOR_COMMANDS`).
    const VISITOR: bool = false;
    /// True only when it changes nothing, tells nobody outside and starts
    /// nothing. Such a command still answers a person on the dashboard after
    /// the module's paid period ended. Declared, never guessed.
    fn reads(&self) -> bool {
        false
    }
    type Input: DeserializeOwned + JsonSchema + Send;
    type Output: Serialize + Send;

    async fn execute(&self, ctx: &Ctx, input: Self::Input) -> Result<Self::Output, CommandError>;

    /// What `execute` would do with this input, without writing anything:
    /// by convention `{"before": .., "after": ..}`. `Ok(None)` (the default)
    /// means the command offers no dry run. It runs the checks the command
    /// runs, so an input the command would refuse fails here the same way.
    async fn dry_run(
        &self,
        _ctx: &Ctx,
        _input: Self::Input,
    ) -> Result<Option<Value>, CommandError> {
        Ok(None)
    }
}

/// Object-safe erasure of `Command`, so heterogeneous (including
/// runtime-generated) commands share a registry.
#[async_trait]
pub trait ErasedCommand: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn permission(&self) -> &str;
    fn autonomy(&self) -> Autonomy;
    fn input_schema(&self) -> Value;
    /// True when an anonymous visitor may run this command (with the
    /// permission) even though it is not `Auto`. See `Command::VISITOR`.
    fn visitor(&self) -> bool {
        false
    }
    /// See [`Command::reads`].
    fn reads(&self) -> bool {
        false
    }
    /// False while the command cannot run (e.g. its module is disabled);
    /// such commands are left out of `list_for`.
    fn available(&self) -> bool {
        true
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError>;
    /// See [`Command::dry_run`].
    async fn dry_run(&self, _ctx: &Ctx, _input: Value) -> Result<Option<Value>, CommandError> {
        Ok(None)
    }
}

/// An input that does not match the command's schema.
fn typed<T: DeserializeOwned>(input: Value) -> Result<T, CommandError> {
    serde_json::from_value(input).map_err(|e| {
        CommandError::Invalid(FieldErrors::root(
            "invalid",
            format!("input does not match the command's schema: {e}"),
        ))
    })
}

#[async_trait]
impl<C: Command + 'static> ErasedCommand for C {
    fn name(&self) -> &str {
        C::NAME
    }
    fn description(&self) -> &str {
        C::DESCRIPTION
    }
    fn permission(&self) -> &str {
        C::PERMISSION
    }
    fn reads(&self) -> bool {
        Command::reads(self)
    }
    fn autonomy(&self) -> Autonomy {
        C::AUTONOMY
    }
    fn visitor(&self) -> bool {
        C::VISITOR
    }
    fn input_schema(&self) -> Value {
        serde_json::to_value(schemars::schema_for!(C::Input)).expect("schema serializes")
    }
    async fn run(&self, ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
        let out = self.execute(ctx, typed(input)?).await?;
        serde_json::to_value(out).map_err(|e| CommandError::Other(e.into()))
    }
    async fn dry_run(&self, ctx: &Ctx, input: Value) -> Result<Option<Value>, CommandError> {
        Command::dry_run(self, ctx, typed(input)?).await
    }
}

pub struct Commands {
    policy: Arc<dyn Policy>,
    by_name: HashMap<String, Box<dyn ErasedCommand>>,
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
        self.register_erased(Box::new(cmd));
    }

    /// Panics on a duplicate name, like `register`.
    pub fn register_erased(&mut self, cmd: Box<dyn ErasedCommand>) {
        let name = cmd.name().to_owned();
        assert!(
            !name.contains("__"),
            "command name must not contain `__` (reserved for agent tool names): {name}"
        );
        let previous = self.by_name.insert(name.clone(), cmd);
        assert!(previous.is_none(), "duplicate command: {name}");
    }

    /// The autonomy a registered command declares; `None` for an unknown name.
    pub fn autonomy(&self, name: &str) -> Option<Autonomy> {
        self.by_name.get(name).map(|c| c.autonomy())
    }

    /// Order is fixed: not-found, policy, agent/visitor autonomy, input, execute.
    /// Policy runs before deserialization so an unauthorised caller learns
    /// nothing about the input shape.
    pub async fn run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Value, CommandError> {
        self.authorize(ctx, name)?.run(ctx, input).await
    }

    /// The checks [`Commands::run`] makes before it executes: not-found,
    /// policy, agent/visitor autonomy. For a caller that applies a
    /// command's effect itself on its own transaction (an approved
    /// changeset), so the registry's checks keep applying to it.
    pub fn authorize(&self, ctx: &Ctx, name: &str) -> Result<&dyn ErasedCommand, CommandError> {
        self.gate(ctx, name, false)
    }

    /// What the command would do with this input, without writing
    /// ([`Command::dry_run`]). The checks of [`Commands::run`] apply in the
    /// same order, except that an agent may dry-run an `Ask` command: a dry
    /// run writes nothing, and it is how a proposal gets its preview. An
    /// agent is still refused a `Never` command, and a visitor anything it
    /// may not run. `Ok(None)`: the command offers no dry run.
    pub async fn dry_run(
        &self,
        ctx: &Ctx,
        name: &str,
        input: Value,
    ) -> Result<Option<Value>, CommandError> {
        self.gate(ctx, name, true)?.dry_run(ctx, input).await
    }

    /// Not-found, policy, agent/visitor autonomy. `dry`: nothing will be
    /// written, so an agent's `Ask` command passes.
    fn gate(&self, ctx: &Ctx, name: &str, dry: bool) -> Result<&dyn ErasedCommand, CommandError> {
        let cmd = self
            .by_name
            .get(name)
            .ok_or_else(|| CommandError::NotFound(name.to_owned()))?;
        if let Decision::Deny { reason } = self.policy.check(&ctx.actor, cmd.permission()) {
            return Err(CommandError::Forbidden { reason });
        }
        // Exhaustive on purpose: a new actor kind must decide here.
        match ctx.actor.kind {
            ActorKind::Human | ActorKind::System => {}
            ActorKind::Agent => match cmd.autonomy() {
                Autonomy::Auto => {}
                Autonomy::Ask if dry => {}
                Autonomy::Ask => return Err(CommandError::NeedsApproval),
                Autonomy::Never => {
                    return Err(CommandError::Forbidden {
                        reason: format!("agents may not run {name}"),
                    });
                }
            },
            // Fail closed: an anonymous visitor runs only `Auto` commands
            // and the reviewed allowlist (`Command::VISITOR`), whatever
            // permissions it was handed.
            ActorKind::Visitor if cmd.visitor() => {}
            ActorKind::Visitor => match cmd.autonomy() {
                Autonomy::Auto => {}
                Autonomy::Ask | Autonomy::Never => {
                    return Err(CommandError::Forbidden {
                        reason: format!("visitors may not run {name}"),
                    });
                }
            },
        }
        Ok(cmd.as_ref())
    }

    /// The input schema of a registered command (whether or not it is
    /// currently available); `None` for an unknown name.
    pub fn input_schema(&self, name: &str) -> Option<Value> {
        self.by_name.get(name).map(|c| served_schema(c.as_ref()))
    }

    /// `[{ name, description, permission, autonomy, visitor, input_schema }]`, sorted by name.
    pub fn list(&self) -> Value {
        self.describe(|_| true)
    }

    /// Like `list`, but only available commands the actor's permissions
    /// allow, and never a `Never` command for an agent.
    pub fn list_for(&self, actor: &Actor) -> Value {
        self.describe(|c| {
            c.available()
                && matches!(self.policy.check(actor, c.permission()), Decision::Allow)
                && !(actor.kind == ActorKind::Agent && c.autonomy() == Autonomy::Never)
        })
    }

    fn describe(&self, keep: impl Fn(&dyn ErasedCommand) -> bool) -> Value {
        let mut cmds: Vec<&dyn ErasedCommand> = self
            .by_name
            .values()
            .map(|c| c.as_ref())
            .filter(|c| keep(*c))
            .collect();
        cmds.sort_by_key(|c| c.name());
        Value::Array(
            cmds.into_iter()
                .map(|c| {
                    json!({
                        "name": c.name(),
                        "description": c.description(),
                        "permission": c.permission(),
                        "autonomy": c.autonomy(),
                        "visitor": c.visitor(),
                        "input_schema": served_schema(c),
                    })
                })
                .collect(),
        )
    }
}

/// A command's input schema as it is served: without what this release does
/// not write.
fn served_schema(c: &dyn ErasedCommand) -> Value {
    let mut schema = c.input_schema();
    crate::site::node::hide_place_keys(&mut schema);
    schema
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::Actor;
    use crate::policy::RolePolicy;

    struct Fake {
        name: &'static str,
        autonomy: Autonomy,
    }

    #[async_trait]
    impl ErasedCommand for Fake {
        fn name(&self) -> &str {
            self.name
        }
        fn description(&self) -> &str {
            "Test command."
        }
        fn permission(&self) -> &str {
            "things:write"
        }
        fn autonomy(&self) -> Autonomy {
            self.autonomy
        }
        fn input_schema(&self) -> Value {
            json!({"type": "object"})
        }
        async fn run(&self, _ctx: &Ctx, input: Value) -> Result<Value, CommandError> {
            Ok(input)
        }
    }

    fn actor(perms: &[&str], kind: ActorKind) -> Actor {
        Actor {
            sub: "a".into(),
            username: "a".into(),
            perms: perms.iter().map(|p| p.to_string()).collect(),
            kind,
        }
    }

    fn commands() -> Commands {
        let mut c = Commands::new(Arc::new(RolePolicy));
        c.register_erased(Box::new(Fake {
            name: "test.echo",
            autonomy: Autonomy::Auto,
        }));
        c.register_erased(Box::new(Fake {
            name: "test.never",
            autonomy: Autonomy::Never,
        }));
        c.register_erased(Box::new(Fake {
            name: "test.ask",
            autonomy: Autonomy::Ask,
        }));
        c
    }

    #[tokio::test]
    async fn erased_command_registers_and_runs() {
        let c = commands();
        let ctx = Ctx::system(actor(&["*:*"], ActorKind::Human));
        let out = c.run(&ctx, "test.echo", json!({"x": 1})).await.unwrap();
        assert_eq!(out, json!({"x": 1}));
        let listed = c.list();
        assert_eq!(listed[0]["description"], "Test command.");
    }

    #[tokio::test]
    async fn agent_ask_command_needs_approval() {
        let c = commands();
        let ctx = Ctx::system(actor(&["*:*"], ActorKind::Agent));
        assert!(matches!(
            c.run(&ctx, "test.ask", json!({})).await,
            Err(CommandError::NeedsApproval)
        ));
    }

    #[test]
    #[should_panic(expected = "must not contain")]
    fn register_rejects_double_underscore() {
        let mut c = commands();
        c.register_erased(Box::new(Fake {
            name: "bad__name",
            autonomy: Autonomy::Auto,
        }));
    }

    #[test]
    #[should_panic(expected = "duplicate command")]
    fn duplicate_erased_panics() {
        let mut c = commands();
        c.register_erased(Box::new(Fake {
            name: "test.echo",
            autonomy: Autonomy::Auto,
        }));
    }

    #[test]
    fn list_for_hides_unpermitted_and_never_commands() {
        let c = commands();
        let reader = actor(&["settings:read"], ActorKind::Human);
        assert_eq!(c.list_for(&reader), json!([]));
        let human = actor(&["*:*"], ActorKind::Human);
        assert_eq!(c.list_for(&human).as_array().unwrap().len(), 3);
        let agent = actor(&["*:*"], ActorKind::Agent);
        let names: Vec<_> = c
            .list_for(&agent)
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["name"].as_str().unwrap().to_owned())
            .collect();
        assert_eq!(names, vec!["test.ask", "test.echo"]);
    }
}
