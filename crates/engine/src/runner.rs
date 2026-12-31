//! The runner: claims due runs and drives each one, step by step, through
//! model calls and tool calls, with governance before every step (spec §5.6:
//! kill switch, then budget, then risk tier).
//!
//! The journal is the only memory of a run. Every pass rebuilds the
//! conversation from the journal and picks the next step from it, so a run
//! resumed after a crash, a pause or an approval continues exactly where its
//! journal stops. Tool effects are exactly-once through `run_tool`'s effect key.
//! A crash between a model call's `record` and its `finish` makes the resumed
//! run call (and pay for) that model step again: both calls really happened.

use crate::alert::{Alert, AlertSink};
use crate::approval::{ApprovalError, ApprovalStore};
use crate::budget::{BudgetDecision, BudgetGuard};
use crate::config::{
    Budgets, ConfigHash, ConfigStore, EngineConfig, Nodes, PolicyFile, RiskTier, Routing,
};
use crate::control::{Control, ControlDecision};
use crate::credit::CostModel;
use crate::gateway::Gateway;
use crate::identity::{role_actor_with, tool_autonomy, tool_permissions};
use crate::journal::{Journal, Provenance, StepKind, ToolOutcome, effect_key, run_tool};
use crate::park::ApprovalStatus;
use crate::policy::{GateDecision, floored_tier, gate};
use crate::run::{Lease, RUN_KIND, RunRow, RunStatus, RunStore};
use crate::workflow::{FixedStep, WorkflowStore};
use anyhow::Context as _;
use chrono::Duration;
use karb_core::auth::{self, Actor};
use karb_core::capability::{
    AiCall, AiGate, AiGateError, AiRequest, CapabilityError, Message, Redactor, ToolCall, ToolSpec,
};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, CommandError, Commands};
use karb_core::command_tools::{command_name, command_tools};
use karb_core::ctx::Ctx;
use karb_core::ids::IdGen;
use karb_core::wallet::WalletError;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::collections::BTreeMap;
use std::sync::Arc;

mod kind;
mod replay;

pub use kind::{Ending, Halted, RunKind};
use replay::{
    BAD_ARGUMENTS, CHANGED, DENIED, EXPIRED, INSUFFICIENT_FUNDS, OVER_BUDGET, PROVIDER_FAILED,
    PROVIDER_UNAVAILABLE, REJECTED, TOOL_ERROR, gen_ai_attrs, replay, tool_input,
};

/// A step held by a control switch is re-checked after this long.
const HELD_RECHECK_SECS: i64 = 60;
/// A full approval queue is retried after this long.
const QUEUE_FULL_RETRY_MINS: i64 = 5;

/// What the model is told when the effect had already happened.
fn already_done() -> Value {
    json!({ "note": "this action was already done; it was not repeated" })
}

/// How the site's own switch for AI ends an inline run.
fn switched_off(e: &AiGateError) -> Halted {
    match e {
        AiGateError::NoLocalModel => Halted::NoLocalModel,
        _ => Halted::AiOff,
    }
}

/// What `run_tool` returns when the lease fence fails.
const LEASE_LOST: &str = "lease lost";
const APPROVAL_PREFIX: &str = "approval:";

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
    /// The human whose permissions bound the agent of a run that has no
    /// owner of its own. A run a workflow started acts for its own owner.
    pub owner: Actor,
    pub clock: Arc<dyn Clock>,
    pub ids: Arc<dyn IdGen>,
    pub sink: Arc<dyn AlertSink>,
    /// For `run_tool`'s applied and fence checks.
    pub pool: SqlitePool,
    pub cost: Arc<dyn CostModel>,
    /// The one door for a model call (the site's switch, the wallet, the
    /// telemetry row); each run reaches it over its own provider route.
    pub gate: AiGate,
}

pub struct Runner {
    deps: EngineDeps,
    /// Command name -> required permission, computed once.
    tool_perms: BTreeMap<String, String>,
    /// Command name -> kernel autonomy, computed once: the gate's floor.
    autonomy: Arc<BTreeMap<String, Autonomy>>,
    /// `engine_run.kind` -> what runs that kind. [`RUN_KIND`] has no entry.
    kinds: BTreeMap<&'static str, Arc<dyn RunKind>>,
}

/// Whether to keep working on the run after a step.
enum Flow {
    Next,
    /// The run left `running`, or the lease is gone: touch nothing more.
    Halt,
    /// As `Halt`, with an outcome an inline caller is told.
    Stop(Halted),
}

