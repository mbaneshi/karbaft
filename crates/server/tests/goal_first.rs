//! The first goal, end to end (the founder's approval of 2026-12-27): "at
//! least 90% of enquiries get a first answer within 24 hours", on a
//! synthetic site, locally, with a fake model and no real provider.
//!
//! Each test prints its table (`cargo test --features goals --test
//! goal_first -- --nocapture`). The columns keep four things apart:
//! - proposed: drafts the follow-up put in the inbox;
//! - approved / rejected: what a person decided;
//! - sent / delivered: what the outbox says became of the message;
//! - in time: what the goal counts, a person's answer, or a message queued
//!   before the deadline and confirmed delivered since. The outbox keeps that
//!   a message arrived, not when.
//!
//! "Answered" is a first response, not a solved question: the follow-up
//! says the request was received.

#![cfg(all(feature = "goals", feature = "leads", feature = "appointments"))]

use karb_core::auth::{self, Actor};
use karb_core::capability::{
    AiProvider, AiRequest, AiResponse, AiUsage, Capabilities, CapabilityError, ToolCall,
};
use karb_core::clock::FixedClock;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_engine::gateway::Jitter;
use karb_engine::{
    ApprovalStore, BudgetGuard, ConfigStore, Control, CostModel, EngineConfig, EngineDeps,
    FakeAlertSink, Gateway, GuardLimits, Guarded, Journal, RunStore, Runner, Scheduler, load_dir,
};
use karb_module_goals::Period;
use karb_server::app::{AppState, build_state};
use karb_server::goals::{GoalReport, Goals, Standing, Window, window};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const WORKFLOW: &str = "lead_follow_up";
const PAGE: &str = "contact";
const OPTOUT: &str = "لغو۱۱";
const DRAFT: &str = "سلام، درخواست شما به دست ما رسید. به‌زودی با شما تماس می‌گیریم.";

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

struct Flat;

impl CostModel for Flat {
    fn estimate(&self) -> i64 {
        1_000
    }
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        (1_000, usage.and_then(|u| u.cost_rial))
    }
}

/// A fake model that drafts for whichever lead its run reads: it finds the
/// lead's id in the request, calls the send tool with the fixed draft, and
/// closes once the tool has answered. It counts its calls.
#[derive(Default)]
struct Drafter {
    leads: Mutex<Vec<String>>,
    calls: Mutex<usize>,
}

#[async_trait::async_trait]
impl AiProvider for Drafter {
    fn id(&self) -> &str {
        "fake"
    }
    async fn complete(&self, req: &AiRequest) -> Result<AiResponse, CapabilityError> {
        *self.calls.lock().unwrap() += 1;
        let text: String = req.messages.iter().map(|m| m.content.as_str()).collect();
        let answered = req.messages.iter().any(|m| !m.tool_calls.is_empty());
        if answered {
            return Ok(AiResponse {
                content: "پیش‌نویس برای تأیید فرستاده شد.".into(),
                tool_calls: vec![],
                usage: None,
            });
        }
        let lead = self
            .leads
            .lock()
            .unwrap()
            .iter()
            .find(|id| text.contains(id.as_str()))
            .cloned()
            .expect("the run names a known lead");
        Ok(AiResponse {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "call-1".into(),
                name: "lead__followup__send".into(),
                arguments: json!({"id": lead, "body": DRAFT}).to_string(),
            }],
            usage: None,
        })
    }
}

struct Engine {
    runner: Runner,
    sched: Scheduler,
}

fn engine(state: &AppState, cfg: &EngineConfig, ai: &Arc<Drafter>) -> Engine {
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
    let approvals = ApprovalStore::new(state.proposals.clone(), pool.clone());
    let runner = Runner::new(EngineDeps {
        runs: runs.clone(),
        journal,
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
    let sched = Scheduler::new(runs, Arc::new(approvals), clock);
    Engine { runner, sched }
}

/// One synthetic enquiry and what the test means it to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Answered by a person, in time.
    Staff,
    /// Nobody answered, and its deadline passed before the goal could act.
    Late,
    /// Nobody answered; its deadline is near. The goal can help.
    AtRisk,
    /// As `AtRisk`, but the form had no consent tick.
    NoConsent,
    /// As `AtRisk`, from a number whose other enquiry was already answered.
    SameNumber,
}

struct Site {
    state: AppState,
    cfg: EngineConfig,
    ai: Arc<Drafter>,
    owner: Ctx,
    dir: tempfile::TempDir,
    leads: Vec<(String, Kind)>,
}

async fn site() -> Site {
    let dir = tempfile::tempdir().unwrap();
    let (cfg, _) = load_dir(&install(dir.path())).unwrap();
    let state = boot(dir.path()).await;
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
        ai: Arc::new(Drafter::default()),
        owner: Ctx::system(owner),
        dir,
        leads: Vec::new(),
    };
    s.allow_sending().await;
    s.run(
        &s.owner,
        "engine.workflow.set",
        json!({"name": WORKFLOW, "on": true}),
    )
    .await;
    s
}

impl Site {
    async fn allow_sending(&self) {
        use chrono::Timelike as _;
        let hour = self
            .state
            .clock
            .now()
            .with_timezone(&chrono_tz::Asia::Tehran)
            .hour();
        self.run(
            &self.owner,
            "crm.outreach.settings_set",
            json!({"optout_line": OPTOUT, "quiet_from_hour": (hour + 2) % 24,
                   "quiet_to_hour": (hour + 3) % 24}),
        )
        .await;
    }

    async fn run(&self, ctx: &Ctx, command: &str, input: Value) -> Value {
        self.state
            .commands
            .run(ctx, command, input)
            .await
            .unwrap_or_else(|e| panic!("{command}: {e:?}"))
    }

