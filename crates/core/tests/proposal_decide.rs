//! Deciding a proposal runs its command as the approving human, under the
//! proposal's effect key, exactly once.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::auth::{Actor, ActorKind};
use karb_core::clock::Clock;
use karb_core::command::{Autonomy, Command, CommandError, Commands, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use karb_core::ids::UuidV7;
use karb_core::policy::RolePolicy;
use karb_core::proposal::{
    ApproveGuard, NewProposal, Proposal, ProposalStatus, Proposals, Provenance, refused,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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

/// Writes one `test_thing.created` event. It yields once first, so two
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

/// Never runnable by an agent, and never through a proposal.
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

/// Says it is running, waits to be released, then writes one event.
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

/// Stands in for another process: settles every pending proposal behind the
/// decision's back, while its command runs.
struct TestMeddle(SqlitePool);

#[async_trait]
impl Command for TestMeddle {
    const NAME: &'static str = "test.meddle";
    const DESCRIPTION: &'static str = "Settles pending proposals elsewhere.";
    const PERMISSION: &'static str = "test:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = MeddleIn;
    type Output = Value;

    async fn execute(&self, _: &Ctx, input: MeddleIn) -> Result<Value, CommandError> {
        sqlx::query(
            "UPDATE proposal SET status = ?, result = '{\"by\":\"elsewhere\"}'
             WHERE status = 'pending'",
        )
        .bind(&input.status)
        .execute(&self.0)
        .await
        .map_err(anyhow::Error::from)?;
        Ok(json!({"meddled": true}))
    }
}

/// A guard that can be flipped to refuse, and counts how often it is asked.
#[derive(Default)]
struct FakeGuard {
    refuse: AtomicBool,
    asked: AtomicUsize,
}

#[async_trait]
impl ApproveGuard for FakeGuard {
    async fn may_approve(&self, _: &Proposal) -> Result<(), CommandError> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        if self.refuse.load(Ordering::SeqCst) {
            return Err(refused("test.held", "held by the fake guard".into()));
        }
        Ok(())
    }
}

/// The origin whose proposals pass through the fake guard.
const GUARDED: &str = "guarded";

struct T {
    _dir: tempfile::TempDir,
    gate: Arc<Gate>,
    pool: SqlitePool,
    clock: Arc<ManualClock>,
    props: Proposals,
    commands: Arc<Commands>,
    guard: Arc<FakeGuard>,
    human: Ctx,
    counter: AtomicUsize,
}

fn human_actor() -> Actor {
    Actor {
        sub: "u1".into(),
        username: "founder".into(),
        perms: vec!["proposal:decide".into(), "test:write".into()],
        kind: ActorKind::Human,
    }
}

async fn setup() -> T {
    // The page blocks live in their own crate since UI stage 5a (#706).
    karb_module_blocks::install();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 20, 9, 0, 0).unwrap(),
    )));
    let human = Ctx {
        lang: None,
        actor: human_actor(),
        clock: clock.clone(),
        ids: Arc::new(UuidV7),
        cause: None,
    };
    let props = Proposals::new(pool.clone(), clock.clone());
    let guard = Arc::new(FakeGuard::default());
    props.guard(GUARDED, guard.clone());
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
    props.register_commands(&mut commands);
    let commands = Arc::new(commands);
    props.bind(&commands);
    T {
        _dir: dir,
        gate,
        pool,
        clock,
        props,
        commands,
        guard,
        human,
        counter: AtomicUsize::new(0),
    }
}

/// A proposal and the effect key its command runs under.
struct Filed {
    id: String,
    effect: String,
}

async fn propose_for(t: &T, origin: &str, command: &str, input: Value) -> Filed {
    let n = t.counter.fetch_add(1, Ordering::SeqCst);
    let effect = format!("test:effect:{n}");
    let key = format!("k{n}");
    let id = t
        .props
        .propose(
            &t.human,
            NewProposal {
                origin,
                key: &key,
                command,
                input: &input,
                summary: "summary-marker",
                provenance: Provenance::Untrusted,
                effect_key: Some(&effect),
                ttl: None,
            },
        )
        .await
        .unwrap();
    Filed { id, effect }
}

