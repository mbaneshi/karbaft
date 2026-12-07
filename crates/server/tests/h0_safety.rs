//! H0-11 (K15) same-origin check and H0-1 (K4) fitness test F1.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use ground_core::{
    auth::{Actor, ActorKind, create_user},
    command::CommandError,
    config::Config,
    ctx::Ctx,
};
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

const HOST: &str = "biz-a.karbaft.ir";

fn req(
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Request<Body> {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::HOST, HOST);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            &[],
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .to_owned();
    set.split(';').next().unwrap().to_owned()
}

async fn status_and_code(app: &Router, r: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(r).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, v["code"].clone())
}

#[tokio::test]
async fn sibling_subdomain_cannot_log_out_or_approve() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    for (method, uri) in [
        ("POST", "/v1/auth/logout"),
        (
            "POST",
            "/v1/changesets/00000000-0000-0000-0000-000000000000/approve",
        ),
        (
            "POST",
            "/v1/changesets/00000000-0000-0000-0000-000000000000/reject",
        ),
    ] {
        let (s, code) = status_and_code(
            &app,
            req(
                method,
                uri,
                Some(&cookie),
                &[
                    ("sec-fetch-site", "same-site"),
                    ("origin", "https://biz-b.karbaft.ir"),
                ],
                None,
            ),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(code, json!("request.cross_origin"), "{uri}");
    }
    // The session survived the forged logout.
    let (s, _) = status_and_code(&app, req("GET", "/v1/auth/me", Some(&cookie), &[], None)).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn cross_site_and_mismatched_origin_are_refused() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    for headers in [
        vec![("sec-fetch-site", "cross-site")],
        vec![("origin", "https://evil.example")],
        vec![("origin", "https://biz-b.karbaft.ir")],
        vec![("origin", "null")],
    ] {
        let (s, code) = status_and_code(
            &app,
            req("POST", "/v1/auth/logout", Some(&cookie), &headers, None),
        )
        .await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{headers:?}");
        assert_eq!(code, json!("request.cross_origin"));
    }
}

#[tokio::test]
async fn cross_origin_login_is_refused() {
    let (app, _s, _d) = setup().await;
    let (s, code) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/auth/login",
            None,
            &[("sec-fetch-site", "cross-site")],
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    assert_eq!(code, json!("request.cross_origin"));
}

#[tokio::test]
async fn same_origin_and_headerless_clients_still_work() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    // Browser, same origin (Sec-Fetch-Site).
    let (s, _) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/commands/settings.update",
            Some(&cookie),
            &[
                ("sec-fetch-site", "same-origin"),
                ("origin", "https://biz-a.karbaft.ir"),
            ],
            Some(json!({"group": "site", "version": 0, "value": {}})),
        ),
    )
    .await;
    assert_ne!(s, StatusCode::FORBIDDEN);
    // Older browser: Origin only, matching Host.
    let (s, code) = status_and_code(
        &app,
        req(
            "POST",
            "/v1/auth/logout",
            Some(&cookie),
            &[("origin", "http://biz-a.karbaft.ir")],
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT, "{code}");
    // Header-less (CLI/script) client.
    let cookie = login(&app).await;
    let (s, _) = status_and_code(
        &app,
        req("POST", "/v1/auth/logout", Some(&cookie), &[], None),
    )
    .await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn reads_are_not_checked() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let (s, _) = status_and_code(
        &app,
        req(
            "GET",
            "/v1/auth/me",
            Some(&cookie),
            &[("sec-fetch-site", "cross-site")],
            None,
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

/// Commands an agent may run without approval. Each entry needs a reason.
/// `*.intake`: accepts only the entity's intake fields, which any anonymous
/// visitor may already submit through the public form.
fn agent_auto_allowed(name: &str) -> bool {
    name.ends_with(".intake")
}

/// F1: over the full application registry, an agent holding every
/// permission is stopped (needs approval, or forbidden) by every command
/// except the reviewed allowlist.
#[tokio::test]
async fn f1_agent_default_deny_over_every_command() {
    let (_app, state, _d) = setup().await;
    let agent = Actor {
        sub: "agent".into(),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    };
    let ctx = Ctx::system(agent);
    let names: Vec<String> = state
        .commands
        .list()
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap().to_owned())
        .collect();
    assert!(names.len() > 5, "registry looks empty: {names:?}");
    let mut leaks = vec![];
    for name in &names {
        if agent_auto_allowed(name) {
            continue;
        }
        match state.commands.run(&ctx, name, json!({})).await {
            Err(CommandError::NeedsApproval) | Err(CommandError::Forbidden { .. }) => {}
            other => leaks.push(format!("{name}: {other:?}")),
        }
    }
    assert!(leaks.is_empty(), "agent ran without approval: {leaks:#?}");
}
