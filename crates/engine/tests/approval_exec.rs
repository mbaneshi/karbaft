//! The approver executes: `ApprovalStore::decide` runs an approved command
//! as the approving human, under the step's effect key, exactly once.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::{Clock, to_db};
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_engine::{
    ApprovalStatus, ApprovalStore, Control, Journal, Lease, NewRun, Provenance, RunId, RunStatus,
    RunStore, StepKind, effect_key, schema,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::{Arc, Mutex};
use tokio::sync::Notify;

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

#[derive(Deserialize, JsonSchema)]
struct WriteIn {
    name: String,
}

/// Writes one `test_thing.created` event (K1). It yields once first, so two
/// unserialized decisions could both pass the applied check.
struct TestWrite(SqlitePool);

#[async_trait]
impl Command for TestWrite {
    const NAME: &'static str = "test.write";
    const DESCRIPTION: &'static str = "Writes a test thing.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = WriteIn;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, input: WriteIn) -> Result<Value, CommandError> {
        tokio::task::yield_now().await;
        let id = ctx.ids.new_id();
        let mut tx = self
            .0
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            Some(Self::NAME),
            NewEvent {
                entity_type: "test_thing",
                entity_id: &id,
                event: "test_thing.created",
                before: None,
                after: None,
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(json!({"thing": id, "marker": "result-marker", "len": input.name.len()}))
    }
}

/// Always refuses its input.
struct TestBad;

#[async_trait]
impl Command for TestBad {
    const NAME: &'static str = "test.bad";
    const DESCRIPTION: &'static str = "Always fails.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Err(CommandError::Invalid(FieldErrors::root(
            "test.bad",
            "always bad".into(),
        )))
    }
}

/// Never runnable by an agent, and never through an approval.
struct TestNever;

#[async_trait]
impl Command for TestNever {
    const NAME: &'static str = "test.never";
    const DESCRIPTION: &'static str = "Never automated.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, _: &Ctx, _: Value) -> Result<Value, CommandError> {
        Ok(json!({"ran": true}))
    }
}

/// Signals that hold `test.gated` inside its `execute`.
#[derive(Default)]
struct Gate {
    entered: Notify,
    release: Notify,
}

/// Says it is running, waits to be released, then writes one
/// `test_thing.created` event.
struct TestGated {
    pool: SqlitePool,
    gate: Arc<Gate>,
}

#[async_trait]
impl Command for TestGated {
    const NAME: &'static str = "test.gated";
    const DESCRIPTION: &'static str = "Waits for a signal, then writes.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = Value;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: Value) -> Result<Value, CommandError> {
        self.gate.entered.notify_one();
        self.gate.release.notified().await;
        TestWrite(self.pool.clone())
            .execute(
                ctx,
                WriteIn {
                    name: "gated".into(),
                },
            )
            .await
    }
}

#[derive(Deserialize, JsonSchema)]
struct MeddleIn {
    status: String,
}

/// Stands in for another process: settles every pending approval behind the
/// decision's back, while its command runs.
struct TestMeddle(SqlitePool);

#[async_trait]
impl Command for TestMeddle {
    const NAME: &'static str = "test.meddle";
    const DESCRIPTION: &'static str = "Settles pending approvals elsewhere.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = MeddleIn;
    type Output = Value;

    async fn execute(&self, _: &Ctx, input: MeddleIn) -> Result<Value, CommandError> {
        sqlx::query(
            "UPDATE engine_approval SET status = ?, result = '{\"by\":\"elsewhere\"}'
             WHERE status = 'pending'",
        )
        .bind(&input.status)
        .execute(&self.0)
        .await
        .map_err(anyhow::Error::from)?;
        Ok(json!({"meddled": true}))
    }
}

struct T {
    gate: Arc<Gate>,
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    runs: RunStore,
    journal: Journal,
    store: ApprovalStore,
    commands: Arc<Commands>,
    human: Ctx,
}

/// An approval for one tool step of a run that is parked on it.
struct Parked {
    run: RunId,
    step_no: i64,
    id: String,
}

