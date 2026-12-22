//! Over HTTP: sign-ins and setup links share the password queue. One test
//! only: it holds the process's slots.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{create_user, issue_setup_link},
    config::Config,
    ids,
    module::Capabilities,
};
use karb_server::app::build_app_with;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::task::JoinSet;
use tower::ServiceExt;

/// Status, the session cookie (if any) and the problem code.
async fn post(app: Router, uri: &str, body: Value) -> (StatusCode, bool, String) {
    let req = Request::builder()
        .method("POST")
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    let status = res.status();
    let cookie = res.headers().contains_key(header::SET_COOKIE);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let code = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|v| v["code"].as_str().map(str::to_owned))
        .unwrap_or_default();
    (status, cookie, code)
}

#[tokio::test(flavor = "multi_thread")]
async fn sign_ins_queue_and_say_busy_alike() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app_with(config, Vec::new(), Capabilities::default())
        .await
        .unwrap();
    let secret = ids::new_id();
    let user = create_user(&state.pool, "admin", &secret, "admin")
        .await
        .unwrap();
    let login = |name: &str| {
        let body = json!({"username": name, "password": secret});
        post(app.clone(), "/v1/auth/login", body)
    };

    let mut all = JoinSet::new();
    for _ in 0..10 {
        all.spawn(login("admin"));
    }
    for (status, cookie, code) in all.join_all().await {
        assert_eq!((status, cookie), (StatusCode::NO_CONTENT, true), "{code}");
    }
    assert!(state.passwords.peak() <= 2);

    let link = issue_setup_link(&state.pool, &user.sub, Duration::from_secs(600))
        .await
        .unwrap();
    let next = ids::new_id();
    let setup = || {
        let body = json!({"token": link, "password": next});
        post(app.clone(), "/v1/auth/setup", body)
    };
    let held = state.passwords.semaphore().acquire_many_owned(2).await;
    let known = login("admin").await;
    let unknown = login("nobody").await;
    assert_eq!(known, unknown);
    let busy = (
        StatusCode::TOO_MANY_REQUESTS,
        false,
        "rate_limited".to_owned(),
    );
    assert_eq!(known, busy);
    assert_eq!(setup().await, busy);
    drop(held);
    let (status, cookie, code) = setup().await;
    assert_eq!((status, cookie), (StatusCode::OK, true), "{code}");
}
