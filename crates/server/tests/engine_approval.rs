//! The approver executes, through the real server: approving an approval
//! runs the product's own command as the approving human, under the step's
//! effect key. The engine's store is bound to the registry at every boot.

use karb_core::auth::{Actor, ActorKind};
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::proposal::NewProposal;
use karb_engine::{
    ApprovalStore, Journal, NewRun, Provenance, RunId, RunStatus, RunStore, StepKind,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};

fn actor(sub: &str, kind: ActorKind, perms: &[&str]) -> Actor {
    Actor {
        sub: sub.into(),
        username: sub.into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind,
    }
}

fn ctx(state: &AppState, actor: Actor) -> Ctx {
    Ctx {
        lang: None,
        actor,
        clock: state.clock.clone(),
        ids: state.ids.clone(),
        cause: None,
    }
}

fn owner(state: &AppState) -> Ctx {
    ctx(state, actor("owner-1", ActorKind::Human, &["*:*"]))
}

fn faq_input() -> Value {
    json!({"data": {"question": "پرسش ۱", "answer": "پاسخ", "position": 1, "published": true}})
}

/// A booted app, and an approval for `tool` on a started tool step of a run
/// parked on it (no engine config, no model: the runner never runs).
struct World {
    state: AppState,
    _dir: tempfile::TempDir,
    run: RunId,
    step_no: i64,
    id: String,
}