fn human_actor() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: vec!["engine:approve".into(), "test:write".into()],
        kind: ActorKind::Human,
    }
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
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    )));
    let human = Ctx {
        lang: None,
        actor: human_actor(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let store = ApprovalStore::new(pool.clone(), clock.clone(), 20);
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TestWrite(pool.clone()));
    commands.register(TestBad);
    commands.register(TestNever);
    let gate = Arc::new(Gate::default());
    commands.register(TestGated {
        pool: pool.clone(),
        gate: gate.clone(),
    });
    commands.register(TestMeddle(pool.clone()));
    let commands = Arc::new(commands);
    store.bind(&commands);
    T {
        gate,
        runs: RunStore::new(pool.clone(), clock.clone()),
        journal: Journal::new(pool.clone(), clock.clone()),
        pool,
        clock,
        store,
        commands,
        human,
    }
}

async fn claimed(t: &T) -> Lease {
    t.runs
        .create(
            &t.human,
            NewRun {
                role: "writer".into(),
                pack: "p".into(),
                config_hash: "h".into(),
                code_version: "v".into(),
                input: json!({}),
                max_turns: 30,
                budget_usd_micros: 300_000,
            },
        )
        .await
        .unwrap();
    t.runs.claim_due("w1", 1).await.unwrap().remove(0)
}

async fn parked(t: &T, tool: &str, input: Value) -> Parked {
    let lease = claimed(t).await;
    let step_no = t
        .journal
        .begin(
            &lease,
            StepKind::Tool,
            &json!({"tool": tool}),
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    let id = t
        .store
        .request(
            &t.human,
            &lease.run_id,
            step_no,
            tool,
            &input,
            "summary-marker",
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    let on = format!("approval:{id}");
    assert!(
        t.runs
            .set_status(&lease, RunStatus::Parked, None, Some(&on))
            .await
            .unwrap()
    );
    Parked {
        run: lease.run_id,
        step_no,
        id,
    }
}

fn write_input() -> Value {
    json!({"name": "input-marker"})
}

fn code_of(e: &CommandError) -> Option<&str> {
    match e {
        CommandError::Invalid(fe) => fe.codes.get("").map(String::as_str),
        _ => None,
    }
}

async fn count(t: &T, event: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = ?")
        .bind(event)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn status_of(t: &T, id: &str) -> String {
    sqlx::query_scalar("SELECT status FROM engine_approval WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn decided_by(t: &T, id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT decided_by FROM engine_approval WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

/// Commits the step's effect as human `sub`, the way an approval by `sub`
/// would, without marking the approval: a crash between the two.
async fn ran_as(t: &T, p: &Parked, sub: &str) {
    let crashed = Ctx {
        actor: Actor {
            sub: sub.into(),
            ..human_actor()
        },
        cause: Some(effect_key(&p.run, p.step_no)),
        ..t.human.clone()
    };
    t.commands
        .run(&crashed, "test.write", write_input())
        .await
        .unwrap();
}

#[tokio::test]
async fn agent_actor_cannot_run_the_ask_command_directly() {
    let t = setup().await;
    let agent = Ctx {
        actor: Actor {
            sub: "agent:writer".into(),
            username: "agent:writer".into(),
            perms: vec!["test:write".into()],
            kind: ActorKind::Agent,
        },
        ..t.human.clone()
    };
    let err = t
        .commands
        .run(&agent, "test.write", write_input())
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval));
    assert_eq!(count(&t, "test_thing.created").await, 0);
}

#[tokio::test]
async fn approve_runs_the_command_as_the_approver_with_the_step_cause() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    let out = t.store.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["id"], p.id.as_str());
    assert_eq!(out["status"], "approved");

    let rows: Vec<(Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT actor, actor_kind, cause FROM event_log WHERE event = 'test_thing.created'",
    )
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 1);
    let (actor, kind, cause) = &rows[0];
    assert_eq!(actor.as_deref(), Some("u1"));
    assert_eq!(kind.as_deref(), Some("human"));
    assert_eq!(
        cause.as_deref(),
        Some(format!("engine:{}:{}", p.run.0, p.step_no).as_str())
    );
    assert_eq!(cause.clone().unwrap(), effect_key(&p.run, p.step_no));

    assert_eq!(status_of(&t, &p.id).await, "approved");
    let stored = t.store.result(&p.id).await.unwrap().unwrap();
    assert_eq!(stored["marker"], "result-marker");
    assert_eq!(out["result"], stored);
}

