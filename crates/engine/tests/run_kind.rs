//! The runner's seam for a second kind of run (issue #834, package G): a
//! chat run is created already claimed, worked inline to its end, answers
//! its own tool calls, settles once and never waits.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::capability::{
    AiGate, AiProvider, AiRequest, AiResponse, AiSender, AiSettings, AiUsage, CapabilityError,
    FakeAi, Message, Role, ToolCall, ToolSpec,
};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_core::settings::commands::{UpdateSettings, UpdateSettingsInput};
use karb_engine::gateway::Jitter;
use karb_engine::{
    AgentDef, ApprovalStore, BudgetGuard, Budgets, Claim, ConfigStore, Control, CostModel, Ending,
    EngineConfig, EngineDeps, FakeAlertSink, Gateway, GuardLimits, Guarded, Halted, Journal, Lease,
    NewRun, Nodes, PolicyFile, Provenance, RiskTier, Routing, RunId, RunKind, RunRow, RunStatus,
    RunStore, Runner, StartedChat, StepKind, StepRecord, StepStatus, schema,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

const CFG: &str = "cfg-chat";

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

struct Free;

impl CostModel for Free {
    fn estimate(&self) -> i64 {
        1_000
    }
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        (1_000, usage.and_then(|u| u.cost_rial))
    }
}

/// `FakeAi` always says "fake"; routing needs an id of its own.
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
struct NoInput {}

/// A command that only counts: the chat kind drafts it instead of running it.
struct TestWrite(Arc<AtomicUsize>);

#[async_trait]
impl Command for TestWrite {
    const NAME: &'static str = "test.write";
    const DESCRIPTION: &'static str = "Writes one record.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Auto;
    type Input = NoInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: NoInput) -> Result<Value, CommandError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!({}))
    }
}

/// An `Ask` command the chat kind offers and does not answer itself.
struct TestSend(Arc<AtomicUsize>);

#[async_trait]
impl Command for TestSend {
    const NAME: &'static str = "test.send";
    const DESCRIPTION: &'static str = "Sends a message outside the company.";
    const PERMISSION: &'static str = "test:send";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = NoInput;
    type Output = Value;

    async fn execute(&self, _ctx: &Ctx, _input: NoInput) -> Result<Value, CommandError> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(json!({}))
    }
}

/// A chat kind: drafts `test.write`, and records every settle.
#[derive(Default)]
struct Chat {
    settled: Mutex<Vec<(RunId, i64, Ending)>>,
    fail_once: AtomicBool,
}

#[async_trait]
impl RunKind for Chat {
    async fn tools(&self, _ctx: &Ctx, _run: &RunRow) -> anyhow::Result<Vec<ToolSpec>> {
        Ok(["test__write", "test__send"]
            .map(|name| ToolSpec {
                name: name.into(),
                description: "A test tool.".into(),
                parameters: json!({"type": "object"}),
            })
            .into())
    }

    async fn opening(&self, run: &RunRow) -> anyhow::Result<Vec<Message>> {
        Ok(vec![
            Message::system("chat"),
            Message::user(run.input["text"].as_str().unwrap_or_default()),
        ])
    }

    async fn handle(
        &self,
        _ctx: &Ctx,
        _run: &RunRow,
        call: &ToolCall,
        earlier: &[StepRecord],
    ) -> anyhow::Result<Option<Value>> {
        Ok((call.name == "test__write").then(|| json!({"drafted": true, "after": earlier.len()})))
    }

    async fn settle(
        &self,
        _ctx: &Ctx,
        run: &RunRow,
        step_no: i64,
        end: Ending,
        _said: &[Message],
    ) -> anyhow::Result<Value> {
        self.settled
            .lock()
            .unwrap()
            .push((run.id.clone(), step_no, end));
        anyhow::ensure!(
            !self.fail_once.swap(false, Ordering::SeqCst),
            "simulated crash while settling"
        );
        Ok(json!({"reply": "settled"}))
    }