async fn filed(t: &T, command: &str, input: Value) -> Filed {
    propose_for(t, "engine", command, input).await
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

fn as_user(t: &T, sub: &str) -> Ctx {
    Ctx {
        actor: Actor {
            sub: sub.into(),
            ..human_actor()
        },
        ..t.human.clone()
    }
}

/// Commits the proposal's effect as human `sub`, the way an approval by `sub`
/// would, without marking the proposal: a crash between the two.
async fn ran_as(t: &T, p: &Filed, sub: &str) {
    let crashed = Ctx {
        cause: Some(p.effect.clone()),
        ..as_user(t, sub)
    };
    t.commands
        .run(&crashed, "test.write", write_input())
        .await
        .unwrap();
}

#[tokio::test]
async fn approve_runs_the_command_as_the_approver_with_the_effect_cause() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    let out = t.props.decide(&t.human, &p.id, true).await.unwrap();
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
    assert_eq!(cause.as_deref(), Some(p.effect.as_str()));

    assert_eq!(status_of(&t, &p.id).await, "approved");
    let stored = t.props.result(&p.id).await.unwrap().unwrap();
    assert_eq!(stored["marker"], "result-marker");
    assert_eq!(out["result"], stored);
}

#[tokio::test]
async fn two_simultaneous_approvals_run_the_command_once() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    let (a, b) = tokio::join!(
        t.props.decide(&t.human, &p.id, true),
        t.props.decide(&t.human, &p.id, true)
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
    let p = filed(&t, "test.write", write_input()).await;
    // The command committed under the effect key; the proposal was never marked.
    let crashed = Ctx {
        cause: Some(p.effect.clone()),
        ..t.human.clone()
    };
    t.commands
        .run(&crashed, "test.write", write_input())
        .await
        .unwrap();
    assert_eq!(status_of(&t, &p.id).await, "pending");

    let out = t.props.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(t.props.result(&p.id).await.unwrap(), Some(Value::Null));
}

#[tokio::test]
async fn failing_command_leaves_the_proposal_pending() {
    let t = setup().await;
    let p = filed(&t, "test.bad", json!({})).await;
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("test.bad"));
    assert_eq!(status_of(&t, &p.id).await, "pending");
    assert_eq!(count(&t, "proposal.decided").await, 0);
}

#[tokio::test]
async fn never_command_is_refused_even_when_approved() {
    let t = setup().await;
    let p = filed(&t, "test.never", json!({})).await;
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
    assert_eq!(status_of(&t, &p.id).await, "pending");
}

#[tokio::test]
async fn expired_proposal_cannot_be_approved() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    t.clock.advance(Duration::hours(24));
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.expired"));
    assert_eq!(status_of(&t, &p.id).await, "expired");
    assert_eq!(count(&t, "proposal.expired").await, 1);
    assert_eq!(count(&t, "test_thing.created").await, 0);
}

#[tokio::test]
async fn already_decided_reports_approval_decided() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    t.props.decide(&t.human, &p.id, true).await.unwrap();
    for approve in [true, false] {
        let err = t.props.decide(&t.human, &p.id, approve).await.unwrap_err();
        assert_eq!(code_of(&err), Some("approval.decided"));
    }
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert!(matches!(
        t.props.decide(&t.human, "missing", true).await.unwrap_err(),
        CommandError::NotFound(_)
    ));
}

#[tokio::test]
async fn reject_runs_nothing() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    let out = t.props.decide(&t.human, &p.id, false).await.unwrap();
    assert_eq!(out, json!({"id": p.id, "status": "rejected"}));
    assert_eq!(status_of(&t, &p.id).await, "rejected");
    assert_eq!(count(&t, "test_thing.created").await, 0);
    assert_eq!(count(&t, "proposal.decided").await, 1);
    assert_eq!(t.props.result(&p.id).await.unwrap(), None);
}