#[tokio::test]
async fn two_simultaneous_approvals_run_the_command_once() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    let (a, b) = tokio::join!(
        t.store.decide(&t.human, &p.id, true),
        t.store.decide(&t.human, &p.id, true)
    );
    let (ok, err) = match (a, b) {
        (Ok(v), Err(e)) | (Err(e), Ok(v)) => (v, e),
        (a, b) => panic!("expected one Ok and one Err, got {a:?} and {b:?}"),
    };
    assert_eq!(ok["status"], "approved");
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn crash_after_commit_before_mark_does_not_rerun() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    // The command committed under the effect key; the approval was never marked.
    let crashed = Ctx {
        cause: Some(effect_key(&p.run, p.step_no)),
        ..t.human.clone()
    };
    t.commands
        .run(&crashed, "test.write", write_input())
        .await
        .unwrap();
    assert_eq!(status_of(&t, &p.id).await, "pending");

    let out = t.store.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(t.store.result(&p.id).await.unwrap(), Some(Value::Null));
}

#[tokio::test]
async fn failing_command_leaves_the_approval_pending() {
    let t = setup().await;
    let p = parked(&t, "test.bad", json!({})).await;
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("test.bad"));
    assert_eq!(status_of(&t, &p.id).await, "pending");
    assert_eq!(count(&t, "engine_approval.decided").await, 0);
}

#[tokio::test]
async fn approval_for_a_run_not_parked_on_it_is_refused() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    sqlx::query("UPDATE engine_run SET status = ?, parked_on = NULL WHERE id = ?")
        .bind(RunStatus::Done.as_str())
        .bind(&p.run.0)
        .execute(&t.pool)
        .await
        .unwrap();
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.stale"));
    assert_eq!(count(&t, "test_thing.created").await, 0);
    assert_eq!(status_of(&t, &p.id).await, "pending");
}

#[tokio::test]
async fn never_command_is_refused_even_when_approved() {
    let t = setup().await;
    let p = parked(&t, "test.never", json!({})).await;
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
    assert_eq!(status_of(&t, &p.id).await, "pending");
}

#[tokio::test]
async fn expired_approval_cannot_be_approved() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    t.clock.advance(Duration::hours(24));
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.expired"));
    assert_eq!(status_of(&t, &p.id).await, "expired");
    assert_eq!(count(&t, "engine_approval.expired").await, 1);
    assert_eq!(count(&t, "test_thing.created").await, 0);
}

#[tokio::test]
async fn already_decided_reports_approval_decided() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    t.store.decide(&t.human, &p.id, true).await.unwrap();
    for approve in [true, false] {
        let err = t.store.decide(&t.human, &p.id, approve).await.unwrap_err();
        assert_eq!(code_of(&err), Some("approval.decided"));
    }
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert!(matches!(
        t.store.decide(&t.human, "missing", true).await.unwrap_err(),
        CommandError::NotFound(_)
    ));
}

#[tokio::test]
async fn reject_runs_nothing() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    let out = t.store.decide(&t.human, &p.id, false).await.unwrap();
    assert_eq!(out, json!({"id": p.id, "status": "rejected"}));
    assert_eq!(status_of(&t, &p.id).await, "rejected");
    assert_eq!(count(&t, "test_thing.created").await, 0);
    assert_eq!(count(&t, "engine_approval.decided").await, 1);
    assert_eq!(t.store.result(&p.id).await.unwrap(), None);
}

#[tokio::test]
async fn phase_a_row_without_a_step_can_only_be_rejected() {
    let t = setup().await;
    let now = to_db(t.clock.now());
    for id in ["legacy-1", "legacy-2"] {
        sqlx::query(
            "INSERT INTO engine_approval (id, run_id, tool, input, content_hash, summary,
                                          provenance, status, requested_at)
             VALUES (?, 'old-run', 'test.write', '{}', 'h', 's', 'untrusted', 'pending', ?)",
        )
        .bind(id)
        .bind(&now)
        .execute(&t.pool)
        .await
        .unwrap();
    }
    let err = t
        .store
        .decide(&t.human, "legacy-1", true)
        .await
        .unwrap_err();
    assert_eq!(code_of(&err), Some("approval.legacy"));
    assert_eq!(status_of(&t, "legacy-1").await, "pending");
    t.store.decide(&t.human, "legacy-1", false).await.unwrap();
    assert_eq!(status_of(&t, "legacy-1").await, "rejected");
    assert_eq!(count(&t, "test_thing.created").await, 0);
}

