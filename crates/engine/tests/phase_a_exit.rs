//! Phase A exit checks (spec §10): the runner drives real stores on a real
//! SQLite pool, with scripted providers and a manual clock.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{
    AiGate, AiProvider, AiRequest, AiResponse, AiSender, AiSettings, AiUsage, CapabilityError,
    FakeAi, Role, ToolCall,
};
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_core::settings::commands::{UpdateSettings, UpdateSettingsInput};
use karb_core::wallet::{self, AiModelPrice, PriceList, WalletCtx};
use karb_engine::agent::telemetry::{self, InvStatus, InvocationFilter};
use karb_engine::credit::{Credit, CreditSource, CreditWatch, ExchangeRate};
use karb_engine::gateway::Jitter;
use karb_engine::{
    AgentDef, Alert, ApprovalStatus, ApprovalStore, BudgetGuard, Budgets, ConfigHash, ConfigStore,
    Control, CostModel, EngineConfig, EngineDeps, EngineGuard, FakeAlertSink, Gateway, GuardLimits,
    Guarded, Journal, NewRun, Nodes, PolicyFile, RiskTier, Routing, RunId, RunStatus, RunStore,
    Runner, Scheduler, StepKind, StepStatus, effect_key, schema,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const CFG: &str = "cfg-1";

struct ManualClock(Mutex<DateTime<Utc>>);

impl ManualClock {
    fn advance(&self, d: Duration) {
        *self.0.lock().unwrap() += d;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// Every model call is estimated and charged at fixed amounts.
struct FlatCost {
    estimate: i64,
    charge: i64,
}

impl CostModel for FlatCost {
    fn estimate(&self) -> i64 {
        self.estimate
    }
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        (self.charge, usage.and_then(|u| u.cost_rial))
    }
}

/// `FakeAi` always says "fake"; routing needs distinct ids.
struct Named(&'static str, Arc<FakeAi>);

#[async_trait]
impl AiProvider for Named {
    fn id(&self) -> &str {
        self.0
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        self.1.complete(req).await
    }
}

#[derive(Deserialize, JsonSchema)]
struct SendIn {
    to: String,
}

/// The R3 outbound action: writes one `test.sent` event in its own
/// transaction (K1), and records the kind of the actor that ran it.
struct TestSend {
    pool: SqlitePool,
    actors: Arc<Mutex<Vec<ActorKind>>>,
}

#[async_trait]
impl Command for TestSend {
    const NAME: &'static str = "test.send";
    const DESCRIPTION: &'static str = "Sends a message outside the company.";
    const PERMISSION: &'static str = "test:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SendIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: SendIn) -> Result<Value, CommandError> {
        self.actors.lock().unwrap().push(ctx.actor.kind);
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "test_message",
                entity_id: &input.to,
                event: "test.sent",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({"sent": true}))
    }
}

#[derive(Deserialize, JsonSchema)]
struct RecordIn {}

/// An R2 tool the agent runs directly: writes one `test.recorded` event in
/// its own transaction (K1). With `crash_once` set it panics after the
/// commit, once.
struct TestRecord {
    pool: SqlitePool,
    crash_once: Arc<AtomicBool>,
}

#[async_trait]
impl Command for TestRecord {
    const NAME: &'static str = "test.record";
    const DESCRIPTION: &'static str = "Records an internal fact.";
    const PERMISSION: &'static str = "test:record";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = RecordIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _input: RecordIn) -> Result<Value, CommandError> {
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "test_record",
                entity_id: "r1",
                event: "test.recorded",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        if self.crash_once.swap(false, Ordering::SeqCst) {
            panic!("simulated crash after the effect committed");
        }
        Ok(json!({"recorded": true}))
    }
}

#[derive(Deserialize, JsonSchema)]
struct NoteIn {}

/// An R1 internal tool. With `pause_on_run` set, a human flips the
/// all-agents pause while it runs.
struct TestNote {
    control: Control,
    human: Ctx,
    pause_on_run: Arc<AtomicBool>,
}

#[async_trait]
impl Command for TestNote {
    const NAME: &'static str = "test.note";
    const DESCRIPTION: &'static str = "Takes an internal note.";
    const PERMISSION: &'static str = "test:note";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = NoteIn;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: NoteIn) -> Result<Value, CommandError> {
        if self.pause_on_run.swap(false, Ordering::SeqCst) {
            self.control.pause_agents(&self.human, true).await?;
        }
        Ok(json!({"noted": true}))
    }
}

fn config() -> EngineConfig {
    EngineConfig {
        agents: [(
            "writer".to_string(),
            AgentDef {
                role: "writer".into(),
                model_class: "chat".into(),
                skills: vec![],
                tools: vec!["test.send".into(), "test.note".into(), "test.record".into()],
                max_turns: 30,
                per_run_usd: 0.3,
                node: "n1".into(),
                reads_untrusted: false,
                reads_sensitive: false,
            },
        )]
        .into(),
        routing: Routing {
            classes: [(
                "chat".to_string(),
                [("n1".to_string(), vec!["p1".to_string(), "p2".to_string()])].into(),
            )]
            .into(),
        },
        budgets: Budgets::default(),
        policy: PolicyFile {
            tiers: [
                ("test.send".to_string(), RiskTier::R3),
                ("test.note".to_string(), RiskTier::R1),
                ("test.record".to_string(), RiskTier::R2),
            ]
            .into(),
            outbound_tools: BTreeSet::new(),
            internal_writes: BTreeSet::new(),
        },
        nodes: Nodes {
            this_node: "n1".into(),
            roles: BTreeMap::new(),
        },
        workflows: BTreeMap::new(),
        prompts: BTreeMap::new(),
    }
}

