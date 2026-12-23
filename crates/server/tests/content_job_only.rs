//! The publication commands the site's jobs run: nobody signed in runs them,
//! whatever their permissions.
#![cfg(feature = "content")]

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
async fn only_the_job_runner_records_and_delivers_publications() {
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
    let event = json!({"entity_type": "post", "entity_id": "x", "event": "post.created",
        "at": "2999-01-01T00:00:00.000Z"});
    for (name, input) in [
        ("content.publication.record", event),
        ("content.publication.claim", json!({})),
        (
            "content.publication.finish",
            json!({"id": "x", "ending": "sent"}),
        ),
    ] {
        let uri = format!("/v1/commands/{name}");
        let status = post(&app, &uri, (header::COOKIE, &cookie), &input).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{name} by an administrator");
    }
}