    async fn count(&self, sql: &'static str) -> i64 {
        sqlx::query_scalar(sql)
            .fetch_one(&self.state.pool)
            .await
            .unwrap()
    }

    /// A visitor's form, arrived `hours_ago`.
    async fn enquiry(&mut self, n: usize, kind: Kind, hours_ago: i64) -> String {
        let phone = match kind {
            Kind::SameNumber => "09120000000".to_owned(),
            _ => format!("0912{n:07}"),
        };
        let visitor = Ctx::system(Actor::visitor(self.state.modules.intake_perms()));
        let data = json!({"name": "نام آزمایشی", "phone": phone, "message": "پیام آزمایشی",
                          "page": PAGE, "consent": kind != Kind::NoConsent});
        let out = self
            .run(&visitor, "lead.intake", json!({ "data": data }))
            .await;
        let id = out["id"].as_str().unwrap().to_owned();
        sqlx::query(
            "UPDATE leads_lead SET created_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?) WHERE id = ?",
        )
        .bind(format!("-{hours_ago} hours"))
        .bind(&id)
        .execute(&self.state.pool)
        .await
        .unwrap();
        self.ai.leads.lock().unwrap().push(id.clone());
        self.leads.push((id.clone(), kind));
        id
    }

    /// A person answers an enquiry by hand.
    async fn answer(&self, id: &str) {
        let (data, version): (String, i64) =
            sqlx::query_as("SELECT data, version FROM leads_lead WHERE id = ?")
                .bind(id)
                .fetch_one(&self.state.pool)
                .await
                .unwrap();
        let mut data: Value = serde_json::from_str(&data).unwrap();
        data["status"] = json!("contacted");
        self.run(
            &self.owner,
            "lead.update",
            json!({"id": id, "version": version, "data": data}),
        )
        .await;
    }

    /// The twenty enquiries of the demonstration: fourteen answered in time
    /// by staff (one of them the answered twin of `SameNumber`), two late,
    /// two the goal can help, one without consent, one from a number already
    /// answered.
    async fn twenty(&mut self) {
        // The twin first, so "same number" finds it answered.
        let twin = self.enquiry(0, Kind::SameNumber, 10).await;
        self.leads.last_mut().unwrap().1 = Kind::Staff;
        self.answer(&twin).await;
        for n in 1..=13 {
            let id = self.enquiry(n, Kind::Staff, 10).await;
            self.answer(&id).await;
        }
        for n in 14..=15 {
            self.enquiry(n, Kind::Late, 30).await;
        }
        for n in 16..=17 {
            self.enquiry(n, Kind::AtRisk, 20).await;
        }
        self.enquiry(18, Kind::NoConsent, 20).await;
        self.enquiry(19, Kind::SameNumber, 20).await;
        assert_eq!(self.leads.len(), 20);
    }

    /// The good conditions: sixteen answered in time by staff, three the goal
    /// can help, one already late. Nothing the goal cannot help.
    async fn good_twenty(&mut self) {
        for n in 0..16 {
            let id = self.enquiry(n, Kind::Staff, 10).await;
            self.answer(&id).await;
        }
        for n in 16..19 {
            self.enquiry(n, Kind::AtRisk, 20).await;
        }
        self.enquiry(19, Kind::Late, 30).await;
        assert_eq!(self.leads.len(), 20);
    }

