//! The engine's human-facing commands, registered in one place:
//! approvals (`engine.approval.*`, aliases over the kernel's proposals),
//! control switches (`engine.pause_*`, `engine.hold_outbox`), the daily cap raise (`engine.budget.raise_today`),
//! the workflow switch (`engine.workflow.*`) and the start of a run (`engine.run.start`).
//! Every one is `Autonomy::Never`: no agent can call it.
//!
//! What phase A deliberately leaves out:
//! - (a) engine model calls take no wallet hold yet (core's hold lives in `agent/turn.rs`);
//! - (b) the owner identity and real alert delivery are wired in a later phase;
//! - (c) the USD cost model is provisional: a call with no reported cost (or
//!   before an exchange rate is known) is booked at the flat
//!   `estimate_per_call_usd`, which under-counts whenever the call cost more.

use crate::approval::{ApprovalStore, register_approval_commands};
use crate::budget::BudgetGuard;
use crate::config::{ConfigHash, EngineConfig};
use crate::control::{Control, register_control_commands};
use crate::run::{NewRun, RunStore, Started};
use crate::workflow::{StepDef, SwitchError, WorkflowStore};
use async_trait::async_trait;
use karb_core::auth;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::proposal::refused;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

/// Largest single raise, so a typo cannot overflow the micro-dollar sums.
const MAX_RAISE_USD: f64 = 1_000_000.0;

/// Registers every `engine.*` command on the shared registry.
pub fn register_engine_commands(
    commands: &mut Commands,
    approvals: ApprovalStore,
    control: Control,
    budgets: BudgetGuard,
    workflows: Workflows,
) {
    register_approval_commands(commands, approvals);
    register_control_commands(commands, control);
    commands.register(RaiseToday(budgets));
    commands.register(SetWorkflow(workflows.clone()));
    commands.register(ListWorkflows(workflows.clone()));
    commands.register(StartRun(workflows));
}

/// What the workflow commands work with.
#[derive(Clone)]
pub struct Workflows {
    pub runs: RunStore,
    pub switches: WorkflowStore,
    /// The site's engine config, when it is present and valid. Without it
    /// no workflow is known and nothing starts.
    pub loaded: Option<Arc<(EngineConfig, ConfigHash)>>,
    /// For reading an owner's username in the list.
    pub pool: SqlitePool,
}

/// The longest start key, and the characters it may hold.
const MAX_KEY: usize = 128;
/// The largest input of a run, as JSON text.
const MAX_INPUT_BYTES: usize = 8 * 1024;

pub const WORKFLOW_UNKNOWN: &str = "engine.workflow.unknown";
pub const WORKFLOW_NEEDS_A_PERSON: &str = "engine.workflow.needs_a_person";
pub const RUN_BAD_KEY: &str = "engine.run.bad_key";
pub const RUN_BAD_INPUT: &str = "engine.run.bad_input";
pub const RUN_MISSING_INPUT: &str = "engine.run.missing_input";

fn unknown_workflow() -> CommandError {
    refused(
        WORKFLOW_UNKNOWN,
        "no workflow of this name is in the site's engine folder".into(),
    )
}

