//! The engine exit test: `faq` arrives as a crate plus one line in
//! `karb-modules`, and this test drives it through the real module list.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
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

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "admin", "password": "pw-123456"})),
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

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(req(method, uri, Some(cookie), body))
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn faq_appears_in_modules() {
    let (app, _s, _d) = setup().await;
    let c = login(&app).await;
    let (status, body) = call(&app, "GET", "/v1/modules", &c, None).await;
    assert_eq!(status, StatusCode::OK);
    let faq = body
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == "faq")
        .unwrap_or_else(|| panic!("faq missing: {body}"));
    let ent = faq["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["type"] == "faq_item")
        .unwrap_or_else(|| panic!("faq_item missing: {faq}"));
    assert_eq!(ent["label_plural"], "پرسش‌های متداول");
    // Whether the assistant may propose changes to this record type.
    assert_eq!(ent["agent_proposes"], true, "{ent}");
    let page = body
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["entities"].as_array().unwrap())
        .find(|e| e["type"] == "page")
        .unwrap_or_else(|| panic!("page missing: {body}"));
    assert_eq!(page["agent_proposes"], false, "{page}");
}

#[tokio::test]
async fn faq_crud_and_tools() {
    let (app, state, _d) = setup().await;
    let c = login(&app).await;
    let item = json!({
        "question": "ساعت کاری چیست؟",
        "answer": "شنبه تا چهارشنبه",
        "position": 1,
        "published": true
    });
    let (status, created) = call(
        &app,
        "POST",
        "/v1/entities/faq_item",
        &c,
        Some(json!({"data": item})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{created}");

    let (status, listed) = call(&app, "GET", "/v1/entities/faq_item", &c, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["items"].as_array().unwrap().len(), 1);

    let (_, tools) = call(&app, "GET", "/v1/agent/tools", &c, None).await;
    let names: Vec<&str> = tools["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"faq_item__create"), "{names:?}");

    let n: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'faq_item.created'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert_eq!(n, 1);
}