    fn interactive(&self) -> bool {
        true
    }

    fn capped(&self) -> bool {
        false
    }

    fn gate(&self) -> Option<AiGate> {
        None
    }

    fn conversation_id(&self, run: &RunRow) -> String {
        run.input["conversation_id"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }
}

struct T {
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    runs: RunStore,
    journal: Journal,
    control: Control,
    deps: EngineDeps,
    chat: Arc<Chat>,
    ai: Arc<FakeAi>,
    ran: Arc<AtomicUsize>,
}

fn config() -> EngineConfig {
    EngineConfig {
        agents: [(
            "assistant".to_string(),
            AgentDef {
                role: "assistant".into(),
                model_class: "chat".into(),
                skills: vec![],
                tools: vec!["test.write".into(), "test.send".into()],
                max_turns: 6,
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
                [("n1".to_string(), vec!["p1".to_string()])].into(),
            )]
            .into(),
        },
        budgets: Budgets::default(),
        policy: PolicyFile {
            tiers: [
                ("test.write".to_string(), RiskTier::R2),
                ("test.send".to_string(), RiskTier::R3),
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

async fn setup() -> T {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 22, 9, 0, 0).unwrap(),
    )));
    let sink = Arc::new(FakeAlertSink::default());
    let cfg = config();
    let runs = RunStore::new(pool.clone(), clock.clone());
    let journal = Journal::new(pool.clone(), clock.clone());
    let control = Control::new(pool.clone(), clock.clone());
    let approvals = ApprovalStore::new(Proposals::new(pool.clone(), clock.clone()), pool.clone());
    let budgets = BudgetGuard::new(
        pool.clone(),
        clock.clone(),
        Budgets::default(),
        sink.clone(),
    );
    let ai = Arc::new(FakeAi::default());
    let jitter: Jitter = Arc::new(|_| std::time::Duration::ZERO);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert(
        "p1".into(),
        Arc::new(Guarded::new(
            Arc::new(Named("p1", ai.clone())),
            clock.clone(),
            sink.clone(),
            jitter,
            GuardLimits::from(&cfg.budgets),
        )),
    );
    let gateway = Arc::new(Gateway::new(cfg.routing.clone(), "n1", providers));
    let ran = Arc::new(AtomicUsize::new(0));
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TestWrite(ran.clone()));
    commands.register(TestSend(ran.clone()));
    let deps = EngineDeps {
        runs: runs.clone(),
        journal: journal.clone(),
        approvals,
        budgets,
        control: control.clone(),
        gateway,
        commands: Arc::new(commands),
        configs: ConfigStore::new(pool.clone(), clock.clone()),
        owner: Actor::system(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        sink,
        pool: pool.clone(),
        cost: Arc::new(Free),
        gate: ai_gate(&pool),
    };
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, created_at)
         VALUES ('mina', 'mina', 'x', '2026-12-22T09:00:00Z')",
    )
    .execute(&pool)
    .await
    .unwrap();
    T {
        pool,
        clock,
        runs,
        journal,
        control,
        deps,
        chat: Arc::new(Chat::default()),
        ai,
        ran,
    }
}

fn says(text: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: text.into(),
        tool_calls: vec![],
        usage: None,
    })
}

fn drafts(id: &str) -> Result<AiResponse, CapabilityError> {
    calls(id, "test__write")
}

fn calls(id: &str, name: &str) -> Result<AiResponse, CapabilityError> {
    Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: id.into(),
            name: name.into(),
            arguments: "{}".into(),
        }],
        usage: None,
    })
}

fn outage() -> Result<AiResponse, CapabilityError> {
    Err(CapabilityError::Unavailable("5xx".into()))
}

fn person(t: &T) -> Ctx {
    Ctx {
        lang: None,
        actor: Actor {
            sub: "mina".into(),
            username: "mina".into(),
            perms: vec!["engine:control".into()],
            kind: ActorKind::Human,
        },
        clock: t.clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    }
}