impl Workflows {
    fn config(&self) -> Option<&EngineConfig> {
        self.loaded.as_deref().map(|(cfg, _)| cfg)
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct SetWorkflowInput {
    pub name: String,
    pub on: bool,
}

struct SetWorkflow(Workflows);

#[async_trait]
impl Command for SetWorkflow {
    const NAME: &'static str = "engine.workflow.set";
    const DESCRIPTION: &'static str = "Turns a workflow on or off. The person who turns it on becomes its owner: its runs act for them.";
    const PERMISSION: &'static str = "engine:workflows";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SetWorkflowInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SetWorkflowInput) -> Result<Value, CommandError> {
        if !self
            .0
            .config()
            .is_some_and(|cfg| cfg.workflows.contains_key(&input.name))
        {
            return Err(unknown_workflow());
        }
        match self.0.switches.set(ctx, &input.name, input.on).await {
            Ok(()) => Ok(json!({ "name": input.name, "on": input.on })),
            Err(e) if matches!(e.downcast_ref(), Some(SwitchError::NeedsAPerson)) => {
                Err(refused(WORKFLOW_NEEDS_A_PERSON, e.to_string()))
            }
            Err(e) => Err(e.into()),
        }
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct ListWorkflowsInput {}

struct ListWorkflows(Workflows);

#[async_trait]
impl Command for ListWorkflows {
    const NAME: &'static str = "engine.workflow.list";
    const DESCRIPTION: &'static str =
        "Lists the site's workflows: the role, the steps, whether each is on, and its owner.";
    const PERMISSION: &'static str = "engine:workflows";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = ListWorkflowsInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: ListWorkflowsInput) -> Result<Value, CommandError> {
        let switches = self.0.switches.all().await?;
        let mut items = Vec::new();
        for (name, def) in self.0.config().into_iter().flat_map(|c| &c.workflows) {
            let switch = switches.iter().find(|s| &s.name == name);
            let owner = match switch {
                Some(s) => auth::user_by_id(&self.0.pool, &s.owner_sub)
                    .await?
                    .map(|u| u.username),
                None => None,
            };
            let steps: Vec<Value> = def
                .steps
                .iter()
                .map(|s| match s {
                    StepDef::Command { command, .. } => json!({ "command": command }),
                    StepDef::Model { prompt, .. } => json!({ "model": prompt }),
                })
                .collect();
            items.push(json!({
                "name": name,
                "role": def.role,
                "steps": steps,
                "on": switch.is_some_and(|s| s.on),
                "owner": owner,
            }));
        }
        Ok(json!({ "items": items }))
    }
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StartRunInput {
    pub workflow: String,
    /// A JSON object. The workflow's fixed steps read their values from it.
    #[serde(default)]
    pub input: Option<Value>,
    /// The same key starts one run of this workflow, however often it is
    /// sent. Letters, digits and `_ . : -`, at most 128.
    #[serde(default)]
    pub key: Option<String>,
    /// For a caller that cannot know whether the site holds the workflow
    /// (a module's own job): a workflow that is not there answers
    /// `skipped: "unknown"` instead of an error, so the job is not failed.
    #[serde(default)]
    pub missing_ok: bool,
}

struct StartRun(Workflows);

#[async_trait]
impl Command for StartRun {
    const NAME: &'static str = "engine.run.start";
    const DESCRIPTION: &'static str = "Starts a run of a workflow that is on. The run acts for the workflow's owner. A workflow that is off starts nothing; with `missing_ok`, neither does one the site does not hold.";
    const PERMISSION: &'static str = "engine:run";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = StartRunInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: StartRunInput) -> Result<Value, CommandError> {
        let key_ok = |k: &str| {
            (1..=MAX_KEY).contains(&k.len())
                && k.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.:-".contains(&b))
        };
        if input.key.as_deref().is_some_and(|k| !key_ok(k)) {
            return Err(refused(
                RUN_BAD_KEY,
                "a key is 1 to 128 letters, digits and `_ . : -`".into(),
            ));
        }
        let run_input = input.input.unwrap_or_else(|| json!({}));
        if !run_input.is_object() || run_input.to_string().len() > MAX_INPUT_BYTES {
            return Err(refused(
                RUN_BAD_INPUT,
                "a run's input is a JSON object of at most 8 KiB".into(),
            ));
        }
        let off = json!({ "run_id": null, "started": false, "skipped": "off" });
        let Some((cfg, hash)) = self.0.loaded.as_deref() else {
            return Ok(off);
        };
        let Some(def) = cfg.workflows.get(&input.workflow) else {
            if input.missing_ok {
                return Ok(json!({ "run_id": null, "started": false, "skipped": "unknown" }));
            }
            return Err(unknown_workflow());
        };
        let Some(switch) = self.0.switches.get(&input.workflow).await?.filter(|s| s.on) else {
            return Ok(off);
        };
        // The key's name only: a value never enters an error.
        if let Some(missing) = def
            .input_keys()
            .into_iter()
            .find(|k| run_input.get(k).is_none())
        {
            return Err(refused(
                RUN_MISSING_INPUT,
                format!("the workflow's steps read `{missing}` from the input"),
            ));
        }
        let (run_id, started) = self
            .0
            .runs
            .start(
                ctx,
                Started {
                    config: cfg,
                    run: NewRun {
                        role: def.role.clone(),
                        pack: def.pack.clone(),
                        config_hash: hash.as_str().to_owned(),
                        code_version: env!("CARGO_PKG_VERSION").to_owned(),
                        input: json!({ "workflow": input.workflow, "input": run_input }),
                        max_turns: def.max_turns,
                        budget_usd_micros: (def.budget_usd * 1_000_000.0).round() as i64,
                    },
                    owner_sub: switch.owner_sub,
                    workflow: input.workflow,
                    key: input.key,
                },
            )
            .await?;
        Ok(json!({ "run_id": run_id.0, "started": started }))
    }
}

#[derive(Deserialize, JsonSchema)]
pub struct RaiseTodayInput {
    /// `"global"` for the global day cap, or an agent role.
    pub scope_key: String,
    /// USD to add to today's cap (Tehran day).
    pub usd: f64,
}

struct RaiseToday(BudgetGuard);

#[async_trait]
impl Command for RaiseToday {
    const NAME: &'static str = "engine.budget.raise_today";
    const DESCRIPTION: &'static str =
        "Raises today's spending cap for one agent role, or for all agents (\"global\").";
    const PERMISSION: &'static str = "engine:budget";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RaiseTodayInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: RaiseTodayInput) -> Result<Value, CommandError> {
        if !(input.usd > 0.0 && input.usd <= MAX_RAISE_USD) {
            return Err(CommandError::Other(anyhow::anyhow!(
                "a cap raise must be more than 0 and at most {MAX_RAISE_USD} USD"
            )));
        }
        let usd_micros = (input.usd * 1_000_000.0).round() as i64;
        self.0
            .raise_today(ctx, &input.scope_key, usd_micros)
            .await?;
        Ok(json!({"scope_key": input.scope_key, "raised_usd_micros": usd_micros}))
    }
}
