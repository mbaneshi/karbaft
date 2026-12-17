//! The licences module served: list, detail, escaping of source text and the
//! sitemap, through the real server.

#![cfg(feature = "licenses")]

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
    site::SiteModule,
};
use karb_server::app::build_app_with;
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
            "id": "42", "title": "<script>x</script> & پروانه", "sector": "صنفی",
            "issuer": "اتحادیه", "source_url": "https://example.test/42",
            "retrieved_at": "2026-11-25T19:06:48Z",
            "items": [{"kind": "document", "seq": 1, "label": "<b>مدرک</b>"}],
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
async fn a_site_without_data_has_no_licence_pages() {
    let (app, _d) = site(false).await;
    assert_eq!(get(&app, "/licenses").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/licenses/x").await.0, StatusCode::NOT_FOUND);
    let (_, sitemap) = get(&app, "/sitemap.xml").await;
    assert!(!sitemap.contains("/licenses"), "{sitemap}");
}

#[tokio::test]
async fn pages_show_source_text_as_text() {
    let (app, _d) = site(true).await;
    for uri in ["/licenses", "/licenses/42"] {
        let (status, body) = get(&app, uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(
            body.contains("&lt;script&gt;x&lt;&#x2f;script&gt;"),
            "{uri}: {body}"
        );
        assert!(!body.contains("<script>x"), "{uri}");
    }
    let (_, detail) = get(&app, "/licenses/42").await;
    assert!(detail.contains("مدارک"));
    assert!(detail.contains("&lt;b&gt;مدرک&lt;&#x2f;b&gt;"));
    assert!(!detail.contains("شرایط"), "an empty group has no heading");
    assert!(!detail.contains("None"));
    let (_, sitemap) = get(&app, "/sitemap.xml").await;
    assert!(sitemap.contains("/licenses/42"), "{sitemap}");
    assert_eq!(get(&app, "/licenses/99").await.0, StatusCode::NOT_FOUND);
    assert_eq!(
        get(&app, "/licenses?page=999999").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(get(&app, "/licenses?page=abc").await.0, StatusCode::OK);
}
