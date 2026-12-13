//! The runner: claims due runs and drives each one, step by step, through
//! model calls and tool calls, with governance before every step (spec §5.6:
//! kill switch, then budget, then risk tier).
//!
//! The journal is the only memory of a run. Every pass rebuilds the
//! conversation from the journal and picks the next step from it, so a run
//! resumed after a crash, a pause or an approval continues exactly where its
//! journal stops. Tool effects are exactly-once through `run_tool`'s effect key.

use crate::alert::AlertSink;
use crate::approval::{ApprovalError, ApprovalStore};
use crate::budget::{BudgetDecision, BudgetGuard};
use crate::config::{ConfigHash, ConfigStore, EngineConfig, RiskTier};
use crate::control::{Control, ControlDecision};
use crate::credit::CostModel;
use crate::gateway::Gateway;
use crate::identity::{role_actor, tool_permissions};
use crate::journal::{
    Journal, Provenance, StepKind, StepRecord, StepStatus, ToolOutcome, run_tool,
};
use crate::park::ApprovalStatus;
use crate::policy::{GateDecision, gate};
use crate::run::{Lease, RunRow, RunStatus, RunStore};
use anyhow::Context as _;
use chrono::Duration;
use karb_core::agent::tools::{command_name, command_tools};
use karb_core::auth::Actor;
use karb_core::capability::{AiRequest, AiSender, AiUsage, Message, Redactor, ToolCall, ToolSpec};
use karb_core::clock::Clock;
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::IdGen;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;

/// A step held by a control switch is re-checked after this long.
const HELD_RECHECK_SECS: i64 = 60;
/// A full approval queue is retried after this long.
const QUEUE_FULL_RETRY_MINS: i64 = 5;
/// What `run_tool` returns when the lease fence fails.
const LEASE_LOST: &str = "lease lost";
const APPROVAL_PREFIX: &str = "approval:";

// `error.type` of failed steps. A failed tool step's kind is also how replay
// tells the model what happened; command errors use `CommandError::code`.
const DENIED: &str = "policy.denied";
const REJECTED: &str = "approval.rejected";
const CHANGED: &str = "approval.content_changed";
const BAD_ARGUMENTS: &str = "tool.invalid_arguments";
const OVER_BUDGET: &str = "budget.denied";
const PROVIDER_FAILED: &str = "provider.failed";

#[derive(Clone)]
pub struct EngineDeps {
    pub runs: RunStore,
    pub journal: Journal,
    pub approvals: ApprovalStore,
    pub budgets: BudgetGuard,
    pub control: Control,
    pub gateway: Arc<Gateway>,
    pub commands: Arc<Commands>,
    pub configs: ConfigStore,
    /// The human whose permissions bound every agent's.
    pub owner: Actor,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
    pub sink: Arc<dyn AlertSink>,
    /// For `run_tool`'s applied and fence checks.
    pub pool: SqlitePool,
    pub cost: Arc<dyn CostModel>,
}

pub struct Runner {
    deps: EngineDeps,
    /// Command name -> required permission, computed once.
    tool_perms: BTreeMap<String, String>,
}

/// Whether to keep working on the run after a step.
enum Flow {
    Next,
    /// The run left `running`, or the lease is gone: touch nothing more.
    Halt,
}

/// One claimed run and what stays fixed while this worker holds it.
struct Claimed {
    lease: Lease,
    run: RunRow,
    prompt: String,
    /// The config the run was pinned to.
    cfg: EngineConfig,
    /// The role's agent actor, with the injected clock and ids.
    ctx: Ctx,
    sender: AiSender,
    tools: Vec<ToolSpec>,
}

/// The run as its journal tells it.
struct Replay {
    messages: Vec<Message>,
    /// The last model reply's tool calls without a finished or failed step.
    pending: VecDeque<ToolCall>,
    model_turns: i64,
    /// The last step is a tool step still `started` (parked, held or cut off).
    open_tool_step: bool,
    /// The last model reply called no tool: it is the final answer.
    answered: bool,
}

impl Runner {
    pub fn new(deps: EngineDeps) -> Runner {
        let tool_perms = tool_permissions(&deps.commands);
        Runner { deps, tool_perms }
    }

