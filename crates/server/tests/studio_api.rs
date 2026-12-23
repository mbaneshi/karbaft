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

/// The tests share the process's one turn to draw; an unoptimised build draws
/// slowly, so they run one after another rather than wait each other out.
static ONE_TEST: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

type Site = (tempfile::TempDir, tokio::sync::MutexGuard<'static, ()>);

async fn setup() -> (Router, AppState, String, Site) {
    let alone = ONE_TEST.lock().await;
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
    (app, state, cookie, (dir, alone))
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
        assert_eq!(r.headers[header::CACHE_CONTROL], "private, no-cache");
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
        // The end of the record's id, its version, the page from 1.
        let tail = &id[id.len() - 8..];
        assert_eq!(
            view.filename,
            format!("carousel-{tail}-v2-{:02}.png", page + 1)
        );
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
         ('role-editor', 'editor', '[\"studio_composition:read\", \"studio_composition:write\"]'),
         ('role-maker', 'maker', '[\"studio_composition:write\", \"storage:write\"]'),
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
    // Writing the record is not writing files: the export needs both.
    for (name, expected) in [("editor", StatusCode::FORBIDDEN), ("maker", StatusCode::OK)] {
        create_user(&state.pool, name, &password, name)
            .await
            .unwrap();
        let cookie = login(&app, name, &password).await;
        assert_eq!(
            call(&app, "POST", &export, &cookie, None).await.status,
            expected,
            "{name}"
        );
    }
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
}

/// A page that did not change is not drawn again: the preview carries a tag
/// of the record's version, and a caller who holds it gets `304`.
#[tokio::test]
async fn an_unchanged_preview_is_not_redrawn() {
    let (app, _state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let uri = format!("/v1/studio/compositions/{id}/pages/1/preview");
    let first = call(&app, "GET", &uri, &cookie, None).await;
    assert_eq!(first.status, StatusCode::OK);
    let tag = first.headers[header::ETAG].to_str().unwrap().to_owned();

    let again = call_with(&app, "GET", &uri, &cookie, None, &[("if-none-match", &tag)]).await;
    assert_eq!(again.status, StatusCode::NOT_MODIFIED);
    assert!(again.body.is_empty());
    assert_eq!(again.headers[header::ETAG].to_str().unwrap(), tag);
    assert_eq!(again.headers[header::CACHE_CONTROL], "private, no-cache");
    // The tag is no way round the permission check.
    let nobody = call_with(&app, "GET", &uri, "", None, &[("if-none-match", &tag)]).await;
    assert_eq!(nobody.status, StatusCode::UNAUTHORIZED);

    // An edit of this page changes its tag.
    let r = call(
        &app,
        "POST",
        "/v1/commands/studio_composition.change",
        &cookie,
        Some(
            json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "b1",
            "content": {"type": "text", "text": "فقط سه گام"}}]}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let after = call_with(&app, "GET", &uri, &cookie, None, &[("if-none-match", &tag)]).await;
    assert_eq!(after.status, StatusCode::OK);
    assert_ne!(after.headers[header::ETAG].to_str().unwrap(), tag);
    assert_ne!(after.body, first.body);
}

/// The tag follows what a page draws: an edit of one page leaves the others'.
#[tokio::test]
async fn an_edit_of_one_page_leaves_the_other_pages_tags() {
    let (app, _state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let uri = |page| format!("/v1/studio/compositions/{id}/pages/{page}/preview");
    let mut tags = Vec::new();
    for page in 0..3 {
        let r = call(&app, "GET", &uri(page), &cookie, None).await;
        tags.push(r.headers[header::ETAG].to_str().unwrap().to_owned());
    }
    let r = call(
        &app,
        "POST",
        "/v1/commands/studio_composition.change",
        &cookie,
        Some(
            json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "b1",
            "content": {"type": "text", "text": "فقط سه گام"}}]}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    for (page, tag) in tags.iter().enumerate() {
        let held = [("if-none-match", tag.as_str())];
        let r = call_with(&app, "GET", &uri(page), &cookie, None, &held).await;
        let expected = if page == 1 {
            StatusCode::OK
        } else {
            StatusCode::NOT_MODIFIED
        };
        assert_eq!(r.status, expected, "page {page}");
    }
}

/// Text that does not fit refuses the page, with the page number only.
#[tokio::test]
async fn a_page_whose_text_does_not_fit_is_refused() {
    let (app, _state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let long = "نوبت‌دهی آنلاین برای همه ".repeat(70);
    let r = call(
        &app,
        "POST",
        "/v1/commands/studio_composition.change",
        &cookie,
        Some(
            json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "b0",
            "content": {"type": "text", "text": long}}]}),
        ),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let r = call(
        &app,
        "GET",
        &format!("/v1/studio/compositions/{id}/pages/0/preview"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.json()["code"], "studio.render.overflow");
    let text = String::from_utf8(r.body).unwrap();
    assert!(text.contains("page 0") && !text.contains("نوبت"), "{text}");
}