fn founder() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    }
}

struct T {
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    sink: Arc<FakeAlertSink>,
    deps: EngineDeps,
    runs: RunStore,
    journal: Journal,
    approvals: ApprovalStore,
    proposals: Proposals,
    control: Control,
    sched: Scheduler,
    human: Ctx,
    p1: Arc<FakeAi>,
    p2: Arc<FakeAi>,
    crash_once: Arc<AtomicBool>,
    send_actors: Arc<Mutex<Vec<ActorKind>>>,
    pause_on_run: Arc<AtomicBool>,
}

/// The gate with the site's `ai` setting registered (never saved: online).
/// Each run reaches it over its own provider route.
fn ai_gate(pool: &SqlitePool) -> AiGate {
    let mut registry = karb_core::settings::Registry::new();
    registry.register::<AiSettings>();
    let settings = karb_core::settings::SettingsStore::new(
        pool.clone(),
        Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    AiGate::new(pool.clone(), Arc::new(settings), AiSender::new(vec![]))
}

async fn setup(cost: FlatCost) -> T {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    )));
    let sink = Arc::new(FakeAlertSink::default());
    let human = Ctx {
        lang: None,
        actor: founder(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let cfg = config();
    let configs = ConfigStore::new(pool.clone(), clock.clone());
    configs.pin(&ConfigHash(CFG.into()), &cfg).await.unwrap();

    let runs = RunStore::new(pool.clone(), clock.clone());
    let journal = Journal::new(pool.clone(), clock.clone());
    let proposals = Proposals::new(pool.clone(), clock.clone());
    let control = Control::new(pool.clone(), clock.clone());
    proposals.limit("engine", 20);
    proposals.guard(
        "engine",
        Arc::new(EngineGuard::new(pool.clone(), control.clone())),
    );
    let approvals = ApprovalStore::new(proposals.clone(), pool.clone());
    let budgets = BudgetGuard::new(
        pool.clone(),
        clock.clone(),
        Budgets::default(),
        sink.clone(),
    );

    let (p1, p2) = (Arc::new(FakeAi::default()), Arc::new(FakeAi::default()));
    let jitter: Jitter = Arc::new(|_| std::time::Duration::ZERO);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    for (id, fake) in [("p1", &p1), ("p2", &p2)] {
        let guarded = Guarded::new(
            Arc::new(Named(id, fake.clone())),
            clock.clone(),
            sink.clone(),
            jitter.clone(),
            GuardLimits::from(&cfg.budgets),
        );
        providers.insert(id.into(), Arc::new(guarded));
    }
    let gateway = Arc::new(Gateway::new(cfg.routing.clone(), "n1", providers));

    let crash_once = Arc::new(AtomicBool::new(false));
    let pause_on_run = Arc::new(AtomicBool::new(false));
    let send_actors = Arc::new(Mutex::new(Vec::new()));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TestSend {
        pool: pool.clone(),
        actors: send_actors.clone(),
    });
    commands.register(TestRecord {
        pool: pool.clone(),
        crash_once: crash_once.clone(),
    });
    commands.register(TestNote {
        control: control.clone(),
        human: human.clone(),
        pause_on_run: pause_on_run.clone(),
    });
    let commands = Arc::new(commands);
    proposals.bind(&commands);

    let deps = EngineDeps {
        runs: runs.clone(),
        journal: journal.clone(),
        approvals: approvals.clone(),
        budgets,
        control: control.clone(),
        gateway,
        commands,
        configs,
        owner: founder(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        sink: sink.clone(),
        pool: pool.clone(),
        cost: Arc::new(cost),
        gate: ai_gate(&pool),
    };
    let sched = Scheduler::new(runs.clone(), Arc::new(approvals.clone()), clock.clone());
    T {
        pool,
        clock,
        sink,
        deps,
        runs,
        journal,
        approvals,
        proposals,
        control,
        sched,
        human,
        p1,
        p2,
        crash_once,
        send_actors,
        pause_on_run,
    }
}

fn cheap() -> FlatCost {
    FlatCost {
        estimate: 1_000,
        charge: 1_000,
    }
}

async fn new_run(t: &T, budget_usd_micros: i64) -> RunId {
    new_run_with_turns(t, budget_usd_micros, 30).await
}

async fn new_run_with_turns(t: &T, budget_usd_micros: i64, max_turns: u32) -> RunId {
    t.runs
        .create(
            &t.human,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: CFG.into(),
                code_version: "v".into(),
                input: json!({"prompt": "Tell the customer the order shipped."}),
                max_turns,
                budget_usd_micros,
            },
        )
        .await
        .unwrap()
}

