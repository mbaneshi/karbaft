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
use std::collections::HashMap;
use std::sync::Arc;

pub use crate::command_error::{CommandError, FieldErrors};

/// What an **agent** actor may do with a command; a **visitor** may run
/// only `Auto` commands. Humans holding the permission always run it directly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Autonomy {
    Auto,
    Ask,
    Never,
}

/// What a command does beyond this site's own records, declared and never
/// guessed. A person confirms every one but `Inside` (`docs/door-asks.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// It changes this site's records only.
    Inside,
    /// Someone outside gets something: a message, a post in a channel.
    Outward(OnceBy),
    /// Money moves.
    Money(OnceBy),
    /// Something is gone for good.
    Erases,
}

/// What stops the same thing from happening twice, inside the command's own
/// write: two requests at one moment carry the same confirmation. That it
/// holds, only a test can say (`crates/server/tests/once_lock.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OnceBy {
    /// The input field with the version the person saw, which the run moves on.
    Version(&'static str),
    /// The input field with a key of its own, stored, made when the window
    /// opens; with another input the same key is refused.
    Key(&'static str),
    /// The state the command finds inside its write, in a sentence.
    State(&'static str),
}

impl Effect {
    /// Its word in the list, and what it holds on to.
    fn said(self) -> (&'static str, Option<OnceBy>) {
        match self {
            Effect::Inside => ("inside", None),
            Effect::Outward(once) => ("outward", Some(once)),
            Effect::Money(once) => ("money", Some(once)),
            Effect::Erases => ("erases", None),
        }
    }
}

/// Who is calling a command, and who a command accepts
/// (`docs/who-may-call.md`): the same names for both. A new name may come (a
/// signed-in member is a visitor who signed in), so a `match` keeps a
/// wildcard arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Caller {
    /// Someone signed in to the dashboard.
    Person,
    /// An assistant, as the command's autonomy allows.
    Agent,
    /// A member of the public on the site.
    Visitor,
    /// The site's own jobs and the kernel.
    Job,
}

impl Caller {
    /// Who a command accepts unless it says otherwise.
    pub const DEFAULT: &'static [Caller] = &[Caller::Person, Caller::Agent, Caller::Job];
    /// The default and visitors: a reviewed list (`h0_safety`).
    pub const WITH_VISITORS: &'static [Caller] =
        &[Caller::Person, Caller::Agent, Caller::Job, Caller::Visitor];
    /// The site's jobs alone: a person is refused whatever right they hold.
    pub const JOBS: &'static [Caller] = &[Caller::Job];

    fn of(kind: &ActorKind) -> Caller {
        // Exhaustive on purpose: a new actor kind must be named here.
        match kind {
            ActorKind::Human => Caller::Person,
            ActorKind::Agent => Caller::Agent,
            ActorKind::Visitor => Caller::Visitor,
            ActorKind::System => Caller::Job,
        }
    }

    fn plural(self) -> &'static str {
        match self {
            Caller::Person => "people",
            Caller::Agent => "agents",
            Caller::Visitor => "visitors",
            Caller::Job => "jobs",
        }
    }
}

impl Ctx {
    /// Who is calling, by the names commands declare.
    pub fn caller(&self) -> Caller {
        Caller::of(&self.actor.kind)
    }
}

