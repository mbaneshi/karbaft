//! Shared harness for the chat link tests (`bot_api.rs`, `bot_logs.rs`).

#![allow(dead_code)]
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, create_user},
    capability::{AiResponse, FakeAi, ToolCall},
    config::Config,
    ctx::Ctx,
    module::Capabilities,
    site::SiteModule,
    wallet::{self, WalletCtx},
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;

pub struct T {
    pub app: Router,
    pub state: AppState,
    pub admin: String,
    pub page_id: String,
    pub ai: Arc<FakeAi>,
    pub _dir: tempfile::TempDir,
}

/// One request. `cookie` is a session cookie, `bearer` a bot token.
#[derive(Default)]
pub struct Call<'a> {
    pub cookie: Option<&'a str>,
    pub bearer: Option<&'a str>,
    pub body: Option<Value>,
    pub headers: Vec<(&'static str, &'a str)>,
}

pub async fn send(app: &Router, method: &str, uri: &str, c: Call<'_>) -> (StatusCode, Value) {
    let (status, text) = send_raw(app, method, uri, c).await;
    (status, serde_json::from_str(&text).unwrap_or(Value::Null))
}

pub async fn send_raw(app: &Router, method: &str, uri: &str, c: Call<'_>) -> (StatusCode, String) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(cookie) = c.cookie {
        req = req.header(header::COOKIE, cookie);
    }
    if let Some(token) = c.bearer {
        req = req.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    for (k, v) in c.headers {
        req = req.header(k, v);
    }
    let req = match c.body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

pub async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

pub async fn setup_with(config: impl FnOnce(&mut Config)) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut c = Config::minimal(dir.path());
    config(&mut c);
    let ai = Arc::new(FakeAi::default());
    let caps = Capabilities::default().with_ai(ai.clone());
    let (app, state) = build_app_with(c, vec![Box::new(SiteModule)], caps)
        .await
        .unwrap();
    // `assistant_parity` runs this file again with the site's switch on.
    if module_path!().starts_with("assistant_parity") {
        sqlx::query(
            "INSERT INTO engine_control (key, value, set_by, set_at)
             VALUES ('assistant', 1, 'test', '2026-12-22T00:00:00.000Z')",
        )
        .execute(&state.pool)
        .await
        .unwrap();
    }
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "تیتر قدیمی"}}]}]}});
    let (status, body) = send(
        &app,
        "POST",
        "/v1/entities/page",
        Call {
            cookie: Some(&admin),
            body: Some(json!({"data": page})),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    T {
        app,
        state,
        admin,
        page_id: body["id"].as_str().unwrap().to_owned(),
        ai,
        _dir: dir,
    }
}

pub async fn setup() -> T {
    setup_with(|_| {}).await
}

pub async fn fund(state: &AppState, rial: i64) {
    let ctx = Ctx::system(Actor::system());
    wallet::topup(&WalletCtx::new(&state.pool, &ctx), rial, "seed")
        .await
        .unwrap();
}

pub async fn issue(t: &T, cookie: &str) -> String {
    let (status, body) = send(
        &t.app,
        "POST",
        "/v1/bot/link-codes",
        Call {
            cookie: Some(cookie),
            body: Some(json!({"password": "pw-123456"})),
            ..Call::default()
        },
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["expires_at"].is_string(), "{body}");
    body["code"].as_str().unwrap().to_owned()
}

pub async fn redeem(t: &T, code: &str, external_ref: &str) -> (StatusCode, Value) {
    send(
        &t.app,
        "POST",
        "/v1/bot/links/redeem",
        Call {
            body: Some(json!({"code": code, "external_ref": external_ref})),
            ..Call::default()
        },
    )
    .await
}

/// Issues and redeems a code for the admin; returns (token, link_id).
pub async fn link(t: &T, external_ref: &str) -> (String, String) {
    let code = issue(t, &t.admin).await;
    let (status, body) = redeem(t, &code, external_ref).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    (
        body["token"].as_str().unwrap().to_owned(),
        body["link_id"].as_str().unwrap().to_owned(),
    )
}

pub async fn chat(t: &T, token: &str, body: Value) -> (StatusCode, Value) {
    send(
        &t.app,
        "POST",
        "/v1/bot/chat",
        Call {
            bearer: Some(token),
            body: Some(body),
            ..Call::default()
        },
    )
    .await
}

pub fn script_set_block(t: &T) {
    t.ai.script.lock().unwrap().extend([
        Ok(AiResponse {
            content: String::new(),
            tool_calls: vec![ToolCall {
                id: "c1".into(),
                name: "page__set_block".into(),
                arguments: json!({"page_id": t.page_id, "block_id": "hero",
                                  "props": {"title": "تیتر تازه"}})
                .to_string(),
            }],
            usage: None,
        }),
        Ok(AiResponse {
            content: "تیتر را عوض کردم.".into(),
            tool_calls: vec![],
            usage: None,
        }),
    ]);
}

pub fn model_calls(t: &T) -> usize {
    t.ai.seen.lock().unwrap().len()
}