    /// Claims due runs one at a time and works each until it leaves
    /// `running`. Returns how many runs it worked on. A run whose step fails
    /// with an error is logged and left `running`: it is claimed again when
    /// its lease lapses.
    pub async fn work_once(&self, worker: &str) -> anyhow::Result<usize> {
        let mut worked = 0;
        while let Some(lease) = self.deps.runs.claim_due(worker, 1).await?.pop() {
            worked += 1;
            let run_id = lease.run_id.0.clone();
            if let Err(e) = self.work_run(lease).await {
                tracing::error!(run_id, error = %e, "run step failed; retried after the lease lapses");
            }
        }
        Ok(worked)
    }

    async fn work_run(&self, lease: Lease) -> anyhow::Result<()> {
        let Some(c) = self.load(lease).await? else {
            return Ok(());
        };
        let mut approval = c
            .run
            .parked_on
            .as_deref()
            .and_then(|p| p.strip_prefix(APPROVAL_PREFIX))
            .map(str::to_owned);
        let mut redactor = Redactor::default();
        loop {
            if !self.deps.runs.renew(&c.lease).await? {
                return Ok(());
            }
            let r = replay(&self.deps.journal.steps(&c.run.id).await?, &c)?;
            // A parked approval belongs to the open tool step. Once that step
            // is settled it is cleared, before any new step begins.
            if approval.is_some() && !r.open_tool_step {
                if !self.set(&c, RunStatus::Running, None, None).await? {
                    return Ok(());
                }
                approval = None;
            }
            let flow = if let Some(call) = r.pending.front() {
                self.tool_step(&c, call, approval.as_deref()).await?
            } else if r.answered {
                self.end(&c, RunStatus::Done).await?
            } else if r.model_turns >= c.run.max_turns {
                tracing::warn!(run_id = c.run.id.0, "run used all its turns");
                self.end(&c, RunStatus::Failed).await?
            } else {
                self.model_step(&c, r.messages, &mut redactor).await?
            };
            if let Flow::Halt = flow {
                return Ok(());
            }
        }
    }

    /// Loads the run and its pinned config. A run that cannot start (config
    /// missing, role unknown, no string `prompt`, no route for the role's
    /// model class) ends `Failed`.
    async fn load(&self, lease: Lease) -> anyhow::Result<Option<Claimed>> {
        let run = self
            .deps
            .runs
            .get(&lease.run_id)
            .await?
            .context("claimed run not found")?;
        let cfg = self
            .deps
            .configs
            .get(&ConfigHash(run.config_hash.clone()))
            .await?;
        let prompt = run.input.get("prompt").and_then(Value::as_str);
        let problem = match (&cfg, prompt) {
            (None, _) => Some("pinned config not found"),
            (Some(cfg), _) if !cfg.agents.contains_key(&run.role) => Some("unknown role"),
            (_, None) => Some("run input has no string prompt"),
            _ => None,
        };
        let sender = cfg
            .as_ref()
            .and_then(|cfg| cfg.agents.get(&run.role))
            .and_then(|agent| self.deps.gateway.sender_for(&agent.model_class));
        let (Some(cfg), Some(prompt), Some(sender), None) = (cfg, prompt, sender, problem) else {
            let why = problem.unwrap_or("no provider route for the role's model class");
            tracing::warn!(run_id = run.id.0, why, "run cannot start");
            self.deps
                .runs
                .set_status(&lease, RunStatus::Failed, None, None)
                .await?;
            return Ok(None);
        };
        let ctx = Ctx {
            actor: role_actor(&self.deps.owner, &cfg, &run.role, &self.tool_perms),
            clock: self.deps.clock.clone(),
            ids: self.deps.ids.clone(),
            cause: None,
        };
        // The role's tools that the gate does not deny, named as core names them.
        let tools = command_tools(&self.deps.commands.list_for(&ctx.actor))
            .into_iter()
            .filter(|t| {
                !matches!(
                    gate(&cfg, &run.role, &command_name(&t.name)),
                    GateDecision::Deny { .. }
                )
            })
            .collect();
        Ok(Some(Claimed {
            lease,
            prompt: prompt.to_owned(),
            run,
            cfg,
            ctx,
            sender,
            tools,
        }))
    }

