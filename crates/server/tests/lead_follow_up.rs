//! The lead follow-up, end to end (AI lane, package F), on the real server
//! state: a lead stays unanswered, and a drafted message appears in the
//! owner's inbox. Nothing is sent before the owner approves it, the run
//! survives a restart, and an answered lead costs no model call.
//!
//! The workflow is the one the leads module ships
//! (`crates/modules/leads/engine/`), copied into the site's engine folder
//! before boot. The model is a fake: the server's own engine tick builds
//! real HTTP providers, so these tests drive a runner of their own over the
//! booted state.

#![cfg(feature = "leads")]

use karb_core::auth::{self, Actor};
use karb_core::capability::{
    AiProvider, AiResponse, AiUsage, Capabilities, CapabilityError, FakeAi, ToolCall,
};
use karb_core::clock::to_db;
use karb_core::config::{AiConfig, Config};
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_engine::gateway::Jitter;
use karb_engine::{
    ApprovalStore, BudgetGuard, ConfigStore, Control, CostModel, EngineConfig, EngineDeps,
    FakeAlertSink, Gateway, GuardLimits, Guarded, Journal, RunId, RunStatus, RunStore, Runner,
    Scheduler, StepKind, StepStatus, check_against_registry, load_dir, tool_autonomy,
};
use karb_server::app::{AppState, build_app_with, build_state};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// `karb_module_leads::follow_up::WORKFLOW`: the server does not depend on
/// the leads crate by name.
const WORKFLOW: &str = "lead_follow_up";
const NAME: &str = "نام آزمایشی";
const PHONE: &str = "09120000000";
const MESSAGE: &str = "پیام آزمایشی بازدیدکننده";
const PAGE: &str = "contact";
/// The line the site's outreach settings add to every SMS.
const OPTOUT: &str = "لغو۱۱";
/// What the fake model drafts.
const DRAFT: &str =
    "سلام، درخواست شما به دست ما رسید. برای هماهنگی به همین پیام پاسخ دهید یا تماس بگیرید.";

/// The folder the leads module ships.
fn shipped() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules/leads/engine")
}

fn copy_toml(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            copy_toml(&path, &to.join(name));
        } else if path.extension().is_some_and(|e| e == "toml") {
            std::fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

/// The site's engine folder: the shipped files as they are, and the three
/// files every site has of its own. The model class `writer` goes to the
/// provider `fake` on the node `hub`.
fn install(data_dir: &Path) -> PathBuf {
    let dir = data_dir.join("engine");
    copy_toml(&shipped(), &dir);
    for (name, text) in [
        ("budgets.toml", ""),
        ("routing.toml", "[classes.writer]\nhub = [\"fake\"]\n"),
        (
            "nodes.toml",
            "this_node = \"hub\"\n[roles]\nhub = [\"lead_follow_up\"]\n",
        ),
    ] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

async fn boot(data_dir: &Path) -> AppState {
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    build_state(Config::minimal(data_dir), modules, Capabilities::default())
        .await
        .unwrap()
}

/// Every model call costs the same small amount.
struct Flat;

impl CostModel for Flat {
    fn estimate(&self) -> i64 {
        1_000
    }
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        (1_000, usage.and_then(|u| u.cost_rial))
    }
}

/// The engine as the server's tick builds it, with the fake model in the
/// place of the HTTP providers.
struct Engine {
    runner: Runner,
    sched: Scheduler,
    runs: RunStore,
    journal: Journal,
}

fn engine(state: &AppState, cfg: &EngineConfig, ai: &Arc<FakeAi>) -> Engine {
    let (pool, clock) = (state.pool.clone(), state.clock.clone());
    let sink = Arc::new(FakeAlertSink::default());
    let jitter: Jitter = Arc::new(|_| std::time::Duration::ZERO);
    let mut providers: BTreeMap<String, Arc<dyn AiProvider>> = BTreeMap::new();
    providers.insert(
        "fake".into(),
        Arc::new(Guarded::new(
            ai.clone(),
            clock.clone(),
            sink.clone(),
            jitter,
            GuardLimits::from(&cfg.budgets),
        )),
    );
    let runs = RunStore::new(pool.clone(), clock.clone());
    let journal = Journal::new(pool.clone(), clock.clone());
    // Over the server's own proposals: the approval is the kernel's.
    let approvals = ApprovalStore::new(state.proposals.clone(), pool.clone());
    let runner = Runner::new(EngineDeps {
        runs: runs.clone(),
        journal: journal.clone(),
        approvals: approvals.clone(),
        budgets: BudgetGuard::new(
            pool.clone(),
            clock.clone(),
            cfg.budgets.clone(),
            sink.clone(),
        ),
        control: Control::new(pool.clone(), clock.clone()),
        gateway: Arc::new(Gateway::new(
            cfg.routing.clone(),
            &cfg.nodes.this_node,
            providers,
        )),
        commands: state.commands.clone(),
        configs: ConfigStore::new(pool.clone(), clock.clone()),
        owner: Actor::system(),
        clock: clock.clone(),
        ids: state.ids.clone(),
        sink,
        pool,
        cost: Arc::new(Flat),
        gate: state.agent.gate.clone(),
    });
    let sched = Scheduler::new(runs.clone(), Arc::new(approvals), clock);
    Engine {
        runner,
        sched,
        runs,
        journal,
    }
}

/// A booted site with the workflow installed, a signed-up owner, and the
/// subscription's bookmark set (its first scan only sets it).
struct Site {
    state: AppState,
    cfg: EngineConfig,
    ai: Arc<FakeAi>,
    owner: Ctx,
    dir: tempfile::TempDir,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _) = load_dir(&install(dir.path())).unwrap();
    let state = boot(dir.path()).await;
    // The owner's password is made at run time; no test signs in with it.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let pw = format!("pw-{}-{now}", std::process::id());
    let owner = auth::create_user(&state.pool, "owner", &pw, "admin")
        .await
        .unwrap();
    let s = Site {
        state,
        cfg,
        ai: Arc::new(FakeAi::default()),
        owner: Ctx::system(owner),
        dir,
    };
    assert_eq!(s.scan().await, 0);
    s.allow_sending().await;
    s
}

