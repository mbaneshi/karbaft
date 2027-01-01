//! The journeys pages served through the real server: the choice of applicant,
//! the staged roadmap, escaping of source text, noindex and no script.

#![cfg(all(feature = "licenses", feature = "journeys"))]

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakeMessenger},
    config::Config,
    ctx::Ctx,
    module::Module,
};
use karb_server::app::build_app_with;
use karb_site::SiteModule;
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

async fn get(app: &axum::Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

async fn site(import: bool) -> (axum::Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let caps = Capabilities::default().with_messenger(Arc::new(FakeMessenger::default()));
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    // A run-time password: no secret literal in the source.
    let password = format!(
        "pw-{:016x}{:016x}",
        rand::random::<u64>(),
        rand::random::<u64>()
    );
    let admin = Ctx::system(
        create_user(&state.pool, "admin", &password, "admin")
            .await
            .unwrap(),
    );
    if import {
        let batch = json!({"licenses": [{
            "id": "42", "title": "پروانه نمونه", "sector": "صنفی",
            "issuer": "اتحادیه", "source_url": "https://example.test/42",
            "retrieved_at": "2026-11-25T19:06:48Z",
            "items": [
                {"kind": "document", "seq": 1, "label": "<script>x</script> & ۱۲۳ اساسنامه شخص حقوقی"},
                {"kind": "cost", "seq": 1, "label": "هزینه"},
            ],
        }]});
        state
            .commands
            .run(&admin, "licenses.import", batch)
            .await
            .unwrap();
    }
    (app, dir)
}

#[tokio::test]
async fn a_site_without_data_has_no_journey_pages() {
    let (app, _d) = site(false).await;
    for uri in [
        "/assessment",
        "/assessment?l=42",
        "/roadmap",
        "/roadmap?l=42",
    ] {
        assert_eq!(get(&app, uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn the_roadmap_shows_source_text_as_text_with_no_script() {
    let (app, _d) = site(true).await;
    let (status, body) = get(&app, "/roadmap?l=42&who=person").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains("&lt;script&gt;x&lt;&#x2f;script&gt; &amp; ۱۲۳ اساسنامه شخص حقوقی"),
        "escaped, digits untouched: {body}"
    );
    assert!(!body.contains("<script>x"));
    assert!(body.contains("مربوط به متقاضی دیگر"), "marked, not dropped");
    assert!(body.contains("مدارک") && body.contains("هزینه‌ها"));
    assert!(!body.contains("None"));
}

#[tokio::test]
async fn the_roadmap_page_is_noindex_and_the_assessment_is_not() {
    let (app, _d) = site(true).await;
    let (_, roadmap) = get(&app, "/roadmap?l=42").await;
    assert!(roadmap.contains(r#"<meta name="robots" content="noindex, nofollow">"#));
    let (status, assessment) = get(&app, "/assessment?l=42").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!assessment.contains("noindex"));
    assert!(
        assessment.contains("/roadmap?l=42&amp;who=person"),
        "{assessment}"
    );
}

#[tokio::test]
async fn odd_queries_give_a_page_or_not_found_never_an_error() {
    let (app, _d) = site(true).await;
    let long = "9".repeat(5000);
    for uri in [
        "/roadmap?l=%3Cscript%3E".to_owned(),
        format!("/roadmap?l={long}"),
        "/roadmap?l=42&who=%3Cscript%3E".to_owned(),
        format!("/roadmap?l=42&who={long}"),
        "/assessment?l=".to_owned(),
        "/assessment?l=%00".to_owned(),
    ] {
        let status = get(&app, &uri).await.0;
        assert!(
            status == StatusCode::OK || status == StatusCode::NOT_FOUND,
            "{} -> {status}",
            &uri[..uri.len().min(40)]
        );
    }
}

#[tokio::test]
async fn without_a_licence_the_flow_starts_with_a_search() {
    let (app, _d) = site(true).await;
    let (status, start) = get(&app, "/assessment").await;
    assert_eq!(status, StatusCode::OK, "{start}");
    assert!(
        start.contains(r#"<form class="lead" method="get" action="/assessment" role="search">"#),
        "{start}"
    );
    assert!(!start.contains("/assessment?l=42"), "nothing is listed yet");
    // A search lists the licence, leading to the choice of applicant; the
    // source text is shown as text.
    let (status, found) = get(&app, "/assessment?q=%D9%BE%D8%B1%D9%88%D8%A7%D9%86%D9%87").await;
    assert_eq!(status, StatusCode::OK, "{found}");
    assert!(found.contains(r#"href="/assessment?l=42""#), "{found}");
    assert!(!found.contains("<script>x"), "{found}");
    assert!(!found.contains("None"), "{found}");
    // The roadmap without a licence points to the start and stays out of the index.
    let (status, roadmap) = get(&app, "/roadmap").await;
    assert_eq!(status, StatusCode::OK, "{roadmap}");
    assert!(roadmap.contains(r#"href="/assessment""#), "{roadmap}");
    assert!(roadmap.contains(r#"<meta name="robots" content="noindex, nofollow">"#));
}
