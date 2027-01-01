//! #82: faithful preview of a draft theme, and the live verdict endpoint.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind, create_user},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use karb_site::changeset::Op;
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    admin: String,
    page_id: String,
    agent: Ctx,
    _dir: tempfile::TempDir,
}

const BANNER: &str = "پیش‌نمایش — هنوز منتشر نشده";

async fn login(app: &Router, username: &str) -> String {
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": username, "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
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
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    let req = match body {
        Some(b) => req
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    let user = create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let admin = login(&app, "admin").await;
    let page = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "hero", "type": "hero", "props": {"title": "تیتر", "cta_label": "تماس",
             "cta_href": "/contact"}}]}]}});
    let (status, _, body) = call(
        &app,
        "POST",
        "/v1/entities/page",
        Some(&admin),
        Some(json!({"data": page})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    // One published post: the automatic menu links to the blog only then
    // (#188), and the previewed chrome should show a full menu.
    let post = json!({"slug": "first", "title": "نوشته", "body": "متن", "published": true});
    let (post_status, _, post_body) = call(
        &app,
        "POST",
        "/v1/entities/post",
        Some(&admin),
        Some(json!({"data": post})),
    )
    .await;
    assert_eq!(post_status, StatusCode::OK, "{post_body}");
    let page_id = serde_json::from_str::<Value>(&body).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let agent = Ctx::system(Actor {
        sub: format!("agent:{}", user.sub),
        username: "agent".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Agent,
    });
    T {
        app,
        state,
        admin,
        page_id,
        agent,
        _dir: dir,
    }
}

fn theme(primary: &str, accent: &str) -> Value {
    json!({"preset": "custom", "primary": primary, "accent": accent, "type_pair": "vazirmatn",
           "roundness": "round", "density": "comfortable", "motion": "subtle",
           "derivation_version": 1})
}

fn theme_op(primary: &str, version: i64) -> Op {
    Op {
        command: "settings.update".into(),
        input: json!({"group": "theme", "value": theme(primary, "#C8553D"), "version": version}),
    }
}

/// FD-27 rule 1: preview renders the draft's theme with the same renderer;
/// the live site keeps its theme until the changeset is approved.
#[tokio::test]
async fn a_draft_brand_colour_shows_in_preview_only_until_published() {
    let t = setup().await;
    let id = t
        .state
        .changesets
        .propose(&t.agent, "رنگ برند", vec![theme_op("#2E7D32", 0)], None)
        .await
        .unwrap();
    let draft = "--color-surface-inverse:#2e7d32;";
    let uri = format!("/v1/changesets/{id}/preview/{}", t.page_id);
    let (status, headers, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(draft), "the preview renders the draft theme");
    assert!(
        body.contains("--radius-control:1.5rem;"),
        "round, from the draft"
    );
    assert!(body.contains(BANNER));
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");

    let (_, _, live) = call(&t.app, "GET", "/", None, None).await;
    assert!(!live.contains(draft), "the live site is unchanged");
    assert!(live.contains("--color-surface-inverse:#16235a;"));

    let (status, _, body) = call(
        &t.app,
        "POST",
        &format!("/v1/changesets/{id}/approve"),
        Some(&t.admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, _, live) = call(&t.app, "GET", "/", None, None).await;
    assert!(live.contains(draft), "published: the live site shows it");
}

#[tokio::test]
async fn a_page_and_theme_draft_preview_together() {
    let t = setup().await;
    let id = t
        .state
        .changesets
        .propose(
            &t.agent,
            "هر دو",
            vec![
                Op {
                    command: "page.set_block".into(),
                    input: json!({"page_id": t.page_id, "version": 1, "block_id": "hero",
                                  "props": {"title": "تیتر تازه"}}),
                },
                theme_op("#5B1A2A", 0),
            ],
            None,
        )
        .await
        .unwrap();
    let uri = format!("/v1/changesets/{id}/preview/{}", t.page_id);
    let (status, _, body) = call(&t.app, "GET", &uri, Some(&t.admin), None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("تیتر تازه"));
    assert!(body.contains("--color-surface-inverse:#5b1a2a;"));
    // A page this changeset does not touch: 404 only without a theme draft.
    let page_only = t
        .state
        .changesets
        .propose(
            &t.agent,
            "فقط صفحه",
            vec![Op {
                command: "page.set_block".into(),
                input: json!({"page_id": t.page_id, "version": 1, "block_id": "hero",
                              "props": {"title": "دیگر"}}),
            }],
            None,
        )
        .await
        .unwrap();
    let (status, _, _) = call(
        &t.app,
        "GET",
        &format!("/v1/changesets/{page_only}/preview/nope"),
        Some(&t.admin),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn derive_endpoint_returns_tokens_and_verdict() {
    let t = setup().await;
    let (status, _, _) = call(
        &t.app,
        "POST",
        "/v1/theme/derive",
        None,
        Some(theme("#1F3A5F", "#F5D547")),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/derive",
        Some(&t.admin),
        Some(theme("#1F3A5F", "#F5D547")),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["derivation_version"], 1);
    assert_eq!(v["modes"]["light"]["color.accent.default"], "#f5d547");
    assert_eq!(v["verdict"]["pass"], true);
    assert!(
        v["verdict"]["adjusted"].as_u64().unwrap() > 0,
        "light accent edge adjusted"
    );
    assert!(v["bands"]["brand"]["dark"]["color.text.default"].is_string());
    assert!(
        v["css"]
            .as_str()
            .unwrap()
            .contains("--color-accent-default:#f5d547;")
    );
    // The light accent gets dark text, from the same function the renderer uses.
    let on = v["modes"]["light"]["color.accent.on-accent"]
        .as_str()
        .unwrap();
    assert_ne!(on, "#ffffff");

    // A v1 body is upgraded; a bad colour is a schema error.
    let v1 = json!({"primary": "#17323A", "accent": "#006B70", "radius": 8, "scale": 1.0});
    let (status, _, body) =
        call(&t.app, "POST", "/v1/theme/derive", Some(&t.admin), Some(v1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/derive",
        Some(&t.admin),
        Some(theme("red", "#000000")),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(body.contains("/primary"), "{body}");
}

/// Polish note 31 (FD-27): the theme screen previews the site's own page
/// with the draft theme and the draft site values, writes nothing and
/// counts no visit.
#[tokio::test]
async fn the_settings_preview_draws_a_real_page_with_drafts_and_writes_nothing() {
    let t = setup().await;
    let site = json!({"name": "دفتر پیش‌نویس", "tagline": "", "primary_color": "#16235A",
        "show_tagline": true, "logo_file": null,
        "favicon_file": "01900000-0000-7000-8000-00000000f001"});
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(json!({"theme": theme("#2E7D32", "#C8553D"), "site": site})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    let html = v["html"].as_str().unwrap();
    assert!(html.contains("تیتر"), "the stored home page is drawn");
    assert!(html.contains("دفتر پیش‌نویس"), "the draft site name is used");
    assert!(
        !html.contains(BANNER),
        "no changeset banner on a settings preview"
    );
    assert!(
        html.contains(
            r#"<link rel="icon" href="/media/01900000-0000-7000-8000-00000000f001?w=64">"#
        ),
        "the favicon setting drives the tab icon"
    );
    assert_eq!(v["colors"]["primary"], "#2e7d32");
    assert_eq!(v["pages"][0]["slug"], "home");

    // nothing saved: the live site keeps its name and theme
    let (_, _, live) = call(&t.app, "GET", "/", None, None).await;
    assert!(!live.contains("دفتر پیش‌نویس"));

    // an unknown page is a 404; a refused draft is a 422
    let (status, _, _) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(json!({"page": "nope"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(json!({"theme": {"preset": "nope"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let (status, _, _) = call(&t.app, "POST", "/v1/theme/preview", None, Some(json!({}))).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

/// The `header` setting is the site's, not the draft theme's: a preview with a
/// draft theme keeps the header where the site has it.
#[tokio::test]
async fn a_draft_theme_preview_keeps_the_header_in_view() {
    let t = setup().await;
    let admin = Ctx::system(Actor {
        sub: "test".into(),
        username: "test".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    let input = json!({"group": "header", "value": {"stay": true}, "version": 0});
    t.state
        .commands
        .run(&admin, "settings.update", input)
        .await
        .unwrap();
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(json!({"theme": theme("#2E7D32", "#C8553D")})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    let html = v["html"].as_str().unwrap();
    assert!(
        html.contains("<nav class=\"site-nav\" data-stay aria-label="),
        "the header stays in the preview"
    );
}

/// The dashboard's Playwright suite answers `/v1/theme/preview` from a
/// fixture written here, so its preview frame shows the renderer's own
/// HTML. Refresh it with
/// `UPDATE_FIXTURES=1 cargo test -p karb-server --test theme_preview`.
#[tokio::test]
async fn dashboard_preview_fixture_is_current() {
    let t = setup().await;
    let mut out = serde_json::Map::new();
    for preset in ["orosi", "firouzeh", "custom"] {
        let theme = json!({"preset": preset, "primary": "#16235A", "accent": "#C8553D",
            "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
            "motion": "subtle", "derivation_version": 1});
        let (status, _, body) = call(
            &t.app,
            "POST",
            "/v1/theme/preview",
            Some(&t.admin),
            Some(json!({"theme": theme})),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        out.insert(preset.to_owned(), serde_json::from_str(&body).unwrap());
    }
    let want = serde_json::to_string_pretty(&Value::Object(out)).unwrap() + "\n";
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../web/dashboard/e2e/fixtures/preview.json");
    if std::env::var_os("UPDATE_FIXTURES").is_some() {
        std::fs::write(&path, &want).unwrap();
        return;
    }
    let have = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        have == want,
        "{} is stale; run UPDATE_FIXTURES=1 cargo test -p karb-server --test theme_preview",
        path.display()
    );
}

/// Composer: the editor sends the page as it is typed; the renderer draws
/// it, and nothing is stored.
#[tokio::test]
async fn a_draft_page_is_drawn_unsaved_and_a_bad_one_is_refused_with_field_codes() {
    let t = setup().await;
    let draft = |blocks: Value| json!({"draft_page": {"slug": "home", "title": "خانه", "doc": {"sections": [{"blocks": blocks}]}}});
    let hero = |title: &str| json!([{"id": "hero", "type": "hero", "props": {"title": title}}]);
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(draft(hero("تیتر تازه"))),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let html = serde_json::from_str::<Value>(&body).unwrap()["html"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(html.contains("تیتر تازه"), "the draft is drawn");
    assert!(!html.contains(BANNER), "no changeset banner");
    let (_, _, live) = call(&t.app, "GET", "/", None, None).await;
    assert!(
        live.contains("تیتر") && !live.contains("تیتر تازه"),
        "the stored page is unchanged"
    );

    let bad = json!([{"id": "x", "type": "nope", "props": {}}]);
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(draft(bad)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    assert!(
        body.contains("/doc/sections/0/blocks/0/type") && body.contains("block.unknown"),
        "{body}"
    );

    let bad_props = json!([{"id": "h", "type": "hero", "props": {"title": 5}}]);
    let (status, _, body) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(draft(bad_props)),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");

    let (status, _, _) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(json!({"draft_page": {"slug": "x"}})),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "a draft without a title or doc is refused"
    );
}

#[tokio::test]
async fn a_draft_for_a_slug_with_no_stored_page_still_draws() {
    let t = setup().await;
    let body = json!({"draft_page": {"slug": "new-one", "title": "تازه", "doc": {"sections": [{"blocks": [
        {"id": "h", "type": "hero", "props": {"title": "هنوز ذخیره نشده"}}]}]}}});
    let (status, _, text) = call(
        &t.app,
        "POST",
        "/v1/theme/preview",
        Some(&t.admin),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(text.contains("هنوز ذخیره نشده"));
    let (status, _, _) = call(&t.app, "GET", "/new-one", None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "nothing was stored");
}