    /// One model call: kill switch, then the budget (its lock held from
    /// preflight across the call to `record`), then the call itself.
    async fn model_step(
        &self,
        c: &Claimed,
        messages: Vec<Message>,
        redactor: &mut Redactor,
    ) -> anyhow::Result<Flow> {
        let role = c.run.role.as_str();
        if let ControlDecision::Stop { reason } =
            self.deps.control.check(role, RiskTier::R0).await?
        {
            return self.hold(c, &reason, None).await;
        }
        let req = AiRequest {
            messages,
            tools: c.tools.clone(),
        };
        let step_no = self
            .deps
            .journal
            .begin(
                &c.lease,
                StepKind::Model,
                &serde_json::to_value(&req)?,
                Provenance::Internal,
            )
            .await?;

        let spend = self.deps.budgets.spend_lock().await;
        let run = self
            .deps
            .runs
            .get(&c.run.id)
            .await?
            .context("run not found")?;
        let estimate = self.deps.cost.estimate();
        if let BudgetDecision::Deny { scope } =
            self.deps.budgets.preflight(&run, role, estimate).await?
        {
            drop(spend);
            tracing::info!(run_id = run.id.0, ?scope, "model step over budget");
            return self
                .fail_then_end(c, step_no, OVER_BUDGET, RunStatus::OverBudget)
                .await;
        }
        let resp = match c.sender.complete(req, redactor).await {
            Ok(resp) => resp,
            Err(e) => {
                drop(spend);
                tracing::warn!(run_id = run.id.0, error = %e, "every provider failed");
                return self
                    .fail_then_end(c, step_no, PROVIDER_FAILED, RunStatus::Failed)
                    .await;
            }
        };
        let (usd_micros, rial) = self.deps.cost.charge(resp.usage.as_ref());
        // Never retried: it can fail after the spend is stored.
        let recorded = self
            .deps
            .budgets
            .record(&run.id, role, usd_micros, rial)
            .await;
        drop(spend);
        recorded?;

        let attrs = gen_ai_attrs(resp.usage.as_ref());
        let mut said = Message::assistant(&resp.content);
        said.tool_calls = resp.tool_calls;
        let output = serde_json::to_value(&said)?;
        self.finish(c, step_no, output, usd_micros, attrs).await
    }

    /// One tool call: kill switch at the tool's configured tier, then the
    /// gate. `approval` is the decided approval the run was parked on.
    async fn tool_step(
        &self,
        c: &Claimed,
        call: &ToolCall,
        approval: Option<&str>,
    ) -> anyhow::Result<Flow> {
        let command = command_name(&call.name);
        // An untiered tool is denied by the gate; the switch treats it as R4.
        let tier = c
            .cfg
            .policy
            .tiers
            .get(&command)
            .copied()
            .unwrap_or(RiskTier::R4);
        if let ControlDecision::Stop { reason } = self.deps.control.check(&c.run.role, tier).await?
        {
            return self.hold(c, &reason, approval).await;
        }
        let decision = gate(&c.cfg, &c.run.role, &command);
        let input = tool_input(&call.arguments);
        let step_input = json!({
            "call_id": call.id,
            "tool": command,
            "input": input.clone().unwrap_or_else(|| Value::String(call.arguments.clone())),
        });
        let step_no = self
            .deps
            .journal
            .begin(&c.lease, StepKind::Tool, &step_input, Provenance::Untrusted)
            .await?;
        match (decision, input) {
            (GateDecision::Deny { .. }, _) => self.fail(c, step_no, DENIED).await,
            (_, None) => self.fail(c, step_no, BAD_ARGUMENTS).await,
            (GateDecision::Run, Some(input)) => self.execute(c, step_no, &command, input).await,
            (GateDecision::NeedsApproval, Some(input)) => match approval {
                Some(id) => self.resume_approval(c, step_no, &command, input, id).await,
                None => self.request_approval(c, &command, &input).await,
            },
        }
    }