fn script(fake: &FakeAi, rs: Vec<Result<AiResponse, CapabilityError>>) {
    fake.script.lock().unwrap().extend(rs);
}

fn call(tool: &str, args: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: "c1".into(),
            name: tool.into(),
            arguments: args.into(),
        }],
        usage: None,
    })
}

fn answer(text: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: text.into(),
        tool_calls: vec![],
        usage: Some(AiUsage {
            prompt_tokens: 12,
            completion_tokens: 3,
            cost_rial: None,
            model: "m-2".into(),
            provider: String::new(),
            ..Default::default()
        }),
    })
}

fn unavailable() -> Result<AiResponse, CapabilityError> {
    Err(CapabilityError::Unavailable("5xx".into()))
}

async fn sent_events(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'test.sent'")
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn recorded_events(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'test.recorded'")
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn status(t: &T, id: &RunId) -> RunStatus {
    t.runs.get(id).await.unwrap().unwrap().status
}

/// The tool results the model saw in its latest request.
fn last_tool_results(fake: &FakeAi) -> Vec<String> {
    let seen = fake.seen.lock().unwrap();
    seen.last()
        .unwrap()
        .messages
        .iter()
        .filter(|m| m.role == Role::Tool)
        .map(|m| m.content.clone())
        .collect()
}

async fn approval_of(t: &T, id: &RunId) -> String {
    let run = t.runs.get(id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Parked);
    run.parked_on
        .unwrap()
        .strip_prefix("approval:")
        .unwrap()
        .to_owned()
}

/// Runs until `test.send` parks the run on an approval; returns its id.
async fn park_on_send(t: &T, runner: &Runner, id: &RunId) -> String {
    script(&t.p1, vec![call("test__send", r#"{"to":"customer-1"}"#)]);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    approval_of(t, id).await
}

#[tokio::test]
async fn r3_tool_parks_then_runs_once_after_human_approval() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;

    let approval = park_on_send(&t, &runner, &id).await;
    assert_eq!(sent_events(&t).await, 0);
    let steps = t.journal.steps(&id).await.unwrap();
    assert_eq!(steps.last().unwrap().kind, StepKind::Tool);
    assert_eq!(steps.last().unwrap().status, StepStatus::Started);

    // Still parked: nothing to claim before the decision.
    assert_eq!(runner.work_once("w1").await.unwrap(), 0);
    t.proposals.decide(&t.human, &approval, true).await.unwrap();
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(sent_events(&t).await, 1);
    // The approver ran the command, once, as a human; the model received
    // the command's own output.
    assert_eq!(*t.send_actors.lock().unwrap(), vec![ActorKind::Human]);
    assert_eq!(
        t.approvals.result(&approval).await.unwrap(),
        Some(json!({"sent": true}))
    );
    assert_eq!(
        last_tool_results(&t.p1),
        vec![json!({"result": {"sent": true}}).to_string()]
    );

    // Nothing left to do, and nothing runs twice.
    t.clock.advance(Duration::seconds(120));
    t.sched.tick().await.unwrap();
    assert_eq!(runner.work_once("w1").await.unwrap(), 0);
    assert_eq!(sent_events(&t).await, 1);
}

#[tokio::test]
async fn approved_step_is_finished_without_calling_the_command_again() {
    let t = setup(cheap()).await;
    let first = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    let approval = park_on_send(&t, &first, &id).await;

    t.proposals.decide(&t.human, &approval, true).await.unwrap();
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    // The first worker never works the run again.
    drop(first);
    t.clock.advance(Duration::seconds(61));
    let second = Runner::new(t.deps.clone());
    assert_eq!(second.work_once("w2").await.unwrap(), 1);

    assert_eq!(t.send_actors.lock().unwrap().len(), 1);
    assert_eq!(sent_events(&t).await, 1);
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Done);
    assert_eq!(
        last_tool_results(&t.p1),
        vec![json!({"result": {"sent": true}}).to_string()]
    );
    assert_eq!(status(&t, &id).await, RunStatus::Done);
}

#[tokio::test]
async fn r3_tool_does_not_run_after_rejection() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;

    let approval = park_on_send(&t, &runner, &id).await;
    t.proposals
        .decide(&t.human, &approval, false)
        .await
        .unwrap();
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);

    assert_eq!(sent_events(&t).await, 0);
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Failed);
    // The model was told, and the run carried on to its final answer.
    assert!(last_tool_results(&t.p1)[0].contains("rejected"));
    assert_eq!(status(&t, &id).await, RunStatus::Done);
}

#[tokio::test]
async fn expired_approval_fails_the_step_and_tells_the_model() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;

    park_on_send(&t, &runner, &id).await;
    t.clock.advance(Duration::hours(24));
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);

    assert_eq!(sent_events(&t).await, 0);
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Failed);
    assert_eq!(tool.attrs["error.type"], "approval.expired");
    assert!(last_tool_results(&t.p1)[0].contains("expired"));
    let expired: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'proposal.expired'")
            .fetch_one(&t.pool)
            .await
            .unwrap();
    assert_eq!(expired, 1);
}