impl T {
    fn script(&self, replies: Vec<Result<AiResponse, CapabilityError>>) {
        self.ai.script.lock().unwrap().extend(replies);
    }

    fn runner(&self) -> Runner {
        Runner::new(self.deps.clone()).with_kind("chat", self.chat.clone())
    }

    async fn claim(&self, key: Option<&str>, max_turns: u32) -> Claim {
        let config = config();
        let started = StartedChat {
            run: NewRun {
                role: "assistant".into(),
                pack: "assistant".into(),
                config_hash: CFG.into(),
                code_version: "test".into(),
                input: json!({"conversation_id": "conv-1", "text": "salam"}),
                max_turns,
                budget_usd_micros: 0,
            },
            config: &config,
            owner_sub: "mina".into(),
            key: key.map(str::to_owned),
        };
        self.runs
            .start_claimed(&person(self), started, "request-1")
            .await
            .unwrap()
    }

    async fn new_run(&self, key: Option<&str>, max_turns: u32) -> Lease {
        match self.claim(key, max_turns).await {
            Claim::New(lease) => lease,
            other => panic!("expected a new run, got {other:?}"),
        }
    }

    async fn status(&self, id: &RunId) -> RunStatus {
        self.runs.get(id).await.unwrap().unwrap().status
    }

    async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql).fetch_one(&self.pool).await.unwrap()
    }

    fn settles(&self) -> Vec<(RunId, i64, Ending)> {
        self.chat.settled.lock().unwrap().clone()
    }

    fn model_calls(&self) -> usize {
        self.ai.seen.lock().unwrap().len()
    }
}

#[tokio::test]
async fn the_tick_never_claims_a_chat_run() {
    let t = setup().await;
    let lease = t.new_run(None, 6).await;
    // Even with its lease long gone.
    t.clock.advance(Duration::hours(1));
    assert_eq!(t.runner().work_once("tick").await.unwrap(), 0);
    assert!(t.runs.claim_due("tick", 10).await.unwrap().is_empty());
    let run = t.runs.get(&lease.run_id).await.unwrap().unwrap();
    assert_eq!(
        (run.kind.as_str(), run.status, run.lease_token),
        ("chat", RunStatus::Running, lease.token)
    );
    assert_eq!(t.model_calls(), 0);
}

#[tokio::test]
async fn a_run_kind_answers_a_drafted_call_without_running_a_command() {
    let t = setup().await;
    t.script(vec![drafts("c1"), says("done")]);
    let lease = t.new_run(None, 6).await;
    let id = lease.run_id.clone();
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::Done(json!({"reply": "settled"})));
    assert_eq!(t.ran.load(Ordering::SeqCst), 0);
    let steps = t.journal.steps(&id).await.unwrap();
    assert_eq!(
        steps.iter().map(|s| (s.kind, s.status)).collect::<Vec<_>>(),
        [
            (StepKind::Model, StepStatus::Done),
            (StepKind::Tool, StepStatus::Done),
            (StepKind::Model, StepStatus::Done),
            (StepKind::Handoff, StepStatus::Done),
        ]
    );
    // A chat run that ended keeps no step output.
    assert!(steps.iter().all(|s| s.output.is_none()));
    // The model saw the kind's opening, then the drafted answer.
    let seen = t.ai.seen.lock().unwrap().clone();
    let roles: Vec<Role> = seen[1].messages.iter().map(|m| m.role).collect();
    assert_eq!(
        roles,
        [Role::System, Role::User, Role::Assistant, Role::Tool]
    );
    assert_eq!(seen[1].messages[1].content, "salam");
    assert_eq!(
        serde_json::from_str::<Value>(&seen[1].messages[3].content).unwrap(),
        json!({"drafted": true, "after": 1})
    );
    assert_eq!(seen[0].tools.len(), 2);
}