impl Site {
    /// The outreach rules as a site that sends has them: an opt-out line,
    /// and quiet hours that are not now (the server runs on the real clock,
    /// so the quiet hour is put two hours ahead of it).
    async fn allow_sending(&self) {
        let hour = self.tehran_hour();
        self.run(
            &self.owner,
            "crm.outreach.settings_set",
            json!({"optout_line": OPTOUT, "quiet_from_hour": (hour + 2) % 24,
                   "quiet_to_hour": (hour + 3) % 24}),
        )
        .await;
    }

    /// The quiet hours hold now: nothing may go out.
    async fn quiet_now(&self) {
        let hour = self.tehran_hour();
        self.run(
            &self.owner,
            "crm.outreach.settings_set",
            json!({"quiet_from_hour": hour, "quiet_to_hour": (hour + 2) % 24}),
        )
        .await;
    }

    fn tehran_hour(&self) -> u32 {
        use chrono::Timelike as _;
        self.state
            .clock
            .now()
            .with_timezone(&chrono_tz::Asia::Tehran)
            .hour()
    }

    async fn run(&self, ctx: &Ctx, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(ctx, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn turn_on(&self) {
        let out = self
            .run(
                &self.owner,
                "engine.workflow.set",
                json!({"name": WORKFLOW, "on": true}),
            )
            .await;
        assert_eq!(out, json!({"name": WORKFLOW, "on": true}));
    }

    /// A visitor's form, as the public route sends it.
    async fn lead(&self, consent: bool) -> String {
        self.lead_from(PHONE, consent).await
    }

    async fn lead_from(&self, phone: &str, consent: bool) -> String {
        let visitor = Ctx::system(Actor::visitor(self.state.modules.intake_perms()));
        let data = json!({"name": NAME, "phone": phone, "message": MESSAGE,
                          "page": PAGE, "consent": consent});
        let out = self
            .run(&visitor, "lead.intake", json!({ "data": data }))
            .await;
        out["id"].as_str().unwrap().to_owned()
    }

    async fn lead_data(&self, id: &str) -> (Value, i64) {
        let (data, version): (String, i64) =
            sqlx::query_as("SELECT data, version FROM leads_lead WHERE id = ?")
                .bind(id)
                .fetch_one(&self.state.pool)
                .await
                .unwrap();
        (serde_json::from_str(&data).unwrap(), version)
    }

    async fn lead_status(&self, id: &str) -> String {
        self.lead_data(id).await.0["status"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// A person answers the lead by hand.
    async fn answer(&self, id: &str) {
        let (mut data, version) = self.lead_data(id).await;
        data["status"] = json!("contacted");
        self.run(
            &self.owner,
            "lead.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await;
    }

    /// One pass of the subscription scan, as its job runs it.
    async fn scan(&self) -> u64 {
        let job = Ctx::system(Actor::job(&["subscription:system"]));
        self.run(&job, "subscription.scan", json!({})).await["scheduled"]
            .as_u64()
            .unwrap()
    }

    /// The waiting run-once jobs: `(command, run_at)`.
    async fn pending(&self) -> Vec<(String, String)> {
        sqlx::query_as(
            "SELECT command, run_at FROM job_once WHERE status = 'pending' ORDER BY rowid",
        )
        .fetch_all(&self.state.pool)
        .await
        .unwrap()
    }

    /// A day passes: the waiting jobs of `lead.followup.due` become due, and
    /// every due job runs, and those they schedule in turn.
    async fn a_day_passes(&self) {
        let past = to_db(self.state.clock.now() - chrono::Duration::minutes(1));
        sqlx::query(
            "UPDATE job_once SET run_at = ?
             WHERE status = 'pending' AND command = 'lead.followup.due'",
        )
        .bind(&past)
        .execute(&self.state.pool)
        .await
        .unwrap();
        while self.state.jobs.run_due().await.unwrap() > 0 {}
    }

    /// The scan finds the new lead and schedules its look a day later; then
    /// the day passes.
    async fn scan_and_wait(&self, new_leads: u64) {
        assert_eq!(self.scan().await, new_leads);
        let soonest = to_db(self.state.clock.now() + chrono::Duration::hours(23));
        for (command, run_at) in self.pending().await {
            assert_eq!(command, "lead.followup.due");
            assert!(run_at > soonest, "the look comes a day later: {run_at}");
        }
        // Before the day has passed nothing runs.
        assert_eq!(self.state.jobs.run_due().await.unwrap(), 0);
        self.a_day_passes().await;
        assert!(self.pending().await.is_empty());
    }

    /// The run of a lead, if one was started: `(id, status)`.
    async fn run_of(&self, lead: &str) -> Option<(RunId, String)> {
        let row: Option<(String, String)> = sqlx::query_as(
            "SELECT id, status FROM engine_run WHERE workflow = ? AND start_key = ?",
        )
        .bind(WORKFLOW)
        .bind(format!("lead:{lead}"))
        .fetch_optional(&self.state.pool)
        .await
        .unwrap();
        row.map(|(id, status)| (RunId(id), status))
    }

    async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql)
            .fetch_one(&self.state.pool)
            .await
            .unwrap()
    }

    /// The SMS waiting in the outbox: `(recipient, body)`.
    async fn sms(&self) -> Vec<(String, String)> {
        sqlx::query_as("SELECT recipient, body FROM outbox WHERE channel = 'sms' ORDER BY rowid")
            .fetch_all(&self.state.pool)
            .await
            .unwrap()
    }

    fn model_calls(&self) -> usize {
        self.ai.seen.lock().unwrap().len()
    }

    async fn invocations(&self) -> i64 {
        self.count("SELECT COUNT(*) FROM ai_invocation").await
    }

    fn engine(&self) -> Engine {
        engine(&self.state, &self.cfg, &self.ai)
    }

    /// The server stops and starts again on the same data.
    async fn restart(mut self) -> Site {
        self.state.pool.close().await;
        self.state.read_pool.close().await;
        self.state = boot(self.dir.path()).await;
        self
    }
}

/// The model's two replies: the tool call with the draft, then its closing
/// answer.
fn script_a_draft(ai: &FakeAi, lead: &str) {
    let mut script = ai.script.lock().unwrap();
    script.push_back(Ok(AiResponse {
        content: String::new(),
        tool_calls: vec![ToolCall {
            id: "call-1".into(),
            name: "lead__followup__send".into(),
            arguments: json!({"id": lead, "body": DRAFT}).to_string(),
        }],
        usage: None,
    }));
    script.push_back(Ok::<_, CapabilityError>(AiResponse {
        content: "پیش‌نویس برای تأیید فرستاده شد.".into(),
        tool_calls: vec![],
        usage: None,
    }));
}

#[tokio::test]
async fn the_shipped_workflow_loads_and_agrees_with_the_command_registry() {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _) = load_dir(&install(dir.path())).unwrap();
    let state = boot(dir.path()).await;
    check_against_registry(&cfg, &tool_autonomy(&state.commands)).unwrap();

    let def = &cfg.workflows[WORKFLOW];
    assert_eq!(def.role, WORKFLOW);
    assert_eq!(def.prompt(), Some(WORKFLOW));
    assert_eq!(def.input_keys(), ["id"]);
    assert!(def.max_turns >= 2);
    let role = &cfg.agents[WORKFLOW];
    assert_eq!(
        role.tools,
        ["lead.followup.check", "lead.read", "lead.followup.send"]
    );
    // It reads what a visitor supplied (the page), never who the visitor
    // is: so it may hold the one tool that sends.
    assert!(role.reads_untrusted && !role.reads_sensitive);
    assert!(cfg.policy.internal_writes.is_empty());
    // Installed, it is known and off: nobody has turned it on.
    let owner = Ctx::system(Actor {
        perms: vec!["engine:workflows".into()],
        ..Actor::system()
    });
    let list = state
        .commands
        .run(&owner, "engine.workflow.list", json!({}))
        .await
        .unwrap();
    assert_eq!(
        list["items"],
        json!([{
            "name": WORKFLOW,
            "role": WORKFLOW,
            "steps": [{"command": "lead.followup.check"}, {"command": "lead.read"},
                      {"model": WORKFLOW}],
            "on": false,
            "owner": null,
        }])
    );
}

#[tokio::test]
async fn an_unanswered_lead_gets_a_draft_the_owner_approves_across_a_restart() {
    let s = site().await;
    // a. A person turns the workflow on.
    s.turn_on().await;
    // b. A visitor's form with the consent tick; a day later the engine is
    // asked for one run, keyed by the lead.
    let lead = s.lead(true).await;
    s.scan_and_wait(1).await;
    let (run, status) = s.run_of(&lead).await.expect("a run for the lead");
    assert_eq!(status, "queued");
    assert_eq!(s.count("SELECT COUNT(*) FROM engine_run").await, 1);

    // c. The run: the check, the read, then the model, whose call parks the
    // run on an approval.
    script_a_draft(&s.ai, &lead);
    let e = s.engine();
    let row = e.runs.get(&run).await.unwrap().unwrap();
    assert_eq!(row.owner_sub.as_deref(), Some(s.owner.actor.sub.as_str()));
    assert_eq!(e.runner.work_once("w1").await.unwrap(), 1);
    let row = e.runs.get(&run).await.unwrap().unwrap();
    assert_eq!(row.status, RunStatus::Parked);
    let approval = row
        .parked_on
        .as_deref()
        .and_then(|p| p.strip_prefix("approval:"))
        .expect("parked on an approval")
        .to_owned();
    let steps = e.journal.steps(&run).await.unwrap();
    assert_eq!(
        steps.iter().map(|s| (s.kind, s.status)).collect::<Vec<_>>(),
        [
            (StepKind::Tool, StepStatus::Done),
            (StepKind::Tool, StepStatus::Done),
            (StepKind::Model, StepStatus::Done),
            (StepKind::Tool, StepStatus::Started),
        ]
    );
    assert_eq!(steps[0].output, Some(json!({"result": {"waiting": true}})));
    assert_eq!(
        steps[1].output,
        Some(json!({"result": {"id": lead, "data": {"page": PAGE, "status": "new"}}}))
    );
    // What the model was sent: the page and the status, and nothing about
    // the person. It was offered the role's three tools and no other.
    assert_eq!(s.model_calls(), 1);
    let seen = s.ai.seen.lock().unwrap()[0].clone();
    let sent = serde_json::to_string(&seen).unwrap();
    for (i, value) in [NAME, PHONE, MESSAGE].into_iter().enumerate() {
        assert!(
            !sent.contains(value),
            "the model was sent private value {i}"
        );
    }
    assert!(seen.messages[1].content.contains(&lead));
    assert!(seen.messages[1].content.contains(PAGE));
    let mut offered: Vec<&str> = seen.tools.iter().map(|t| t.name.as_str()).collect();
    offered.sort_unstable();
    assert_eq!(
        offered,
        [
            "lead__followup__check",
            "lead__followup__send",
            "lead__read"
        ]
    );

    // d. The draft waits in the owner's inbox, and nothing is sent.
    // An assistant that previews the same call learns the page, not the name.
    let assistant = Ctx::system(Actor::agent_for(&s.owner.actor));
    let seen = s
        .state
        .commands
        .dry_run(
            &assistant,
            "lead.followup.send",
            json!({"id": lead, "body": DRAFT}),
        )
        .await
        .unwrap()
        .expect("a preview");
    assert_eq!(seen["sms"]["to"], json!({"page": PAGE}));
    let draft_of = |view: karb_core::inbox::InboxView| {
        assert!(view.failed.is_empty());
        let item = view
            .items
            .into_iter()
            .find(|i| i.source == "proposal")
            .expect("a proposal in the inbox");
        assert_eq!(item.detail["command"], "lead.followup.send");
        assert_eq!(item.detail["origin"], "engine");
        assert_eq!(
            item.detail["input"],
            json!({"id": lead, "body": DRAFT}),
            "the owner reads the draft"
        );
        // What approving would do, and to whom: shown to the person only.
        assert_eq!(
            item.detail["preview"]["sms"]["to"],
            json!({"page": PAGE, "name": NAME})
        );
        assert_eq!(
            item.detail["preview"]["after"],
            json!({"status": "contacted"})
        );
        assert!(item.approve.is_some() && item.reject.is_some());
        item.id
    };
    assert_eq!(draft_of(s.state.inbox.waiting(&s.owner).await), approval);
    assert!(s.sms().await.is_empty());
    assert_eq!(s.lead_status(&lead).await, "new");
    drop(e);

    // e. The server restarts. The run and the draft are still there.
    let s = s.restart().await;
    let e = s.engine();
    assert_eq!(e.sched.tick().await.unwrap().resumed, 0);
    assert_eq!(e.runner.work_once("w2").await.unwrap(), 0);
    assert_eq!(
        e.runs.get(&run).await.unwrap().unwrap().status,
        RunStatus::Parked
    );
    assert_eq!(draft_of(s.state.inbox.waiting(&s.owner).await), approval);
    assert!(s.sms().await.is_empty());

    // An approval in the quiet hours sends nothing and settles nothing: the
    // draft still waits, and the same approval works in the day.
    s.quiet_now().await;
    let held = s
        .state
        .commands
        .run(
            &s.owner,
            "proposal.decide",
            json!({"id": approval, "approve": true}),
        )
        .await
        .unwrap_err();
    assert!(format!("{held:?}").contains("quiet_hours"), "{held:?}");
    assert!(s.sms().await.is_empty());
    assert_eq!(s.lead_status(&lead).await, "new");
    // The inbox says why approving now would not send.
    let view = s.state.inbox.waiting(&s.owner).await;
    let waiting = view.items.iter().find(|i| i.source == "proposal").unwrap();
    assert_eq!(waiting.detail["preview"]["held"], "quiet_hours");
    assert_eq!(draft_of(view), approval);
    s.allow_sending().await;

    // The owner approves: now the message is queued for the lead's number,
    // and the lead is marked.
    let out = s
        .run(
            &s.owner,
            "proposal.decide",
            json!({"id": approval, "approve": true}),
        )
        .await;
    assert_eq!(out["status"], "approved");
    assert_eq!(
        s.sms().await,
        [(PHONE.to_owned(), format!("{DRAFT}\n{OPTOUT}"))],
        "the opt-out line is added"
    );
    assert_eq!(s.lead_status(&lead).await, "contacted");
    // The send is the owner's act, and its record names the run.
    let (actor, kind, cause): (String, String, Option<String>) = sqlx::query_as(
        "SELECT actor, actor_kind, cause FROM event_log WHERE event = 'lead.followup_sent'",
    )
    .fetch_one(&s.state.pool)
    .await
    .unwrap();
    assert_eq!(
        (actor.as_str(), kind.as_str()),
        (s.owner.actor.sub.as_str(), "human")
    );
    assert!(
        cause
            .as_deref()
            .is_some_and(|c| c.starts_with(&format!("engine:{}:", run.0))),
        "{cause:?}"
    );

    // The run takes the approver's result, hears the model's closing
    // answer and ends.
    assert_eq!(e.sched.tick().await.unwrap().resumed, 1);
    assert_eq!(e.runner.work_once("w2").await.unwrap(), 1);
    assert_eq!(
        e.runs.get(&run).await.unwrap().unwrap().status,
        RunStatus::Done
    );
    let steps = e.journal.steps(&run).await.unwrap();
    assert_eq!(steps.len(), 5);
    assert_eq!(steps[3].output, Some(json!({"result": {"queued": true}})));
    assert_eq!(s.model_calls(), 2);
    assert_eq!(s.invocations().await, 2);
    // One message, however often the passes run again.
    s.a_day_passes().await;
    e.sched.tick().await.unwrap();
    assert_eq!(e.runner.work_once("w2").await.unwrap(), 0);
    assert_eq!(s.sms().await.len(), 1);

    // The event log names what happened and never the person or the text.
    let rows: Vec<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT event, before, after FROM event_log ORDER BY seq")
            .fetch_all(&s.state.pool)
            .await
            .unwrap();
    let log = format!("{rows:?}");
    for (i, value) in [NAME, PHONE, MESSAGE, DRAFT].into_iter().enumerate() {
        assert!(
            !log.contains(value),
            "the event log holds private value {i}"
        );
    }
}

#[tokio::test]
async fn an_answered_lead_makes_no_model_call() {
    let s = site().await;
    s.turn_on().await;
    // Answered before the day has passed: no run is asked for.
    let early = s.lead(true).await;
    // Answered after its run was queued, before the runner works it.
    // Another person: one number's answer settles all of its requests.
    let late = s.lead_from("09120000001", true).await;
    assert_eq!(s.scan().await, 2);
    s.answer(&early).await;
    s.a_day_passes().await;
    assert!(s.pending().await.is_empty());
    assert!(s.run_of(&early).await.is_none());
    let (run, status) = s.run_of(&late).await.expect("a run for the late lead");
    assert_eq!(status, "queued");
    assert_eq!(s.count("SELECT COUNT(*) FROM engine_run").await, 1);

    s.answer(&late).await;
    let e = s.engine();
    assert_eq!(e.runner.work_once("w1").await.unwrap(), 1);
    // The run ends at its first step: the lead no longer waits.
    assert_eq!(
        e.runs.get(&run).await.unwrap().unwrap().status,
        RunStatus::Done
    );
    let steps = e.journal.steps(&run).await.unwrap();
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0].output, Some(json!({"result": {"waiting": false}})));

