//! The public `/d/<tag>` demo link (revenue circulation S3, Task 3).

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
    response::Response,
};
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

const DEMO: &str = "https://amir.karbaft.ir";

fn owner() -> Ctx {
    Ctx::system(Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    })
}

async fn run(state: &AppState, command: &str, input: Value) -> Value {
    state
        .commands
        .run(&owner(), command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

/// A site with one opportunity that has a demo attached; returns the tag.
async fn site() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let biz = run(
        &state,
        "crm_business.create",
        json!({"data": {"name": "کلینیک", "city": "شیراز", "source": "osm",
                         "source_ref": "osm:node/1"}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let opp = run(
        &state,
        "crm_opportunity.create",
        json!({"data": {"business": biz, "title": "سایت"}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let out = run(
        &state,
        "crm.opportunity.attach_demo",
        json!({"opportunity": opp, "demo_url": DEMO}),
    )
    .await;
    let tag = out["tag"].as_str().unwrap().to_owned();
    (app, state, tag, dir)
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    ua: Option<&str>,
    host: Option<&str>,
) -> Response {
    let mut r = Request::builder().method(method).uri(uri);
    if let Some(ua) = ua {
        r = r.header(header::USER_AGENT, ua);
    }
    if let Some(h) = host {
        r = r.header(header::HOST, h);
    }
    app.clone()
        .oneshot(r.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn opens(state: &AppState) -> i64 {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM crm_crm_activity WHERE json_extract(data, '$.kind') = 'link_opened'",
    )
    .fetch_one(&state.pool)
    .await
    .unwrap()
}

fn location(res: &Response) -> &str {
    res.headers()[header::LOCATION].to_str().unwrap()
}

#[tokio::test]
async fn redirects_to_the_demo_and_logs_one_open() {
    let (app, state, tag, _d) = site().await;
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("curl/8.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(location(&res), DEMO);
    assert_eq!(opens(&state).await, 1);
    // A second open within ten minutes redirects but adds nothing.
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("Mozilla/5.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(opens(&state).await, 1);
}

#[tokio::test]
async fn head_and_preview_agents_redirect_without_logging() {
    let (app, state, tag, _d) = site().await;
    let uri = format!("/d/{tag}");
    let res = send(&app, "HEAD", &uri, Some("curl/8.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(location(&res), DEMO);
    for ua in [
        "WhatsApp/2.23",
        "TelegramBot (like TwitterBot)",
        "facebookexternalhit/1.1",
        "Bale/1.0",
        "Googlebot/2.1",
        "Slackbot-LinkExpanding",
    ] {
        let res = send(&app, "GET", &uri, Some(ua), None).await;
        assert_eq!(res.status(), StatusCode::FOUND, "{ua}");
        assert_eq!(location(&res), DEMO, "{ua}");
    }
    assert_eq!(opens(&state).await, 0);
    // curl is not a preview agent.
    send(&app, "GET", &uri, Some("curl/8.0"), None).await;
    assert_eq!(opens(&state).await, 1);
}

#[tokio::test]
async fn unknown_tag_is_the_not_found_page() {
    let (app, state, _tag, _d) = site().await;
    let junk = "a".repeat(200);
    for uri in [
        "/d/000000000000",
        "/d/ABCDEF012345",
        "/d/..",
        "/d/short",
        junk.as_str(),
    ] {
        let uri = if uri.starts_with("/d/") {
            uri.to_owned()
        } else {
            format!("/d/{uri}")
        };
        let res = send(&app, "GET", &uri, Some("Mozilla/5.0"), None).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{uri}");
        assert!(res.headers().get(header::LOCATION).is_none());
        assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
    }
    assert_eq!(opens(&state).await, 0);
}

#[tokio::test]
async fn next_param_and_host_header_do_not_change_the_target() {
    let (app, _state, tag, _d) = site().await;
    let res = send(
        &app,
        "GET",
        &format!("/d/{tag}?next=https://evil.example/&url=//evil.example"),
        Some("Mozilla/5.0"),
        Some("evil.example"),
    )
    .await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(location(&res), DEMO);
}

#[tokio::test]
async fn headers_are_set() {
    let (app, _state, tag, _d) = site().await;
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("Mozilla/5.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
    assert_eq!(res.headers()[header::REFERRER_POLICY], "no-referrer");
    assert_eq!(res.headers()["x-robots-tag"], "noindex");
}

#[tokio::test]
async fn d_route_does_not_swallow_language_pages() {
    let (app, state, tag, _d) = site().await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرزانیکا", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "chrome", "version": 0, "value": {"menu": []}}),
    )
    .await;
    let home = run(
        &state,
        "page.create",
        json!({"data": {"slug": "home", "title": "خانه", "published": true,
               "doc": {"sections": [{"blocks": [
                   {"id": "t1", "type": "text", "props": {"markdown": "خانه"}}]}]}}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let page = run(
        &state,
        "page.create",
        json!({"data": {"slug": "about", "title": "درباره", "published": true,
               "doc": {"sections": [{"blocks": [
                   {"id": "t2", "type": "text", "props": {"markdown": "درباره ما"}}]}]}}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for (t, id, f) in [
        ("settings", "site", json!({"name": "Farzanica"})),
        ("settings", "chrome", json!({})),
        (
            "page",
            home.as_str(),
            json!({"title": "Home", "block:t1/markdown": "Home"}),
        ),
        (
            "page",
            page.as_str(),
            json!({"title": "About", "block:t2/markdown": "About us"}),
        ),
    ] {
        run(
            &state,
            "translation.set",
            json!({"target_type": t, "target_id": id, "lang": "en", "fields": f, "published": true}),
        )
        .await;
    }
    let res = send(&app, "GET", "/en/about", Some("Mozilla/5.0"), None).await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("Mozilla/5.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(location(&res), DEMO);
}

/// Sets `demo_url` through the generic entity update (no URL rules run).
async fn force_url(state: &AppState, url: &str) {
    let (id, data, version): (String, String, i64) =
        sqlx::query_as("SELECT id, data, version FROM crm_crm_opportunity LIMIT 1")
            .fetch_one(&state.pool)
            .await
            .unwrap();
    let mut data: Value = serde_json::from_str(&data).unwrap();
    data["demo_url"] = json!(url);
    run(
        state,
        "crm_opportunity.update",
        json!({"id": id, "data": data, "version": version}),
    )
    .await;
}

#[tokio::test]
async fn a_stored_bad_url_is_not_found_and_writes_nothing() {
    for url in ["https://amir.karbaft.ir/فارسی", "", "http://evil.example"] {
        let (app, state, tag, _d) = site().await;
        force_url(&state, url).await;
        let res = send(&app, "GET", &format!("/d/{tag}"), Some("Mozilla/5.0"), None).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{url:?}");
        assert!(res.headers().get(header::LOCATION).is_none(), "{url:?}");
        assert_eq!(opens(&state).await, 0, "{url:?}");
    }
}

#[tokio::test]
async fn telegram_android_is_an_open_but_telegrambot_is_not() {
    let (app, state, tag, _d) = site().await;
    let uri = format!("/d/{tag}");
    send(
        &app,
        "GET",
        &uri,
        Some("TelegramBot (like TwitterBot)"),
        None,
    )
    .await;
    assert_eq!(opens(&state).await, 0);
    let res = send(
        &app,
        "GET",
        &uri,
        Some("Telegram-Android/10.0 (Android 14)"),
        None,
    )
    .await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(opens(&state).await, 1);
}

#[tokio::test]
async fn a_disabled_crm_module_answers_not_found() {
    let (app, state, tag, _d) = site().await;
    run(
        &state,
        "modules.set_enabled",
        json!({"module": "crm", "enabled": false}),
    )
    .await;
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("Mozilla/5.0"), None).await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert!(res.headers().get(header::LOCATION).is_none());
}

#[tokio::test]
async fn a_sample_site_redirects_and_notes_no_open() {
    let (_, _, tag, dir) = site().await;
    std::fs::write(dir.path().join(karb_server::sample_site::FILE), "x").unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let res = send(&app, "GET", &format!("/d/{tag}"), Some("curl/8.0"), None).await;
    assert_eq!(res.status(), StatusCode::FOUND);
    assert_eq!(location(&res), DEMO);
    assert_eq!(opens(&state).await, 0);
}