    /// Runs the command once under the step's effect key.
    async fn execute(
        &self,
        c: &Claimed,
        step_no: i64,
        command: &str,
        input: Value,
    ) -> anyhow::Result<Flow> {
        let d = &self.deps;
        let output = match run_tool(
            &d.pool,
            &d.commands,
            &c.ctx,
            &c.lease,
            step_no,
            command,
            input,
        )
        .await
        {
            Ok(ToolOutcome::Ran(v)) => json!({ "result": v }),
            Ok(ToolOutcome::AlreadyApplied) => {
                json!({ "note": "this action was already done; it was not repeated" })
            }
            Err(CommandError::Forbidden { reason }) if reason == LEASE_LOST => {
                return Ok(Flow::Halt);
            }
            Err(e) => {
                tracing::warn!(run_id = c.run.id.0, command, error = %e, "tool failed");
                return self.fail(c, step_no, e.code()).await;
            }
        };
        self.finish(c, step_no, output, 0, json!({})).await
    }

    /// Queues the call for a human and parks the run on it. The tool step
    /// stays `started` until the decision.
    async fn request_approval(
        &self,
        c: &Claimed,
        command: &str,
        input: &Value,
    ) -> anyhow::Result<Flow> {
        let summary = format!("Agent `{}` asks to run `{command}`.", c.run.role);
        let requested = self
            .deps
            .approvals
            .request(
                &c.ctx,
                &c.run.id,
                command,
                input,
                &summary,
                Provenance::Untrusted,
            )
            .await;
        match requested {
            Ok(id) => {
                let on = format!("{APPROVAL_PREFIX}{id}");
                self.set(c, RunStatus::Parked, None, Some(&on)).await?;
            }
            Err(e) if matches!(e.downcast_ref(), Some(ApprovalError::QueueFull)) => {
                let wake = self.deps.clock.now() + Duration::minutes(QUEUE_FULL_RETRY_MINS);
                self.set(c, RunStatus::Waiting, Some(wake), None).await?;
            }
            Err(e) => return Err(e),
        }
        Ok(Flow::Halt)
    }

    /// The run was re-queued on a decided approval: run the tool only if it
    /// was approved and its content is exactly what was approved.
    async fn resume_approval(
        &self,
        c: &Claimed,
        step_no: i64,
        command: &str,
        input: Value,
        id: &str,
    ) -> anyhow::Result<Flow> {
        let approvals = &self.deps.approvals;
        match approvals.status(id).await? {
            ApprovalStatus::Pending => {
                let on = format!("{APPROVAL_PREFIX}{id}");
                self.set(c, RunStatus::Parked, None, Some(&on)).await?;
                Ok(Flow::Halt)
            }
            ApprovalStatus::Rejected => self.fail(c, step_no, REJECTED).await,
            ApprovalStatus::Approved => {
                if approvals.check_unchanged(id, command, &input).await? {
                    self.execute(c, step_no, command, input).await
                } else {
                    self.fail(c, step_no, CHANGED).await
                }
            }
        }
    }

    /// A control switch stopped the step: re-check later, keeping any
    /// approval the run was parked on.
    async fn hold(
        &self,
        c: &Claimed,
        reason: &str,
        approval: Option<&str>,
    ) -> anyhow::Result<Flow> {
        tracing::info!(run_id = c.run.id.0, reason, "step held");
        let wake = self.deps.clock.now() + Duration::seconds(HELD_RECHECK_SECS);
        let on = approval.map(|id| format!("{APPROVAL_PREFIX}{id}"));
        self.set(c, RunStatus::Waiting, Some(wake), on.as_deref())
            .await?;
        Ok(Flow::Halt)
    }

    async fn finish(
        &self,
        c: &Claimed,
        step_no: i64,
        output: Value,
        cost_usd_micros: i64,
        attrs: Value,
    ) -> anyhow::Result<Flow> {
        let done = self
            .deps
            .journal
            .finish(&c.lease, step_no, output, cost_usd_micros, attrs)
            .await?;
        Ok(if done { Flow::Next } else { Flow::Halt })
    }

    async fn fail(&self, c: &Claimed, step_no: i64, kind: &str) -> anyhow::Result<Flow> {
        let failed = self.deps.journal.fail(&c.lease, step_no, kind).await?;
        Ok(if failed { Flow::Next } else { Flow::Halt })
    }

