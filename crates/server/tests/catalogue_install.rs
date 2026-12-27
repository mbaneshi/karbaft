//! The server installs the base block catalogue before any page is read
//! (UI primitives stage 5a, #670). Alone in its binary: it empties the
//! process-wide block table, which would break any test running beside it.

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, site::builtin_blocks};
use karb_server::app::build_app;
use serde_json::json;
use tower::ServiceExt;

/// Built at run time from the process id and the clock.
fn test_password() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("pw-{}-{nanos}", std::process::id())
}

#[tokio::test]
async fn the_server_installs_the_catalogue_before_any_page_is_read() {
    karb_core::site::blocks::uninstall();
    assert!(builtin_blocks().is_empty());
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    assert_eq!(builtin_blocks().len(), 32);
    let pw = test_password();
    create_user(&state.pool, "admin", &pw, "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": pw}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(res.status().is_success(), "login: {}", res.status());
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let page = json!({"data": {"slug": "x", "title": "x", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "b1", "type": "hero", "props": {"title": "سلام"}}]}
    ]}}});
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/entities/page")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::COOKIE, cookie)
                .body(Body::from(page.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
}
