//! The studio over HTTP (#617): one carousel is created, edited, previewed
//! and exported. The preview and the export are the same picture, and the
//! exported files are files of the site's own storage.
#![cfg(feature = "studio")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    config::Config,
    module::Capabilities,
    site::SiteModule,
    storage::{Kind, Scope},
};
use karb_module_studio::{Composition, PageRenderer, Studio, TakumiRenderer};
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
    let mut req = Request::builder().method(method).uri(uri);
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

fn pixels(png: &[u8]) -> image::RgbaImage {
    image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .unwrap()
        .to_rgba8()
}

#[tokio::test]
async fn a_carousel_is_previewed_and_exported_into_the_sites_own_storage() {
    let (app, state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;

    // Preview: the PNG of one page, exactly what the one render function gives.
    let row = call(
        &app,
        "GET",
        &format!("/v1/entities/studio_composition/{id}"),
        &cookie,
        None,
    )
    .await
    .json();
    let doc: Composition = serde_json::from_value(row["data"]["document"].clone()).unwrap();
    let mut previews = Vec::new();
    for page in 0..3 {
        let r = call(
            &app,
            "GET",
            &format!("/v1/studio/compositions/{id}/pages/{page}/preview"),
            &cookie,
            None,
        )
        .await;
        assert_eq!(r.status, StatusCode::OK);
        assert_eq!(r.headers[header::CONTENT_TYPE], "image/png");
        assert_eq!(r.headers[header::CACHE_CONTROL], "private, no-store");
        assert_eq!(
            r.body,
            TakumiRenderer::new().render_page(&doc, page).unwrap()
        );
        previews.push(r.body);
    }
    let r = call(
        &app,
        "GET",
        &format!("/v1/studio/compositions/{id}/pages/3/preview"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.json()["code"], "studio.render.no_such_page");

    // Export: every page becomes a file of the site's storage.
    let r = call(
        &app,
        "POST",
        &format!("/v1/studio/compositions/{id}/export"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let out = r.json();
    assert_eq!(out["version"], 2);
    let files = out["files"].as_array().unwrap();
    assert_eq!(files.len(), 3);
    // Ids only: the answer holds no address of any kind.
    let text = String::from_utf8(r.body.clone()).unwrap();
    assert!(!text.contains("http") && !text.contains("://"), "{text}");

    let listed = call(&app, "GET", "/v1/storage/files", &cookie, None)
        .await
        .json();
    assert_eq!(listed["items"].as_array().unwrap().len(), 3);
    for (page, file) in files.iter().enumerate() {
        assert_eq!(file["page"], page);
        let fid = file["id"].as_str().unwrap();
        let (view, bytes) = state
            .files
            .storage
            .read(fid, Scope::Subject("site"), 20 * 1024 * 1024)
            .await
            .unwrap();
        assert_eq!(view.kind, Kind::File);
        assert_eq!(view.content_type, "image/png");
        assert_eq!(view.filename, format!("carousel-{:02}.png", page + 1));
        // The store re-encodes every image to drop metadata, so the bytes
        // may differ; the picture may not.
        assert_eq!(pixels(&bytes), pixels(&previews[page]), "page {page}");
    }

    // The log says that an export happened and how many pages; no text.
    let events: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT event, after FROM event_log WHERE entity_type = 'studio_composition'
         AND entity_id = ? ORDER BY seq",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await
    .unwrap();
    let last = events.last().unwrap();
    assert_eq!(last.0, "studio_composition.exported");
    let after: Value = serde_json::from_str(last.1.as_deref().unwrap()).unwrap();
    assert_eq!(after["pages"], 3);
    assert_eq!(after["version"], 2);
    for (_, after) in &events {
        let after = after.clone().unwrap_or_default();
        assert!(!after.contains("کلینیک"), "{after}");
    }
}

#[tokio::test]
async fn a_page_that_cannot_be_drawn_is_refused_and_nothing_is_stored() {
    let (app, _state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let r = call(
        &app,
        "POST",
        "/v1/commands/studio_composition.change",
        &cookie,
        Some(
            json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "b2",
            "content": {"type": "text", "text": "ورق بزنید ←"}}]}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());

    let r = call(
        &app,
        "GET",
        &format!("/v1/studio/compositions/{id}/pages/2/preview"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "studio.render.uncovered");
    let text = String::from_utf8(r.body).unwrap();
    assert!(!text.contains('←') && !text.contains("ورق"), "{text}");

    // One bad page refuses the whole export, and no file is left behind.
    let r = call(
        &app,
        "POST",
        &format!("/v1/studio/compositions/{id}/export"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "studio.render.uncovered");
    let listed = call(&app, "GET", "/v1/storage/files", &cookie, None)
        .await
        .json();
    assert_eq!(listed["items"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn preview_needs_read_and_export_needs_write() {
    let (app, state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let preview = format!("/v1/studio/compositions/{id}/pages/0/preview");
    let export = format!("/v1/studio/compositions/{id}/export");

    // Nobody.
    assert_eq!(
        call(&app, "GET", &preview, "", None).await.status,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(&app, "POST", &export, "", None).await.status,
        StatusCode::UNAUTHORIZED
    );

    // A reader sees the preview and may not export.
    sqlx::query(
        "INSERT INTO roles (id, name, perms) VALUES
         ('role-reader', 'reader', '[\"studio_composition:read\"]'),
         ('role-other', 'other', '[\"faq_item:read\"]')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let password = fresh_password();
    create_user(&state.pool, "reader", &password, "reader")
        .await
        .unwrap();
    create_user(&state.pool, "other", &password, "other")
        .await
        .unwrap();
    let reader = login(&app, "reader", &password).await;
    assert_eq!(
        call(&app, "GET", &preview, &reader, None).await.status,
        StatusCode::OK
    );
    assert_eq!(
        call(&app, "POST", &export, &reader, None).await.status,
        StatusCode::FORBIDDEN
    );
    let other = login(&app, "other", &password).await;
    assert_eq!(
        call(&app, "GET", &preview, &other, None).await.status,
        StatusCode::FORBIDDEN
    );

    // An unknown id is not found, for a caller who may read.
    let r = call(
        &app,
        "GET",
        "/v1/studio/compositions/nobody/pages/0/preview",
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    let listed = call(&app, "GET", "/v1/storage/files", &cookie, None)
        .await
        .json();
    assert_eq!(listed["items"].as_array().unwrap().len(), 0);
}
