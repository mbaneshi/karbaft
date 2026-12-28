//! Over HTTP: previews and exports share one place to draw. One test only:
//! it holds the process's turn.
#![cfg(feature = "studio")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config, module::Capabilities, site::SiteModule};
use karb_module_studio::Studio;
use karb_server::api::studio::DrawQueue;
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use tower::ServiceExt;

struct Resp {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    body: Vec<u8>,
}

impl Resp {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or(Value::Null)
    }
}

async fn call(app: &Router, method: &str, uri: &str, cookie: &str, body: Option<Value>) -> Resp {
    call_with(app, method, uri, cookie, body, &[]).await
}

async fn call_with(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: Option<Value>,
    extra: &[(&str, &str)],
) -> Resp {
    let mut req = Request::builder().method(method).uri(uri);
    for (k, v) in extra {
        req = req.header(*k, *v);
    }
    if !cookie.is_empty() {
        req = req.header(header::COOKIE, cookie);
    }
    let body = match body {
        Some(b) => {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(b.to_string())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let body = res.into_body().collect().await.unwrap().to_bytes().to_vec();
    Resp {
        status,
        headers,
        body,
    }
}

async fn login(app: &Router, username: &str, password: &str) -> String {
    let r = call(
        app,
        "POST",
        "/v1/auth/login",
        "",
        Some(json!({"username": username, "password": password})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NO_CONTENT);
    r.headers[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

/// A password made at run time: no secret is written into a test.
fn fresh_password() -> String {
    format!("pw-{:016x}", rand::random::<u64>())
}

async fn setup() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app_with(
        Config::minimal(dir.path()),
        vec![Box::new(SiteModule), Box::new(Studio)],
        Capabilities::default(),
    )
    .await
    .unwrap();
    let password = fresh_password();
    create_user(&state.pool, "owner", &password, "admin")
        .await
        .unwrap();
    let cookie = login(&app, "owner", &password).await;
    (app, state, cookie, dir)
}

fn page_ops(page: u32, title: &str, body: &str, bg: &str) -> Vec<Value> {
    vec![
        json!({"op": "add_item", "track": "title", "item": {
            "id": format!("t{page}"), "at": {"page": page},
            "content": {"type": "text", "text": title},
            "props": {"role": "title", "background": bg, "color": "#ffffff"}}}),
        json!({"op": "add_item", "track": "body", "item": {
            "id": format!("b{page}"), "at": {"page": page},
            "content": {"type": "text", "text": body},
            "props": {"role": "body", "color": "#ffffff"}}}),
    ]
}

/// A three-page Persian carousel, made through the API; returns its id.
async fn carousel(app: &Router, cookie: &str) -> String {
    let r = call(
        app,
        "POST",
        "/v1/entities/studio_composition",
        cookie,
        Some(json!({"data": {"title": "معرفی کلینیک"}})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let id = r.json()["id"].as_str().unwrap().to_owned();
    let mut ops = page_ops(0, "کلینیک تابان", "نوبت‌دهی آنلاین، ۲۴ ساعته", "#0f766e");
    ops.extend(page_ops(
        1,
        "سه گام ساده",
        "نام، موبایل و ساعت دلخواه",
        "#1d4ed8",
    ));
    ops.extend(page_ops(
        2,
        "همین امروز",
        "از نشانی سایت نوبت بگیرید",
        "#7c2d12",
    ));
    let r = call(
        app,
        "POST",
        "/v1/commands/studio_composition.change",
        cookie,
        Some(json!({"id": id, "base": 1, "ops": ops})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    assert_eq!(r.json()["pages"], 3);
    id
}

#[tokio::test(flavor = "multi_thread")]
async fn while_the_turn_is_taken_a_request_waits_and_then_is_told_busy() {
    let (app, _state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let page = |n| format!("/v1/studio/compositions/{id}/pages/{n}/preview");
    let export = format!("/v1/studio/compositions/{id}/export");
    let first = call(&app, "GET", &page(0), &cookie, None).await;
    let tag = first.headers[header::ETAG].to_str().unwrap().to_owned();

    let held = DrawQueue::shared()
        .semaphore()
        .acquire_owned()
        .await
        .unwrap();
    // A page the caller already holds needs no turn.
    let held_tag = [("if-none-match", tag.as_str())];
    let page0 = page(0);
    let same = call_with(&app, "GET", &page0, &cookie, None, &held_tag).await;
    assert_eq!(same.status, StatusCode::NOT_MODIFIED);
    let page1 = page(1);
    let (preview, exported) = tokio::join!(
        call(&app, "GET", &page1, &cookie, None),
        call(&app, "POST", &export, &cookie, None),
    );
    for r in [preview, exported] {
        assert_eq!(r.status, StatusCode::TOO_MANY_REQUESTS, "{}", r.json());
        assert_eq!(r.json()["code"], "server.busy");
        assert_eq!(r.headers[header::RETRY_AFTER], "5");
    }
    let listed = call(&app, "GET", "/v1/storage/files", &cookie, None).await;
    assert_eq!(listed.json()["items"].as_array().unwrap().len(), 0);

    drop(held);
    let r = call(&app, "POST", &export, &cookie, None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
}