/// One claimed run and what stays fixed while this worker holds it.
struct Claimed {
    lease: Lease,
    run: RunRow,
    /// `None` for a rule: a workflow with no model step.
    prompt: Option<String>,
    /// The run's fixed steps, in order, with their inputs filled in.
    fixed: Vec<FixedStep>,
    /// The config the run was pinned to.
    cfg: EngineConfig,
    /// The role's agent actor, with the injected clock and ids.
    ctx: Ctx,
    /// The gate over the providers this run is routed to; `None` for a
    /// rule, which calls no model.
    gate: Option<AiGate>,
    /// The tools the run may use, fixed at claim time: its fixed steps' and
    /// the model's.
    tools: Vec<ToolSpec>,
    /// The tools of the model step, offered to the model. A call of the
    /// model outside them is denied.
    model_tools: Vec<ToolSpec>,
    /// Command name -> kernel autonomy: the gate's floor.
    autonomy: Arc<BTreeMap<String, Autonomy>>,
    /// `None` for a workflow or agent run.
    kind: Option<Arc<dyn RunKind>>,
    /// The kind's messages before the run's own steps.
    opening: Option<Vec<Message>>,
}

impl Claimed {
    fn interactive(&self) -> bool {
        self.kind.as_ref().is_some_and(|k| k.interactive())
    }

    /// Whether the engine's money limits hold this run.
    fn capped(&self) -> bool {
        self.kind.as_ref().is_none_or(|k| k.capped())
    }

    /// Whether `command` is offered to this step: a fixed step's among the
    /// run's tools, a model call's among the model step's.
    fn offered(&self, command: &str, fixed: bool) -> bool {
        let tools = if fixed {
            &self.tools
        } else {
            &self.model_tools
        };
        tools.iter().any(|t| command_name(&t.name) == command)
    }

    /// The gate's decision for one of the run's tool calls, with the kernel
    /// autonomy as the floor. A tool the model was not offered (say, the
    /// owner lacks its permission) is denied outright: the role's
    /// allow-list alone must never reach the approval queue.
    fn gate(&self, command: &str, fixed: bool) -> GateDecision {
        if !self.offered(command, fixed) {
            return GateDecision::Deny {
                reason: format!("tool `{command}` was not offered to this run"),
            };
        }
        gate(
            &self.cfg,
            &self.run.role,
            command,
            self.autonomy.get(command).copied(),
        )
    }
}

/// A config that allows nothing, for settling a run whose own is gone.
fn nothing() -> EngineConfig {
    EngineConfig {
        agents: BTreeMap::new(),
        routing: Routing {
            classes: BTreeMap::new(),
        },
        budgets: Budgets::default(),
        policy: PolicyFile {
            tiers: BTreeMap::new(),
            outbound_tools: Default::default(),
            internal_writes: Default::default(),
        },
        nodes: Nodes {
            this_node: String::new(),
            roles: BTreeMap::new(),
        },
        workflows: BTreeMap::new(),
        prompts: BTreeMap::new(),
    }
}

/// What a run does: its prompt, when it has a model step, and its fixed
/// steps. A workflow's run reads both from its pinned config, so a change to
/// the folder never changes a run that exists. Any other run has only the
/// string `prompt` of its input.
fn plan(
    cfg: &EngineConfig,
    run: &RunRow,
) -> Result<(Option<String>, Vec<FixedStep>), &'static str> {
    let Some(name) = &run.workflow else {
        let prompt = run.input.get("prompt").and_then(Value::as_str);
        return match prompt {
            Some(prompt) => Ok((Some(prompt.to_owned()), Vec::new())),
            None => Err("run input has no string prompt"),
        };
    };
    let def = cfg
        .workflows
        .get(name)
        .ok_or("workflow not in the pinned config")?;
    let fixed = def
        .fixed_steps(run.input.get("input").unwrap_or(&Value::Null))
        .ok_or("run input lacks a value a fixed step reads")?;
    let prompt = match def.prompt() {
        None => None,
        Some(name) => Some(
            cfg.prompts
                .get(name)
                .ok_or("prompt not in the pinned config")?
                .clone(),
        ),
    };
    Ok((prompt, fixed))
}

impl Runner {
    pub fn new(deps: EngineDeps) -> Runner {
        let tool_perms = tool_permissions(&deps.commands);
        let autonomy = Arc::new(tool_autonomy(&deps.commands));
        Runner {
            deps,
            tool_perms,
            autonomy,
            kinds: BTreeMap::new(),
        }
    }

