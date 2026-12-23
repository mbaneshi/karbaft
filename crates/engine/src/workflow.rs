//! Workflows: data in the site's engine folder (`workflows/<name>.toml`),
//! and the per-site switch that turns one on.
//!
//! A workflow names a role and its steps. A command step is a command and
//! its input; a model step is a reference to a prompt in the same folder
//! (`prompts/<name>.toml`) and runs in the workflow's role. A workflow with
//! no model step is a rule: it calls no model and holds no money.
//!
//! A workflow is off until a person turns it on. That person is its owner:
//! every run it starts acts for them and never above them.

use crate::config::{ConfigError, EngineConfig};
use karb_core::auth::ActorKind;
use karb_core::clock::{Clock, to_db};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkflowDef {
    /// `a-z`, `0-9` and `_`; equals the file's name without `.toml`.
    pub name: String,
    /// The role every step runs in: its tools and tiers bound the steps.
    pub role: String,
    pub pack: String,
    /// Model calls a run may make. A rule leaves it out.
    #[serde(default)]
    pub max_turns: u32,
    /// What a run may spend on the model. A rule leaves it out.
    #[serde(default)]
    pub budget_usd: f64,
    /// How long an approval this workflow's run asks for waits for a
    /// decision. Left out: the site's `budgets.approval_ttl_hours`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approval_ttl_hours: Option<u32>,
    pub steps: Vec<StepDef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StepDef {
    /// A fixed step: one command and its input.
    Command {
        command: String,
        /// A JSON object. A string that is exactly `{{input.<key>}}` is
        /// replaced by that key of the run's input.
        #[serde(default = "empty_object")]
        input: Value,
        /// A JSON pointer into the command's result. The run ends `done`
        /// after this step unless the value there is `true`.
        #[serde(default)]
        stop_unless: Option<String>,
    },
    /// The model, with the named prompt and the results of the fixed steps.
    Model {
        prompt: String,
        /// The tools the model is offered. Left out: the role's tools that no
        /// fixed step of this workflow uses.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        tools: Option<Vec<String>>,
    },
}

/// A prompt file: `prompts/<name>.toml`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PromptDef {
    pub text: String,
}

fn empty_object() -> Value {
    json!({})
}

fn is_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The key a string asks for when it is exactly one placeholder. `Err` when
/// it holds `{{` but is not one.
fn placeholder(s: &str) -> Result<Option<&str>, ()> {
    if !s.contains("{{") {
        return Ok(None);
    }
    s.strip_prefix("{{input.")
        .and_then(|rest| rest.strip_suffix("}}"))
        .filter(|key| is_name(key))
        .map(Some)
        .ok_or(())
}

/// Every placeholder key in `v`, or `Err` on a malformed one.
fn placeholder_keys<'a>(v: &'a Value, out: &mut Vec<&'a str>) -> Result<(), ()> {
    match v {
        Value::String(s) => {
            if let Some(key) = placeholder(s)? {
                out.push(key);
            }
        }
        Value::Array(items) => {
            for item in items {
                placeholder_keys(item, out)?;
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                placeholder_keys(item, out)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn fill(v: &Value, input: &Map<String, Value>) -> Option<Value> {
    Some(match v {
        Value::String(s) => match placeholder(s).ok()? {
            Some(key) => input.get(key)?.clone(),
            None => v.clone(),
        },
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| fill(item, input))
                .collect::<Option<_>>()?,
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, item)| Some((k.clone(), fill(item, input)?)))
                .collect::<Option<_>>()?,
        ),
        _ => v.clone(),
    })
}

/// One fixed step of a run, with its input filled in.
#[derive(Debug, Clone, PartialEq)]
pub struct FixedStep {
    pub command: String,
    pub input: Value,
    pub stop_unless: Option<String>,
    /// The input holds a value from the run's input, which the caller of
    /// `engine.run.start` chose: the step is recorded as untrusted content.
    pub filled: bool,
}

