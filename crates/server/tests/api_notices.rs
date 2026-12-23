//! Signed notices: a request arrives, the chosen address is told its name
//! and id under a signature, and a failed call is tried again.
#![cfg(all(feature = "mcp", feature = "leads"))]

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use karb_core::auth::create_user;
use karb_core::auth::{Actor, ActorKind};
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_server::app::{AppState, build_app};
use karb_server::notice_deliver::{Notice, Sender, deliver_once};
use serde_json::{Value, json};
use sha2::Sha256;
use std::sync::Mutex;

/// Answers `takes` and keeps what it was given.
struct Far {
    takes: bool,
    got: Mutex<Vec<Notice>>,
}

#[async_trait]
impl Sender for Far {
    async fn send(&self, notice: &Notice) -> bool {
        self.got.lock().unwrap().push(notice.clone());
        self.takes
    }
}

fn far(takes: bool) -> Far {
    Far {
        takes,
        got: Mutex::new(Vec::new()),
    }
}

/// The person whose addresses these are: a real user, so they may still
/// manage them when a delivery is made.
async fn owner_id(s: &AppState) -> String {
    sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&s.pool)
        .await
        .unwrap()
}

async fn run(s: &AppState, kind: ActorKind, name: &str, input: Value) -> Value {
    let ctx = Ctx {
        lang: None,
        actor: Actor {
            sub: owner_id(s).await,
            username: "owner".into(),
            perms: vec!["*:*".into()],
            kind,
        },
        clock: s.clock.clone(),
        ids: s.ids.clone(),
        cause: None,
    };
    s.commands.run(&ctx, name, input).await.unwrap()
}

async fn settle(s: &AppState) {
    run(s, ActorKind::System, "subscription.scan", json!({})).await;
    s.jobs.run_due().await.unwrap();
}

async fn site() -> (AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let password = format!("pw-{}-notices", std::process::id());
    create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    settle(&state).await;
    (state, dir)
}

async fn address(s: &AppState) -> String {
    let input = json!({"url": "https://example.com/hook", "events": ["lead.created"]});
    run(s, ActorKind::Human, "mcp.notice.create", input).await["secret"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn lead(s: &AppState) -> String {
    let input = json!({"data": {"name": "مریم", "phone": "09121234567", "message": "سلام",
        "page": "/", "consent": true, "status": "new"}});
    run(s, ActorKind::Human, "lead.create", input).await["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn a_new_request_is_told_once_signed_and_without_its_contents() {
    let (s, _d) = site().await;
    let secret = address(&s).await;
    let id = lead(&s).await;
    settle(&s).await;
    let far = far(true);
    assert!(deliver_once(&s, &far).await.unwrap());
    assert!(!deliver_once(&s, &far).await.unwrap());
    let got = far.got.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    let body: Value = serde_json::from_str(&got[0].body).unwrap();
    assert_eq!(body["event"], "lead.created");
    assert_eq!(body["id"], id.as_str());
    assert_eq!(body.as_object().unwrap().len(), 4, "{body}");
    assert!(!got[0].body.contains("0912"));
    let header = |name: &str| {
        got[0]
            .headers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone())
            .unwrap()
    };
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{}.{}", header("x-karb-timestamp"), got[0].body).as_bytes());
    let expected: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(header("x-karb-signature"), format!("sha256={expected}"));
}

#[tokio::test]
async fn a_failed_call_waits_and_a_removed_address_gets_nothing() {
    let (s, _d) = site().await;
    address(&s).await;
    lead(&s).await;
    settle(&s).await;
    let down = far(false);
    assert!(deliver_once(&s, &down).await.unwrap());
    // Not due again yet.
    assert!(!deliver_once(&s, &down).await.unwrap());
    let (tries, state): (i64, String) = sqlx::query_as("SELECT tries, state FROM mcp_delivery")
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert_eq!((tries, state.as_str()), (1, "queued"));

    let listed = run(&s, ActorKind::Human, "mcp.notice.list", json!({})).await;
    assert!(listed["notices"][0]["secret"].is_null());
    let id = listed["notices"][0]["id"].clone();
    run(
        &s,
        ActorKind::Human,
        "mcp.notice.remove",
        json!({ "id": id }),
    )
    .await;
    sqlx::query("UPDATE mcp_delivery SET next_at = '2000-01-01T00:00:00.000Z'")
        .execute(&s.pool)
        .await
        .unwrap();
    let up = far(true);
    assert!(!deliver_once(&s, &up).await.unwrap());
    assert!(up.got.lock().unwrap().is_empty());
}

#[tokio::test]
async fn nothing_leaves_for_a_person_who_may_no_longer_manage_addresses() {
    let (s, _d) = site().await;
    address(&s).await;
    lead(&s).await;
    settle(&s).await;
    sqlx::query("DELETE FROM user_roles WHERE user_id = ?")
        .bind(owner_id(&s).await)
        .execute(&s.pool)
        .await
        .unwrap();
    let up = far(true);
    assert!(deliver_once(&s, &up).await.unwrap());
    assert!(up.got.lock().unwrap().is_empty());
    let listed = run(&s, ActorKind::Human, "mcp.notice.list", json!({})).await;
    assert_eq!(listed["notices"][0]["off"], "no_access");
}

#[tokio::test]
async fn a_pass_takes_one_per_address_and_too_many_failures_switch_it_off() {
    let (s, _d) = site().await;
    address(&s).await;
    lead(&s).await;
    lead(&s).await;
    settle(&s).await;
    let down = far(false);
    assert!(deliver_once(&s, &down).await.unwrap());
    assert_eq!(down.got.lock().unwrap().len(), 1);
    for _ in 0..25 {
        sqlx::query("UPDATE mcp_delivery SET next_at = '2000-01-01T00:00:00.000Z'")
            .execute(&s.pool)
            .await
            .unwrap();
        lead(&s).await;
        settle(&s).await;
        deliver_once(&s, &down).await.unwrap();
    }
    assert_eq!(down.got.lock().unwrap().len(), 20);
    let listed = run(&s, ActorKind::Human, "mcp.notice.list", json!({})).await;
    assert_eq!(listed["notices"][0]["off"], "failures");
}

#[tokio::test]
async fn a_test_is_asked_for_once_tried_once_and_shown_as_the_last_delivery() {
    let (s, _d) = site().await;
    address(&s).await;
    let listed = run(&s, ActorKind::Human, "mcp.notice.list", json!({})).await;
    assert!(listed["notices"][0]["last"].is_null());
    let id = listed["notices"][0]["id"].clone();
    let ask = json!({ "id": id });
    let first = run(&s, ActorKind::Human, "mcp.notice.test", ask.clone()).await;
    assert_eq!(first["queued"], true);
    let second = run(&s, ActorKind::Human, "mcp.notice.test", ask).await;
    assert_eq!(second["queued"], false);
    let down = far(false);
    assert!(deliver_once(&s, &down).await.unwrap());
    let got = down.got.lock().unwrap().clone();
    assert_eq!(got.len(), 1);
    assert!(
        got[0].body.contains("\"event\":\"test\""),
        "{}",
        got[0].body
    );
    let listed = run(&s, ActorKind::Human, "mcp.notice.list", json!({})).await;
    let last = &listed["notices"][0]["last"];
    assert_eq!(last["event"], "test");
    assert_eq!(last["state"], "failed");
    assert_eq!(last["tries"], 1);
}