#[tokio::test]
async fn decided_event_holds_no_content() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    t.store.decide(&t.human, &p.id, true).await.unwrap();
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'engine_approval.decided' AND entity_id = ?",
    )
    .bind(&p.id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    let v: Value = serde_json::from_str(&after).unwrap();
    let keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    for k in ["input", "result", "summary", "output"] {
        assert!(!keys.contains(&k), "{k} in {after}");
    }
    for marker in ["input-marker", "result-marker", "summary-marker"] {
        assert!(!after.contains(marker), "{marker} in {after}");
    }
    assert_eq!(v["status"], "approved");
}

#[tokio::test]
async fn unbound_store_refuses_approve_but_rejects() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    let unbound = ApprovalStore::new(t.pool.clone(), t.clock.clone(), 20);
    let err = unbound.decide(&t.human, &p.id, true).await.unwrap_err();
    assert!(matches!(err, CommandError::Other(_)), "{err:?}");
    assert_eq!(status_of(&t, &p.id).await, "pending");
    unbound.decide(&t.human, &p.id, false).await.unwrap();
    assert_eq!(status_of(&t, &p.id).await, "rejected");
}

#[tokio::test]
async fn approval_cannot_expire_while_its_command_is_running() {
    let t = setup().await;
    let p = parked(&t, "test.gated", json!({})).await;
    let deciding = tokio::spawn({
        let (store, human, id) = (t.store.clone(), t.human.clone(), p.id.clone());
        async move { store.decide(&human, &id, true).await }
    });
    // The command is running; the TTL passes and the scheduler side expires.
    t.gate.entered.notified().await;
    t.clock.advance(Duration::hours(24));
    let expiring = tokio::spawn({
        let (store, human, id) = (t.store.clone(), t.human.clone(), p.id.clone());
        async move { store.expire(&human, &id).await }
    });
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    t.gate.release.notify_one();

    let out = deciding.await.unwrap().unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(expiring.await.unwrap().unwrap(), ApprovalStatus::Approved);
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(count(&t, "engine_approval.expired").await, 0);
}