    /// The owner's goal: at least 90% get a first answer within 24 hours;
    /// the goal acts 6 hours before a deadline.
    async fn goal(&self, on: bool) -> String {
        let data = json!({"title": "پاسخ اول ظرف ۲۴ ساعت", "measure": "first_answer_within",
                          "param": 24, "target": 90, "direction": "at_least",
                          "period": "month", "act_before": 6, "on": on});
        self.run(&self.owner, "goal.create", json!({ "data": data }))
            .await["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// One pass of the goals job over the demonstration's span: the last
    /// three days, ending `ends_in_hours` from now (0: the span has ended).
    async fn pass(&self, ends_in_hours: i64) -> Vec<GoalReport> {
        let now = self.state.clock.now();
        let over = Window {
            from: now - chrono::Duration::days(3),
            to: now + chrono::Duration::hours(ends_in_hours),
        };
        Goals::of(&self.state)
            .pass(
                &self.state.commands,
                &Goals::job_ctx(&self.state),
                Some(over),
            )
            .await
            .unwrap()
    }

    /// The jobs the goal's steps queued run, and every engine run goes as far
    /// as it can: each follow-up drafts once and waits for its approval.
    async fn work(&self) {
        while self.state.jobs.run_due().await.unwrap() > 0 {}
        let e = engine(&self.state, &self.cfg, &self.ai);
        e.sched.tick().await.unwrap();
        while e.runner.work_once("w").await.unwrap() > 0 {}
    }

    /// The drafts waiting for a person, by lead.
    async fn drafts(&self) -> Vec<(String, String)> {
        sqlx::query_as(
            "SELECT id, json_extract(input, '$.id') FROM proposal
             WHERE command = 'lead.followup.send' AND status = 'pending' ORDER BY rowid",
        )
        .fetch_all(&self.state.pool)
        .await
        .unwrap()
    }

    async fn decide(&self, proposal: &str, approve: bool) {
        self.run(
            &self.owner,
            "proposal.decide",
            json!({"id": proposal, "approve": approve}),
        )
        .await;
    }

    /// What the provider later reports for the message to `lead`.
    async fn report_delivery(&self, lead: &str, delivered: bool) {
        sqlx::query(
            "UPDATE outbox SET status = 'sent', delivery = ?
             WHERE id = (SELECT outbox_id FROM leads_answer WHERE lead = ?)",
        )
        .bind(if delivered {
            "delivered"
        } else {
            "undelivered"
        })
        .bind(lead)
        .execute(&self.state.pool)
        .await
        .unwrap();
    }

    /// Time passes: every enquiry and answer moves `hours` into the past.
    async fn hours_pass(&self, hours: i64) {
        for sql in [
            "UPDATE leads_lead SET created_at = strftime('%Y-%m-%dT%H:%M:%fZ', created_at, ?)",
            "UPDATE leads_answer SET person_at = strftime('%Y-%m-%dT%H:%M:%fZ', person_at, ?)",
            "UPDATE leads_answer SET message_at = strftime('%Y-%m-%dT%H:%M:%fZ', message_at, ?)",
        ] {
            sqlx::query(sql)
                .bind(format!("-{hours} hours"))
                .execute(&self.state.pool)
                .await
                .unwrap();
        }
    }

    fn model_calls(&self) -> usize {
        *self.ai.calls.lock().unwrap()
    }

    async fn restart(mut self) -> Site {
        self.state.pool.close().await;
        self.state.read_pool.close().await;
        self.state = boot(self.dir.path()).await;
        self
    }

    /// The demonstration's table: one line per goal.
    async fn table(&self, title: &str, reports: &[GoalReport]) -> Row {
        let row = Row {
            at_risk: reports.first().map_or(0, |r| r.at_risk),
            proposed: self
                .count("SELECT COUNT(*) FROM proposal WHERE command = 'lead.followup.send'")
                .await,
            approved: self
                .count("SELECT COUNT(*) FROM proposal WHERE command = 'lead.followup.send' AND status = 'approved'")
                .await,
            rejected: self
                .count("SELECT COUNT(*) FROM proposal WHERE command = 'lead.followup.send' AND status = 'rejected'")
                .await,
            sent: self
                .count("SELECT COUNT(*) FROM outbox WHERE channel = 'sms' AND id IN (SELECT outbox_id FROM leads_answer)")
                .await,
            delivered: self
                .count("SELECT COUNT(*) FROM outbox WHERE delivery = 'delivered' AND id IN (SELECT outbox_id FROM leads_answer)")
                .await,
        };
        println!("\n== {title}");
        println!(
            "{:<20} {:>7} {:>8} {:>8} {:>8} {:>5} {:>9} {:>7} {:>5} {:>4} {:>6} {:>9}",
            "goal",
            "at risk",
            "proposed",
            "approved",
            "rejected",
            "sent",
            "delivered",
            "in time",
            "late",
            "open",
            "share",
            "result"
        );
        for r in reports {
            println!(
                "{:<20} {:>7} {:>8} {:>8} {:>8} {:>5} {:>9} {:>7} {:>5} {:>4} {:>6} {:>9}",
                r.measure,
                r.at_risk,
                row.proposed,
                row.approved,
                row.rejected,
                row.sent,
                row.delivered,
                r.hit,
                r.miss,
                r.open,
                r.value.map_or("-".to_owned(), |v| format!("{v:.0}%")),
                format!("{:?}", r.standing),
            );
            println!("   detail: {}", r.detail);
        }
        println!(
            "   in time = a person's answer, or a follow-up queued before the deadline and confirmed delivered since.\n   late = deadline passed without that. open = still inside its 24 hours; counts for neither side.\n   \"answered\" is a first response (the request was received), not a solved question."
        );
        row
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Row {
    at_risk: usize,
    proposed: i64,
    approved: i64,
    rejected: i64,
    sent: i64,
    delivered: i64,
}

fn only(reports: &[GoalReport]) -> &GoalReport {
    assert_eq!(reports.len(), 1, "{reports:?}");
    &reports[0]
}

/// Case 1. With the goal off, nothing acts: the four that could be helped
/// run out of time, and the share stays under 90.
#[tokio::test]
async fn with_the_goal_off_the_number_stays_under_ninety() {
    let mut s = site().await;
    s.twenty().await;
    let goal = s.goal(false).await;
    // An off goal is neither counted nor acted on.
    assert!(s.pass(1).await.is_empty());
    s.work().await;
    assert!(s.drafts().await.is_empty());

    // The day ends: the goal is switched on only to read the number.
    s.hours_pass(6).await;
    let (data, version): (String, i64) =
        sqlx::query_as("SELECT data, version FROM goals_goal WHERE id = ?")
            .bind(&goal)
            .fetch_one(&s.state.pool)
            .await
            .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["on"] = json!(true);
    data["act_before"] = json!(1);
    s.run(
        &s.owner,
        "goal.update",
        json!({"id": goal, "version": version, "data": data}),
    )
    .await;
    // Nothing is at risk any more: every deadline has passed.
    let reports = s.pass(0).await;
    let row = s
        .table("with refusals and failures, case 1: goal off", &reports)
        .await;
    let r = only(&reports);
    assert_eq!((r.hit, r.miss, r.open), (14, 6, 0));
    assert_eq!(r.standing, Standing::Missed);
    assert_eq!(row.proposed, 0);
    assert_eq!(s.model_calls(), 0);
}

/// Case 2 and 3. With the goal on, it finds the four at risk before their
/// deadline and starts the follow-up for the two it can help; the other two
/// it reports skipped. One draft is approved and delivered; the other is
/// rejected and nothing is sent. A third run is approved, but the message is
/// not delivered: an action without an outcome.
#[tokio::test]
async fn with_the_goal_on_it_acts_before_the_deadline_and_counts_only_outcomes() {
    let mut s = site().await;
    s.twenty().await;
    // A third enquiry it can help, for the undelivered message.
    let extra = s.enquiry(20, Kind::AtRisk, 20).await;
    s.goal(true).await;

    let first = s.pass(1).await;
    let r = only(&first);
    assert_eq!(r.at_risk, 5, "two late ones are past helping");
    assert_eq!((r.started, r.skipped), (3, 2), "no consent, same number");
    assert_eq!(r.standing, Standing::Behind);
    s.work().await;
    let drafts = s.drafts().await;
    assert_eq!(drafts.len(), 3, "one draft per enquiry it could help");
    // Nothing leaves before a person decides.
    assert_eq!(
        s.count("SELECT COUNT(*) FROM outbox WHERE channel = 'sms'")
            .await,
        0
    );
    s.table(
        "with refusals and failures, case 2: goal on, drafts waiting",
        &first,
    )
    .await;

    let at_risk: Vec<&str> = s
        .leads
        .iter()
        .filter(|(_, k)| *k == Kind::AtRisk)
        .map(|(id, _)| id.as_str())
        .collect();
    let draft_for = |lead: &str| {
        drafts
            .iter()
            .find(|(_, l)| l == lead)
            .map(|(p, _)| p.clone())
            .unwrap()
    };
    let (good, refused) = (at_risk[0], at_risk[1]);
    s.decide(&draft_for(good), true).await;
    s.decide(&draft_for(refused), false).await;
    s.decide(&draft_for(&extra), true).await;
    s.report_delivery(good, true).await;
    s.report_delivery(&extra, false).await;

    // While their deadlines are still ahead, the queued-but-unconfirmed and
    // the refused one are open.
    let mid = s.pass(1).await;
    s.table(
        "with refusals and failures, case 3: decided, before the deadlines",
        &mid,
    )
    .await;

    // The deadlines pass.
    s.hours_pass(6).await;
    let end = s.pass(0).await;
    let row = s
        .table(
            "with refusals and failures, case 3: after the deadlines",
            &end,
        )
        .await;
    let r = only(&end);
    // 14 by staff + 1 delivered follow-up.
    assert_eq!((r.hit, r.miss, r.open), (15, 6, 0), "{}", r.detail);
    assert_eq!(r.detail["message_delivered"], 1);
    assert_eq!(r.detail["message_undelivered"], 1);
    assert_eq!(r.standing, Standing::Missed);
    assert_eq!(
        row,
        Row {
            at_risk: 0,
            proposed: 3,
            approved: 2,
            rejected: 1,
            sent: 2,
            delivered: 1,
        }
    );
    // The refused draft sent nothing: its enquiry has no answer at all.
    let none: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leads_answer WHERE lead = ?")
        .bind(refused)
        .fetch_one(&s.state.pool)
        .await
        .unwrap();
    assert_eq!(none, 0);
}

/// Case 4. "Stop all agents": the goal still counts, and starts nothing.
#[tokio::test]
async fn stop_all_agents_counts_but_starts_nothing() {
    let mut s = site().await;
    s.twenty().await;
    s.goal(true).await;
    s.run(&s.owner, "engine.pause_agents", json!({"on": true}))
        .await;
    let reports = s.pass(1).await;
    s.table(
        "with refusals and failures, case 4: agents stopped",
        &reports,
    )
    .await;
    let r = only(&reports);
    assert!(r.stopped);
    // Reading goes on while stopped: the four at risk are counted, none
    // is acted on.
    assert_eq!((r.at_risk, r.started, r.skipped), (4, 0, 0));
    assert_eq!((r.hit, r.miss, r.open), (14, 2, 4));
    s.work().await;
    assert!(s.drafts().await.is_empty());
    assert_eq!(s.model_calls(), 0);
    // Started again, it acts.
    s.run(&s.owner, "engine.pause_agents", json!({"on": false}))
        .await;
    assert_eq!(only(&s.pass(1).await).started, 2);
}

/// Case 6. A restart between the goal's step and the draft: the enquiry
/// still gets one draft, however often the goal asks again.
#[tokio::test]
async fn a_restart_in_the_middle_gives_no_enquiry_two_drafts() {
    let mut s = site().await;
    s.twenty().await;
    s.goal(true).await;
    assert_eq!(only(&s.pass(1).await).started, 2);
    // Down before the queued jobs ran.
    let s = s.restart().await;
    assert_eq!(only(&s.pass(1).await).started, 2, "asked again");
    s.work().await;
    assert_eq!(only(&s.pass(1).await).started, 2, "and again");
    s.work().await;
    assert_eq!(s.drafts().await.len(), 2);
    assert_eq!(
        s.count("SELECT COUNT(*) FROM engine_run WHERE workflow = 'lead_follow_up'")
            .await,
        2
    );
    assert_eq!(s.model_calls(), 2, "one model call per draft, no more");
}

/// Case 5. The same code runs a goal of another module: bookings kept.
/// Ten synthetic bookings, written as rows (not through the booking
/// commands): five attended, two missed, two cancelled, one still to come.
/// A cancelled booking counts for neither side: the patient told the clinic,
/// so it says nothing about whether booked patients come.
#[tokio::test]
async fn a_goal_of_another_module_runs_through_the_same_code() {
    let s = site().await;
    let data = json!({"title": "نوبت‌هایی که بیمار آمد", "measure": "bookings_kept",
                      "param": 1, "target": 80, "period": "week", "on": true});
    s.run(&s.owner, "goal.create", json!({ "data": data }))
        .await;
    // Before any booking: nothing decided, so no standing either way.
    let empty = s.pass(1).await;
    s.table("bookings kept, case 5: no bookings yet", &empty)
        .await;
    assert_eq!(only(&empty).standing, Standing::NoData);
    assert_eq!(only(&s.pass(0).await).standing, Standing::NoData);

    let rows = [
        ("attended", -50),
        ("attended", -40),
        ("attended", -30),
        ("attended", -20),
        ("attended", -10),
        ("no_show", -26),
        ("no_show", -6),
        ("cancelled", -12),
        ("cancelled", -3),
        ("booked", 0),
    ];
    for (n, (status, hours)) in rows.into_iter().enumerate() {
        // "Still to come" starts half an hour from now.
        let minutes = if hours == 0 { 30 } else { hours * 60 };
        sqlx::query(
            "INSERT INTO appointments_booking
               (id, data, version, search_key, created_at, updated_at)
             VALUES (?, json_object('status', ?, 'start_at',
                       strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?)),
                     1, '', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        )
        .bind(format!("bk{n}"))
        .bind(status)
        .bind(format!("{minutes} minutes"))
        .execute(&s.state.pool)
        .await
        .unwrap();
    }
    let reports = s.pass(1).await;
    s.table("bookings kept, case 5: ten bookings", &reports)
        .await;
    let r = only(&reports);
    assert_eq!(r.measure, "bookings_kept");
    assert_eq!((r.hit, r.miss, r.open, r.at_risk), (5, 2, 1, 0));
    assert_eq!(r.standing, Standing::Behind, "5 of 7 = 71%, under 80");
}

/// The pair the founder was told about, on its own data: the same twenty
/// enquiries with nothing the goal cannot help, once with the goal off and
/// once with it on and every draft approved and delivered. A demonstration
/// under good conditions, not a promise.
#[tokio::test]
async fn under_good_conditions_the_goal_turns_missed_into_met() {
    // Off.
    let mut off = site().await;
    off.good_twenty().await;
    off.goal(false).await;
    assert!(off.pass(1).await.is_empty());
    off.hours_pass(6).await;
    // The goal is switched on only to read the number; nothing is at risk.
    sqlx::query(
        "UPDATE goals_goal SET data = json_set(data, '$.on', json('true'), '$.act_before', 1)",
    )
    .execute(&off.state.pool)
    .await
    .unwrap();
    let end_off = off.pass(0).await;
    off.table("good conditions: goal off", &end_off).await;
    let r = only(&end_off);
    assert_eq!((r.hit, r.miss, r.open), (16, 4, 0));
    assert_eq!(r.standing, Standing::Missed);

    // On.
    let mut on = site().await;
    on.good_twenty().await;
    on.goal(true).await;
    let first = on.pass(1).await;
    assert_eq!((only(&first).started, only(&first).skipped), (3, 0));
    on.work().await;
    let drafts = on.drafts().await;
    assert_eq!(drafts.len(), 3);
    for (proposal, lead) in &drafts {
        on.decide(proposal, true).await;
        on.report_delivery(lead, true).await;
    }
    on.hours_pass(6).await;
    let end_on = on.pass(0).await;
    on.table(
        "good conditions: goal on, every draft approved and delivered",
        &end_on,
    )
    .await;
    let r = only(&end_on);
    assert_eq!((r.hit, r.miss, r.open), (19, 1, 0));
    assert_eq!(r.value, Some(95.0));
    assert_eq!(r.standing, Standing::Met);
}

/// A goal names an entry of the catalogue, or it is not saved.
#[tokio::test]
async fn a_goal_with_an_unknown_measure_is_refused() {
    let s = site().await;
    let data = json!({"title": "x", "measure": "engine.pause_agents", "target": 50});
    let e = s
        .state
        .commands
        .run(&s.owner, "goal.create", json!({ "data": data }))
        .await
        .unwrap_err();
    assert!(format!("{e:?}").contains("unknown_measure"), "{e:?}");
    assert_eq!(s.count("SELECT COUNT(*) FROM goals_goal").await, 0);
}

/// Only a person sets or changes a goal: an assistant may at most propose
/// it, and is not even offered that.
#[tokio::test]
async fn an_assistant_cannot_set_or_change_a_goal() {
    let s = site().await;
    let goal = s.goal(false).await;
    let assistant = Ctx::system(Actor::agent_for(&s.owner.actor));
    let data = json!({"title": "x", "measure": "first_answer_within", "target": 90, "on": true});
    for (command, input) in [
        ("goal.create", json!({ "data": data })),
        (
            "goal.update",
            json!({"id": goal, "version": 1, "data": data}),
        ),
    ] {
        let e = s
            .state
            .commands
            .run(&assistant, command, input)
            .await
            .unwrap_err();
        assert!(
            matches!(e, karb_core::command::CommandError::NeedsApproval),
            "{command}: {e:?}"
        );
    }
    assert_eq!(
        s.count("SELECT COUNT(*) FROM goals_goal WHERE json_extract(data, '$.on') = 1")
            .await,
        0
    );
    let offered = s
        .state
        .modules
        .agent_proposed()
        .iter()
        .any(|d| d.type_ == "goal");
    assert!(!offered, "the assistant is not offered goals");
}

/// The goals code names no lead, booking, message or hour: those live only
/// in the catalogue.
#[test]
fn the_goals_code_names_no_module_of_its_own() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = [
        root.join("src/goals.rs"),
        root.join("../modules/goals/src/lib.rs"),
    ];
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n");
        for word in [
            "lead",
            "booking",
            "appointment",
            "sms",
            "followup",
            "follow_up",
            "24",
        ] {
            assert!(
                !code.to_lowercase().contains(word),
                "{} names `{word}`",
                file.display()
            );
        }
    }
}

/// A person's answer in time counts after a follow-up that failed; the
/// approving person's own save of the follow-up does not.
#[tokio::test]
async fn a_persons_answer_after_an_undelivered_message_counts() {
    let mut s = site().await;
    let lead = s.enquiry(1, Kind::AtRisk, 20).await;
    s.goal(true).await;
    assert_eq!(only(&s.pass(1).await).started, 1);
    s.work().await;
    let drafts = s.drafts().await;
    s.decide(&drafts[0].0, true).await;
    s.report_delivery(&lead, false).await;
    // Approving is not answering: still open, nobody counted.
    let r = s.pass(1).await;
    assert_eq!((only(&r).hit, only(&r).open), (0, 1));
    assert_eq!(only(&r).detail["by_person"], 0);
    // A colleague phones, in time, and marks it.
    let (data, version): (String, i64) =
        sqlx::query_as("SELECT data, version FROM leads_lead WHERE id = ?")
            .bind(&lead)
            .fetch_one(&s.state.pool)
            .await
            .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["status"] = json!("won");
    s.run(
        &s.owner,
        "lead.update",
        json!({"id": lead, "version": version, "data": data}),
    )
    .await;
    s.hours_pass(6).await;
    let end = s.pass(0).await;
    s.table("a person answers after an undelivered message", &end)
        .await;
    let r = only(&end);
    assert_eq!((r.hit, r.miss, r.open), (1, 0, 0));
    assert_eq!(r.detail["by_person"], 1);
    assert_eq!(r.detail["message_undelivered"], 1);
}

/// The end of a period: an enquiry of the last evening has its deadline in
/// the next period. The job keeps the period before open until its last
/// case is decided, acts on it, and only then gives it a final reading,
/// with met or missed. Run on a clock handed in, around a month's start
/// that is at least four weeks in the past.
#[tokio::test]
async fn the_job_helps_across_a_months_end_and_settles_it() {
    let mut s = site().await;
    let goals = Goals::of(&s.state);
    let real_now = s.state.clock.now();
    let current = window(Period::Month, goals.tz, real_now);
    // The start of last month: a month boundary safely in the past.
    let boundary = window(
        Period::Month,
        goals.tz,
        current.from - chrono::Duration::seconds(1),
    )
    .from;
    let at = |hours: i64| boundary + chrono::Duration::hours(hours);
    // An enquiry two hours before the month ended.
    let lead = s.enquiry(1, Kind::AtRisk, 0).await;
    let base = Goals::job_ctx(&s.state);
    let job_at = |t: chrono::DateTime<chrono::Utc>| Ctx {
        clock: Arc::new(FixedClock(t)),
        ..base.clone()
    };
    sqlx::query("UPDATE leads_lead SET created_at = ? WHERE id = ?")
        .bind(at(-2).format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .bind(&lead)
        .execute(&s.state.pool)
        .await
        .unwrap();
    s.goal(true).await;

    // 18 hours into the new month: its deadline is 4 hours away.
    let first = goals
        .pass(&s.state.commands, &job_at(at(18)), None)
        .await
        .unwrap();
    s.table("month end: 18 hours into the new month", &first)
        .await;
    assert_eq!(first.len(), 2, "the month before and this one");
    let before = &first[0];
    assert_eq!(
        before.period_from,
        window(Period::Month, goals.tz, at(-2)).from
    );
    assert!(!before.settled);
    assert_eq!((before.at_risk, before.started, before.open), (1, 1, 1));
    s.work().await;
    // The owner approves an hour later, in that day's sending hours.
    let approve_at = at(19);
    let hour = chrono::Timelike::hour(&approve_at.with_timezone(&chrono_tz::Asia::Tehran));
    s.run(
        &s.owner,
        "crm.outreach.settings_set",
        json!({"quiet_from_hour": (hour + 2) % 24, "quiet_to_hour": (hour + 3) % 24}),
    )
    .await;
    let drafts = s.drafts().await;
    assert_eq!(drafts.len(), 1);
    let owner_then = Ctx {
        clock: Arc::new(FixedClock(approve_at)),
        ..s.owner.clone()
    };
    s.run(
        &owner_then,
        "proposal.decide",
        json!({"id": drafts[0].0, "approve": true}),
    )
    .await;
    s.report_delivery(&lead, true).await;

    // A day after the month ended, past the deadline: the final reading.
    let end = goals
        .pass(&s.state.commands, &job_at(at(25)), None)
        .await
        .unwrap();
    s.table("month end: the day after", &end).await;
    let before = &end[0];
    assert!(before.settled);
    assert_eq!((before.hit, before.miss, before.open), (1, 0, 0));
    assert_eq!(before.standing, Standing::Met);
    assert_eq!(end[1].standing, Standing::NoData);
    // Settled once: the next pass reads only the month it is in.
    let later = goals
        .pass(&s.state.commands, &job_at(at(26)), None)
        .await
        .unwrap();
    assert_eq!(later.len(), 1);
    assert_eq!(later[0].period_from, boundary);
}

/// One goal whose read fails does not stop the goals after it.
#[tokio::test]
async fn a_failing_goal_does_not_stop_the_others() {
    let mut s = site().await;
    let data = json!({"title": "نوبت‌ها", "measure": "bookings_kept", "target": 80, "on": true});
    s.run(&s.owner, "goal.create", json!({ "data": data }))
        .await;
    s.goal(true).await;
    s.enquiry(1, Kind::AtRisk, 20).await;
    sqlx::query("DROP TABLE appointments_booking")
        .execute(&s.state.pool)
        .await
        .unwrap();
    let reports = s.pass(1).await;
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].measure, "first_answer_within");
    assert_eq!(reports[0].started, 1);
}

/// The follow-up's mark on its own update cannot swallow a later answer:
/// when the send fails after the message was recorded, the transaction takes
/// the record and the mark back, and a colleague's next change counts.
#[tokio::test]
async fn a_failed_send_leaves_no_mark_that_hides_a_later_answer() {
    let mut s = site().await;
    let lead = s.enquiry(1, Kind::AtRisk, 20).await;
    s.goal(true).await;
    assert_eq!(only(&s.pass(1).await).started, 1);
    s.work().await;
    let drafts = s.drafts().await;
    // The lead's update fails inside the send, after the message was recorded.
    sqlx::query(
        "CREATE TRIGGER fail_mark BEFORE UPDATE ON leads_lead
         BEGIN SELECT RAISE(ABORT, 'simulated fault'); END",
    )
    .execute(&s.state.pool)
    .await
    .unwrap();
    let failed = s
        .state
        .commands
        .run(
            &s.owner,
            "proposal.decide",
            json!({"id": drafts[0].0, "approve": true}),
        )
        .await;
    assert!(failed.is_err(), "{failed:?}");
    sqlx::query("DROP TRIGGER fail_mark")
        .execute(&s.state.pool)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leads_answer WHERE lead = ?")
        .bind(&lead)
        .fetch_one(&s.state.pool)
        .await
        .unwrap();
    assert_eq!(left, 0, "nothing of the failed send stays");
    assert_eq!(
        s.count("SELECT COUNT(*) FROM outbox WHERE channel = 'sms' AND body LIKE '%به‌زودی%'")
            .await,
        0
    );
    // A colleague answers by hand: it counts.
    s.answer(&lead).await;
    let r = s.pass(1).await;
    assert_eq!((only(&r).hit, only(&r).open), (1, 0));
    assert_eq!(only(&r).detail["by_person"], 1);
}

// ------------------------------------------------- the second goal acts

const PATIENT: &str = "09121112233";

impl Site {
    /// A booked visit with a mobile and reminders on (hour 0), starting at
    /// `start` and booked three days before it, not yet reminded: invented
    /// data, written as a row.
    async fn visit(&self, id: &str, start: chrono::DateTime<chrono::Utc>) {
        self.visit_made(id, start, start - chrono::Duration::days(3))
            .await;
    }