    async fn fail_then_end(
        &self,
        c: &Claimed,
        step_no: i64,
        kind: &str,
        status: RunStatus,
    ) -> anyhow::Result<Flow> {
        match self.fail(c, step_no, kind).await? {
            Flow::Next => self.end(c, status).await,
            Flow::Halt => Ok(Flow::Halt),
        }
    }

    async fn end(&self, c: &Claimed, status: RunStatus) -> anyhow::Result<Flow> {
        self.set(c, status, None, None).await?;
        Ok(Flow::Halt)
    }

    /// `set_status` through the lease; false when the lease is gone.
    async fn set(
        &self,
        c: &Claimed,
        status: RunStatus,
        wake_at: Option<chrono::DateTime<chrono::Utc>>,
        parked_on: Option<&str>,
    ) -> anyhow::Result<bool> {
        self.deps
            .runs
            .set_status(&c.lease, status, wake_at, parked_on)
            .await
    }
}

/// Rebuilds the conversation from the journal: the prompt, then every
/// finished model reply and every settled tool result, in step order.
fn replay(steps: &[StepRecord], c: &Claimed) -> anyhow::Result<Replay> {
    let mut messages = vec![
        Message::system(&system_prompt(&c.run.role)),
        Message::user(&c.prompt),
    ];
    let mut pending = VecDeque::new();
    let mut model_turns = 0;
    let mut answered = false;
    for s in steps {
        match (s.kind, s.status) {
            (StepKind::Model, StepStatus::Done) => {
                let said: Message = serde_json::from_value(
                    s.output
                        .clone()
                        .context("finished model step has no output")?,
                )?;
                pending = said.tool_calls.iter().cloned().collect();
                answered = pending.is_empty();
                model_turns += 1;
                messages.push(said);
            }
            (StepKind::Tool, StepStatus::Done | StepStatus::Failed) => {
                let call = pending
                    .pop_front()
                    .context("tool step without a pending tool call")?;
                let result = tool_result(s, &call, c);
                messages.push(Message::tool(&call.id, &result));
            }
            // A model call cut off before `finish` is begun again with the
            // same request; an open tool step is the front pending call.
            _ => {}
        }
    }
    let open_tool_step = steps
        .last()
        .is_some_and(|s| s.kind == StepKind::Tool && s.status == StepStatus::Started);
    Ok(Replay {
        messages,
        pending,
        model_turns,
        open_tool_step,
        answered,
    })
}

/// What the model is told about a settled tool step.
fn tool_result(s: &StepRecord, call: &ToolCall, c: &Claimed) -> String {
    if s.status == StepStatus::Done {
        return s.output.as_ref().map(Value::to_string).unwrap_or_default();
    }
    let error = match s.attrs["error.type"].as_str().unwrap_or("internal") {
        DENIED => match gate(&c.cfg, &c.run.role, &command_name(&call.name)) {
            GateDecision::Deny { reason } => format!("denied by policy: {reason}"),
            _ => "denied by policy".to_owned(),
        },
        REJECTED => "a human rejected this action; it was not run".to_owned(),
        CHANGED => {
            "refused: the action's content changed after it was approved; it was not run".to_owned()
        }
        BAD_ARGUMENTS => "arguments must be a JSON object".to_owned(),
        code => format!("the tool failed: {code}"),
    };
    json!({ "error": error }).to_string()
}

/// The model's raw arguments as a JSON object, or `None`.
fn tool_input(raw: &str) -> Option<Value> {
    if raw.trim().is_empty() {
        return Some(json!({}));
    }
    match serde_json::from_str(raw) {
        Ok(v @ Value::Object(_)) => Some(v),
        _ => None,
    }
}

fn system_prompt(role: &str) -> String {
    format!(
        "You are the `{role}` agent. Act only through the tools you are given. \
         When the task is done, give your final answer without calling a tool."
    )
}

/// OTel GenAI attributes of a model step. Never prompt or reply text.
fn gen_ai_attrs(usage: Option<&AiUsage>) -> Value {
    match usage {
        Some(u) => json!({
            "gen_ai.system": u.provider,
            "gen_ai.response.model": u.model,
            "gen_ai.usage.input_tokens": u.prompt_tokens,
            "gen_ai.usage.output_tokens": u.completion_tokens,
        }),
        None => json!({}),
    }
}
