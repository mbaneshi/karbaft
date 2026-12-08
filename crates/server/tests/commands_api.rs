use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use ground_core::{auth::create_user, config::Config};
use ground_server::app::{AppState, build_app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        sms: vec![],
        trust_proxy: false,
        zibal: None,
        wallet: None,
    };
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn json_of(res: Response<Body>) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

async fn login(app: &Router, user: &str) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": user, "password": "pw-123456"})),
        ))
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

fn settings_body() -> Value {
    json!({
        "group": "site",
        "version": 0,
        "value": {
            "name": "x", "tagline": "", "primary_color": "#16235A", "show_tagline": true
        }
    })
}

async fn event_count(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn post_command_runs_settings_update() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app, "admin").await;
    let res = app
        .oneshot(req(
            "POST",
            "/v1/commands/settings.update",
            Some(&cookie),
            Some(settings_body()),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(json_of(res).await, json!({"version": 1}));
}

#[tokio::test]
async fn post_command_unknown_is_404() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app, "admin").await;
    let res = app
        .oneshot(req(
            "POST",
            "/v1/commands/nope",
            Some(&cookie),
            Some(json!({})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert_eq!(json_of(res).await["code"], "command.not_found");
}

#[tokio::test]
async fn agent_ask_command_needs_approval() {
    let (app, state, _d) = setup().await;
    create_user(&state.pool, "bot", "pw-123456", "admin")
        .await
        .unwrap();
    sqlx::query("UPDATE users SET kind = 'agent' WHERE username = 'bot'")
        .execute(&state.pool)
        .await
        .unwrap();
    let cookie = login(&app, "bot").await;
    let before = event_count(&state).await;
    let res = app
        .oneshot(req(
            "POST",
            "/v1/commands/settings.update",
            Some(&cookie),
            Some(settings_body()),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_of(res).await["code"], "command.needs_approval");
    assert_eq!(event_count(&state).await, before);
}