impl WorkflowDef {
    /// The prompt reference of the model step, when the workflow has one.
    pub fn prompt(&self) -> Option<&str> {
        self.steps.iter().find_map(|s| match s {
            StepDef::Model { prompt, .. } => Some(prompt.as_str()),
            StepDef::Command { .. } => None,
        })
    }

    /// The commands of `role_tools` the model step offers: the ones it names,
    /// else those no fixed step uses.
    pub fn model_tools(&self, role_tools: &[String]) -> Vec<String> {
        let named = self.steps.iter().find_map(|s| match s {
            StepDef::Model { tools, .. } => tools.as_ref(),
            StepDef::Command { .. } => None,
        });
        let fixed = |name: &String| {
            self.steps
                .iter()
                .any(|s| matches!(s, StepDef::Command { command, .. } if command == name))
        };
        role_tools
            .iter()
            .filter(|t| match named {
                Some(named) => named.contains(t),
                None => !fixed(t),
            })
            .cloned()
            .collect()
    }

    /// The keys of the run's input that the fixed steps read.
    pub fn input_keys(&self) -> Vec<&str> {
        let mut keys = Vec::new();
        for s in &self.steps {
            if let StepDef::Command { input, .. } = s {
                // A loaded workflow has no malformed placeholder.
                let _ = placeholder_keys(input, &mut keys);
            }
        }
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// The fixed steps with their placeholders filled from `input`. `None`
    /// when `input` is not an object or lacks a key a step reads.
    pub fn fixed_steps(&self, input: &Value) -> Option<Vec<FixedStep>> {
        let input = input.as_object()?;
        self.steps
            .iter()
            .filter_map(|s| match s {
                StepDef::Command {
                    command,
                    input: template,
                    stop_unless,
                } => Some((command, template, stop_unless)),
                StepDef::Model { .. } => None,
            })
            .map(|(command, template, stop_unless)| {
                let mut keys = Vec::new();
                placeholder_keys(template, &mut keys).ok()?;
                Some(FixedStep {
                    command: command.clone(),
                    input: fill(template, input)?,
                    stop_unless: stop_unless.clone(),
                    filled: !keys.is_empty(),
                })
            })
            .collect()
    }
}

/// What is wrong with a workflow file, as one fixed word. Never a value
/// from the file.
fn problem(cfg: &EngineConfig, file_stem: &str, w: &WorkflowDef) -> Option<&'static str> {
    if w.name != file_stem || !is_name(&w.name) {
        return Some("name");
    }
    let Some(agent) = cfg.agents.get(&w.role) else {
        return Some("unknown_role");
    };
    if w.steps.is_empty() {
        return Some("empty");
    }
    let models = w
        .steps
        .iter()
        .filter(|s| matches!(s, StepDef::Model { .. }))
        .count();
    if models > 1 || (models == 1 && !matches!(w.steps.last(), Some(StepDef::Model { .. }))) {
        return Some("model_step");
    }
    for s in &w.steps {
        match s {
            StepDef::Command {
                command,
                input,
                stop_unless,
            } => {
                if !agent.tools.contains(command) {
                    return Some("command_not_in_role");
                }
                if !input.is_object() {
                    return Some("input");
                }
                if placeholder_keys(input, &mut Vec::new()).is_err() {
                    return Some("placeholder");
                }
                if stop_unless
                    .as_deref()
                    .is_some_and(|p| !(p.is_empty() || p.starts_with('/')))
                {
                    return Some("pointer");
                }
            }
            StepDef::Model { prompt, tools } => {
                if !cfg.prompts.contains_key(prompt) {
                    return Some("unknown_prompt");
                }
                if tools.iter().flatten().any(|t| !agent.tools.contains(t)) {
                    return Some("model_tool_not_in_role");
                }
            }
        }
    }
    if !(w.budget_usd.is_finite() && w.budget_usd >= 0.0) {
        return Some("budget");
    }
    if w.approval_ttl_hours == Some(0) {
        return Some("approval_ttl");
    }
    // A workflow never asks for more than its role or the site allows.
    if w.max_turns > agent.max_turns.min(cfg.budgets.max_turns) {
        return Some("turns");
    }
    if w.budget_usd > agent.per_run_usd.min(cfg.budgets.per_run_usd) {
        return Some("budget");
    }
    if models == 1 {
        if w.max_turns == 0 {
            return Some("turns");
        }
        if w.budget_usd <= 0.0 {
            return Some("budget");
        }
    }
    None
}

