//! #456: the public "What's new" page renders the release notes in
//! docs/releases, newest first, Persian, with no foreign URL.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use tower::ServiceExt;

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&body).into_owned())
}

/// The notes are about our releases, so only the control room shows them.
async fn control_room(state: &AppState) {
    let mut owner = Actor::system();
    owner.kind = ActorKind::Human;
    owner.perms = vec!["*:*".to_owned()];
    state
        .commands
        .run(
            &Ctx::system(owner),
            "modules.set_enabled",
            serde_json::json!({"module": "fleet", "enabled": true}),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn a_customers_site_does_not_show_our_release_notes() {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let (status, body) = get(&app, "/whats-new").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("id=\"v0.18"), "no release note");
}

#[tokio::test]
async fn lists_the_notes_newest_first_without_foreign_urls() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    control_room(&state).await;
    let (status, body) = get(&app, "/whats-new").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("dir=\"rtl\""), "Persian, RTL");
    let at = |v: &str| {
        body.find(&format!("id=\"v{v}\""))
            .unwrap_or_else(|| panic!("note {v} missing"))
    };
    assert!(at("0.18.8") < at("0.18.7"), "newest first");
    assert!(at("0.18.7") < at("0.18.6"), "newest first");
    // No foreign asset may load: the site's footer credit is an ordinary
    // outbound link, but nothing is fetched from another origin.
    for external in [
        "src=\"http",
        "src=\"//",
        "url(http",
        "url(//",
        "url(\"http",
        "@import",
        "rel=\"stylesheet\"",
        "<link rel=\"preload\" href=\"http",
    ] {
        assert!(!body.contains(external), "foreign asset: {external}");
    }
    assert!(
        !body.contains("http://") && body.matches("https://").count() <= 1,
        "the only absolute URL is the footer credit link"
    );
}

#[tokio::test]
async fn the_page_does_not_need_a_cms_page_and_is_not_the_not_found_page() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    control_room(&state).await;
    let (status, body) = get(&app, "/whats-new").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("صفحه پیدا نشد"));
}