    /// Adds what works the runs whose `engine_run.kind` is `kind_name`.
    pub fn with_kind(mut self, kind_name: &'static str, kind: Arc<dyn RunKind>) -> Runner {
        self.kinds.insert(kind_name, kind);
        self
    }

    /// Works a run the caller holds until it leaves `running`, and says how
    /// it ended. An error leaves the run as it is (`running`, to be resumed
    /// once the lease lapses), except for a run that could not start, asked
    /// for an approval, or whose model answer is not used, which has already
    /// ended. The lease is renewed for as long as the run is worked, so a
    /// long model call or settle step is never taken for a run that was
    /// cut off.
    pub async fn work_inline(&self, lease: Lease) -> anyhow::Result<Halted> {
        let held = lease.clone();
        self.deps
            .runs
            .keep_leased(&held, self.work_run(lease))
            .await?
            .context("run stopped without an outcome: it could not start, or its lease is gone")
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

    async fn work_run(&self, lease: Lease) -> anyhow::Result<Option<Halted>> {
        let Some(c) = self.load(lease).await? else {
            return Ok(None);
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
                return Ok(None);
            }
            let r = replay(&self.deps.journal.steps(&c.run.id).await?, &c)?;
            // A parked approval belongs to the open tool step. Once that step
            // is settled it is cleared, before any new step begins.
            if approval.is_some() && !r.open_tool_step {
                if !self.set(&c, RunStatus::Running, None, None).await? {
                    return Ok(None);
                }
                approval = None;
            }
            let flow = if let Some(status) = r.ends {
                self.end(&c, status).await?
            } else if let Some(call) = r.pending.front() {
                self.tool_step(&c, call, approval.as_deref(), r.fixed)
                    .await?
            } else if r.answered || r.model_turns >= c.run.max_turns {
                let end = if r.answered {
                    Ending::Answered
                } else {
                    tracing::warn!(run_id = c.run.id.0, "run used all its turns");
                    Ending::OutOfTurns
                };
                match &c.kind {
                    Some(kind) => {
                        let said = &r.messages[c.opening.as_ref().map_or(0, Vec::len)..];
                        self.settle_step(&c, kind.as_ref(), r.settled, r.settling, end, said)
                            .await?
                    }
                    None if r.answered => self.end(&c, RunStatus::Done).await?,
                    None => self.end(&c, RunStatus::Failed).await?,
                }
            } else {
                self.model_step(&c, r.messages, &mut redactor).await?
            };
            match flow {
                Flow::Next => {}
                Flow::Halt => return Ok(None),
                Flow::Stop(halted) => return Ok(Some(halted)),
            }
        }
    }