#[tokio::test]
async fn decided_event_holds_no_content() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    t.props.decide(&t.human, &p.id, true).await.unwrap();
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'proposal.decided' AND entity_id = ?",
    )
    .bind(&p.id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    let v: Value = serde_json::from_str(&after).unwrap();
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "command",
            "content_hash",
            "decided_by",
            "key",
            "origin",
            "status"
        ]
    );
    for marker in ["input-marker", "result-marker", "summary-marker"] {
        assert!(!after.contains(marker), "{marker} in {after}");
    }
    assert_eq!(v["status"], "approved");
}

#[tokio::test]
async fn unbound_store_refuses_approve_but_rejects() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    let unbound = Proposals::new(t.pool.clone(), t.clock.clone());
    let err = unbound.decide(&t.human, &p.id, true).await.unwrap_err();
    assert!(matches!(err, CommandError::Other(_)), "{err:?}");
    assert_eq!(status_of(&t, &p.id).await, "pending");
    unbound.decide(&t.human, &p.id, false).await.unwrap();
    assert_eq!(status_of(&t, &p.id).await, "rejected");
}

#[tokio::test]
async fn proposal_cannot_expire_while_its_command_is_running() {
    let t = setup().await;
    let p = filed(&t, "test.gated", json!({})).await;
    let deciding = tokio::spawn({
        let (props, human, id) = (t.props.clone(), t.human.clone(), p.id.clone());
        async move { props.decide(&human, &id, true).await }
    });
    // The command is running; the TTL passes and the scheduler side expires.
    t.gate.entered.notified().await;
    t.clock.advance(Duration::hours(24));
    let expiring = tokio::spawn({
        let (props, human, id) = (t.props.clone(), t.human.clone(), p.id.clone());
        async move { props.expire(&human, &id).await }
    });
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
    t.gate.release.notify_one();

    let out = deciding.await.unwrap().unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(expiring.await.unwrap().unwrap(), ProposalStatus::Approved);
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(count(&t, "proposal.expired").await, 0);
}

#[tokio::test]
async fn proposal_whose_effect_already_happened_is_settled_not_expired() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the proposal was never marked.
    ran_as(&t, &p, "uA").await;
    t.clock.advance(Duration::hours(24));

    // The expiry runs as someone else; the decider recorded is A.
    assert_eq!(
        t.props.expire(&t.human, &p.id).await.unwrap(),
        ProposalStatus::Approved
    );
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.props.result(&p.id).await.unwrap(), Some(Value::Null));
    assert_eq!(count(&t, "proposal.decided").await, 1);
    assert_eq!(count(&t, "proposal.expired").await, 0);
    // Settling again changes nothing.
    assert_eq!(
        t.props.expire(&t.human, &p.id).await.unwrap(),
        ProposalStatus::Approved
    );
    assert_eq!(count(&t, "proposal.decided").await, 1);
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn rejecting_after_the_effect_happened_settles_as_approved() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the mark never happened.
    ran_as(&t, &p, "uA").await;
    assert_eq!(status_of(&t, &p.id).await, "pending");

    // Human B, who saw an error, rejects.
    let b = as_user(&t, "uB");
    let err = t.props.decide(&b, &p.id, false).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.props.result(&p.id).await.unwrap(), Some(Value::Null));

    let afters: Vec<String> = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'proposal.decided' AND entity_id = ?",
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

#[tokio::test]
async fn mark_reports_the_real_status_when_the_row_moved() {
    let t = setup().await;
    let p = filed(&t, "test.meddle", json!({"status": "approved"})).await;
    let out = t.props.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(out["result"], json!({"by": "elsewhere"}));

    let p = filed(&t, "test.meddle", json!({"status": "expired"})).await;
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.expired"));

    let p = filed(&t, "test.meddle", json!({"status": "rejected"})).await;
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    assert_eq!(count(&t, "proposal.decided").await, 0);
}

#[tokio::test]
async fn reapproving_after_the_effect_happened_keeps_the_first_approver() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    // Human A's approval ran the command; the mark never happened.
    ran_as(&t, &p, "uA").await;

    let out = t
        .props
        .decide(&as_user(&t, "uB"), &p.id, true)
        .await
        .unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status_of(&t, &p.id).await, "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.props.result(&p.id).await.unwrap(), Some(Value::Null));
    assert_eq!(count(&t, "test_thing.created").await, 1);
    assert_eq!(count(&t, "proposal.decided").await, 1);
}