#[tokio::test]
async fn expired_approval_whose_effect_happened_is_not_failed() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    let approval = park_on_send(&t, &runner, &id).await;

    // The approver's command committed, but the approval was never marked.
    let step = t.journal.steps(&id).await.unwrap().last().unwrap().step_no;
    let crashed = Ctx {
        cause: Some(effect_key(&id, step)),
        ..t.human.clone()
    };
    t.deps
        .commands
        .run(&crashed, "test.send", json!({"to": "customer-1"}))
        .await
        .unwrap();
    t.clock.advance(Duration::hours(24));
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);

    assert_eq!(sent_events(&t).await, 1);
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Done);
    assert_ne!(tool.attrs["error.type"], "approval.expired");
    assert_eq!(
        t.approvals.status(&approval).await.unwrap(),
        ApprovalStatus::Approved
    );
    assert_eq!(status(&t, &id).await, RunStatus::Done);
}

#[tokio::test]
async fn crash_mid_run_resumes_without_duplicate_effect() {
    let t = setup(cheap()).await;
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![call("test__record", "{}")]);

    // The worker dies after the record commits, before the step is finished.
    t.crash_once.store(true, Ordering::SeqCst);
    let doomed = Runner::new(t.deps.clone());
    let crashed = tokio::spawn(async move { doomed.work_once("w1").await }).await;
    assert!(crashed.unwrap_err().is_panic());
    assert_eq!(recorded_events(&t).await, 1);
    let open = t.journal.steps(&id).await.unwrap();
    assert_eq!(open.last().unwrap().status, StepStatus::Started);
    assert_eq!(status(&t, &id).await, RunStatus::Running);

    // Its lease lapses; a new worker reclaims and finishes without resending.
    t.clock.advance(Duration::seconds(61));
    let runner = Runner::new(t.deps.clone());
    assert_eq!(runner.work_once("w2").await.unwrap(), 1);
    assert_eq!(recorded_events(&t).await, 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert!(last_tool_results(&t.p1)[0].contains("already"));
}

#[tokio::test]
async fn over_budget_run_stops_with_over_budget_status() {
    let t = setup(FlatCost {
        estimate: 100_000,
        charge: 100_000,
    })
    .await;
    let runner = Runner::new(t.deps.clone());
    // Room for one call, not two.
    let id = new_run(&t, 150_000).await;
    script(&t.p1, vec![call("test__note", "{}")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::OverBudget);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 1);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.spent_usd_micros, 100_000);
    let steps = t.journal.steps(&id).await.unwrap();
    assert_eq!(steps[0].cost_usd_micros, 100_000);
}

#[tokio::test]
async fn pause_agents_stops_within_one_step() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    // The founder pulls the switch while the first tool runs.
    t.pause_on_run.store(true, Ordering::SeqCst);
    script(&t.p1, vec![call("test__note", "{}")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    // The next step (the second model call) never ran.
    assert_eq!(t.p1.seen.lock().unwrap().len(), 1);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Waiting);
    assert_eq!(run.wake_at, Some(t.clock.now() + Duration::seconds(60)));

    // Lifting the switch lets the run finish where it stopped.
    t.control.pause_agents(&t.human, false).await.unwrap();
    t.clock.advance(Duration::seconds(60));
    assert_eq!(t.sched.tick().await.unwrap().woken, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 2);
    assert!(last_tool_results(&t.p1)[0].contains("noted"));
}

#[tokio::test]
async fn provider_outage_fails_over_to_next_provider() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![unavailable(), unavailable(), unavailable()]);
    script(&t.p2, vec![answer("Done: the customer was told.")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 3);
    assert_eq!(t.p2.seen.lock().unwrap().len(), 1);
    assert!(t.sink.sent().contains(&Alert::BreakerOpen {
        provider: "p1".into()
    }));
    let steps = t.journal.steps(&id).await.unwrap();
    let attrs = &steps[0].attrs;
    assert_eq!(attrs["gen_ai.system"], "p2");
    assert_eq!(attrs["gen_ai.response.model"], "m-2");
    assert_eq!(attrs["gen_ai.usage.input_tokens"], 12);
    assert_eq!(attrs["gen_ai.usage.output_tokens"], 3);
    // Attributes never hold prompt or reply text.
    assert!(!attrs.to_string().contains("customer"));
}

/// Every provider fails (each breaker opens after its 3 attempts).
fn total_outage(t: &T) {
    script(&t.p1, vec![unavailable(), unavailable(), unavailable()]);
    script(&t.p2, vec![unavailable(), unavailable(), unavailable()]);
}

#[tokio::test]
async fn total_provider_outage_waits_then_finishes() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    total_outage(&t);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Waiting);
    // Waits as long as a breaker stays open (pinned config: 15 minutes).
    assert_eq!(run.wake_at, Some(t.clock.now() + Duration::minutes(15)));
    let steps = t.journal.steps(&id).await.unwrap();
    assert_eq!(steps[0].kind, StepKind::Model);
    assert_eq!(steps[0].status, StepStatus::Failed);
    assert_eq!(steps[0].attrs["error.type"], "provider.unavailable");
    assert_eq!(run.spent_usd_micros, 0);

    // Not woken early.
    t.clock.advance(Duration::minutes(14));
    assert_eq!(t.sched.tick().await.unwrap().woken, 0);
    // Past the wake time the providers are back.
    t.clock.advance(Duration::minutes(1));
    assert_eq!(t.sched.tick().await.unwrap().woken, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 4);
}