/// A store that fails part of the way leaves no page behind: the pages
/// already stored are removed, and the caller gets the store's own error.
#[tokio::test]
async fn an_export_that_fails_part_way_leaves_nothing() {
    let (app, state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    // One whole export, to learn what the pages weigh once stored.
    let uri = format!("/v1/studio/compositions/{id}/export");
    let first = call(&app, "POST", &uri, &cookie, None).await.json();
    let size = |n: usize| first["files"][n]["size_bytes"].as_u64().unwrap();
    let used = size(0) + size(1) + size(2);
    // Room for the first page of a second export, and not for its second.
    let r = call(
        &app,
        "PUT",
        "/v1/storage/quota",
        &cookie,
        Some(json!({"subject_id": "site", "max_bytes": used + size(0) + size(1) - 1})),
    )
    .await;
    assert!(r.status.is_success(), "{}", r.json());
    let r = call(
        &app,
        "POST",
        &format!("/v1/studio/compositions/{id}/export"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT, "{}", r.json());
    assert_eq!(r.json()["code"], "storage.quota_exceeded");
    let listed = call(&app, "GET", "/v1/storage/files", &cookie, None)
        .await
        .json();
    assert_eq!(listed["items"].as_array().unwrap().len(), 3);
    // It did fail part of the way: a page had been stored, and was removed.
    let removed: i64 =
        sqlx::query_scalar("SELECT count(*) FROM storage_object WHERE state = 'deleted'")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    assert!(removed >= 1, "{removed}");
}

/// The edit command offers a dry run, so an agent's edit can be proposed
/// (ADR 0037): the checks of the real edit, a before and an after, and
/// nothing written.
#[tokio::test]
async fn an_agent_can_dry_run_an_edit_and_nothing_is_written() {
    use karb_core::{auth::Actor, command::CommandError, ctx::Ctx};

    let (app, state, cookie, _dir) = setup().await;
    let id = carousel(&app, &cookie).await;
    let owner_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let human = Actor {
        sub: owner_id,
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    };
    let agent = Ctx::system(Actor::agent_for(&human));
    let events = || async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM event_log")
            .fetch_one(&state.pool)
            .await
            .unwrap()
    };
    let before_events = events().await;

    let input = json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "t0",
        "content": {"type": "text", "text": "تیتر تازه"}}]});
    let out = state
        .commands
        .dry_run(&agent, "studio_composition.change", input.clone())
        .await
        .unwrap()
        .expect("the command offers a dry run");
    let text_of = |side: &Value| {
        side["document"]["tracks"][0]["items"][0]["content"]["text"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(text_of(&out["before"]), "کلینیک تابان");
    assert_eq!(text_of(&out["after"]), "تیتر تازه");
    assert_eq!(out["after"]["title"], "معرفی کلینیک");

    // What the edit would refuse, the dry run refuses the same way.
    let stale = json!({"id": id, "base": 1, "ops": input["ops"]});
    let err = state
        .commands
        .dry_run(&agent, "studio_composition.change", stale)
        .await
        .unwrap_err();
    assert!(
        matches!(err, CommandError::EntityConflict { current: 2 }),
        "{err:?}"
    );
    let bad = json!({"id": id, "base": 2, "ops": [{"op": "remove_item", "id": "nobody"}]});
    let err = state
        .commands
        .dry_run(&agent, "studio_composition.change", bad)
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");

    // Nothing was written, and the agent still cannot run the edit itself.
    assert_eq!(events().await, before_events);
    let row = call(
        &app,
        "GET",
        &format!("/v1/entities/studio_composition/{id}"),
        &cookie,
        None,
    )
    .await
    .json();
    assert_eq!(row["version"], 2);
    let err = state
        .commands
        .run(&agent, "studio_composition.change", input)
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
}

fn template_item(n: u32, layout: &str, slots: Value, props: Value) -> Value {
    json!({"op": "add_item", "track": "title", "item": {
        "id": format!("p{n}"), "at": {"page": n},
        "content": {"type": "template", "template": format!("tip@1/{layout}"), "slots": slots},
        "props": props}})
}

/// A cover, one body page and a closing page made from `tip@1`.
async fn tip_carousel(app: &Router, cookie: &str) -> String {
    let id = carousel_of(app, cookie, json!([])).await;
    let ops = json!([
        template_item(
            0,
            "cover",
            json!({"title": "سه نکتهٔ کوتاه"}),
            json!({"ground": "primary"})
        ),
        template_item(1, "body", json!({"title": "یک", "body": "متن"}), json!({})),
        template_item(2, "closing", json!({"title": "سر بزنید"}), json!({})),
    ]);
    let r = call(
        app,
        "POST",
        "/v1/commands/studio_composition.change",
        cookie,
        Some(json!({"id": id, "base": 1, "ops": ops})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    id
}

async fn carousel_of(app: &Router, cookie: &str, tracks: Value) -> String {
    let mut document = json!({"format": 1, "kind": "paged",
        "canvas": {"width": 1080, "height": 1350},
        "tracks": [{"id": "title", "kind": "visual", "items": []}]});
    if tracks.as_array().is_some_and(|t| !t.is_empty()) {
        document["tracks"] = tracks;
    }
    let r = call(
        app,
        "POST",
        "/v1/entities/studio_composition",
        cookie,
        Some(json!({"data": {"title": "نکته", "document": document}})),
    )
    .await;
    assert!(r.status.is_success(), "{}", r.json());
    r.json()["id"].as_str().unwrap().to_owned()
}

async fn setting(app: &Router, cookie: &str, group: &str, change: Value) {
    let uri = format!("/v1/settings/{group}");
    let got = call(app, "GET", &uri, cookie, None).await.json();
    let mut value = got["value"].clone();
    for (k, v) in change.as_object().unwrap() {
        value[k] = v.clone();
    }
    let r = call(
        app,
        "PUT",
        &uri,
        cookie,
        Some(json!({"value": value, "version": got["version"]})),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
}

#[tokio::test]
async fn a_template_page_takes_the_sites_name_logo_and_theme() {
    let (app, state, cookie, _dir) = setup().await;
    let id = tip_carousel(&app, &cookie).await;
    let preview = |page: u32| {
        let uri = format!("/v1/studio/compositions/{id}/pages/{page}/preview");
        let (app, cookie) = (&app, &cookie);
        async move {
            let r = call(app, "GET", &uri, cookie, None).await;
            assert_eq!(r.status, StatusCode::OK, "{}", r.json());
            let tag = r.headers[header::ETAG].to_str().unwrap().to_owned();
            (r.body, tag)
        }
    };
    let first = preview(0).await;

    setting(
        &app,
        &cookie,
        "theme",
        json!({"preset": "custom", "primary": "#7c2d12", "accent": "#166534",
               "type_pair": "lalezar-vazirmatn"}),
    )
    .await;
    let themed = preview(0).await;
    assert_ne!(first.1, themed.1);
    assert_ne!(
        pixels(&first.0).get_pixel(4, 4),
        pixels(&themed.0).get_pixel(4, 4)
    );

    setting(&app, &cookie, "site", json!({"name": "فروشگاه چای"})).await;
    let named = preview(0).await;
    assert_ne!(themed.0, named.0);

    let owner_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let ctx = karb_core::ctx::Ctx::system(karb_core::auth::Actor {
        sub: owner_id,
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    });
    let mut logo = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(64, 64, image::Rgba([200, 10, 10, 255]))
        .write_to(&mut logo, image::ImageFormat::Png)
        .unwrap();
    let stored = state
        .files
        .storage
        .put_small(
            &ctx,
            karb_core::storage::SITE_SUBJECT,
            Kind::Media,
            "logo.png",
            "image/png",
            logo.into_inner(),
        )
        .await
        .unwrap();
    setting(&app, &cookie, "site", json!({"logo_file": stored.id})).await;
    let with_logo = preview(0).await;
    assert_ne!(named.0, with_logo.0);

    // The export is the preview.
    let r = call(
        &app,
        "POST",
        &format!("/v1/studio/compositions/{id}/export"),
        &cookie,
        None,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    let file = r.json()["files"][0]["id"].as_str().unwrap().to_owned();
    let (_, bytes) = state
        .files
        .storage
        .read(&file, Scope::All, 16 * 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(pixels(&bytes), pixels(&with_logo.0));
}

#[tokio::test]
async fn a_person_and_the_agent_get_the_same_refusal_for_words_that_do_not_fit() {
    use karb_core::{auth::Actor, command::CommandError, ctx::Ctx};

    let (app, state, cookie, _dir) = setup().await;
    let id = tip_carousel(&app, &cookie).await;
    let input = json!({"id": id, "base": 2, "ops": [{"op": "set_content", "id": "p1",
        "content": {"type": "template", "template": "tip@1/body",
                    "slots": {"title": "سلامت دهان ".repeat(30)}}}]});
    let person = call(
        &app,
        "POST",
        "/v1/commands/studio_composition.change",
        &cookie,
        Some(input.clone()),
    )
    .await;
    assert_eq!(person.status, StatusCode::UNPROCESSABLE_ENTITY);
    let person = person.json();
    let pointer = "/ops/pages[1].slots.title";
    assert_eq!(
        person["error_codes"][pointer], "studio.slot.overflow",
        "{person}"
    );

    let owner_id: String = sqlx::query_scalar("SELECT id FROM users WHERE username = 'owner'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    let agent = Ctx::system(Actor::agent_for(&Actor {
        sub: owner_id,
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    }));
    let err = state
        .commands
        .dry_run(&agent, "studio_composition.change", input)
        .await
        .unwrap_err();
    let CommandError::Invalid(fields) = err else {
        panic!("{err:?}");
    };
    assert_eq!(fields.codes[pointer], "studio.slot.overflow");
    assert_eq!(person["errors"][pointer], json!(fields.messages[pointer]));
}

#[tokio::test]
async fn the_tip_starter_follows_the_sites_industry_pack() {
    let (app, state, cookie, _dir) = setup().await;
    let starter = "/v1/studio/templates/tip/starter?story=true";
    let r = call(&app, "GET", starter, &cookie, None).await;
    assert_eq!(r.status, StatusCode::OK, "{}", r.json());
    assert_eq!(r.json()["trade"], "neutral");
    assert_eq!(r.json()["document"]["canvas"]["height"], 1920);
    sqlx::query(
        "INSERT INTO pack_seed (pack_id, key, entity_type, entity_id) VALUES ('salon', 'k', 't', 'i')",
    )
    .execute(&state.pool)
    .await
    .unwrap();
    let r = call(&app, "GET", starter, &cookie, None).await;
    assert_eq!(r.json()["trade"], "salon");
    // What it answers can be stored as it is.
    let made = call(
        &app,
        "POST",
        "/v1/entities/studio_composition",
        &cookie,
        Some(json!({"data": {"title": "نکته", "document": r.json()["document"]}})),
    )
    .await;
    assert!(made.status.is_success(), "{}", made.json());
    let anonymous = call(&app, "GET", starter, "", None).await;
    assert_eq!(anonymous.status, StatusCode::UNAUTHORIZED);
}