#[tokio::test]
async fn a_settled_decision_names_the_decide_command() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    ran_as(&t, &p, "uA").await;
    let err = t
        .props
        .decide(&as_user(&t, "uB"), &p.id, false)
        .await
        .unwrap_err();
    assert_eq!(code_of(&err), Some("approval.decided"));
    let commands: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT command FROM event_log WHERE event = 'proposal.decided' AND entity_id = ?",
    )
    .bind(&p.id)
    .fetch_all(&t.pool)
    .await
    .unwrap();
    assert_eq!(commands, vec![Some("proposal.decide".to_owned())]);
}

#[tokio::test]
async fn an_agent_cannot_decide() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    for kind in [ActorKind::Agent, ActorKind::System] {
        let ctx = Ctx {
            actor: Actor {
                kind,
                ..human_actor()
            },
            ..t.human.clone()
        };
        for approve in [true, false] {
            let err = t.props.decide(&ctx, &p.id, approve).await.unwrap_err();
            assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
        }
    }
    assert_eq!(status_of(&t, &p.id).await, "pending");
    assert_eq!(count(&t, "test_thing.created").await, 0);
}

/// Nobody approves what they could not do themselves: the approved command
/// runs under the approver's own permissions.
#[tokio::test]
async fn an_approver_without_the_commands_permission_cannot_approve() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    let weak = Ctx {
        actor: Actor {
            perms: vec!["proposal:decide".into()],
            ..human_actor()
        },
        ..t.human.clone()
    };
    let err = t.props.decide(&weak, &p.id, true).await.unwrap_err();
    match &err {
        CommandError::Forbidden { reason } => assert!(reason.contains("test:write"), "{reason}"),
        other => panic!("{other:?}"),
    }
    assert_eq!(status_of(&t, &p.id).await, "pending");
    assert_eq!(count(&t, "proposal.decided").await, 0);
    assert_eq!(count(&t, "test_thing.created").await, 0);

    // A human who holds it approves the same proposal.
    let out = t.props.decide(&t.human, &p.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn a_guard_refusal_keeps_the_proposal_pending_and_rejection_still_works() {
    let t = setup().await;
    let held = propose_for(&t, GUARDED, "test.write", write_input()).await;
    let other = propose_for(&t, GUARDED, "test.write", write_input()).await;
    t.guard.refuse.store(true, Ordering::SeqCst);

    let err = t.props.decide(&t.human, &held.id, true).await.unwrap_err();
    assert_eq!(code_of(&err), Some("test.held"));
    assert_eq!(status_of(&t, &held.id).await, "pending");
    assert_eq!(count(&t, "test_thing.created").await, 0);
    assert_eq!(count(&t, "proposal.decided").await, 0);

    // Rejecting is never guarded.
    let asked = t.guard.asked.load(Ordering::SeqCst);
    let out = t.props.decide(&t.human, &other.id, false).await.unwrap();
    assert_eq!(out["status"], "rejected");
    assert_eq!(t.guard.asked.load(Ordering::SeqCst), asked);

    t.guard.refuse.store(false, Ordering::SeqCst);
    let out = t.props.decide(&t.human, &held.id, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn a_guard_is_not_asked_once_the_effect_happened() {
    let t = setup().await;
    let p = propose_for(&t, GUARDED, "test.write", write_input()).await;
    ran_as(&t, &p, "uA").await;
    t.guard.refuse.store(true, Ordering::SeqCst);

    let out = t
        .props
        .decide(&as_user(&t, "uB"), &p.id, true)
        .await
        .unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(decided_by(&t, &p.id).await.as_deref(), Some("uA"));
    assert_eq!(t.guard.asked.load(Ordering::SeqCst), 0);
    assert_eq!(count(&t, "test_thing.created").await, 1);
}

#[tokio::test]
async fn approving_an_unknown_command_is_refused_and_can_be_rejected() {
    let t = setup().await;
    let p = filed(&t, "test.nothing", json!({})).await;
    let err = t.props.decide(&t.human, &p.id, true).await.unwrap_err();
    assert_eq!(err.code(), "command.not_found");
    assert_eq!(status_of(&t, &p.id).await, "pending");
    let out = t.props.decide(&t.human, &p.id, false).await.unwrap();
    assert_eq!(out["status"], "rejected");
    assert_eq!(status_of(&t, &p.id).await, "rejected");
}

#[tokio::test]
async fn expired_event_holds_no_content() {
    let t = setup().await;
    let p = filed(&t, "test.write", write_input()).await;
    t.clock.advance(Duration::hours(24));
    assert_eq!(
        t.props.expire(&t.human, &p.id).await.unwrap(),
        ProposalStatus::Expired
    );
    let after: String = sqlx::query_scalar(
        "SELECT after FROM event_log WHERE event = 'proposal.expired' AND entity_id = ?",
    )
    .bind(&p.id)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    let v: Value = serde_json::from_str(&after).unwrap();
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["command", "content_hash", "key", "origin", "status"]);
    for marker in ["input-marker", "summary-marker"] {
        assert!(!after.contains(marker), "{marker} in {after}");
    }
    assert_eq!(v["status"], "expired");
}

#[tokio::test]
async fn a_sweep_during_a_decision_does_nothing_and_the_next_one_settles() {
    let t = setup().await;
    let p = filed(&t, "test.gated", json!({})).await;
    let q = filed(&t, "test.write", write_input()).await;
    let deciding = tokio::spawn({
        let (props, human, id) = (t.props.clone(), t.human.clone(), p.id.clone());
        async move { props.decide(&human, &id, true).await }
    });
    t.gate.entered.notified().await;
    t.clock.advance(Duration::hours(24));
    // The decision holds the lock: the pass skips, and changes nothing.
    assert_eq!(t.props.sweep(&t.human).await.unwrap(), (0, 0));
    assert_eq!(status_of(&t, &q.id).await, "pending");
    assert_eq!(count(&t, "proposal.expired").await, 0);
    t.gate.release.notify_one();
    assert_eq!(deciding.await.unwrap().unwrap()["status"], "approved");
    // The next pass takes what is due.
    assert_eq!(t.props.sweep(&t.human).await.unwrap(), (1, 0));
    assert_eq!(status_of(&t, &q.id).await, "expired");
    assert_eq!(status_of(&t, &p.id).await, "approved");
}

#[tokio::test]
async fn a_proposal_is_not_settled_by_its_own_events() {
    let t = setup().await;
    // A proposer whose own cause is the effect key: the proposal's own
    // events carry that cause, and must not count as the effect.
    let n = t.counter.fetch_add(1, Ordering::SeqCst);
    let effect = format!("test:effect:{n}");
    let under_effect = Ctx {
        cause: Some(effect.clone()),
        ..t.human.clone()
    };
    let file = |key: &'static str| {
        let (props, ctx, effect) = (t.props.clone(), under_effect.clone(), effect.clone());
        async move {
            props
                .propose(
                    &ctx,
                    NewProposal {
                        origin: "engine",
                        key,
                        command: "test.write",
                        input: &write_input(),
                        summary: "summary-marker",
                        provenance: Provenance::Untrusted,
                        effect_key: Some(&effect),
                        ttl: None,
                    },
                )
                .await
                .unwrap()
        }
    };
    let expiring = file("self-1").await;
    let proposed_under_effect: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM event_log WHERE event = 'proposal.proposed' AND cause = ?",
    )
    .bind(&effect)
    .fetch_one(&t.pool)
    .await
    .unwrap();
    assert_eq!(proposed_under_effect, 1);
    t.clock.advance(Duration::hours(24));
    assert_eq!(
        t.props.expire(&t.human, &expiring).await.unwrap(),
        ProposalStatus::Expired
    );
    assert_eq!(status_of(&t, &expiring).await, "expired");
    assert_eq!(count(&t, "proposal.decided").await, 0);

    // Approved, its command runs; it is not settled without running.
    let approving = file("self-2").await;
    let out = t.props.decide(&t.human, &approving, true).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_ne!(out["result"], Value::Null);
    assert_eq!(count(&t, "test_thing.created").await, 1);
}