#[async_trait]
pub trait Command: Send + Sync {
    const NAME: &'static str;
    /// English, one line, for agents.
    const DESCRIPTION: &'static str;
    const PERMISSION: &'static str;
    const AUTONOMY: Autonomy;
    /// Who may call it (`docs/who-may-call.md`). With `Visitor` in it, an
    /// anonymous visitor may run it when it holds the permission: the
    /// reviewed list lives in `crates/server/tests/h0_safety.rs`
    /// (`VISITOR_COMMANDS`).
    const CALLERS: &'static [Caller] = Caller::DEFAULT;
    /// See [`Effect`]. `None`: not said yet, and nobody is asked.
    const EFFECT: Option<Effect> = None;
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
    /// See [`Command::CALLERS`].
    fn callers(&self) -> &'static [Caller] {
        Caller::DEFAULT
    }
    /// See [`Command::EFFECT`].
    fn effect(&self) -> Option<Effect> {
        None
    }
    /// A person confirms it before it runs, and nobody runs it unseen.
    fn asks(&self) -> bool {
        !matches!(self.effect(), None | Some(Effect::Inside))
    }
    /// An entity's generated intake command: the visitor's form path, which
    /// the list does not mark as one of the reviewed visitor commands.
    fn generated_intake(&self) -> bool {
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
    fn callers(&self) -> &'static [Caller] {
        C::CALLERS
    }
    fn effect(&self) -> Option<Effect> {
        C::EFFECT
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
    /// Whether `actor` holds `right`, as a command asking it would be judged.
    pub(crate) fn may(&self, actor: &Actor, right: &str) -> bool {
        matches!(self.policy.check(actor, right), Decision::Allow)
    }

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

    /// Panics on a duplicate name, like `register`, on a once-lock whose field
    /// a caller could leave out, and on an effect an assistant could reach
    /// without a person (`Auto`).
    pub fn register_erased(&mut self, cmd: Box<dyn ErasedCommand>) {
        let name = cmd.name().to_owned();
        assert!(
            !name.contains("__"),
            "command name must not contain `__` (reserved for agent tool names): {name}"
        );
        if let Some((_, Some(OnceBy::Version(field) | OnceBy::Key(field)))) =
            cmd.effect().map(Effect::said)
        {
            let required = cmd.input_schema()["required"].to_string();
            let there = required.contains(&format!("\"{field}\""));
            assert!(there, "{name}: once-lock `{field}` is not a required input");
        }
        let alone = cmd.autonomy() == Autonomy::Auto && cmd.callers().contains(&Caller::Agent);
        assert!(
            !(cmd.asks() && alone),
            "{name}: an agent would run it unasked"
        );
        let previous = self.by_name.insert(name.clone(), cmd);
        assert!(previous.is_none(), "duplicate command: {name}");
    }

    /// The autonomy a registered command declares; `None` for an unknown name.
    pub fn autonomy(&self, name: &str) -> Option<Autonomy> {
        self.by_name.get(name).map(|c| c.autonomy())
    }

    /// Whether a registered command declares that it only reads
    /// ([`Command::reads`]); `None` for an unknown name.
    pub fn reads(&self, name: &str) -> Option<bool> {
        self.by_name.get(name).map(|c| c.reads())
    }

    /// [`Commands::run_confirmed`] with nothing confirmed: a person is refused
    /// a command that must be.
    pub async fn run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Value, CommandError> {
        self.run_confirmed(ctx, name, input, None).await
    }

    /// Order is fixed: not-found, policy, agent/visitor autonomy, input,
    /// a person's confirmation, execute. Policy runs before deserialization
    /// so an unauthorised caller learns nothing about the input shape.
    pub async fn run_confirmed(
        &self,
        ctx: &Ctx,
        name: &str,
        input: Value,
        confirm: Option<&str>,
    ) -> Result<Value, CommandError> {
        let cmd = self.authorize(ctx, name)?;
        if cmd.asks() && ctx.caller() == Caller::Person {
            let preview = cmd.dry_run(ctx, input.clone()).await?;
            let preview = preview.ok_or(CommandError::NoPreview)?;
            let exactly = json!([ctx.actor.sub, name, input, preview]).to_string();
            let now = crate::hash::sha256_hex(exactly.as_bytes());
            if confirm != Some(now.as_str()) {
                let confirm = now;
                return Err(CommandError::ConfirmationNeeded { preview, confirm });
            }
        }
        cmd.run(ctx, input).await
    }

    /// The checks [`Commands::run`] makes before it executes: not-found,
    /// policy, agent/visitor autonomy; not a person's confirmation. For a
    /// caller that applies a command's effect itself on its own transaction
    /// (an approved changeset), or runs what a person approved in the inbox,
    /// where they saw its preview: they are not asked again.
    pub(crate) fn authorize(
        &self,
        ctx: &Ctx,
        name: &str,
    ) -> Result<&dyn ErasedCommand, CommandError> {
        self.gate(ctx, name, false)
    }

    /// Those checks for a caller outside the kernel that applies the effect
    /// itself on its own transaction. It is handed no command to run, and one
    /// that asks a person is refused: here nobody would ask them.
    pub fn may_apply(&self, ctx: &Ctx, name: &str) -> Result<(), CommandError> {
        let cmd = self.authorize(ctx, name)?;
        if cmd.asks() && ctx.caller() == Caller::Person {
            return Err(CommandError::NoPreview);
        }
        Ok(())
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
        // An agent's autonomy first, as before; then who may call it.
        if ctx.actor.kind == ActorKind::Agent {
            match cmd.autonomy() {
                Autonomy::Auto => {}
                Autonomy::Ask if dry => {}
                Autonomy::Ask => return Err(CommandError::NeedsApproval),
                Autonomy::Never => {
                    return Err(CommandError::Forbidden {
                        reason: format!("agents may not run {name}"),
                    });
                }
            }
        }
        // Fail closed: a caller the command does not name is refused,
        // whatever permissions it holds. A visitor runs only commands that
        // name `Visitor` (the reviewed list), not every `Auto` one.
        let caller = ctx.caller();
        if !cmd.callers().contains(&caller) {
            return Err(CommandError::Forbidden {
                reason: format!("{} may not run {name}", caller.plural()),
            });
        }
        Ok(cmd.as_ref())
    }

    /// Who may call a registered command; `None` for an unknown name.
    pub fn callers(&self, name: &str) -> Option<&'static [Caller]> {
        self.by_name.get(name).map(|c| c.callers())
    }

    /// The input schema of a registered command (whether or not it is
    /// currently available); `None` for an unknown name.
    pub fn input_schema(&self, name: &str) -> Option<Value> {
        self.by_name.get(name).map(|c| served_schema(c.as_ref()))
    }

    /// `[{ name, description, permission, autonomy, visitor, effect, once, input_schema }]`, sorted by name.
    pub fn list(&self) -> Value {
        self.describe(|_| true)
    }

    /// Whether some command asks for `permission`: a right nothing asks for
    /// is a mistyped one.
    pub(crate) fn asks(&self, permission: &str) -> bool {
        self.by_name.values().any(|c| c.permission() == permission)
    }

    /// Like `list`, but only available commands the actor's permissions
    /// allow and that accept such a caller; no `Never` command for an agent.
    pub fn list_for(&self, actor: &Actor) -> Value {
        self.describe(|c| {
            // A job's command is in no person's and no assistant's list.
            c.available()
                && c.callers().contains(&Caller::of(&actor.kind))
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
                        "visitor": c.callers().contains(&Caller::Visitor) && !c.generated_intake(),
                        "effect": c.effect().map(|e| e.said().0),
                        "once": c.effect().and_then(|e| e.said().1),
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
    crate::stored_shapes::hide_place_keys(&mut schema);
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