#[tokio::test]
async fn failed_model_steps_count_against_max_turns() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run_with_turns(&t, 300_000, 1).await;
    total_outage(&t);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Waiting);
    t.clock.advance(Duration::minutes(15));
    assert_eq!(t.sched.tick().await.unwrap().woken, 1);

    // The failed call used the run's only turn: it ends without calling again.
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Failed);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 3);
    assert_eq!(t.journal.steps(&id).await.unwrap().len(), 1);
}

#[tokio::test]
async fn worker_that_lost_its_lease_waiting_for_the_spend_lock_makes_no_model_call() {
    let t = setup(cheap()).await;
    let id = new_run(&t, 300_000).await;
    // Another run's model call holds the process-wide spend lock.
    let held = t.deps.budgets.spend_lock().await;
    let w1 = Runner::new(t.deps.clone());
    let worker = tokio::spawn(async move { w1.work_once("w1").await });

    // Wait until w1 has begun its model step and is queued on the lock.
    let mut polls = 0;
    loop {
        let steps = t.journal.steps(&id).await.unwrap();
        if steps
            .last()
            .is_some_and(|s| s.kind == StepKind::Model && s.status == StepStatus::Started)
        {
            break;
        }
        polls += 1;
        assert!(polls < 1_000, "w1 never reached the spend lock");
        tokio::task::yield_now().await;
    }

    // w1's lease lapses while it waits, and w2 takes the run over.
    t.clock.advance(Duration::seconds(61));
    assert_eq!(t.runs.claim_due("w2", 1).await.unwrap().len(), 1);
    drop(held);

    assert_eq!(worker.await.unwrap().unwrap(), 1);
    assert!(t.p1.seen.lock().unwrap().is_empty());
    assert!(t.p2.seen.lock().unwrap().is_empty());
    let spends: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM engine_spend")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(spends, 0);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Running);
    assert_eq!(run.lease_worker.as_deref(), Some("w2"));
}

/// A provider balance that answers from a fixed value and counts the calls.
struct FixedCredit {
    credit: Credit,
    calls: AtomicUsize,
}

#[async_trait]
impl CreditSource for FixedCredit {
    async fn credit(&self) -> Result<Credit, CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.credit)
    }
}

async fn spend_at(t: &T, usd_micros: i64, at: DateTime<Utc>) {
    sqlx::query(
        "INSERT INTO engine_spend (run_id, role, usd_micros, rial, at) VALUES ('r', 'writer', ?, NULL, ?)",
    )
    .bind(usd_micros)
    .bind(to_db(at))
    .execute(&t.pool)
    .await
    .unwrap();
}

fn watch(t: &T, credit: Credit) -> (CreditWatch, Arc<FixedCredit>, ExchangeRate) {
    let source = Arc::new(FixedCredit {
        credit,
        calls: AtomicUsize::new(0),
    });
    let rate = ExchangeRate::default();
    let w = CreditWatch::new(
        t.pool.clone(),
        t.clock.clone(),
        source.clone(),
        t.sink.clone(),
        Budgets::default().runway_alert_days,
        rate.clone(),
    );
    (w, source, rate)
}

fn runway_alerts(t: &T) -> Vec<Alert> {
    t.sink
        .sent()
        .into_iter()
        .filter(|a| matches!(a, Alert::BalanceRunway { .. }))
        .collect()
}

#[tokio::test]
async fn runway_alert_below_7_days() {
    let t = setup(cheap()).await;
    let now = t.clock.now();
    // 7 USD over the last 7 days (1 USD a day); older spend does not count.
    spend_at(&t, 4_000_000, now - Duration::days(6)).await;
    spend_at(&t, 3_000_000, now - Duration::hours(1)).await;
    spend_at(&t, 50_000_000, now - Duration::days(8)).await;
    // 500,000 toman at 100,000 toman per USD = 5 USD: 5 days left.
    let (w, source, rate) = watch(
        &t,
        Credit {
            remaining_irt: 500_000,
            exchange_rate: 100_000.0,
        },
    );

    w.check_due().await.unwrap();
    assert_eq!(runway_alerts(&t), vec![Alert::BalanceRunway { days: 5.0 }]);
    // The cost model now converts with the rate the watcher saw.
    assert_eq!(rate.get(), Some(100_000.0));

    // At most once per 24 hours of clock time.
    t.clock.advance(Duration::hours(23));
    w.check_due().await.unwrap();
    assert_eq!(source.calls.load(Ordering::SeqCst), 1);
    t.clock.advance(Duration::hours(1));
    w.check_due().await.unwrap();
    assert_eq!(source.calls.load(Ordering::SeqCst), 2);
    assert_eq!(runway_alerts(&t).len(), 2);
}

