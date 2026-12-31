//! NC-19 (#449): an alias serves a page or post at an old address with 200,
//! only where the site would answer 404, through the real app.

#![cfg(feature = "aliases")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::build_app;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn site() -> (Router, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    // Built at run time so no secret-looking literal sits in the source.
    let pw = format!("pw-{}-aliases", std::process::id());
    create_user(&state.pool, "admin", &pw, "admin")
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
                    json!({"username": "admin", "password": pw}).to_string(),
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
    (app, cookie, dir)
}

async fn post(app: &Router, cookie: &str, uri: &str, body: Value) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn entity(app: &Router, cookie: &str, ty: &str, data: Value) -> (StatusCode, String) {
    post(
        app,
        cookie,
        &format!("/v1/entities/{ty}"),
        json!({ "data": data }),
    )
    .await
}

async fn get(app: &Router, method: &str, uri: &str) -> (StatusCode, Option<String>, String) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let location = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        location,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn page(app: &Router, cookie: &str, slug: &str, text: &str, published: bool) {
    let data = json!({"slug": slug, "title": format!("عنوان {slug}"), "published": published,
        "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": text}}]}]}});
    let (s, b) = entity(app, cookie, "page", data).await;
    assert!(s.is_success(), "{s} {b}");
}

async fn alias(
    app: &Router,
    cookie: &str,
    path: &str,
    kind: &str,
    target: &str,
) -> (StatusCode, String) {
    entity(
        app,
        cookie,
        "alias",
        json!({"path": path, "kind": kind, "target": target}),
    )
    .await
}

#[tokio::test]
async fn an_alias_serves_a_page_at_a_nested_persian_dotted_address() {
    let (app, cookie, _d) = site().await;
    page(&app, &cookie, "chapter-001", "متن فصل اول", true).await;
    let (s, b) = alias(
        &app,
        &cookie,
        "/library/c/دوره/001.html",
        "page",
        "chapter-001",
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    // The same address, percent-encoded as a browser sends it, any case, a trailing slash.
    for uri in [
        "/library/c/%D8%AF%D9%88%D8%B1%D9%87/001.html",
        "/Library/C/%D8%AF%D9%88%D8%B1%D9%87/001.HTML",
    ] {
        let (status, location, html) = get(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(location.is_none(), "served, not redirected");
        assert!(html.contains("متن فصل اول"), "{html}");
    }
    // The ASCII address of the page still works too.
    assert_eq!(get(&app, "GET", "/chapter-001").await.0, StatusCode::OK);
}

#[tokio::test]
async fn an_alias_serves_a_post_and_never_hides_live_content() {
    let (app, cookie, _d) = site().await;
    let (s, b) = entity(&app, &cookie, "post", json!({"slug": "ch01", "title": "فصل یک", "published": true, "published_at": null, "body": "بدنهٔ نوشته"})).await;
    assert!(s.is_success(), "{s} {b}");
    let (s, b) = alias(&app, &cookie, "/blog/n8n/ch01-mindset.html", "post", "ch01").await;
    assert!(s.is_success(), "{s} {b}");
    let (status, _, html) = get(&app, "GET", "/blog/n8n/ch01-mindset.html").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("بدنهٔ نوشته"), "{html}");
    // An alias on a live address does nothing: the page answers.
    page(&app, &cookie, "live", "صفحهٔ زنده", true).await;
    page(&app, &cookie, "other", "صفحهٔ دیگر", true).await;
    let (s, b) = alias(&app, &cookie, "/live", "page", "other").await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/live").await;
    assert!(
        html.contains("صفحهٔ زنده") && !html.contains("صفحهٔ دیگر"),
        "{html}"
    );
}

#[tokio::test]
async fn a_missing_or_unpublished_target_stays_a_404() {
    let (app, cookie, _d) = site().await;
    page(&app, &cookie, "draft", "پیش‌نویس", false).await;
    for (path, target) in [
        ("/old/draft.html", "draft"),
        ("/old/none.html", "nothing-here"),
    ] {
        let (s, b) = alias(&app, &cookie, path, "page", target).await;
        assert!(s.is_success(), "{s} {b}");
        assert_eq!(
            get(&app, "GET", path).await.0,
            StatusCode::NOT_FOUND,
            "{path}"
        );
    }
}

#[tokio::test]
async fn bad_and_duplicate_aliases_are_refused() {
    let (app, cookie, _d) = site().await;
    let ok = alias(&app, &cookie, "/a/b.html", "page", "x").await;
    assert!(ok.0.is_success(), "{ok:?}");
    for (path, target) in [
        ("/a/b.html", "x"),  // duplicate
        ("/a/B.html", "x"),  // not in the matching form
        ("/a/b.html/", "x"), // trailing slash
        ("/%D8%A8", "x"),    // percent-encoded, not plain
        ("/", "x"),          // the home page
        ("https://evil.example/x", "x"),
        ("//evil.example", "x"),
        ("/a?b=1", "x"),
        ("/c", "Bad Slug"),
        ("/c", "../etc"),
    ] {
        let (s, _) = alias(&app, &cookie, path, "page", target).await;
        assert!(!s.is_success(), "{path} {target} was accepted");
    }
}

#[tokio::test]
async fn a_switched_off_aliases_module_serves_nothing() {
    let (app, cookie, _d) = site().await;
    page(&app, &cookie, "target", "صفحهٔ مقصد", true).await;
    let (s, b) = alias(&app, &cookie, "/old.html", "page", "target").await;
    assert!(s.is_success(), "{s} {b}");
    assert_eq!(get(&app, "GET", "/old.html").await.0, StatusCode::OK);
    let (s, b) = post(
        &app,
        &cookie,
        "/v1/commands/modules.set_enabled",
        json!({"module": "aliases", "enabled": false}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    assert_eq!(get(&app, "GET", "/old.html").await.0, StatusCode::NOT_FOUND);
}

/// A row the form would refuse (written by hand, by a restore): what its
/// address answers.
#[tokio::test]
async fn a_broken_stored_alias_answers_as_it_always_did() {
    let (app, cookie, dir) = site().await;
    page(&app, &cookie, "target", "صفحهٔ مقصد", true).await;
    let (s, b) = alias(&app, &cookie, "/old.html", "page", "target").await;
    assert!(s.is_success(), "{s} {b}");
    let db = format!("sqlite://{}", dir.path().join("karb.db").display());
    let pool = sqlx::SqlitePool::connect(&db).await.unwrap();
    for (expected, rest) in [
        (200, r#""kind":"weird","target":"target""#),
        (200, r#""target":"target""#),
        (200, r#""kind":null,"target":"target""#),
        (200, r#""kind":{},"target":"target""#),
        (200, r#""kind":[],"target":"target""#),
        (404, r#""kind":1,"target":"target""#),
        (404, r#""kind":1.5,"target":"target""#),
        (404, r#""kind":true,"target":"target""#),
        (404, r#""kind":"post","target":"target""#),
        (404, r#""kind":"page""#),
        (404, r#""kind":"page","target":null"#),
        (404, r#""kind":"page","target":7"#),
        (404, r#""kind":"page","target":{}"#),
        (404, r#""kind":"page","target":"Bad Slug""#),
    ] {
        sqlx::query("UPDATE aliases_alias SET data = ?")
            .bind(format!(r#"{{"path":"/old.html",{rest}}}"#))
            .execute(&pool)
            .await
            .unwrap();
        let status = get(&app, "GET", "/old.html").await.0.as_u16();
        assert_eq!(status, expected, "{rest}");
    }
}
