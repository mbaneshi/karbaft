//! "Stop all agents" and the assistant's own pause stop the kernel's chat
//! too: the dashboard chat and the Bale bot, with the engine's switch for
//! the assistant off (the default). They answer as the engine's path does:
//! 503 `agent.paused`, no model call, nothing stored.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{AiResponse, FakeAi},
    config::Config,
    ctx::Ctx,
    module::Capabilities,
    site::SiteModule,
};
use karb_engine::ASSISTANT_ROLE;
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

struct Site {
    app: Router,
    state: AppState,
    cookie: String,
    owner: Actor,
    ai: Arc<FakeAi>,
    _dir: tempfile::TempDir,
}

/// A site whose model answers each call with one short reply, its owner
/// signed in, and the assistant's engine switch left off.
async fn site() -> Site {
    let ai = Arc::new(FakeAi::default());
    ai.script.lock().unwrap().extend((0..4).map(|_| {
        Ok(AiResponse {
            content: "باشه".into(),
            tool_calls: vec![],
            usage: None,
        })
    }));
    let dir = tempfile::tempdir().unwrap();
    let caps = Capabilities::default().with_ai(ai.clone());
    let mut config = Config::minimal(dir.path());
    // For the bot's route: the test site has no wallet.
    config.bot.require_wallet = false;
    let (app, state) = build_app_with(config, vec![Box::new(SiteModule)], caps)
        .await
        .unwrap();
    let password = format!("p{}-stop", std::process::id());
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
    Site {
        app,
        state,
        cookie,
        owner,
        ai,
        _dir: dir,
    }
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn post(s: &Site, uri: &str, cookie: bool, body: Value) -> (StatusCode, Value) {
    let mut req = Request::post(uri).header(header::CONTENT_TYPE, "application/json");
    if cookie {
        req = req.header(header::COOKIE, &s.cookie);
    }
    send(&s.app, req.body(Body::from(body.to_string())).unwrap()).await
}

async fn chat(s: &Site) -> (StatusCode, Value) {
    post(s, "/v1/agent/chat", true, json!({"text": "سلام"})).await
}

/// A bearer token for the owner's linked Bale chat.
async fn bot_token(s: &Site) -> String {
    let (status, body) = post(
        s,
        "/v1/bot/link-codes",
        true,
        json!({"password": format!("p{}-stop", std::process::id())}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let redeem = json!({"code": body["code"], "external_ref": "chat-1"});
    let (status, body) = post(s, "/v1/bot/links/redeem", false, redeem).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body["token"].as_str().unwrap().to_owned()
}

async fn bot_message(s: &Site, token: &str, turn_ref: &str) -> (StatusCode, Value) {
    let body = json!({"text": "سلام", "turn_ref": turn_ref});
    let req = Request::post("/v1/bot/chat")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .body(Body::from(body.to_string()))
        .unwrap();
    send(&s.app, req).await
}

async fn command(s: &Site, name: &str, input: Value) {
    let ctx = Ctx::system(s.owner.clone());
    s.state.commands.run(&ctx, name, input).await.unwrap();
}

async fn count(s: &Site, table: &str) -> i64 {
    let sql = match table {
        "agent_message" => "SELECT COUNT(*) FROM agent_message",
        "bot_turn" => "SELECT COUNT(*) FROM bot_turn",
        "engine_run" => "SELECT COUNT(*) FROM engine_run",
        other => panic!("no count for {other}"),
    };
    sqlx::query_scalar(sql)
        .fetch_one(&s.state.pool)
        .await
        .unwrap()
}

fn model_calls(s: &Site) -> usize {
    s.ai.seen.lock().unwrap().len()
}

/// The engine's answer to a turn refused before it began.
fn assert_paused(status: StatusCode, body: &Value) {
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["code"], "agent.paused", "{body}");
    assert_eq!(body["unfinished"], Value::Null, "{body}");
}

#[tokio::test]
async fn the_dashboard_chat_is_stopped_on_the_kernels_path() {
    let s = site().await;
    command(&s, "engine.pause_agents", json!({"on": true})).await;
    let (status, body) = chat(&s).await;
    assert_paused(status, &body);
    assert_eq!(model_calls(&s), 0);
    assert_eq!(count(&s, "agent_message").await, 0);
    assert_eq!(count(&s, "engine_run").await, 0);
}

#[tokio::test]
async fn the_bale_bot_is_stopped_on_the_kernels_path() {
    let s = site().await;
    let token = bot_token(&s).await;
    command(&s, "engine.pause_agents", json!({"on": true})).await;
    let (status, body) = bot_message(&s, &token, "u-1").await;
    assert_paused(status, &body);
    assert_eq!(model_calls(&s), 0);
    // No half-begun turn is left behind to answer "in progress" later.
    assert_eq!(count(&s, "bot_turn").await, 0);
    assert_eq!(count(&s, "agent_message").await, 0);
}

#[tokio::test]
async fn pausing_only_the_assistants_role_stops_both() {
    let s = site().await;
    let token = bot_token(&s).await;
    let role = json!({"role": ASSISTANT_ROLE, "on": true});
    command(&s, "engine.pause_role", role).await;
    let (status, body) = chat(&s).await;
    assert_paused(status, &body);
    let (status, body) = bot_message(&s, &token, "u-1").await;
    assert_paused(status, &body);
    assert_eq!(model_calls(&s), 0);
}

#[tokio::test]
async fn pausing_another_role_does_not_stop_the_chat() {
    let s = site().await;
    command(
        &s,
        "engine.pause_role",
        json!({"role": "writer", "on": true}),
    )
    .await;
    let (status, body) = chat(&s).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn the_chat_answers_again_once_the_agents_are_resumed() {
    let s = site().await;
    let token = bot_token(&s).await;
    command(&s, "engine.pause_agents", json!({"on": true})).await;
    let (status, body) = chat(&s).await;
    assert_paused(status, &body);
    command(&s, "engine.pause_agents", json!({"on": false})).await;

    let (status, body) = chat(&s).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "باشه");
    // The message refused while stopped is answered when sent again.
    let (status, body) = bot_message(&s, &token, "u-1").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "باشه");
    assert_eq!(model_calls(&s), 2);
    // Neither ran on the engine.
    assert_eq!(count(&s, "engine_run").await, 0);
}

#[tokio::test]
async fn a_bale_message_already_answered_gets_its_answer_while_stopped() {
    let s = site().await;
    let token = bot_token(&s).await;
    let (status, first) = bot_message(&s, &token, "u-1").await;
    assert_eq!(status, StatusCode::OK, "{first}");
    command(&s, "engine.pause_agents", json!({"on": true})).await;

    // The same message again: its stored answer, as the engine gives it.
    let (status, again) = bot_message(&s, &token, "u-1").await;
    assert_eq!(status, StatusCode::OK, "{again}");
    assert_eq!(again, first);
    // A new message is refused.
    let (status, body) = bot_message(&s, &token, "u-2").await;
    assert_paused(status, &body);
    assert_eq!(model_calls(&s), 1);
}

#[tokio::test]
async fn a_bale_message_still_being_answered_stays_in_progress_while_stopped() {
    let s = site().await;
    let token = bot_token(&s).await;
    let (status, body) = bot_message(&s, &token, "u-1").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    sqlx::query("UPDATE bot_turn SET state = 'running'")
        .execute(&s.state.pool)
        .await
        .unwrap();
    command(&s, "engine.pause_agents", json!({"on": true})).await;
    let (status, body) = bot_message(&s, &token, "u-1").await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(model_calls(&s), 1);
}
