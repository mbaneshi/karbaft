//! The public site in more than one language (language layer, slice 2a).
//!
//! `persian_site_renders_unchanged` is the guard for the whole slice: a site
//! that never turns a second language on must render byte for byte as before.
//! Refresh the golden files deliberately with `UPDATE_GOLDEN=1`.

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

/// A Persian site with a `home` and an `about` page, signed in as an admin.
/// Returns the router, the state, the admin cookie and the data directory.
async fn persian_site() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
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
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    create_page(
        &app,
        &cookie,
        "home",
        "خانه",
        json!([
            {"id": "h1", "type": "hero", "props": {"title": "دفتر مهندسی نقشه‌برداری", "subtitle": "دقت در هر متر"}},
            {"id": "t1", "type": "text", "props": {"markdown": "سلام **دنیا**"}}
        ]),
    )
    .await;
    create_page(
        &app,
        &cookie,
        "about",
        "درباره",
        json!([{"id": "t2", "type": "text", "props": {"markdown": "درباره ما"}}]),
    )
    .await;
    (app, state, cookie, dir)
}

async fn create_page(app: &Router, cookie: &str, slug: &str, title: &str, blocks: Value) {
    let data = json!({"slug": slug, "title": title, "published": true,
                      "doc": {"sections": [{"blocks": blocks}]}});
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": data}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(
        status.is_success(),
        "create page {slug}: {status} {}",
        String::from_utf8_lossy(&body)
    );
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn golden(name: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{name}.html",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{name} changed; refresh only on purpose");
}

#[tokio::test]
async fn persian_site_renders_unchanged() {
    let (app, _state, _cookie, _dir) = persian_site().await;
    let (status, home) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    golden("home", &home);
    let (status, about) = get(&app, "/about").await;
    assert_eq!(status, StatusCode::OK);
    golden("page", &about);
    let (status, missing) = get(&app, "/no-such-page").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    golden("not_found", &missing);
}