    assert_eq!(s.model_calls(), 0);
    assert_eq!(s.invocations().await, 0);
    assert_eq!(s.count("SELECT COUNT(*) FROM wallet_hold").await, 0);
    assert_eq!(s.count("SELECT COUNT(*) FROM proposal").await, 0);
    assert!(s.sms().await.is_empty());
    assert!(s.state.inbox.waiting(&s.owner).await.items.is_empty());
}

#[tokio::test]
async fn a_lead_without_the_consent_tick_starts_nothing() {
    let s = site().await;
    s.turn_on().await;
    let lead = s.lead(false).await;
    s.scan_and_wait(1).await;
    assert!(s.run_of(&lead).await.is_none());
    assert_eq!(s.count("SELECT COUNT(*) FROM engine_run").await, 0);
    assert_eq!(s.engine().runner.work_once("w1").await.unwrap(), 0);
    assert_eq!(s.model_calls(), 0);
    assert_eq!(s.invocations().await, 0);
    assert!(s.sms().await.is_empty());
    assert_eq!(s.lead_status(&lead).await, "new");
}

#[tokio::test]
async fn a_workflow_nobody_turned_on_starts_nothing() {
    let s = site().await;
    let lead = s.lead(true).await;
    s.scan_and_wait(1).await;
    // The look happened and asked; the engine started nothing.
    assert_eq!(
        s.count("SELECT COUNT(*) FROM event_log WHERE event = 'lead.followup_due'")
            .await,
        1
    );
    assert!(s.run_of(&lead).await.is_none());
    assert_eq!(s.engine().runner.work_once("w1").await.unwrap(), 0);
    assert_eq!(s.model_calls(), 0);
    assert!(s.sms().await.is_empty());
}

