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
    let (app, _, dir) = site_with_commands(import).await;
    (app, dir)
}

async fn site_with_commands(
    import: bool,
) -> (axum::Router, karb_server::app::AppState, tempfile::TempDir) {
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
    (app, state, dir)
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

#[tokio::test]
async fn the_finder_page_searches_and_keeps_its_view_in_the_address() {
    let (app, _d) = site(true).await;
    // The form is a plain GET form: the whole view lives in the address.
    let (status, list) = get(&app, "/licenses").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        list.contains(r#"<form class="lead" method="get" action="/licenses" role="search">"#),
        "{list}"
    );
    assert!(list.contains(r#"name="q""#) && list.contains(r#"<select name="sector">"#));
    assert!(!list.contains("None"), "{list}");
    // A hit, with the query shown back in the box (escaped) and in the title.
    let (status, hit) = get(
        &app,
        "/licenses?q=%D9%BE%D8%B1%D9%88%D8%A7%D9%86%D9%87&who=person",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{hit}");
    assert!(hit.contains(r#"value="پروانه""#), "{hit}");
    assert!(hit.contains(r#"href="&#x2f;licenses""#) || hit.contains(r#"href="/licenses""#));
    // The licence has no applicant data, so the applicant filter leaves nothing:
    // the page says so and is still a page.
    assert!(hit.contains("مجوزی با این مشخصات پیدا نشد"), "{hit}");
    let (status, found) = get(&app, "/licenses?q=%D9%BE%D8%B1%D9%88%D8%A7%D9%86%D9%87").await;
    assert_eq!(status, StatusCode::OK);
    assert!(found.contains(r#"href="/licenses/42""#), "{found}");
    assert!(found.contains("۱ مجوز از ۱"), "{found}");
    // What a visitor types is shown as text.
    let (_, odd) = get(&app, "/licenses?q=%3Cscript%3E").await;
    assert!(!odd.contains("<script>\""), "{odd}");
    assert!(odd.contains("&lt;script&gt;"), "{odd}");
    // The old site's page parameter.
    assert_eq!(get(&app, "/licenses?p=2").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/licenses?p=1").await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_sector_pages_are_served_and_show_source_text_as_text() {
    let (app, _d) = site(true).await;
    let (status, list) = get(&app, "/sectors").await;
    assert_eq!(status, StatusCode::OK, "{list}");
    // The fixture's sector is «صنفی»: its address is percent-encoded.
    assert!(list.contains("/sectors/%D8%B5%D9%86%D9%81%DB%8C"), "{list}");
    let (status, one) = get(&app, "/sectors/%D8%B5%D9%86%D9%81%DB%8C").await;
    assert_eq!(status, StatusCode::OK, "{one}");
    assert!(one.contains("مجوزهای بخش صنفی"), "{one}");
    assert!(one.contains("&lt;b&gt;مدرک&lt;&#x2f;b&gt;"), "{one}");
    assert!(!one.contains("<b>مدرک"), "{one}");
    assert!(!one.contains("None"), "{one}");
    assert_eq!(get(&app, "/sectors/nowhere").await.0, StatusCode::NOT_FOUND);
    let (_, sitemap) = get(&app, "/sitemap.xml").await;
    assert!(
        sitemap.contains("/sectors/%D8%B5%D9%86%D9%81%DB%8C"),
        "{sitemap}"
    );
    // A site without data has no sector pages.
    let (empty, _d2) = site(false).await;
    assert_eq!(get(&empty, "/sectors").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_compare_page_is_served_without_script_and_kept_out_of_the_index() {
    let (app, _d) = site(true).await;
    // One licence only: the page says how to pick, and is still a page.
    let (status, one) = get(&app, "/licenses/compare?ids=42").await;
    assert_eq!(status, StatusCode::OK, "{one}");
    assert!(one.contains("برای مقایسه دست‌کم دو مجوز"), "{one}");
    assert!(
        one.contains(r#"<meta name="robots" content="noindex, follow">"#),
        "{one}"
    );
    // `compare` is the comparison, never a licence id.
    assert!(!one.contains("None"), "{one}");
    // The finder's cards carry a box to tick, in a plain GET form to the comparison.
    let (_, list) = get(&app, "/licenses").await;
    assert!(
        list.contains(r#"<form method="get" action="/licenses/compare">"#),
        "{list}"
    );
    assert!(
        list.contains(r#"<input type="checkbox" name="c.1" value="42" aria-label="مقایسه: "#),
        "{list}"
    );
}

#[tokio::test]
async fn the_search_section_is_a_plain_form_on_any_page() {
    let (app, state, _dir) = site_with_commands(false).await;
    let admin = Ctx::system(karb_core::auth::Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    });
    let doc = json!({"sections": [{"blocks": [{"id": "s", "type": "licenses_search",
        "props": {"title": "<b>مجوز</b>", "ready": "کافه، نان\"وایی ،"}}]}]});
    state
        .commands
        .run(
            &admin,
            "page.create",
            json!({"data": {"slug": "find", "title": "t", "published": true, "doc": doc}}),
        )
        .await
        .unwrap();
    let (status, body) = get(&app, "/find").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("action=\"/licenses\" role=\"search\""));
    assert!(body.contains("<h2>&lt;b&gt;مجوز"));
    assert!(body.contains("name=\"q\" value=\"کافه\""));
    // Two words, the empty last one left out, the quote escaped.
    assert_eq!(body.matches("name=\"q\" value=").count(), 2);
    assert!(!body.contains("نان\"وایی"));
}
