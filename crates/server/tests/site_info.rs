//! S2 and S4 (FD-24): `/v1/site/info` names the operator from the config,
//! never a fixed brand; `/v1/version` reports what `ground --version` does.
//! Both need a session.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use ground_core::{
    auth::create_user,
    config::{Config, DEFAULT_OPERATOR_NAME, OperatorConfig},
};
use ground_server::app::build_app;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup(config: Config) -> Router {
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    app
}

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value, String) {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res
        .headers()
        .get(header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
        .unwrap_or_default();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        cookie,
    )
}

async fn login(app: &Router) -> String {
    let body = json!({"username": "admin", "password": "pw-123456"});
    let (status, _, cookie) = call(app, "POST", "/v1/auth/login", None, Some(body)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    cookie
}

#[tokio::test]
async fn site_info_names_the_configured_operator() {
    let dir = tempfile::tempdir().unwrap();
    let app = setup(Config {
        operator: OperatorConfig {
            name: "Example Hosting".into(),
        },
        ..Config::minimal(dir.path())
    })
    .await;
    let (status, _, _) = call(&app, "GET", "/v1/site/info", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let cookie = login(&app).await;
    let (status, info, _) = call(&app, "GET", "/v1/site/info", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["operator_name"], "Example Hosting");
    assert!(info["site_name"].as_str().is_some_and(|s| !s.is_empty()));
}

#[tokio::test]
async fn site_info_defaults_to_a_neutral_operator() {
    let dir = tempfile::tempdir().unwrap();
    let app = setup(Config::minimal(dir.path())).await;
    let cookie = login(&app).await;
    let (_, info, _) = call(&app, "GET", "/v1/site/info", Some(&cookie), None).await;
    assert_eq!(info["operator_name"], DEFAULT_OPERATOR_NAME);
    assert_eq!(
        info["bale_bot"], false,
        "no [bale] in the config: no own bot"
    );
    assert!(!info.to_string().to_lowercase().contains("karbaft"));
    assert!(!info.to_string().contains("کاربافت"));
}

#[tokio::test]
async fn version_reports_the_binary_version_and_build() {
    let dir = tempfile::tempdir().unwrap();
    let app = setup(Config::minimal(dir.path())).await;
    let (status, _, _) = call(&app, "GET", "/v1/version", None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let cookie = login(&app).await;
    let (status, v, _) = call(&app, "GET", "/v1/version", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v["version"], ground_server::api::site::VERSION);
    assert_eq!(v["build"], ground_server::api::site::BUILD);
    assert!(v["build"].as_str().is_some_and(|b| !b.is_empty()));
}

/// The same string `ground --version` prints.
#[test]
fn version_matches_the_cli() {
    let out = assert_cmd::Command::cargo_bin("ground")
        .unwrap()
        .arg("--version")
        .output()
        .unwrap();
    let printed = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        printed.trim(),
        format!("ground {}", ground_server::api::site::VERSION)
    );
}
