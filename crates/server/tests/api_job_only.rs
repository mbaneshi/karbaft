//! The job runner's own commands: nobody signed in and no access key runs
//! them, whatever their permissions.
#![cfg(feature = "mcp")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn post(
    app: &Router,
    uri: &str,
    auth: (header::HeaderName, &str),
    body: &Value,
) -> StatusCode {
    let req = Request::post(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .header(auth.0, auth.1)
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn only_the_job_runner_runs_the_job_commands() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let password = format!("pw-{}-job-only", std::process::id());
    create_user(&state.pool, "second", &password, "admin")
        .await
        .unwrap();
    let login = Request::post("/v1/auth/login")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(
            json!({"username": "second", "password": password}).to_string(),
        ))
        .unwrap();
    let res = app.clone().oneshot(login).await.unwrap();
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    let made = Request::post("/v1/commands/mcp.key.create")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &cookie)
        .body(Body::from(json!({"label": "k"}).to_string()))
        .unwrap();
    let res = app.clone().oneshot(made).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(res.into_body(), 4096).await.unwrap();
    let key: Value = serde_json::from_slice(&bytes).unwrap();
    let bearer = format!("Bearer {}", key["key"].as_str().unwrap());

    let event = json!({"entity_type": "user", "entity_id": "someone",
        "event": "lead.created", "at": "2999-01-01T00:00:00.000Z"});
    for (name, input) in [
        ("mcp.notice.claim", json!({})),
        ("mcp.notice.queue", event.clone()),
        ("mcp.notice.finish", json!({"id": "x", "taken": true})),
        ("mcp.key.revoke_for_user", event.clone()),
        ("mcp.api.sweep", json!({})),
    ] {
        let uri = format!("/v1/commands/{name}");
        let status = post(&app, &uri, (header::COOKIE, &cookie), &input).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{name} by an administrator");
        for uri in [uri, format!("/v1/api/commands/{name}")] {
            let status = post(&app, &uri, (header::AUTHORIZATION, &bearer), &input).await;
            assert!(status.is_client_error(), "{uri} by a key: {status}");
        }
    }
}
