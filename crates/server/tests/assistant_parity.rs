//! The chat's HTTP contract on the engine (issue #834, package G): the
//! suites below run a second time here with the site's switch on. Each one's
//! setup turns it on when it finds itself inside this file.
//!
//! `agent_answers.rs` is not here: a turn that can draw a view stays on the
//! kernel's path whatever the switch says.
#![allow(clippy::duplicate_mod)]

#[path = "agent_api.rs"]
mod agent_api;
#[path = "binding_action.rs"]
mod binding_action;
#[path = "bot_api.rs"]
mod bot_api;
#[path = "s2_exit.rs"]
mod s2_exit;
#[path = "wallet_api.rs"]
mod wallet_api;

// ---- the switch itself

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{AiResponse, FakeAi},
    config::Config,
    ctx::Ctx,
    module::Capabilities,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

async fn post(app: &Router, uri: &str, cookie: Option<&str>, body: Value) -> (StatusCode, Value) {
    let mut req = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A site with a model that answers twice, its owner signed in, and the
/// owner's actor.
async fn site() -> (
    Router,
    AppState,
    String,
    karb_core::auth::Actor,
    tempfile::TempDir,
) {
    let ai = FakeAi::default();
    ai.script.lock().unwrap().extend((0..2).map(|_| {
        Ok(AiResponse {
            content: "باشه".into(),
            tool_calls: vec![],
            usage: None,
        })
    }));
    site_with(Arc::new(ai)).await
}

async fn site_with(
    ai: Arc<dyn karb_core::capability::AiProvider>,
) -> (
    Router,
    AppState,
    String,
    karb_core::auth::Actor,
    tempfile::TempDir,
) {
    let dir = tempfile::tempdir().unwrap();
    let caps = Capabilities::default().with_ai(ai);
    let mut config = Config::minimal(dir.path());
    // For the bot's route: the test site has no wallet.
    config.bot.require_wallet = false;
    let (app, state) = build_app_with(config, vec![Box::new(SiteModule)], caps)
        .await
        .unwrap();
    let password = format!("p{}-switch", std::process::id());
    let owner = create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "owner", "password": password}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cookie = res.headers()[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap().to_owned();
    (app, state, cookie, owner, dir)
}

async fn runs(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM engine_run")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn command(state: &AppState, owner: &karb_core::auth::Actor, name: &str, input: Value) {
    let ctx = Ctx::system(owner.clone());
    state.commands.run(&ctx, name, input).await.unwrap();
}

#[tokio::test]
async fn the_switch_moves_chat_to_the_engine_and_back() {
    let (app, state, cookie, owner, _dir) = site().await;
    let chat = |body| post(&app, "/v1/agent/chat", Some(&cookie), body);
    // Off at first.
    let (status, body) = chat(json!({"text": "سلام"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(runs(&state).await, 0);

    command(&state, &owner, "engine.assistant.set", json!({"on": true})).await;
    let (status, body) = chat(json!({"text": "سلام"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["view"], Value::Null);
    assert_eq!(runs(&state).await, 1);
}

#[tokio::test]
async fn chat_while_agents_are_paused_is_agent_paused() {
    let (app, state, cookie, owner, _dir) = site().await;
    command(&state, &owner, "engine.assistant.set", json!({"on": true})).await;
    command(&state, &owner, "engine.pause_agents", json!({"on": true})).await;
    // The page editor's turn and the assistant screen's, which draws views.
    for body in [
        json!({"text": "سلام"}),
        json!({"text": "سلام", "views": true}),
    ] {
        let (status, body) = post(&app, "/v1/agent/chat", Some(&cookie), body).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["code"], "agent.paused");
        // Refused before it began: nothing is unfinished.
        assert_eq!(body["unfinished"], Value::Null, "{body}");
    }
    assert_eq!(runs(&state).await, 0);
}

/// Stops the agents while its one answer is being made.
#[derive(Default)]
struct StopsDuring(std::sync::OnceLock<(AppState, karb_core::auth::Actor)>);

#[async_trait::async_trait]
impl karb_core::capability::AiProvider for StopsDuring {
    fn id(&self) -> &str {
        "fake"
    }
    async fn complete(
        &self,
        _req: &karb_core::capability::AiRequest,
    ) -> Result<AiResponse, karb_core::capability::CapabilityError> {
        let (state, owner) = self.0.get().expect("the site is built");
        command(state, owner, "engine.pause_agents", json!({"on": true})).await;
        Ok(AiResponse {
            content: "باشه".into(),
            tool_calls: vec![],
            usage: None,
        })
    }
}

#[tokio::test]
async fn a_turn_stopped_half_way_is_reported_as_unfinished_with_its_charge() {
    let ai = Arc::new(StopsDuring::default());
    let (app, state, cookie, owner, _dir) = site_with(ai.clone()).await;
    assert!(ai.0.set((state.clone(), owner.clone())).is_ok());
    command(&state, &owner, "engine.assistant.set", json!({"on": true})).await;
    let said = json!({"text": "سلام"});
    let (status, body) = post(&app, "/v1/agent/chat", Some(&cookie), said).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["code"], "agent.paused");
    assert_eq!(body["unfinished"], true, "{body}");
    assert_eq!(body["charged_rial"], 0, "{body}");
}

/// Every site builds the assistant at boot: with its switch off, nothing it
/// cannot write may keep the site from starting.
#[tokio::test]
async fn a_site_starts_when_the_assistant_cannot_write() {
    let (_app, state, _cookie, _owner, dir) = site().await;
    sqlx::query(
        "CREATE TRIGGER no_config BEFORE INSERT ON engine_config_version
         BEGIN SELECT RAISE(ABORT, 'simulated fault'); END",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    sqlx::query("DELETE FROM engine_config_version")
        .execute(&state.pool)
        .await
        .unwrap();
    let started = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        Capabilities::default(),
    )
    .await;
    assert!(started.is_ok(), "{:?}", started.err());
}

/// One message from the owner's linked chat.
async fn bot_message(app: &Router, token: &str) -> (StatusCode, Value) {
    let body = json!({"text": "سلام", "turn_ref": "u-1"});
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/bot/chat")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn a_bale_message_the_engine_holds_is_not_run_again_with_the_switch_off() {
    let (app, state, cookie, owner, _dir) = site().await;
    let (status, body) = post(&app, "/v1/bot/link-codes", Some(&cookie), json!({})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let redeem = json!({"code": body["code"], "external_ref": "chat-1"});
    let (status, body) = post(&app, "/v1/bot/links/redeem", None, redeem).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_owned();

    command(&state, &owner, "engine.assistant.set", json!({"on": true})).await;
    let (status, first) = bot_message(&app, &token).await;
    assert_eq!(status, StatusCode::OK, "{first}");
    command(&state, &owner, "engine.assistant.set", json!({"on": false})).await;

    // Done: replayed.
    let (status, again) = bot_message(&app, &token).await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again, first);
    // Still being worked: refused.
    sqlx::query("DELETE FROM engine_chat_turn")
        .execute(&state.pool)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE engine_run SET status = 'running',
                               lease_expires_at = '2999-01-01T00:00:00.000Z'",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let (status, body) = bot_message(&app, &token).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    let old: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bot_turn")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(old, 0);
    assert_eq!(runs(&state).await, 1);
}

/// What the subscriber wrote, shared with the test.
#[derive(Clone, Default)]
struct Log(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn retention_log_has_counts_only() {
    let (app, state, cookie, owner, _dir) = site().await;
    command(&state, &owner, "engine.assistant.set", json!({"on": true})).await;
    let secret = json!({"text": "SECRET-WORDS"});
    let (status, body) = post(&app, "/v1/agent/chat", Some(&cookie), secret).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    sqlx::query("UPDATE engine_run SET updated_at = '2020-01-01T00:00:00.000Z'")
        .execute(&state.pool)
        .await
        .unwrap();

    let log = Log::default();
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    {
        // While one subscriber is alive, tracing asks only the thread that
        // meets a call site first. That may be another test's thread, which
        // has none, and the line would not be written. With a second one
        // alive it asks every subscriber.
        let _second = tracing::Dispatch::new(tracing_subscriber::registry());
        let _capture = tracing::subscriber::set_default(subscriber);
        // Call sites met before now are asked again.
        tracing::callsite::rebuild_interest_cache();
        karb_server::app::sweep_engine_records(&state.assistant).await;
    }

    assert_eq!(runs(&state).await, 0);
    let written = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let line = written
        .lines()
        .find(|l| l.contains("engine retention sweep"))
        .unwrap_or_else(|| panic!("no sweep line in {written}"));
    assert!(line.contains("runs=1"), "{line}");
    for said in ["SECRET-WORDS", "باشه", &owner.sub] {
        assert!(!written.contains(said), "{written}");
    }
}