    /// Loads the run and its pinned config. A run that cannot start ends
    /// `Failed`: config missing, role unknown, no prompt and no fixed step,
    /// no route for the role's model class, or an owner who no longer
    /// exists. A run whose workflow has been turned off ends `Cancelled`.
    async fn load(&self, lease: Lease) -> anyhow::Result<Option<Claimed>> {
        let run = self
            .deps
            .runs
            .get(&lease.run_id)
            .await?
            .context("claimed run not found")?;
        let kind = match run.kind.as_str() {
            RUN_KIND => None,
            // Left as it is: another build of the engine may know the kind.
            other => Some(
                self.kinds
                    .get(other)
                    .cloned()
                    .context("no handler for the run's kind")?,
            ),
        };
        let cfg = self
            .deps
            .configs
            .get(&ConfigHash(run.config_hash.clone()))
            .await?;
        let plan = match &cfg {
            None => Err("pinned config not found"),
            Some(cfg) if !cfg.agents.contains_key(&run.role) => Err("unknown role"),
            // A run of a kind is told what to do by its opening.
            Some(cfg) => match &kind {
                Some(_) => Ok((None, Vec::new())),
                None => plan(cfg, &run),
            },
        };
        // The person the run acts for, with the permissions they hold now.
        let owner = match &run.owner_sub {
            None => Some(self.deps.owner.clone()),
            Some(sub) => auth::user_by_id(&self.deps.pool, sub).await?,
        };
        let plan = match (plan, &owner) {
            (Ok(_), None) => Err("owner not found"),
            (plan, _) => plan,
        };
        let on = match &run.workflow {
            None => true,
            Some(name) => {
                WorkflowStore::new(self.deps.pool.clone(), self.deps.clock.clone())
                    .lends(name, run.owner_sub.as_deref())
                    .await?
            }
        };
        // Routed by the run's pinned config; the guarded providers (and their
        // breakers) are the gateway's shared ones. A rule needs no route.
        let sender = cfg.as_ref().and_then(|cfg| {
            let agent = cfg.agents.get(&run.role)?;
            self.deps
                .gateway
                .sender_with(&cfg.routing, &agent.model_class)
        });
        let own_gate = kind.as_ref().and_then(|k| k.gate());
        let asks_model = kind.is_some() || matches!(&plan, Ok((Some(_), _)));
        let stop = match (&plan, on) {
            (Err(why), _) => Some((*why, RunStatus::Failed)),
            (Ok(_), false) => Some((
                "its workflow is off or has another owner",
                RunStatus::Cancelled,
            )),
            (Ok(_), true) if asks_model && own_gate.is_none() && sender.is_none() => Some((
                "no provider route for the role's model class",
                RunStatus::Failed,
            )),
            _ => None,
        };
        // A settle step that was begun may have filed already: whatever has
        // since gone, the run is finished, not failed, since failing it would
        // free its key over those effects. Settling calls no model. A person
        // who has been removed is the exception: nothing more is filed for
        // them, and nobody is left to send their message again.
        let settling = kind.is_some()
            && owner.is_some()
            && self
                .deps
                .journal
                .steps(&run.id)
                .await?
                .last()
                .is_some_and(|s| s.kind == StepKind::Handoff);
        let (cfg, plan, owner, stop) = match settling {
            true => (
                Some(cfg.unwrap_or_else(nothing)),
                Ok((None, Vec::new())),
                owner,
                None,
            ),
            false => (cfg, plan, owner, stop),
        };
        let (Some(cfg), Ok((prompt, fixed)), Some(owner), None) = (cfg, plan, owner, stop) else {
            let (why, status) = stop.unwrap_or(("run cannot start", RunStatus::Failed));
            tracing::warn!(run_id = run.id.0, why, "run cannot start");
            self.deps
                .runs
                .set_status(&lease, status, None, None)
                .await?;
            return Ok(None);
        };
        let ctx = Ctx {
            lang: None,
            actor: role_actor_with(
                &owner,
                &cfg,
                &run.role,
                &self.tool_perms,
                &kind.as_ref().map(|k| k.grants()).unwrap_or_default(),
            ),
            clock: self.deps.clock.clone(),
            ids: self.deps.ids.clone(),
            // What the run writes outside a tool's effect (an approval it
            // asks for, a wallet hold) names its owner too.
            cause: run
                .owner_sub
                .as_ref()
                .map(|owner| format!("engine:{}:for:{owner}", run.id.0)),
        };
        let (tools, opening) = match &kind {
            Some(kind) => (
                kind.tools(&ctx, &run).await?,
                Some(kind.opening(&run).await?),
            ),
            // The role's tools that the gate does not deny, named as core
            // names them.
            None => {
                let tools = command_tools(&self.deps.commands.list_for(&ctx.actor))
                    .into_iter()
                    .filter(|t| {
                        !matches!(
                            {
                                let name = command_name(&t.name);
                                gate(&cfg, &run.role, &name, self.autonomy.get(&name).copied())
                            },
                            GateDecision::Deny { .. }
                        )
                    })
                    .collect();
                (tools, None)
            }
        };
        // A workflow's model step is offered its own tools only; any other
        // run's model step has all the run's.
        // A workflow the config no longer holds is offered nothing.
        let model_tools = match run.workflow.as_ref().map(|w| cfg.workflows.get(w)) {
            Some(None) => Vec::new(),
            Some(Some(def)) => {
                let role = cfg.agents.get(&run.role).map(|a| a.tools.as_slice());
                let named = def.model_tools(role.unwrap_or_default());
                tools
                    .iter()
                    .filter(|t| named.contains(&command_name(&t.name)))
                    .cloned()
                    .collect()
            }
            None => tools.clone(),
        };
        Ok(Some(Claimed {
            model_tools,
            lease,
            gate: own_gate.or_else(|| {
                sender
                    .filter(|_| asks_model)
                    .map(|route| self.deps.gate.over(route))
            }),
            kind,
            opening,
            prompt,
            fixed,
            run,
            cfg,
            ctx,
            tools,
            autonomy: self.autonomy.clone(),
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
        // `load` gives every run with a prompt a route, and so a gate.
        let ai = c.gate.as_ref().context("run has no model route")?;
        // The site's own switch for AI: a run waits while it says no, as it
        // does for a control switch.
        match ai.check().await {
            Ok(()) => {}
            Err(e @ (AiGateError::Off | AiGateError::NoLocalModel)) => {
                if c.interactive() {
                    return self.stop(c, RunStatus::Failed, switched_off(&e)).await;
                }
                return self.hold(c, &e.to_string(), None).await;
            }
            Err(e) => return Err(anyhow::Error::new(e).context("asking the ai gate")),
        }
        let req = AiRequest {
            messages,
            tools: c.model_tools.clone(),
            ..Default::default()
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

        let spend = match c.capped() {
            true => Some(self.deps.budgets.spend_lock().await),
            false => None,
        };
        let run = self
            .deps
            .runs
            .get(&c.run.id)
            .await?
            .context("run not found")?;
        // The wait for the lock can outlast the lease: never pay for a call
        // on a run another worker now owns.
        if run.status != RunStatus::Running || run.lease_token != c.lease.token {
            drop(spend);
            return Ok(Flow::Halt);
        }
        let estimate = self.deps.cost.estimate();
        if c.capped()
            && let BudgetDecision::Deny { scope } =
                self.deps.budgets.preflight(&run, role, estimate).await?
        {
            drop(spend);
            tracing::info!(run_id = run.id.0, ?scope, "model step over budget");
            return self
                .fail_then_stop(
                    c,
                    step_no,
                    OVER_BUDGET,
                    RunStatus::OverBudget,
                    Halted::OverBudget,
                )
                .await;
        }
        // The gate pays for the call from the wallet (FD-20) and writes its
        // telemetry row. A crashed step resumes with the same step number,
        // so its retry is a new call of the same turn: what the crash left
        // held is released first (that money must not block the retry), and
        // the call takes the turn's next number. The spend lock is held, so
        // no call of this step is in flight. A run the limits leave alone
        // takes no lock and relies on its lease alone.
        let turn_ref = effect_key(&run.id, step_no);
        ai.release_open(&c.ctx, &turn_ref).await?;
        let call = AiCall {
            request: req,
            call_index: ai.next_index(&turn_ref).await?,
            turn_ref,
            conversation_id: match &c.kind {
                Some(kind) => kind.conversation_id(&run),
                None => run.id.0.clone(),
            },
            // The person the run acts for; a run with no owner of its own
            // acts for the engine's.
            owner: run
                .owner_sub
                .clone()
                .unwrap_or_else(|| self.deps.owner.sub.clone()),
        };
        let resp = match ai.call(&c.ctx, call, redactor).await {
            Ok(resp) => resp,
            // The call happened and was paid for: a failed capture must not
            // fail the step, or the step would be redone and the provider
            // paid twice.
            // A request is not redone, so its answer is not used.
            Err(AiGateError::NotCaptured { error, .. }) if c.interactive() => {
                drop(spend);
                self.fail_then_stop(
                    c,
                    step_no,
                    PROVIDER_FAILED,
                    RunStatus::Failed,
                    Halted::Unavailable,
                )
                .await?;
                return Err(anyhow::Error::new(error).context("the model call was not charged"));
            }
            Err(AiGateError::NotCaptured { response, error }) => {
                tracing::warn!(run_id = run.id.0, error = %error, "wallet capture failed after a model call");
                *response
            }
            Err(AiGateError::Wallet(WalletError::InsufficientFunds {
                needed_rial,
                available_rial,
            })) => {
                drop(spend);
                tracing::info!(
                    run_id = run.id.0,
                    "model step: wallet cannot cover the call"
                );
                // A person is waiting and is told; no alert for them.
                if !c.interactive() {
                    self.deps
                        .sink
                        .send(Alert::WalletShort {
                            needed_rial,
                            available_rial,
                        })
                        .await;
                }
                return self
                    .fail_then_stop(
                        c,
                        step_no,
                        INSUFFICIENT_FUNDS,
                        RunStatus::OverBudget,
                        Halted::InsufficientFunds {
                            needed_rial,
                            available_rial,
                        },
                    )
                    .await;
            }
            // Only a chat turn carries pictures, and a person is waiting.
            Err(AiGateError::PictureUnreadable) => {
                drop(spend);
                return self
                    .fail_then_stop(
                        c,
                        step_no,
                        PROVIDER_FAILED,
                        RunStatus::Failed,
                        Halted::PictureUnreadable,
                    )
                    .await;
            }
            Err(AiGateError::Provider(e)) => {
                drop(spend);
                return self
                    .provider_failed(c, step_no, e, Halted::Unavailable)
                    .await;
            }
            // The switch moved between the check above and the call: wait,
            // as for a provider that is down.
            Err(e @ (AiGateError::Off | AiGateError::NoLocalModel)) => {
                drop(spend);
                let halted = switched_off(&e);
                return self
                    .provider_failed(
                        c,
                        step_no,
                        CapabilityError::Unavailable(e.to_string()),
                        halted,
                    )
                    .await;
            }
            Err(e) => {
                return Err(anyhow::Error::new(e).context("a model call through the ai gate"));
            }
        };
        let (usd_micros, rial) = self.deps.cost.charge(resp.usage.as_ref());
        // Never retried: it can fail after the spend is stored. What the
        // limits leave alone does not count towards them either.
        let recorded = match c.capped() {
            true => {
                self.deps
                    .budgets
                    .record(&run.id, role, usd_micros, rial)
                    .await
            }
            false => Ok(()),
        };
        drop(spend);
        recorded?;

        let attrs = gen_ai_attrs(resp.usage.as_ref());
        let mut said = Message::assistant(&resp.content);
        said.tool_calls = resp.tool_calls;
        let output = serde_json::to_value(&said)?;
        self.finish(c, step_no, output, usd_micros, attrs).await
    }

    /// One tool call: a step resuming on an approved approval finishes from
    /// the approver's stored result, since the action already happened; a
    /// tool the model was not offered is denied outright; otherwise kill
    /// switch at the tool's governed tier (config tier floored by the
    /// kernel), then the gate. `approval` is the decided approval the run
    /// was parked on. `fixed` marks a fixed step of the run: it passes the
    /// same switch, gate, effect key and approval path as a model's call.
    /// It is recorded as the run's own (`Provenance::Internal`) unless its
    /// input holds a value from the run's input, which the caller chose.
    async fn tool_step(
        &self,
        c: &Claimed,
        call: &ToolCall,
        approval: Option<&str>,
        fixed: bool,
    ) -> anyhow::Result<Flow> {
        let literal = fixed
            && c.fixed
                .iter()
                .enumerate()
                .any(|(i, f)| call.id == format!("fixed:{i}") && !f.filled);
        let provenance = if literal {
            Provenance::Internal
        } else {
            Provenance::Untrusted
        };
        let command = command_name(&call.name);
        // An approved action already ran as its approver: the step is
        // finished from what it stored, even when the tool is no longer
        // offered (the owner lost its permission after the decision), so the
        // model is never told an action was denied when it happened. A
        // pending, rejected or expired approval is not let through here.
        let decided = match approval {
            Some(id) => Some(self.settled_status(c, id).await?),
            None => None,
        };
        let approved = decided == Some(ApprovalStatus::Approved);
        // A tool that was not offered is denied before anything else: no
        // hold, no approval, no command.
        let offered = c.offered(&command, fixed);
        let input = tool_input(&call.arguments);
        let step_input = json!({
            "call_id": call.id,
            "tool": command,
            "input": input.clone().unwrap_or_else(|| Value::String(call.arguments.clone())),
        });
        // The run's kind answers first: what it reads or drafts sends
        // nothing, so only the pause switches apply (tier R0).
        if let Some(kind) = &c.kind
            && offered
        {
            if let ControlDecision::Stop { reason } =
                self.deps.control.check(&c.run.role, RiskTier::R0).await?
            {
                return self.hold(c, &reason, approval).await;
            }
            let step_no = self
                .deps
                .journal
                .begin(&c.lease, StepKind::Tool, &step_input, provenance)
                .await?;
            let mut earlier = self.deps.journal.steps(&c.run.id).await?;
            earlier.retain(|s| s.step_no < step_no);
            if let Some(output) = kind.handle(&c.ctx, &c.run, call, &earlier).await? {
                // A kind answers a refusal or a failure as `{"error": ..}`. The
                // step is done, the model reads the answer; the mark outlives
                // the output of an ended run.
                let attrs = match output.get("error") {
                    Some(_) => json!({"error.type": TOOL_ERROR}),
                    None => json!({}),
                };
                return self.finish(c, step_no, output, 0, attrs).await;
            }
        }
        // The tier the gate decides on: the config tier, floored by the
        // kernel's autonomy. An untiered or unregistered tool is denied by
        // the gate; the switch treats it as R4.
        let tier = match (c.cfg.policy.tiers.get(&command), c.autonomy.get(&command)) {
            (Some(&tier), Some(&autonomy)) => floored_tier(tier, autonomy),
            _ => RiskTier::R4,
        };
        if (offered || approved)
            && let ControlDecision::Stop { reason } =
                self.deps.control.check(&c.run.role, tier).await?
        {
            return self.hold(c, &reason, approval).await;
        }
        let step_no = self
            .deps
            .journal
            .begin(&c.lease, StepKind::Tool, &step_input, provenance)
            .await?;
        if let (true, Some(id)) = (approved, approval) {
            return match input {
                Some(input) => self.resume_approval(c, step_no, &command, input, id).await,
                None => self.fail(c, step_no, BAD_ARGUMENTS).await,
            };
        }
        // A person's decision is recorded as theirs when only the step's
        // narrowing keeps the run's tool from the model now. A tool the run
        // lost altogether stays "denied".
        if c.offered(&command, true) && !c.offered(&command, fixed) {
            match decided {
                Some(ApprovalStatus::Rejected) => return self.fail(c, step_no, REJECTED).await,
                Some(ApprovalStatus::Expired) => return self.fail(c, step_no, EXPIRED).await,
                _ => {}
            }
        }
        match (c.gate(&command, fixed), input) {
            (GateDecision::Deny { .. }, _) => self.fail(c, step_no, DENIED).await,
            (_, None) => self.fail(c, step_no, BAD_ARGUMENTS).await,
            (GateDecision::Run, Some(input)) => self.execute(c, step_no, &command, input).await,
            // Nobody waits for a person inside a request.
            (GateDecision::NeedsApproval, Some(_)) if c.interactive() => {
                self.fail(c, step_no, DENIED).await?;
                self.end(c, RunStatus::Failed).await?;
                anyhow::bail!("tool `{command}` needs an approval, which this run cannot wait for")
            }
            (GateDecision::NeedsApproval, Some(input)) => match approval {
                Some(id) => self.resume_approval(c, step_no, &command, input, id).await,
                None => {
                    self.request_approval(c, step_no, &command, &input, provenance, fixed)
                        .await
                }
            },
        }
    }

    /// The approval's status, with a due approval settled first: its effect
    /// may have happened.
    async fn settled_status(&self, c: &Claimed, id: &str) -> anyhow::Result<ApprovalStatus> {
        let approvals = &self.deps.approvals;
        Ok(match approvals.status(id).await? {
            ApprovalStatus::Expired => approvals.expire(&c.ctx, id).await?,
            other => other,
        })
    }

    /// The model call failed after failover. A provider-level failure
    /// (`Unavailable`, `Quota`, `Auth`) is an outage the run waits out, for
    /// as long as a breaker stays open; the failed step still uses a turn, so
    /// the retries are bounded by `max_turns`. Any other error ends the run.
    async fn provider_failed(
        &self,
        c: &Claimed,
        step_no: i64,
        e: CapabilityError,
        halted: Halted,
    ) -> anyhow::Result<Flow> {
        tracing::warn!(run_id = c.run.id.0, error = %e, "every provider failed");
        if !matches!(
            e,
            CapabilityError::Unavailable(_) | CapabilityError::Quota | CapabilityError::Auth
        ) {
            let flow = self
                .fail_then_stop(c, step_no, PROVIDER_FAILED, RunStatus::Failed, halted)
                .await?;
            // Not an outage: a waiting person is told it went wrong.
            if c.interactive() {
                return Err(anyhow::Error::new(e).context("the model call failed"));
            }
            return Ok(flow);
        }
        if c.interactive() {
            return self
                .fail_then_stop(c, step_no, PROVIDER_UNAVAILABLE, RunStatus::Failed, halted)
                .await;
        }
        if let Flow::Halt = self.fail(c, step_no, PROVIDER_UNAVAILABLE).await? {
            return Ok(Flow::Halt);
        }
        let wait = Duration::minutes(i64::from(c.cfg.budgets.breaker_open_minutes));
        let wake = self.deps.clock.now() + wait;
        self.set(c, RunStatus::Waiting, Some(wake), None).await?;
        Ok(Flow::Halt)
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
            Ok(ToolOutcome::AlreadyApplied) => already_done(),
            Err(CommandError::Forbidden { reason }) if reason == LEASE_LOST => {
                return Ok(Flow::Halt);
            }
            Err(e) => {
                // The code only: the error text can quote the model's arguments.
                let code = e.code();
                tracing::warn!(run_id = c.run.id.0, step_no, command, code, "tool failed");
                return self.fail(c, step_no, code).await;
            }
        };
        self.finish(c, step_no, output, 0, json!({})).await
    }

    /// Queues the call for a human and parks the run on it. The tool step
    /// stays `started` until the decision.
    async fn request_approval(
        &self,
        c: &Claimed,
        step_no: i64,
        command: &str,
        input: &Value,
        provenance: Provenance,
        fixed: bool,
    ) -> anyhow::Result<Flow> {
        let summary = match &c.run.workflow {
            Some(workflow) if fixed => {
                format!("Workflow `{workflow}` asks to run `{command}`.")
            }
            _ => format!("Agent `{}` asks to run `{command}`.", c.run.role),
        };
        let requested = self
            .deps
            .approvals
            .request(
                &c.ctx, &c.run.id, step_no, command, input, &summary, provenance,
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

    /// The run was re-queued on a decided approval: finish the step from the
    /// approver's stored result, only if the content is exactly what was
    /// approved. The runner never runs an approval-gated command itself.
    async fn resume_approval(
        &self,
        c: &Claimed,
        step_no: i64,
        command: &str,
        input: Value,
        id: &str,
    ) -> anyhow::Result<Flow> {
        let approvals = &self.deps.approvals;
        match self.settled_status(c, id).await? {
            ApprovalStatus::Pending => {
                let on = format!("{APPROVAL_PREFIX}{id}");
                self.set(c, RunStatus::Parked, None, Some(&on)).await?;
                Ok(Flow::Halt)
            }
            ApprovalStatus::Rejected => self.fail(c, step_no, REJECTED).await,
            ApprovalStatus::Expired => self.fail(c, step_no, EXPIRED).await,
            ApprovalStatus::Approved => {
                if !approvals.check_unchanged(id, command, &input).await? {
                    return self.fail(c, step_no, CHANGED).await;
                }
                // The approver already ran the command; the step finishes
                // from what it stored. Nothing is stored when the approval
                // was settled after a crash: the effect happened, its output
                // was never recorded.
                let output = match approvals.result(id).await? {
                    Some(v) if !v.is_null() => json!({ "result": v }),
                    _ => already_done(),
                };
                self.finish(c, step_no, output, 0, json!({})).await
            }
        }
    }

    /// A control switch stopped the step: re-check later, keeping any
    /// approval the run was parked on. An interactive run ends instead.
    async fn hold(
        &self,
        c: &Claimed,
        reason: &str,
        approval: Option<&str>,
    ) -> anyhow::Result<Flow> {
        tracing::info!(run_id = c.run.id.0, reason, "step held");
        if c.interactive() {
            return self.stop(c, RunStatus::Cancelled, Halted::Paused).await;
        }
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

    async fn fail_then_stop(
        &self,
        c: &Claimed,
        step_no: i64,
        kind: &str,
        status: RunStatus,
        halted: Halted,
    ) -> anyhow::Result<Flow> {
        match self.fail(c, step_no, kind).await? {
            Flow::Next => self.stop(c, status, halted).await,
            other => Ok(other),
        }
    }

    /// Ends the run and says why; `Halt` when the lease is gone.
    async fn stop(&self, c: &Claimed, status: RunStatus, halted: Halted) -> anyhow::Result<Flow> {
        Ok(match self.set(c, status, None, None).await? {
            true => Flow::Stop(halted),
            false => Flow::Halt,
        })
    }

    /// Settles a run of a kind, once: a finished settle step (a crash before
    /// the run was marked `done`) is not asked for again. One that was begun
    /// and cut off is finished whatever the switches say: it may have filed
    /// already, and ending the run here would free its key over those effects.
    async fn settle_step(
        &self,
        c: &Claimed,
        kind: &dyn RunKind,
        settled: Option<Value>,
        settling: bool,
        end: Ending,
        said: &[Message],
    ) -> anyhow::Result<Flow> {
        let output = match settled {
            Some(output) => output,
            None => {
                if !settling
                    && let ControlDecision::Stop { reason } =
                        self.deps.control.check(&c.run.role, RiskTier::R0).await?
                {
                    return self.hold(c, &reason, None).await;
                }
                let step_no = self
                    .deps
                    .journal
                    .begin(
                        &c.lease,
                        StepKind::Handoff,
                        &json!({ "settle": end.as_str() }),
                        Provenance::Internal,
                    )
                    .await?;
                let output = kind.settle(&c.ctx, &c.run, step_no, end, said).await?;
                match self
                    .finish(c, step_no, output.clone(), 0, json!({}))
                    .await?
                {
                    Flow::Next => output,
                    other => return Ok(other),
                }
            }
        };
        self.stop(c, RunStatus::Done, Halted::Done(output)).await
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