#[tokio::test]
async fn approval_whose_effect_already_happened_is_settled_not_expired() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the approval was never marked.
    ran_as(&t, &p, "uA").await;
    t.clock.advance(Duration::hours(24));

    // The expiry runs as someone else; the decider recorded is A.
    assert_eq!(
        t.store.expire(&t.human, &p.id).await.unwrap(),
        ApprovalStatus::Approved
    );
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.store.result(&p.id).await.unwrap(), Some(Value::Null));
    assert_eq!(count(&t, "engine_approval.decided").await, 1);
    assert_eq!(count(&t, "engine_approval.expired").await, 0);
    // Settling again changes nothing.
    assert_eq!(
        t.store.expire(&t.human, &p.id).await.unwrap(),
        ApprovalStatus::Approved
    );
    assert_eq!(count(&t, "engine_approval.decided").await, 1);
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn rejecting_after_the_effect_happened_settles_as_approved() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the mark never happened.
    ran_as(&t, &p, "uA").await;
    assert_eq!(status_of(&t, &p.id).await, "pending");

    // Human B, who saw an error, rejects.
    let b = Ctx {
        actor: Actor {
            sub: "uB".into(),
            ..human_actor()
        },
        ..t.human.clone()
    };
    let err = t.store.decide(&b, &p.id, false).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.store.result(&p.id).await.unwrap(), Some(Value::Null));

    let afters: Vec<String> = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'engine_approval.decided' AND entity_id = ?",
    )
    .bind(&p.id)
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(afters.len(), 1);
    let after: Value = serde_json::from_str(&afters[0]).unwrap();
    assert_eq!(after["status"], "approved");
    assert_eq!(after["decided_by"], "uA");
    let rejected: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log WHERE entity_id = ? AND after LIKE '%rejected%'",
    )
    .bind(&p.id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(rejected, 0);
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

/// One of the three kill switches.
#[derive(Clone, Copy, Debug)]
enum Switch {
    PauseAgents,
    PauseRole(&'static str),
    HoldOutbox,
}

async fn flip(control: &Control, human: &Ctx, switch: Switch, on: bool) {
    match switch {
        Switch::PauseAgents => control.pause_agents(human, on).await,
        Switch::PauseRole(role) => control.pause_role(human, role, on).await,
        Switch::HoldOutbox => control.hold_outbox(human, on).await,
    }
    .unwrap();
}

fn message_of(e: &CommandError) -> Option<&str> {
    match e {
        CommandError::Invalid(fe) => fe.messages.get("").map(String::as_str),
        _ => None,
    }
}

#[tokio::test]
async fn approve_is_refused_while_a_switch_covers_the_run() {
    for (switch, key) in [
        (Switch::PauseAgents, "pause_agents"),
        (Switch::PauseRole("writer"), "pause_role:writer"),
        (Switch::HoldOutbox, "hold_outbox"),
    ] {
        let t = setup().await;
        let control = Control::new(t.pool.clone(), t.clock.clone());
        // Attached through a clone: every clone of the store shares it.
        let _attached = t.store.clone().with_control(control.clone());
        let held = parked(&t, "test.write", write_input()).await;
        let other = parked(&t, "test.write", write_input()).await;
        flip(&control, &t.human, switch, true).await;

        let err = t.store.decide(&t.human, &held.id, true).await.unwrap_err();
        assert_eq!(code_of(&err), Some("approval.held"), "{switch:?}");
        let message = message_of(&err).unwrap();
        assert!(message.contains(key), "{switch:?}: {message}");
        assert!(!message.contains("input-marker"), "{switch:?}: {message}");
        assert_eq!(status_of(&t, &held.id).await, "pending", "{switch:?}");
        assert_eq!(count(&t, "test_thing.created").await, 0, "{switch:?}");
        assert_eq!(count(&t, "engine_approval.decided").await, 0, "{switch:?}");

        // Rejecting is always allowed.
        let out = t.store.decide(&t.human, &other.id, false).await.unwrap();
        assert_eq!(out["status"], "rejected", "{switch:?}");

        flip(&control, &t.human, switch, false).await;
        let out = t.store.decide(&t.human, &held.id, true).await.unwrap();
        assert_eq!(out["status"], "approved", "{switch:?}");
        assert_eq!(count(&t, "test_thing.created").await, 1, "{switch:?}");
    }
}

#[tokio::test]
async fn a_paused_role_does_not_hold_another_roles_approval() {
    let t = setup().await;
    let control = Control::new(t.pool.clone(), t.clock.clone());
    let store = t.store.clone().with_control(control.clone());
    let p = parked(&t, "test.write", write_input()).await;
    flip(&control, &t.human, Switch::PauseRole("reader"), true).await;
    let out = store.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn mark_reports_the_real_status_when_the_row_moved() {
    let t = setup().await;
    let p = parked(&t, "test.meddle", json!({"status": "approved"})).await;
    let out = t.store.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(out["result"], json!({"by": "elsewhere"}));

    let p = parked(&t, "test.meddle", json!({"status": "expired"})).await;
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.expired"));

    let p = parked(&t, "test.meddle", json!({"status": "rejected"})).await;
    let err = t.store.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(count(&t, "engine_approval.decided").await, 0);
}

fn as_b(t: &T) -> Ctx {
    Ctx {
        actor: Actor {
            sub: "uB".into(),
            ..human_actor()
        },
        ..t.human.clone()
    }
}

/// The `command` column of the approval's `engine_approval.decided` events.
async fn decided_commands(t: &T, id: &str) -> Vec<Option<String>> {
    sqlx::query_scalar(
        "SELECT command FROM event_log WHERE event = 'engine_approval.decided' AND entity_id = ?",
    )
    .bind(id)
    .fetch_all(&t.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn reapproving_after_the_effect_happened_keeps_the_first_approver() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the mark never happened.
    ran_as(&t, &p, "uA").await;

    let out = t.store.decide(&as_b(&t), &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.store.result(&p.id).await.unwrap(), Some(Value::Null));
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(count(&t, "engine_approval.decided").await, 1);
}

#[tokio::test]
async fn reapproving_after_the_effect_happened_is_not_held_by_a_switch() {
    let t = setup().await;
    let control = Control::new(t.pool.clone(), t.clock.clone());
    let _attached = t.store.clone().with_control(control.clone());
    let p = parked(&t, "test.write", write_input()).await;
    ran_as(&t, &p, "uA").await;
    flip(&control, &t.human, Switch::PauseAgents, true).await;

    // Nothing would run: the approval is settled, not held.
    let out = t.store.decide(&as_b(&t), &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn a_settled_decision_names_the_decide_command() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    ran_as(&t, &p, "uA").await;
    let err = t.store.decide(&as_b(&t), &p.id, false).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(
        decided_commands(&t, &p.id).await,
        vec![Some("engine.approval.decide".to_owned())]
    );
}