/// A site with a queued run for one consented lead.
async fn queued() -> (Site, String, RunId) {
    let s = site().await;
    s.turn_on().await;
    let lead = s.lead(true).await;
    s.scan_and_wait(1).await;
    let (run, status) = s.run_of(&lead).await.expect("a run for the lead");
    assert_eq!(status, "queued");
    (s, lead, run)
}

async fn status_of(e: &Engine, run: &RunId) -> RunStatus {
    e.runs.get(run).await.unwrap().unwrap().status
}

#[tokio::test]
async fn an_approval_given_before_a_restart_is_resumed_after_it() {
    let (s, lead, run) = queued().await;
    script_a_draft(&s.ai, &lead);
    let e = s.engine();
    e.runner.work_once("w1").await.unwrap();
    let parked = e.runs.get(&run).await.unwrap().unwrap().parked_on.unwrap();
    let approval = parked.strip_prefix("approval:").unwrap().to_owned();
    s.run(
        &s.owner,
        "proposal.decide",
        json!({"id": approval, "approve": true}),
    )
    .await;
    drop(e);

    let s = s.restart().await;
    let e = s.engine();
    assert_eq!(e.sched.tick().await.unwrap().resumed, 1);
    assert_eq!(e.runner.work_once("w2").await.unwrap(), 1);
    assert_eq!(status_of(&e, &run).await, RunStatus::Done);
    assert_eq!(s.sms().await.len(), 1);
}

