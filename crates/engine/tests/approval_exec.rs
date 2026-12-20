//! What stays engine business once approvals are kernel proposals: the guard
//! (the run still waits on it, no kill switch covers it) and the resume.

use async_trait::async_trait;
use chrono::{TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::FixedClock;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::Proposals;
use karb_engine::{
    ApprovalStatus, ApprovalStore, Control, EngineGuard, Journal, Lease, NewRun, Provenance, RunId,
    RunStatus, RunStore, StepKind, effect_key, schema,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::Arc;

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

struct T {
    pool: SqlitePool,
    runs: RunStore,
    journal: Journal,
    proposals: Proposals,
    control: Control,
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
    let clock = Arc::new(FixedClock(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    ));
    let human = Ctx {
        lang: None,
        actor: human_actor(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let proposals = Proposals::new(pool.clone(), clock.clone());
    let control = Control::new(pool.clone(), clock.clone());
    proposals.limit("engine", 20);
    proposals.guard(
        "engine",
        Arc::new(EngineGuard::new(pool.clone(), control.clone())),
    );
    let store = ApprovalStore::new(proposals.clone());
    let mut commands = Commands::new(Arc::new(RolePolicy));
    commands.register(TestWrite(pool.clone()));
    let commands = Arc::new(commands);
    proposals.bind(&commands);
    T {
        runs: RunStore::new(pool.clone(), clock.clone()),
        journal: Journal::new(pool.clone(), clock.clone()),
        pool,
        proposals,
        control,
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
    sqlx::query_scalar("SELECT status FROM proposal WHERE id = ?")
        .bind(id)
        .fetch_one(&t.pool)
        .await
        .unwrap()
}

async fn decided_by(t: &T, id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT decided_by FROM proposal WHERE id = ?")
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
async fn approval_for_a_run_not_parked_on_it_is_refused() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    sqlx::query("UPDATE engine_run SET status = ?, parked_on = NULL WHERE id = ?")
        .bind(RunStatus::Done.as_str())
        .bind(&p.run.0)
        .execute(&t.pool)
        .await
        .unwrap();
    let err = t.proposals.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.stale"));
    assert_eq!(count(&t, "test_thing.created").await, 0);
    assert_eq!(status_of(&t, &p.id).await, "pending");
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
        let control = t.control.clone();
        let held = parked(&t, "test.write", write_input()).await;
        let other = parked(&t, "test.write", write_input()).await;
        flip(&control, &t.human, switch, true).await;

        let err = t
            .proposals
            .decide(&t.human, &held.id, true)
            .await
            .unwrap_err();
        assert_eq!(code_of(&err), Some("approval.held"), "{switch:?}");
        let message = message_of(&err).unwrap();
        assert!(message.contains(key), "{switch:?}: {message}");
        assert!(!message.contains("input-marker"), "{switch:?}: {message}");
        assert_eq!(status_of(&t, &held.id).await, "pending", "{switch:?}");
        assert_eq!(count(&t, "test_thing.created").await, 0, "{switch:?}");
        assert_eq!(count(&t, "proposal.decided").await, 0, "{switch:?}");

        // Rejecting is always allowed.
        let out = t
            .proposals
            .decide(&t.human, &other.id, false)
            .await
            .unwrap();
        assert_eq!(out["status"], "rejected", "{switch:?}");

        flip(&control, &t.human, switch, false).await;
        let out = t.proposals.decide(&t.human, &held.id, true).await.unwrap();
        assert_eq!(out["status"], "approved", "{switch:?}");
        assert_eq!(count(&t, "test_thing.created").await, 1, "{switch:?}");
    }
}

#[tokio::test]
async fn a_paused_role_does_not_hold_another_roles_approval() {
    let t = setup().await;
    let control = t.control.clone();
    let p = parked(&t, "test.write", write_input()).await;
    flip(&control, &t.human, Switch::PauseRole("reader"), true).await;
    let out = t.proposals.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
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

#[tokio::test]
async fn reapproving_after_the_effect_happened_is_not_held_by_a_switch() {
    let t = setup().await;
    let control = t.control.clone();
    let p = parked(&t, "test.write", write_input()).await;
    ran_as(&t, &p, "uA").await;
    flip(&control, &t.human, Switch::PauseAgents, true).await;

    // Nothing would run: the approval is settled, not held.
    let out = t.proposals.decide(&as_b(&t), &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn a_parked_run_resumes_with_the_result_of_the_approved_command() {
    let t = setup().await;
    let p = parked(&t, "test.write", write_input()).await;
    assert_eq!(
        t.store.status(&p.id).await.unwrap(),
        ApprovalStatus::Pending
    );
    assert!(t.store.result(&p.id).await.unwrap().is_none());

    let out = t.proposals.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");

    // What the runner reads when the scheduler re-queues the run.
    assert_eq!(
        t.store.status(&p.id).await.unwrap(),
        ApprovalStatus::Approved
    );
    assert!(
        t.store
            .check_unchanged(&p.id, "test.write", &write_input())
            .await
            .unwrap()
    );
    assert!(
        !t.store
            .check_unchanged(&p.id, "test.write", &json!({"name": "other"}))
            .await
            .unwrap()
    );
    let result = t.store.result(&p.id).await.unwrap().unwrap();
    assert_eq!(result["marker"], "result-marker");
    assert_eq!(result, out["result"]);
}