    /// [`Site::visit`], booked at `made`.
    async fn visit_made(
        &self,
        id: &str,
        start: chrono::DateTime<chrono::Utc>,
        made: chrono::DateTime<chrono::Utc>,
    ) {
        use karb_module_appointments::switches::{BookingSettings, ServiceSwitches, resolve};
        let mut switches = resolve(
            &BookingSettings::default(),
            &ServiceSwitches::default(),
            None,
            30,
        );
        switches.reminder = true;
        switches.reminder_hour = 0;
        let local = start.with_timezone(&chrono_tz::Asia::Tehran).date_naive();
        let location = self
            .run(
                &self.owner,
                "location.create",
                json!({"data": {"name": "مطب آزمایشی", "timezone": "Asia/Tehran"}}),
            )
            .await["id"]
            .clone();
        let service = self
            .run(
                &self.owner,
                "service.create",
                json!({"data": {"name": "ویزیت", "duration_min": 30, "location": location}}),
            )
            .await["id"]
            .clone();
        let at = |t: chrono::DateTime<chrono::Utc>| t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
        let data = json!({"status": "booked", "mobile": PATIENT, "name": "بیمار آزمایشی",
            "service": service, "location": location, "location_mode": "in_person",
            "start_at": at(start), "end_at": at(start + chrono::Duration::minutes(30)),
            "local_date": local.format("%Y-%m-%d").to_string(), "source": "web",
            "tracking_code": format!("K-{id}"), "switches": switches});
        sqlx::query(
            "INSERT INTO appointments_booking
               (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', ?, ?)",
        )
        .bind(id)
        .bind(data.to_string())
        .bind(made.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .bind(made.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .execute(&self.state.pool)
        .await
        .unwrap();
    }

    async fn kept_goal(&self) {
        let data = json!({"title": "نوبت‌هایی که بیمار آمد", "measure": "bookings_kept",
                          "target": 80, "period": "week", "act_before": 6, "on": true});
        self.run(&self.owner, "goal.create", json!({ "data": data }))
            .await;
    }

    async fn texts_to_patient(&self) -> i64 {
        sqlx::query_scalar("SELECT COUNT(*) FROM outbox WHERE channel = 'sms' AND recipient LIKE ?")
            .bind(format!("%{}", &PATIENT[1..]))
            .fetch_one(&self.state.pool)
            .await
            .unwrap()
    }

    async fn reminded(&self, id: &str) -> bool {
        sqlx::query_scalar(
            "SELECT json_extract(data, '$.reminded_at') IS NOT NULL
             FROM appointments_booking WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.state.pool)
        .await
        .unwrap()
    }

    async fn remind_early(&self, id: &str) -> Value {
        let job = Goals::job_ctx(&self.state);
        self.run(
            &job,
            "appointment.remind_early",
            json!({ "booking": id, "before": 6 }),
        )
        .await
    }
}

#[tokio::test]
async fn the_second_goal_reminds_early_once() {
    let s = site().await;
    s.kept_goal().await;
    let now = s.state.clock.now();
    s.visit("soon", now + chrono::Duration::hours(3)).await;
    // Too far ahead for the goal's six hours: not at risk yet.
    s.visit("later", now + chrono::Duration::hours(30)).await;
    let r = only(&s.pass(48).await).clone();
    assert_eq!((r.at_risk, r.started, r.skipped), (1, 1, 0));
    assert!(s.reminded("soon").await && !s.reminded("later").await);
    assert_eq!(s.texts_to_patient().await, 1);
    // A second pass finds it reminded: nothing at risk, nothing sent.
    let r = only(&s.pass(48).await).clone();
    assert_eq!((r.at_risk, r.started), (0, 0));
    // And the step itself, asked again, does nothing.
    assert_eq!(s.remind_early("soon").await["asked"], json!(false));
    assert_eq!(s.texts_to_patient().await, 1);
}

#[tokio::test]
async fn the_steps_change_carries_the_callers_cause() {
    let s = site().await;
    s.visit("soon", s.state.clock.now() + chrono::Duration::hours(3))
        .await;
    let job = Ctx {
        cause: Some("goal:k1-cause".to_owned()),
        ..Goals::job_ctx(&s.state)
    };
    let out = s
        .run(
            &job,
            "appointment.remind_early",
            json!({"booking": "soon", "before": 6}),
        )
        .await;
    assert_eq!(out["asked"], json!(true));
    let causes: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT cause FROM event_log WHERE entity_type = 'booking' AND entity_id = 'soon'",
    )
    .fetch_all(&s.state.pool)
    .await
    .unwrap();
    assert!(!causes.is_empty());
    assert!(
        causes.iter().all(|c| c.as_deref() == Some("goal:k1-cause")),
        "{causes:?}"
    );
}

#[tokio::test]
async fn a_visit_booked_the_same_morning_gets_no_early_reminder() {
    let s = site().await;
    s.kept_goal().await;
    let now = s.state.clock.now();
    // Booked an hour ago for three hours from now: inside the goal's six.
    let start = now + chrono::Duration::hours(3);
    s.visit_made("fresh", start, now - chrono::Duration::hours(1))
        .await;
    let r = only(&s.pass(48).await).clone();
    assert_eq!((r.at_risk, r.started), (0, 0));
    // Asked directly, the step leaves it alone too.
    assert_eq!(s.remind_early("fresh").await["asked"], json!(false));
    assert_eq!(s.texts_to_patient().await, 0);
    assert!(!s.reminded("fresh").await);
}

#[tokio::test]
async fn the_second_goal_counts_but_does_not_act_while_agents_are_stopped() {
    let s = site().await;
    s.kept_goal().await;
    s.visit("soon", s.state.clock.now() + chrono::Duration::hours(3))
        .await;
    s.run(&s.owner, "engine.pause_agents", json!({"on": true}))
        .await;
    let r = only(&s.pass(48).await).clone();
    assert!(r.stopped);
    assert_eq!((r.at_risk, r.started, r.open), (1, 0, 1));
    assert_eq!(s.texts_to_patient().await, 0);
    assert!(!s.reminded("soon").await);
}

#[tokio::test]
async fn the_evening_reminder_and_the_goals_step_at_once_send_one_text() {
    let s = site().await;
    // Tomorrow at noon in Tehran: the evening's own reminder is due now
    // (hour 0), and the goal's step may send it early too.
    let tz = chrono_tz::Asia::Tehran;
    let tomorrow = s.state.clock.now().with_timezone(&tz).date_naive() + chrono::Duration::days(1);
    let start = tomorrow
        .and_hms_opt(12, 0, 0)
        .unwrap()
        .and_local_timezone(tz)
        .unwrap()
        .with_timezone(&chrono::Utc);
    s.visit("eve", start).await;
    let evening = Ctx::system(Actor::job(&["appointment:system"]));
    let input = json!({ "booking": "eve" });
    let goal = Goals::job_ctx(&s.state);
    let (a, b) = tokio::join!(
        s.state.commands.run(&evening, "appointment.remind", input),
        s.state.commands.run(
            &goal,
            "appointment.remind_early",
            json!({ "booking": "eve", "before": 48 })
        ),
    );
    let (a, b) = (a.unwrap(), b.unwrap());
    let sent = [a["reminded"] == json!(true), b["asked"] == json!(true)];
    assert_eq!(sent.iter().filter(|x| **x).count(), 1, "{a} {b}");
    assert_eq!(s.texts_to_patient().await, 1);
    assert!(s.reminded("eve").await);
}

#[tokio::test]
async fn the_goals_step_leaves_alone_a_patient_who_said_no() {
    let s = site().await;
    s.visit("soon", s.state.clock.now() + chrono::Duration::hours(3))
        .await;
    let business = s
        .run(
            &s.owner,
            "crm_business.create",
            json!({"data": {"name": "کسب‌وکار آزمایشی", "city": "شیراز", "phone": PATIENT}}),
        )
        .await["id"]
        .clone();
    s.run(
        &s.owner,
        "crm_contact.create",
        json!({"data": {"business": business, "name": "بیمار آزمایشی",
                        "how_obtained": "نمونه", "do_not_contact": true}}),
    )
    .await;
    let out = s.remind_early("soon").await;
    assert_eq!(out, json!({"asked": false, "held": "do_not_contact"}));
    assert_eq!(s.texts_to_patient().await, 0);
    // Not marked: the booking's own reminder is left as it was.
    assert!(!s.reminded("soon").await);
}

#[tokio::test]
async fn the_goals_step_waits_out_quiet_hours() {
    use chrono::Timelike as _;
    let s = site().await;
    s.visit("soon", s.state.clock.now() + chrono::Duration::hours(3))
        .await;
    let hour = s
        .state
        .clock
        .now()
        .with_timezone(&chrono_tz::Asia::Tehran)
        .hour();
    s.run(
        &s.owner,
        "crm.outreach.settings_set",
        json!({"optout_line": OPTOUT, "quiet_from_hour": hour, "quiet_to_hour": (hour + 1) % 24}),
    )
    .await;
    let out = s.remind_early("soon").await;
    assert_eq!(out, json!({"asked": false, "held": "quiet_hours"}));
    assert_eq!(s.texts_to_patient().await, 0);
    assert!(!s.reminded("soon").await);
}