#[tokio::test]
async fn with_the_sites_ai_setting_off_the_run_waits_and_no_model_is_called() {
    let (s, _lead, run) = queued().await;
    s.run(
        &s.owner,
        "settings.update",
        json!({"group": "ai", "value": {"mode": "off"}, "version": 0}),
    )
    .await;
    let e = s.engine();
    e.runner.work_once("w1").await.unwrap();
    assert_ne!(status_of(&e, &run).await, RunStatus::Done);
    assert_ne!(status_of(&e, &run).await, RunStatus::Failed);
    assert_eq!(s.model_calls(), 0);
    assert_eq!(s.invocations().await, 0);
    assert!(s.sms().await.is_empty());
}

#[tokio::test]
async fn an_empty_wallet_ends_the_run_without_calling_the_model() {
    let (s, _lead, run) = queued().await;
    sqlx::query(
        "INSERT INTO wallet (id, balance_rial, created_at) VALUES (1, 1, '2026-01-01T00:00:00.000Z')",
    )
    .execute(&s.state.pool)
    .await
    .unwrap();
    let e = s.engine();
    e.runner.work_once("w1").await.unwrap();
    assert_eq!(status_of(&e, &run).await, RunStatus::OverBudget);
    assert_eq!(s.model_calls(), 0);
    assert!(s.sms().await.is_empty());
}