#[tokio::test]
async fn runway_of_7_days_or_more_sends_no_alert() {
    let t = setup(cheap()).await;
    spend_at(&t, 7_000_000, t.clock.now() - Duration::days(1)).await;
    let (w, _, _) = watch(
        &t,
        Credit {
            remaining_irt: 700_000,
            exchange_rate: 100_000.0,
        },
    );
    w.check().await.unwrap();
    assert!(runway_alerts(&t).is_empty());

    // No spend at all: infinite runway, no alert.
    let t = setup(cheap()).await;
    let (w, _, _) = watch(
        &t,
        Credit {
            remaining_irt: 1,
            exchange_rate: 100_000.0,
        },
    );
    w.check().await.unwrap();
    assert!(runway_alerts(&t).is_empty());
}

#[tokio::test]
async fn runway_check_refuses_an_unusable_exchange_rate() {
    for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
        let t = setup(cheap()).await;
        spend_at(&t, 7_000_000, t.clock.now() - Duration::days(1)).await;
        let (w, _, rate) = watch(
            &t,
            Credit {
                remaining_irt: 500_000,
                exchange_rate: bad,
            },
        );
        assert!(w.check().await.is_err(), "{bad}");
        assert!(runway_alerts(&t).is_empty());
        assert_eq!(rate.get(), None);
    }
}

#[tokio::test]
async fn run_uses_the_model_routing_of_its_pinned_config() {
    let t = setup(cheap()).await;
    // The gateway was built from a newer config B that renamed the class
    // `chat` to `talk`; the run is pinned to config A, which routes `chat`
    // to p1.
    let jitter: Jitter = Arc::new(|_| std::time::Duration::ZERO);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    for (id, fake) in [("p1", &t.p1), ("p2", &t.p2)] {
        let guarded = Guarded::new(
            Arc::new(Named(id, fake.clone())),
            t.clock.clone(),
            t.sink.clone(),
            jitter.clone(),
            GuardLimits::from(&Budgets::default()),
        );
        providers.insert(id.into(), Arc::new(guarded));
    }
    let routing_b = Routing {
        classes: [(
            "talk".to_string(),
            [("n1".to_string(), vec!["p2".to_string()])].into(),
        )]
        .into(),
    };
    let mut deps = t.deps.clone();
    deps.gateway = Arc::new(Gateway::new(routing_b, "n1", providers));
    let runner = Runner::new(deps);
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("Done: the customer was told.")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 1);
    assert!(t.p2.seen.lock().unwrap().is_empty());
}