async fn world(tool: &str, input: Value) -> World {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let owner = owner(&state);
    let runs = RunStore::new(state.pool.clone(), state.clock.clone());
    let journal = Journal::new(state.pool.clone(), state.clock.clone());
    let approvals = ApprovalStore::new(state.proposals.clone(), state.pool.clone());
    runs.create(
        &owner,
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
    let lease = runs.claim_due("w1", 1).await.unwrap().remove(0);
    let step_no = journal
        .begin(
            &lease,
            StepKind::Tool,
            &json!({"tool": tool}),
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    let id = approvals
        .request(
            &owner,
            &lease.run_id,
            step_no,
            tool,
            &input,
            "summary",
            Provenance::Untrusted,
        )
        .await
        .unwrap();
    let on = format!("approval:{id}");
    assert!(
        runs.set_status(&lease, RunStatus::Parked, None, Some(&on))
            .await
            .unwrap()
    );
    World {
        state,
        _dir: dir,
        run: lease.run_id,
        step_no,
        id,
    }
}

async fn decide(w: &World, by: &Ctx) -> Result<Value, CommandError> {
    w.state
        .commands
        .run(by, "proposal.decide", json!({"id": w.id, "approve": true}))
        .await
}

async fn status(w: &World) -> String {
    sqlx::query_scalar("SELECT status FROM proposal WHERE id = ?")
        .bind(&w.id)
        .fetch_one(&w.state.pool)
        .await
        .unwrap()
}

async fn events_of(w: &World, entity_type: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE entity_type = ?")
        .bind(entity_type)
        .fetch_one(&w.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn approving_a_real_ask_command_creates_the_record_as_the_owner() {
    let w = world("faq_item.create", faq_input()).await;
    let out = decide(&w, &owner(&w.state)).await.unwrap();
    assert_eq!(out["status"], "approved");
    let cause = format!("engine:{}:{}", w.run.0, w.step_no);
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT actor, actor_kind, cause FROM event_log
         WHERE entity_type = 'faq_item' AND cause IS NOT NULL",
    )
    .fetch_all(&w.state.pool)
    .await
    .unwrap();
    assert_eq!(rows, vec![("owner-1".into(), "human".into(), cause)]);
    assert_eq!(status(&w).await, "approved");
}

#[tokio::test]
async fn the_agent_actor_is_refused_the_same_command() {
    let w = world("faq_item.create", faq_input()).await;
    let agent = ctx(&w.state, actor("agent-1", ActorKind::Agent, &["*:*"]));
    let err = w
        .state
        .commands
        .run(&agent, "faq_item.create", faq_input())
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
    assert_eq!(events_of(&w, "faq_item").await, 0);
}

#[tokio::test]
async fn an_approver_without_the_permission_cannot_approve_it() {
    let w = world("faq_item.create", faq_input()).await;
    // Holds the decide permission, not `faq_item:write`: nobody approves
    // what they could not do themselves (ADR 0025). The refusal must come
    // from the inner command, not from `proposal.decide`'s own check.
    let approver = ctx(
        &w.state,
        actor("approver-1", ActorKind::Human, &["proposal:decide"]),
    );
    let err = decide(&w, &approver).await.unwrap_err();
    match &err {
        CommandError::Forbidden { reason } => {
            assert!(!reason.contains("proposal"), "{reason}");
            assert!(reason.contains("faq_item:write"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(status(&w).await, "pending");
    assert_eq!(events_of(&w, "faq_item").await, 0);
}

/// `lead.erase` exists only with the leads module; without it the engine-level
/// `never_command_is_refused_even_when_approved` still covers `Never`.
#[cfg(feature = "leads")]
#[tokio::test]
async fn erase_cannot_be_approved() {
    let w = world("lead.erase", json!({"id": "any-lead"})).await;
    let err = decide(&w, &owner(&w.state)).await.unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
    assert_eq!(status(&w).await, "pending");
    assert_eq!(events_of(&w, "lead").await, 0);
}

async fn pause_agents(w: &World, on: bool) {
    w.state
        .commands
        .run(&owner(&w.state), "engine.pause_agents", json!({"on": on}))
        .await
        .unwrap();
}

#[tokio::test]
async fn approval_is_refused_while_agents_are_paused() {
    let w = world("faq_item.create", faq_input()).await;
    pause_agents(&w, true).await;
    let err = decide(&w, &owner(&w.state)).await.unwrap_err();
    let code = match &err {
        CommandError::Invalid(fe) => fe.codes.get("").cloned(),
        _ => None,
    };
    assert_eq!(code.as_deref(), Some("approval.held"), "{err:?}");
    assert_eq!(status(&w).await, "pending");
    assert_eq!(events_of(&w, "faq_item").await, 0);

    pause_agents(&w, false).await;
    let out = decide(&w, &owner(&w.state)).await.unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(events_of(&w, "faq_item").await, 1);
}

/// `proposal.decide` is `Never`: an agent is refused before anything runs,
/// and the approval stays pending.
#[tokio::test]
async fn an_agent_actor_cannot_decide_through_the_registry() {
    let w = world("faq_item.create", faq_input()).await;
    let agent = ctx(&w.state, actor("agent-1", ActorKind::Agent, &["*:*"]));
    let err = decide(&w, &agent).await.unwrap_err();
    match &err {
        CommandError::Forbidden { reason } => {
            assert!(reason.contains("agents may not run"), "{reason}");
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(status(&w).await, "pending");
    assert_eq!(events_of(&w, "faq_item").await, 0);
}

/// `engine:approve` must not reach proposals of other origins.
#[tokio::test]
async fn the_engine_alias_decides_only_engine_proposals() {
    let w = world("faq_item.create", faq_input()).await;
    let owner = owner(&w.state);
    let id = w
        .state
        .proposals
        .propose(
            &owner,
            NewProposal {
                origin: "assistant",
                key: "chat-1",
                command: "faq_item.create",
                input: &faq_input(),
                summary: "summary",
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();
    let err = w
        .state
        .commands
        .run(
            &owner,
            "engine.approval.decide",
            json!({"id": id, "approve": true}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NotFound(_)), "{err:?}");
    // An unknown id looks the same.
    let err = w
        .state
        .commands
        .run(
            &owner,
            "engine.approval.decide",
            json!({"id": "nope", "approve": true}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NotFound(_)), "{err:?}");
    let pending = |id: String| {
        let pool = w.state.pool.clone();
        async move {
            sqlx::query_scalar::<_, String>("SELECT status FROM proposal WHERE id = ?")
                .bind(id)
                .fetch_one(&pool)
                .await
                .unwrap()
        }
    };
    assert_eq!(pending(id.clone()).await, "pending");
    assert_eq!(events_of(&w, "faq_item").await, 0);

    // The kernel command decides it.
    let out = w
        .state
        .commands
        .run(
            &owner,
            "proposal.decide",
            json!({"id": id, "approve": false}),
        )
        .await
        .unwrap();
    assert_eq!(out["status"], "rejected");
    assert_eq!(pending(id).await, "rejected");
}

/// A role granted only `engine:approve` (plus what the command needs) keeps
/// approving the engine's approvals under the old name.
#[tokio::test]
async fn a_role_with_only_engine_approve_still_decides_an_engine_approval() {
    let w = world("faq_item.create", faq_input()).await;
    let role = ctx(
        &w.state,
        actor(
            "role-1",
            ActorKind::Human,
            &["engine:approve", "faq_item:write"],
        ),
    );
    let out = w
        .state
        .commands
        .run(
            &role,
            "engine.approval.decide",
            json!({"id": w.id, "approve": true}),
        )
        .await
        .unwrap();
    assert_eq!(out["status"], "approved");
    assert_eq!(status(&w).await, "approved");
    assert_eq!(events_of(&w, "faq_item").await, 1);
    // `proposal.decide` stays closed to it.
    let err = decide(&w, &role).await.unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }), "{err:?}");
}