#[tokio::test]
async fn settle_runs_once_when_the_model_answers() {
    let t = setup().await;
    t.script(vec![says("hello")]);
    let lease = t.new_run(Some("k1"), 6).await;
    let id = lease.run_id.clone();
    // The first try dies inside settle: the run stays `running`.
    t.chat.fail_once.store(true, Ordering::SeqCst);
    assert!(t.runner().work_inline(lease).await.is_err());
    assert_eq!(t.status(&id).await, RunStatus::Running);

    t.clock.advance(Duration::seconds(61));
    let Claim::Resume(lease) = t.claim(Some("k1"), 6).await else {
        panic!("expected a resume");
    };
    let end = t.runner().work_inline(lease).await.unwrap();
    assert_eq!(end, Halted::Done(json!({"reply": "settled"})));
    assert_eq!(t.status(&id).await, RunStatus::Done);
    // Both tries named the same step, and the model was not asked again.
    let settles = t.settles();
    assert_eq!(settles.len(), 2);
    assert_eq!(settles[0], settles[1]);
    assert_eq!(settles[0].2, Ending::Answered);
    assert_eq!(t.model_calls(), 1);
    // The telemetry row names the conversation, and a chat counts towards no
    // engine money limit (F-1).
    let conversation: String = sqlx::query_scalar("SELECT conversation_id FROM ai_invocation")
        .fetch_one(&t.pool)
        .await
        .unwrap();
    assert_eq!(conversation, "conv-1");
    assert_eq!(t.count("SELECT COUNT(*) FROM engine_spend").await, 0);
}

#[tokio::test]
async fn settle_runs_once_when_the_turns_run_out() {
    let t = setup().await;
    t.script(vec![drafts("c1"), drafts("c2")]);
    let lease = t.new_run(None, 2).await;
    let id = lease.run_id.clone();
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::Done(json!({"reply": "settled"})));
    assert_eq!(t.status(&id).await, RunStatus::Done);
    assert_eq!(t.model_calls(), 2);
    let settles = t.settles();
    assert_eq!(settles.len(), 1);
    assert_eq!(settles[0].2, Ending::OutOfTurns);
}

#[tokio::test]
async fn an_interactive_run_ends_instead_of_waiting_on_a_switch() {
    let t = setup().await;
    t.control.pause_agents(&person(&t), true).await.unwrap();
    let lease = t.new_run(None, 6).await;
    let id = lease.run_id.clone();
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::Paused);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!((run.status, run.wake_at), (RunStatus::Cancelled, None));
    assert_eq!(t.model_calls(), 0);
    assert!(t.settles().is_empty());
}

#[tokio::test]
async fn an_interactive_run_ends_instead_of_waiting_on_a_provider_outage() {
    let t = setup().await;
    t.script(vec![outage(), outage(), outage(), outage()]);
    let lease = t.new_run(None, 6).await;
    let id = lease.run_id.clone();
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::Unavailable);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!((run.status, run.wake_at), (RunStatus::Failed, None));
    assert!(t.settles().is_empty());
}

#[tokio::test]
async fn start_claimed_returns_the_existing_run_for_the_same_key() {
    let t = setup().await;
    t.script(vec![says("hello")]);
    let lease = t.new_run(Some("k1"), 6).await;
    let id = lease.run_id.clone();
    assert_eq!(t.claim(Some("k1"), 6).await, Claim::InProgress);
    t.runner().work_inline(lease).await.unwrap();
    assert_eq!(t.claim(Some("k1"), 6).await, Claim::Done(id));
    assert_eq!(t.count("SELECT COUNT(*) FROM engine_run").await, 1);
    assert_eq!(
        t.count("SELECT COUNT(*) FROM event_log WHERE event = 'engine_run.created'")
            .await,
        1
    );
    // No key always starts a run.
    t.new_run(None, 6).await;
    t.new_run(None, 6).await;
    assert_eq!(t.count("SELECT COUNT(*) FROM engine_run").await, 3);
}