async fn approvals_filed(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM proposal")
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn hold_outbox_holds_an_ask_tool_its_config_tiers_low() {
    let t = setup(cheap()).await;
    // An older pinned config tiers the kernel's `Ask` command `test.send` at
    // R1; the kernel floor still makes it R3, so the outbox hold covers it.
    let mut old = config();
    old.policy
        .tiers
        .insert("test.send".to_string(), RiskTier::R1);
    let configs = ConfigStore::new(t.pool.clone(), t.clock.clone());
    configs
        .pin(&ConfigHash("cfg-old".into()), &old)
        .await
        .unwrap();
    let id = t
        .runs
        .create(
            &t.human,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: "cfg-old".into(),
                code_version: "v".into(),
                input: json!({"prompt": "Tell the customer the order shipped."}),
                max_turns: 30,
                budget_usd_micros: 300_000,
            },
        )
        .await
        .unwrap();
    t.control.hold_outbox(&t.human, true).await.unwrap();
    let runner = Runner::new(t.deps.clone());
    script(&t.p1, vec![call("test__send", r#"{"to":"customer-1"}"#)]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Waiting);
    assert_eq!(run.wake_at, Some(t.clock.now() + Duration::seconds(60)));
    assert_eq!(approvals_filed(&t).await, 0);
    assert_eq!(sent_events(&t).await, 0);
}

#[tokio::test]
async fn a_tool_that_was_not_offered_is_denied_without_an_approval() {
    let t = setup(cheap()).await;
    // `test.send` is in the role's allow-list, but the owner lacks
    // `test:send`, so the model is never offered it.
    let mut deps = t.deps.clone();
    deps.owner = Actor {
        perms: vec!["test:note".into(), "test:record".into()],
        ..founder()
    };
    let runner = Runner::new(deps);
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![call("test__send", r#"{"to":"customer-1"}"#)]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    let offered: Vec<String> = t.p1.seen.lock().unwrap()[0]
        .tools
        .iter()
        .map(|s| s.name.clone())
        .collect();
    assert!(!offered.contains(&"test__send".to_string()), "{offered:?}");
    assert_eq!(approvals_filed(&t).await, 0);
    assert_eq!(sent_events(&t).await, 0);
    assert!(t.send_actors.lock().unwrap().is_empty());
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Failed);
    assert_eq!(tool.attrs["error.type"], "policy.denied");
    // The model was told, and the run carried on to its final answer.
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 2);
}

/// A runner whose owner lacks `test:send`: the model is not offered it.
fn runner_without_send(t: &T) -> Runner {
    let mut deps = t.deps.clone();
    deps.owner = Actor {
        perms: vec!["test:note".into(), "test:record".into()],
        ..founder()
    };
    Runner::new(deps)
}

#[tokio::test]
async fn an_approved_step_finishes_from_its_result_after_the_owner_lost_the_tool() {
    let t = setup(cheap()).await;
    let first = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    let approval = park_on_send(&t, &first, &id).await;
    t.proposals.decide(&t.human, &approval, true).await.unwrap();
    assert_eq!(sent_events(&t).await, 1);
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);

    // The owner lost `test:send` before the run was claimed again.
    drop(first);
    let runner = runner_without_send(&t);
    assert_eq!(runner.work_once("w2").await.unwrap(), 1);

    // The action happened, so the step is done from its stored result and
    // the model is told what happened, never that the tool was denied.
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Done);
    assert_eq!(
        last_tool_results(&t.p1),
        vec![json!({"result": {"sent": true}}).to_string()]
    );
    assert_eq!(sent_events(&t).await, 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
}

#[tokio::test]
async fn a_rejected_step_whose_tool_is_no_longer_offered_stays_denied() {
    let t = setup(cheap()).await;
    let first = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    let approval = park_on_send(&t, &first, &id).await;
    t.proposals
        .decide(&t.human, &approval, false)
        .await
        .unwrap();
    assert_eq!(t.sched.tick().await.unwrap().resumed, 1);

    drop(first);
    let runner = runner_without_send(&t);
    assert_eq!(runner.work_once("w2").await.unwrap(), 1);
    let steps = t.journal.steps(&id).await.unwrap();
    let tool = steps.iter().find(|s| s.kind == StepKind::Tool).unwrap();
    assert_eq!(tool.status, StepStatus::Failed);
    assert_eq!(tool.attrs["error.type"], "policy.denied");
    assert_eq!(sent_events(&t).await, 0);
}

// ---- the wallet pays for every model call (#382 gap 1) ----

/// Credits the wallet, which also leaves free mode.
async fn fund(t: &T, rial: i64) {
    wallet::topup(&WalletCtx::new(&t.pool, &t.human), rial, "test-topup")
        .await
        .unwrap();
}

/// 1 rial per 1k prompt tokens x 1000 and 2000 per 1k completion tokens:
/// `answer()` (12 + 3 tokens) costs (12 * 1000 + 3 * 2000) / 1000 = 18 rial.
fn priced() -> PriceList {
    PriceList {
        ai_models: vec![AiModelPrice {
            model: "*".into(),
            prompt_per_1k_rial: 1000,
            completion_per_1k_rial: 2000,
        }],
        ..PriceList::default()
    }
}

async fn wallet_now(t: &T) -> wallet::WalletStatus {
    wallet::status(&t.pool).await.unwrap()
}

async fn holds(t: &T) -> Vec<(String, String, i64)> {
    sqlx::query_as("SELECT ref, state, free FROM wallet_hold ORDER BY id")
        .fetch_all(&t.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn a_model_call_is_captured_from_the_wallet() {
    let mut t = setup(cheap()).await;
    t.deps.gate = t.deps.gate.with_config_prices(Some(priced()));
    fund(&t, 1_000_000).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    let w = wallet_now(&t).await;
    assert_eq!(w.balance_rial, 1_000_000 - 18);
    assert_eq!(w.held_rial, 0);
}

#[tokio::test]
async fn a_model_step_leaves_one_invocation_row() {
    let t = setup(cheap()).await;
    fund(&t, 1_000_000).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    let rows = telemetry::list(&t.pool, &InvocationFilter::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    let r = &rows[0].inv;
    assert_eq!(r.turn_ref, format!("engine:{}:1", id.0));
    assert_eq!(r.call_index, 0);
    assert_eq!(r.conversation_id, id.0);
    // The role's agent made the call, for the engine's owner.
    assert_eq!(
        (r.actor_sub.as_str(), r.agent_sub.as_str()),
        ("u1", "agent:writer")
    );
    assert_eq!(r.status, InvStatus::Ok);
    assert_eq!(r.prompt_tokens, Some(12));
    // The ledger and the telemetry agree for an engine call too.
    assert!(
        telemetry::captures_without_invocation(&t.pool)
            .await
            .unwrap()
            .is_empty()
    );
}

/// A provider that voids its own hold mid-call, so the capture that follows
/// fails after the model call really happened.
struct VoidsHold {
    pool: SqlitePool,
    calls: AtomicUsize,
}

#[async_trait]
impl AiProvider for VoidsHold {
    fn id(&self) -> &str {
        "p1"
    }
    async fn complete(&self, _: &AiRequest) -> Result<AiResponse, CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        sqlx::query("UPDATE wallet_hold SET state = 'released' WHERE ref LIKE 'ai:%'")
            .execute(&self.pool)
            .await
            .map_err(|e| CapabilityError::Other(e.into()))?;
        answer("ok")
    }
}

#[tokio::test]
async fn an_answer_the_wallet_did_not_charge_is_used_and_not_asked_for_again() {
    let mut t = setup(cheap()).await;
    fund(&t, 1_000_000).await;
    let voids = Arc::new(VoidsHold {
        pool: t.pool.clone(),
        calls: AtomicUsize::new(0),
    });
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert("p1".into(), voids.clone());
    t.deps.gateway = Arc::new(Gateway::new(config().routing, "n1", providers));
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    // The step is not redone, so the provider is paid once.
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(voids.calls.load(Ordering::SeqCst), 1);
    let rows = telemetry::list(&t.pool, &InvocationFilter::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].inv.status, InvStatus::Error);
    assert_eq!(rows[0].inv.customer_charge_rial, 0);
}

/// Saves the site's `ai` setting, as its owner does on the settings screen.
async fn set_ai_mode(t: &T, mode: &str, version: i64) {
    let mut registry = karb_core::settings::Registry::new();
    registry.register::<AiSettings>();
    let store = karb_core::settings::SettingsStore::new(
        t.pool.clone(),
        Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    UpdateSettings::new(store)
        .execute(
            &t.human,
            UpdateSettingsInput {
                group: "ai".into(),
                value: json!({"mode": mode}),
                version,
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn a_site_with_ai_off_makes_no_model_call_and_the_run_waits() {
    let t = setup(cheap()).await;
    fund(&t, 1_000_000).await;
    set_ai_mode(&t, "off", 0).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    // Nothing was sent, held, journalled or recorded.
    assert_eq!(t.p1.seen.lock().unwrap().len(), 0);
    assert!(holds(&t).await.is_empty());
    assert!(t.journal.steps(&id).await.unwrap().is_empty());
    assert!(
        telemetry::list(&t.pool, &InvocationFilter::default())
            .await
            .unwrap()
            .is_empty()
    );
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!(run.status, RunStatus::Waiting);
    assert_eq!(run.wake_at, Some(t.clock.now() + Duration::seconds(60)));

    // Switched on again, the run goes on from where it waited.
    set_ai_mode(&t, "online", 1).await;
    t.clock.advance(Duration::seconds(60));
    assert_eq!(t.sched.tick().await.unwrap().woken, 1);
    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(t.p1.seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_run_stops_when_the_wallet_cannot_cover_the_call() {
    let t = setup(cheap()).await;
    fund(&t, 49_999).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::OverBudget);
    assert!(t.p1.seen.lock().unwrap().is_empty(), "no provider was paid");
    assert_eq!(wallet_now(&t).await.balance_rial, 49_999);
    assert!(t.sink.sent().contains(&Alert::WalletShort {
        needed_rial: 50_000,
        available_rial: 49_999
    }));
}

#[tokio::test]
async fn a_failed_provider_call_releases_the_hold() {
    let t = setup(cheap()).await;
    fund(&t, 1_000_000).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    total_outage(&t);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Waiting);
    let w = wallet_now(&t).await;
    assert_eq!(w.balance_rial, 1_000_000);
    assert_eq!(w.held_rial, 0);
    assert!(holds(&t).await.iter().all(|h| h.1 == "released"));
}

#[tokio::test]
async fn a_retried_step_takes_a_new_hold() {
    let t = setup(cheap()).await;
    fund(&t, 1_000_000).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    // What a crash leaves behind: the step's first hold, already settled.
    let agent = t.human.clone();
    let old = wallet::hold(
        &WalletCtx::new(&t.pool, &agent),
        wallet::AI_CAPABILITY,
        &format!("ai:engine:{}:1:0", id.0),
        50_000,
    )
    .await
    .unwrap();
    wallet::release(&WalletCtx::new(&t.pool, &agent), old)
        .await
        .unwrap();
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    let new = format!("ai:engine:{}:1:1", id.0);
    assert!(
        holds(&t)
            .await
            .iter()
            .any(|h| h.0 == new && h.1 == "captured"),
        "the retry must not reuse the settled hold: {:?}",
        holds(&t).await
    );
}

#[tokio::test]
async fn free_mode_runs_and_charges_nothing() {
    let t = setup(cheap()).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    let hs = holds(&t).await;
    assert!(!hs.is_empty() && hs.iter().all(|h| h.2 == 1), "{hs:?}");
    let wallet_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM wallet")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(wallet_rows, 0);
}

#[tokio::test]
async fn a_crashed_steps_own_open_hold_does_not_block_its_retry() {
    let t = setup(cheap()).await;
    // Room for one hold of 50,000, not two.
    fund(&t, 80_000).await;
    let runner = Runner::new(t.deps.clone());
    let id = new_run(&t, 300_000).await;
    // What a crash leaves behind: the step's first hold, still open (it
    // expires after 15 minutes, but the run is retried after the lease).
    wallet::hold(
        &WalletCtx::new(&t.pool, &t.human),
        wallet::AI_CAPABILITY,
        &format!("ai:engine:{}:1:0", id.0),
        50_000,
    )
    .await
    .unwrap();
    script(&t.p1, vec![answer("ok")]);

    assert_eq!(runner.work_once("w1").await.unwrap(), 1);
    assert_eq!(status(&t, &id).await, RunStatus::Done);
    assert_eq!(wallet_now(&t).await.held_rial, 0);
}