/// Checks every workflow of a loaded config.
pub(crate) fn validate(cfg: &EngineConfig) -> Result<(), ConfigError> {
    for (stem, w) in &cfg.workflows {
        if let Some(problem) = problem(cfg, stem, w) {
            return Err(ConfigError::Workflow {
                file: format!("workflows/{stem}.toml"),
                problem,
            });
        }
    }
    Ok(())
}

/// One workflow's switch on this site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkflowSwitch {
    pub name: String,
    pub on: bool,
    /// The person who last turned it on (`users.id`).
    pub owner_sub: String,
}

/// Why a workflow was not switched.
#[derive(Debug, thiserror::Error)]
pub enum SwitchError {
    #[error("only a signed-in person can turn a workflow on")]
    NeedsAPerson,
}

#[derive(Clone)]
pub struct WorkflowStore {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
}

impl WorkflowStore {
    pub fn new(pool: SqlitePool, clock: Arc<dyn Clock>) -> WorkflowStore {
        WorkflowStore { pool, clock }
    }

    /// Turns `name` on or off and records `engine_workflow.set` with
    /// `{"on": bool}`. Turning it on makes `ctx.actor` its owner, so only a
    /// person can. Turning it off keeps the owner it had.
    pub async fn set(&self, ctx: &Ctx, name: &str, on: bool) -> anyhow::Result<()> {
        if on && ctx.actor.kind != ActorKind::Human {
            return Err(SwitchError::NeedsAPerson.into());
        }
        let now = to_db(self.clock.now());
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        if on {
            sqlx::query(
                "INSERT INTO engine_workflow (name, enabled, owner_sub, set_at) VALUES (?, 1, ?, ?)
                 ON CONFLICT (name) DO UPDATE SET enabled = 1, owner_sub = excluded.owner_sub,
                                                  set_at = excluded.set_at",
            )
            .bind(name)
            .bind(&ctx.actor.sub)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        } else {
            sqlx::query("UPDATE engine_workflow SET enabled = 0, set_at = ? WHERE name = ?")
                .bind(&now)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }
        eventlog::append(
            &mut tx,
            ctx,
            Some("engine.workflow.set"),
            NewEvent {
                entity_type: "engine_workflow",
                entity_id: name,
                event: "engine_workflow.set",
                before: None,
                after: Some(json!({ "on": on })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// The switch of `name`; `None` when nobody ever turned it on.
    pub async fn get(&self, name: &str) -> anyhow::Result<Option<WorkflowSwitch>> {
        let row: Option<(String, bool, String)> =
            sqlx::query_as("SELECT name, enabled, owner_sub FROM engine_workflow WHERE name = ?")
                .bind(name)
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.map(|(name, on, owner_sub)| WorkflowSwitch {
            name,
            on,
            owner_sub,
        }))
    }

    /// Whether `workflow` still lends itself to a run owned by `owner`: it
    /// is on, and the person who turned it on is that owner. A run started
    /// under an earlier owner stops when someone else takes the workflow.
    pub async fn lends(&self, workflow: &str, owner: Option<&str>) -> anyhow::Result<bool> {
        Ok(self
            .get(workflow)
            .await?
            .is_some_and(|s| s.on && Some(s.owner_sub.as_str()) == owner))
    }

    pub async fn all(&self) -> anyhow::Result<Vec<WorkflowSwitch>> {
        let rows: Vec<(String, bool, String)> =
            sqlx::query_as("SELECT name, enabled, owner_sub FROM engine_workflow ORDER BY name")
                .fetch_all(&self.pool)
                .await?;
        Ok(rows
            .into_iter()
            .map(|(name, on, owner_sub)| WorkflowSwitch {
                name,
                on,
                owner_sub,
            })
            .collect())
    }
}
