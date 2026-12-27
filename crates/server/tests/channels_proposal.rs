#![cfg(feature = "channels")]
//! An agent's message, approved: `channels.send` run by an agent waits for a
//! person; approved, it runs as the approving person under the proposal's
//! effect key, and the stored message is still the agent's (`origin` agent,
//! with the proposal's id). Both doors that file such a proposal: the
//! kernel's own (`proposal:<id>`) and an engine step's (`engine:<run>:<step>`).

use karb_core::auth::{Actor, ActorKind};
use karb_core::command::CommandError;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::proposal::{NewProposal, Provenance};
use karb_engine::{ApprovalStore, Journal, NewRun, RunStatus, RunStore, StepKind};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};

fn actor(sub: &str, kind: ActorKind) -> Actor {
    Actor {
        sub: sub.into(),
        username: sub.into(),
        perms: vec!["*:*".into()],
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
    ctx(state, actor("owner-1", ActorKind::Human))
}

fn agent(state: &AppState) -> Ctx {
    ctx(state, actor("agent-1", ActorKind::Agent))
}

async fn run(state: &AppState, c: &Ctx, cmd: &str, input: Value) -> Value {
    state
        .commands
        .run(c, cmd, input)
        .await
        .unwrap_or_else(|e| panic!("{cmd}: {e:?}"))
}

/// A site that may send an SMS now (the opt-out line every SMS carries, and
/// a zone in which it is around noon, outside quiet hours at any time of
/// day), a contact with a mobile, and the `channels.send` input to them.
async fn site() -> (AppState, tempfile::TempDir, Value) {
    let dir = tempfile::tempdir().unwrap();
    let (_app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let o = owner(&state);
    let utc_hour = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        / 3600
        % 24) as i64;
    let offset = (12 - utc_hour + 11).rem_euclid(24) - 11; // -11..=12
    // `Etc/GMT-3` is UTC+3: the sign is inverted.
    let zone = if offset == 0 {
        "Etc/UTC".to_owned()
    } else {
        format!("Etc/GMT{:+}", -offset)
    };
    run(
        &state,
        &o,
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو ارسال: عدد ۱۱ را بفرستید", "timezone": zone,
               "link_base": "https://karbaft.ir"}),
    )
    .await;
    let business = run(
        &state,
        &o,
        "crm_business.create",
        json!({"data": {"name": "کسب‌وکار نمونه", "city": "شیراز"}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let contact = run(
        &state,
        &o,
        "crm_contact.create",
        json!({"data": {"business": business, "name": "مخاطب نمونه",
                        "how_obtained": "نمونه", "phone": "09121234567"}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let input = json!({"contact_id": contact, "channel": "sms", "body": "سلام، نوبت شما فردا است.",
                       "purpose": "service"});
    (state, dir, input)
}

async fn count(state: &AppState, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

/// The agent's own run is held: nothing is written or queued.
async fn held(state: &AppState, input: &Value) {
    let err = state
        .commands
        .run(&agent(state), "channels.send", input.clone())
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
    assert_eq!(count(state, "SELECT COUNT(*) FROM outbox").await, 0);
    assert_eq!(
        count(state, "SELECT COUNT(*) FROM channels_channels_message").await,
        0
    );
}

/// Approves `id` as the owner, then checks one queued SMS and one message
/// that is the agent's, carrying `id`.
async fn approved(state: &AppState, id: &str) {
    assert_eq!(
        count(
            state,
            "SELECT COUNT(*) FROM proposal WHERE status = 'pending'"
        )
        .await,
        1
    );
    let out = run(
        state,
        &owner(state),
        "proposal.decide",
        json!({"id": id, "approve": true}),
    )
    .await;
    assert_eq!(out["status"], "approved", "{out}");
    assert_eq!(out["result"]["refused"], Value::Null, "{out}");
    assert_eq!(count(state, "SELECT COUNT(*) FROM outbox").await, 1);
    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT json_extract(data, '$.origin'), json_extract(data, '$.proposal_id'),
                json_extract(data, '$.outbox_id')
         FROM channels_channels_message",
    )
    .fetch_all(&state.pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (origin, proposal_id, outbox_id) = &rows[0];
    assert_eq!(origin, "agent");
    assert_eq!(proposal_id.as_deref(), Some(id));
    assert!(outbox_id.is_some());
}

#[tokio::test]
async fn an_approved_agent_send_is_the_agents_message() {
    let (state, _dir, input) = site().await;
    held(&state, &input).await;
    let id = state
        .proposals
        .propose(
            &agent(&state),
            NewProposal {
                origin: "assistant",
                key: "channels-send-1",
                command: "channels.send",
                input: &input,
                summary: "پیامک به مخاطب نمونه",
                provenance: Provenance::Untrusted,
                effect_key: None,
                ttl: None,
            },
        )
        .await
        .unwrap();
    approved(&state, &id).await;
}

#[tokio::test]
async fn an_approved_engine_send_is_the_agents_message() {
    let (state, _dir, input) = site().await;
    held(&state, &input).await;
    let o = owner(&state);
    let runs = RunStore::new(state.pool.clone(), state.clock.clone());
    let journal = Journal::new(state.pool.clone(), state.clock.clone());
    let approvals = ApprovalStore::new(state.proposals.clone(), state.pool.clone());
    runs.create(
        &o,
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
            &json!({"tool": "channels.send"}),
            karb_engine::Provenance::Untrusted,
        )
        .await
        .unwrap();
    let id = approvals
        .request(
            &o,
            &lease.run_id,
            step_no,
            "channels.send",
            &input,
            "summary",
            karb_engine::Provenance::Untrusted,
        )
        .await
        .unwrap();
    let on = format!("approval:{id}");
    assert!(
        runs.set_status(&lease, RunStatus::Parked, None, Some(&on))
            .await
            .unwrap()
    );
    approved(&state, &id).await;
}