#[tokio::test]
async fn a_run_whose_owner_is_gone_fails_and_calls_no_model() {
    let (s, _lead, run) = queued().await;
    sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(&s.owner.actor.sub)
        .execute(&s.state.pool)
        .await
        .unwrap();
    let e = s.engine();
    e.runner.work_once("w1").await.unwrap();
    assert_eq!(status_of(&e, &run).await, RunStatus::Failed);
    assert_eq!(s.model_calls(), 0);
    assert!(s.sms().await.is_empty());
}

/// The server's own tick, not a runner built by the test. Its provider
/// refuses at once, so only the steps before the model can finish.
#[tokio::test]
async fn the_servers_own_tick_takes_up_a_queued_run() {
    let (s, _lead, run) = queued().await;
    s.state.pool.close().await;
    s.state.read_pool.close().await;
    let mut config = Config::minimal(s.dir.path());
    config.ai = vec![AiConfig {
        id: "fake".into(),
        api_base: "http://127.0.0.1:1/v1".parse().unwrap(),
        model: "m".into(),
        token: None,
        timeout_secs: 1,
        local: false,
    }];
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let (_app, state) = build_app_with(config, modules, Capabilities::default())
        .await
        .unwrap();
    let journal = Journal::new(state.pool.clone(), state.clock.clone());
    let mut done = 0;
    for _ in 0..100 {
        let steps = journal.steps(&run).await.unwrap();
        done = steps
            .iter()
            .filter(|s| s.status == StepStatus::Done)
            .count();
        if done >= 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert!(
        done >= 2,
        "the tick did not work the run: {done} steps done"
    );
}

/// The look a day later is the job the subscription scheduled, and the
/// event says which one.
#[tokio::test]
async fn the_due_event_names_the_scheduled_job_as_its_cause() {
    let (s, _lead, _run) = queued().await;
    let cause: String =
        sqlx::query_scalar("SELECT cause FROM event_log WHERE event = 'lead.followup_due'")
            .fetch_one(&s.state.pool)
            .await
            .unwrap();
    let job = cause.strip_prefix("once:").expect("a run-once job");
    let command: String = sqlx::query_scalar("SELECT command FROM job_once WHERE id = ?")
        .bind(job)
        .fetch_one(&s.state.pool)
        .await
        .unwrap();
    assert_eq!(command, "lead.followup.due");
}
