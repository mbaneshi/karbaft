//! #53: failed logins are throttled per client address and per username;
//! the session cookie is `Secure` when the site is served over https.
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use ground_core::{auth::create_user, config::Config};
use ground_server::app::build_app;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::net::SocketAddr;
use tower::ServiceExt;

async fn setup(base_url: &str) -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: base_url.parse().unwrap(),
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
    create_user(&state.pool, "editor", "pw-654321", "admin")
        .await
        .unwrap();
    (app, dir)
}

async fn attempt(
    app: &Router,
    from: &str,
    username: &str,
    password: &str,
) -> (StatusCode, Value, Option<String>) {
    let peer: SocketAddr = format!("{from}:40000").parse().unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .extension(ConnectInfo(peer))
                .body(Body::from(
                    json!({"username": username, "password": password}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let retry = res
        .headers()
        .get(header::RETRY_AFTER)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        retry,
    )
}

#[tokio::test]
async fn ten_failures_from_one_address_block_it_but_not_others() {
    let (app, _dir) = setup("http://127.0.0.1/").await;
    for _ in 0..10 {
        let (s, _, _) = attempt(&app, "198.51.100.7", "admin", "wrong-pass").await;
        assert_eq!(s, StatusCode::UNAUTHORIZED);
    }
    // Over the limit: refused even with the right password, before checking it.
    let (s, body, retry) = attempt(&app, "198.51.100.7", "admin", "pw-123456").await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["code"], "auth.too_many_attempts");
    let secs: u64 = retry.expect("Retry-After").parse().unwrap();
    assert!(secs > 0 && secs <= 15 * 60, "retry after {secs}s");
    // Another address is unaffected.
    let (s, _, _) = attempt(&app, "198.51.100.8", "admin", "pw-123456").await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn successful_logins_do_not_use_the_budget() {
    let (app, _dir) = setup("http://127.0.0.1/").await;
    for _ in 0..15 {
        let (s, _, _) = attempt(&app, "198.51.100.9", "admin", "pw-123456").await;
        assert_eq!(s, StatusCode::NO_CONTENT);
    }
}

#[tokio::test]
async fn failures_for_one_username_across_addresses_block_only_that_username() {
    let (app, _dir) = setup("http://127.0.0.1/").await;
    for i in 0..20 {
        // Two failures per address stay under the per-address limit.
        let from = format!("203.0.113.{}", i / 2 + 1);
        let (s, _, _) = attempt(&app, &from, "Admin", "wrong-pass").await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "attempt {i}");
    }
    // Case-folded: "admin" is the same account.
    let (s, body, _) = attempt(&app, "203.0.113.200", "admin", "pw-123456").await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["code"], "auth.too_many_attempts");
    // Another username from a fresh address still works.
    let (s, _, _) = attempt(&app, "203.0.113.201", "editor", "pw-654321").await;
    assert_eq!(s, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn the_session_cookie_is_secure_over_https() {
    let (app, _dir) = setup("https://example.ir/").await;
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE].to_str().unwrap();
    assert!(set.starts_with("ground_session="));
    assert!(set.contains("; Secure"), "{set}");
    assert!(set.contains("HttpOnly"));
}