#[tokio::test]
async fn start_claimed_resumes_a_run_whose_lease_expired() {
    let t = setup().await;
    let first = t.new_run(Some("k1"), 6).await;
    t.clock.advance(Duration::seconds(61));
    let Claim::Resume(second) = t.claim(Some("k1"), 6).await else {
        panic!("expected a resume");
    };
    assert_eq!(second.run_id, first.run_id);
    assert_eq!(second.token, first.token + 1);
    // The old holder is fenced out.
    assert!(!t.runs.renew(&first).await.unwrap());
    assert!(t.runs.renew(&second).await.unwrap());
}

#[tokio::test]
async fn a_failed_chat_run_frees_its_key() {
    let t = setup().await;
    t.script(vec![outage(), outage(), outage(), outage()]);
    let lease = t.new_run(Some("k1"), 6).await;
    let failed = lease.run_id.clone();
    t.runner().work_inline(lease).await.unwrap();
    assert_eq!(t.status(&failed).await, RunStatus::Failed);

    let again = t.new_run(Some("k1"), 6).await;
    assert_ne!(again.run_id, failed);
}

#[tokio::test]
async fn a_pause_does_not_cancel_a_half_done_settle() {
    let t = setup().await;
    t.script(vec![says("hello")]);
    let lease = t.new_run(Some("k1"), 6).await;
    let id = lease.run_id.clone();
    // Settle filed something, then the process died before its step finished.
    t.chat.fail_once.store(true, Ordering::SeqCst);
    assert!(t.runner().work_inline(lease).await.is_err());
    t.control.pause_agents(&person(&t), true).await.unwrap();

    t.clock.advance(Duration::seconds(61));
    let Claim::Resume(lease) = t.claim(Some("k1"), 6).await else {
        panic!("expected a resume");
    };
    let end = t.runner().work_inline(lease).await.unwrap();
    assert_eq!(end, Halted::Done(json!({"reply": "settled"})));
    assert_eq!(t.status(&id).await, RunStatus::Done);
    assert_eq!(t.settles().len(), 2);
}

#[tokio::test]
async fn a_finished_settle_step_is_not_settled_again() {
    let t = setup().await;
    let lease = t.new_run(None, 6).await;
    let id = lease.run_id.clone();
    // The process died after the settle step finished, before the run did.
    let said = serde_json::to_value(Message::assistant("hello")).unwrap();
    for (kind, input, output) in [
        (StepKind::Model, json!({}), said),
        (
            StepKind::Handoff,
            json!({"settle": "answered"}),
            json!({"reply": "stored"}),
        ),
    ] {
        let no = t
            .journal
            .begin(&lease, kind, &input, Provenance::Internal)
            .await
            .unwrap();
        assert!(
            t.journal
                .finish(&lease, no, output, 0, json!({}))
                .await
                .unwrap()
        );
    }
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::Done(json!({"reply": "stored"})));
    assert_eq!(t.status(&id).await, RunStatus::Done);
    assert!(t.settles().is_empty());
    assert_eq!(t.model_calls(), 0);
}

#[tokio::test]
async fn an_interactive_run_ends_instead_of_waiting_on_ai_off() {
    let t = setup().await;
    let mut registry = karb_core::settings::Registry::new();
    registry.register::<AiSettings>();
    let settings = karb_core::settings::SettingsStore::new(
        t.pool.clone(),
        Arc::new(registry),
        karb_core::events::Bus::new(),
    );
    UpdateSettings::new(settings)
        .execute(
            &Ctx::system(Actor::system()),
            UpdateSettingsInput {
                group: "ai".into(),
                value: json!({"mode": "off"}),
                version: 0,
            },
        )
        .await
        .unwrap();
    let lease = t.new_run(None, 6).await;
    let id = lease.run_id.clone();
    let end = t.runner().work_inline(lease).await.unwrap();

    assert_eq!(end, Halted::AiOff);
    let run = t.runs.get(&id).await.unwrap().unwrap();
    assert_eq!((run.status, run.wake_at), (RunStatus::Failed, None));
    assert_eq!(t.model_calls(), 0);
    assert!(t.settles().is_empty());
}

