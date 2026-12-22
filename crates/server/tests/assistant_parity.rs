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
    let dir = tempfile::tempdir().unwrap();
    let ai = FakeAi::default();
    ai.script.lock().unwrap().extend((0..2).map(|_| {
        Ok(AiResponse {
            content: "باشه".into(),
            tool_calls: vec![],
            usage: None,
        })
    }));
    let caps = Capabilities::default().with_ai(Arc::new(ai));
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule)],
        caps,
    )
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
    }
    assert_eq!(runs(&state).await, 0);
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
