//! #82: faithful preview of a draft theme, and the live verdict endpoint.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use ground_core::{
    auth::{Actor, ActorKind, create_user},
    changeset::Op,
    config::Config,
    ctx::Ctx,
};
use ground_server::app::{AppState, build_app};
use http_body_util::BodyExt;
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