#[tokio::test]
async fn an_interactive_run_ends_instead_of_waiting_on_an_approval() {
    let t = setup().await;
    t.script(vec![calls("c1", "test__send")]);
    let lease = t.new_run(Some("k1"), 6).await;
    let id = lease.run_id.clone();
    assert!(t.runner().work_inline(lease).await.is_err());

    assert_eq!(t.status(&id).await, RunStatus::Failed);
    assert_eq!(t.ran.load(Ordering::SeqCst), 0);
    assert_eq!(t.count("SELECT COUNT(*) FROM proposal").await, 0);
    let steps = t.journal.steps(&id).await.unwrap();
    assert_eq!(steps.last().unwrap().attrs["error.type"], "policy.denied");
    assert!(t.settles().is_empty());
    t.new_run(Some("k1"), 6).await;
}

/// A settle step that was begun may have filed already: losing the route (or
/// the pinned config) must not fail the run and free its key.
#[tokio::test]
async fn a_half_done_settle_is_finished_when_the_run_could_no_longer_start() {
    for lost in ["route", "config"] {
        let t = setup().await;
        t.script(vec![says("done")]);
        t.chat.fail_once.store(true, Ordering::SeqCst);
        let lease = t.new_run(Some("k1"), 6).await;
        let id = lease.run_id.clone();
        assert!(t.runner().work_inline(lease).await.is_err(), "{lost}");

        let mut deps = t.deps.clone();
        match lost {
            "route" => {
                deps.gateway = Arc::new(Gateway::new(config().routing, "n1", BTreeMap::new()));
            }
            _ => {
                sqlx::query("DELETE FROM engine_config_version")
                    .execute(&t.pool)
                    .await
                    .unwrap();
            }
        }
        t.clock.advance(Duration::hours(1));
        let Claim::Resume(lease) = t.claim(Some("k1"), 6).await else {
            panic!("{lost}: the cut-off run was not resumed");
        };
        // Resuming pins the config again, as any claim does.
        if lost == "config" {
            sqlx::query("DELETE FROM engine_config_version")
                .execute(&t.pool)
                .await
                .unwrap();
        }
        let runner = Runner::new(deps).with_kind("chat", t.chat.clone());
        let end = runner.work_inline(lease).await.unwrap();
        assert_eq!(end, Halted::Done(json!({"reply": "settled"})), "{lost}");
        assert_eq!(t.status(&id).await, RunStatus::Done, "{lost}");
        assert_eq!(t.model_calls(), 1, "{lost}");
    }
}

/// Nothing more is filed for a person who has been removed.
#[tokio::test]
async fn a_half_done_settle_of_a_removed_owner_is_dropped() {
    let t = setup().await;
    t.script(vec![says("done")]);
    t.chat.fail_once.store(true, Ordering::SeqCst);
    let lease = t.new_run(Some("k1"), 6).await;
    let id = lease.run_id.clone();
    assert!(t.runner().work_inline(lease).await.is_err());
    sqlx::query("DELETE FROM users")
        .execute(&t.pool)
        .await
        .unwrap();
    t.clock.advance(Duration::hours(1));
    let Claim::Resume(lease) = t.claim(Some("k1"), 6).await else {
        panic!("the cut-off run was not resumed");
    };
    let settled = t.settles().len();

    assert!(t.runner().work_inline(lease).await.is_err());

    assert_eq!(t.status(&id).await, RunStatus::Failed);
    assert_eq!(t.settles().len(), settled);
}
