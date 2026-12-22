//! #188 item 4: the automatic menu offers the blog only once there is
//! something to read there.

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

async fn setup() -> (Router, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let res = send(
        &app,
        "POST",
        "/v1/auth/login",
        None,
        Some(json!({"username": "admin", "password": "pw-123456"})),
    )
    .await;
    let cookie = res.1[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    (app, cookie, dir)
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    let req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    let res = app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn post(app: &Router, cookie: &str, slug: &str, published: bool) {
    let data = json!({"slug": slug, "title": "نوشته", "body": "متن", "published": published,
        "published_at": "2026-12-01"});
    let (status, _, body) = send(
        app,
        "POST",
        "/v1/entities/post",
        Some(cookie),
        Some(json!({"data": data})),
    )
    .await;
    assert!(status.is_success(), "create post: {status} {body}");
}

async fn page(
    app: &Router,
    cookie: &str,
    slug: &str,
    title: Value,
    published: Value,
) -> StatusCode {
    let data = json!({"slug": slug, "title": title, "published": published,
        "doc": {"sections": [{"blocks": [{"id": "t", "type": "text",
            "props": {"markdown": "متن ".repeat(2000)}}]}]}});
    send(
        app,
        "POST",
        "/v1/entities/page",
        Some(cookie),
        Some(json!({"data": data})),
    )
    .await
    .0
}

/// The header's menu and the footer's copy of it, from any public page.
async fn chrome(app: &Router) -> (String, String) {
    let (_, _, html) = send(app, "GET", "/blog", None, None).await;
    let nav = &html[html.find("<nav class=\"site-nav").unwrap()..];
    let nav = nav[..nav.find("</nav>").unwrap()].to_owned();
    let footer = &html[html.find("<footer").unwrap()..];
    let footer = footer[..footer.find("</footer>").unwrap()].to_owned();
    (nav, footer)
}

const BLOG: &str = r#"<a href="/blog">وبلاگ</a>"#;

#[tokio::test]
async fn no_blog_link_until_a_post_is_published() {
    let (app, cookie, _dir) = setup().await;
    let (nav, footer) = chrome(&app).await;
    assert!(!nav.contains(BLOG), "no posts: {nav}");
    assert!(!footer.contains(BLOG), "no posts: {footer}");

    post(&app, &cookie, "draft", false).await;
    let (nav, _) = chrome(&app).await;
    assert!(!nav.contains(BLOG), "only a draft: {nav}");

    post(&app, &cookie, "first", true).await;
    let (nav, footer) = chrome(&app).await;
    assert!(nav.contains(BLOG), "one published post: {nav}");
    assert!(
        footer.contains(BLOG),
        "the footer repeats the menu: {footer}"
    );
}

/// A menu the owner wrote is theirs: a blog item in it stays whatever the
/// site holds.
#[tokio::test]
async fn the_owners_own_menu_is_left_alone() {
    let (app, cookie, _dir) = setup().await;
    let (_, _, got) = send(&app, "GET", "/v1/settings/chrome", Some(&cookie), None).await;
    let got: Value = serde_json::from_str(&got).unwrap();
    let mut value = got["value"].clone();
    value["menu"] = json!([{"label": "وبلاگ", "href": "/blog"}]);
    let (status, _, body) = send(
        &app,
        "PUT",
        "/v1/settings/chrome",
        Some(&cookie),
        Some(json!({"value": value, "version": got["version"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (nav, _) = chrome(&app).await;
    assert!(nav.contains(BLOG), "{nav}");
}

/// The menu is built on every public page, from the slug, title and
/// published flag alone: a page's content, however long, is not read for it.
/// What it lists must stay what it always listed.
#[tokio::test]
async fn the_menu_lists_published_pages_by_title_and_nothing_else() {
    let (app, cookie, _dir) = setup().await;
    assert!(
        page(&app, &cookie, "about", json!("دربارهٔ ما"), json!(true))
            .await
            .is_success()
    );
    assert!(
        page(&app, &cookie, "services", json!("خدمات"), json!(true))
            .await
            .is_success()
    );
    assert!(
        page(&app, &cookie, "draft", json!("پیش‌نویس"), json!(false))
            .await
            .is_success()
    );
    // The home page and the privacy notice are never menu entries; a fresh
    // site may already have them, so their creation may be refused.
    page(&app, &cookie, "home", json!("خانه"), json!(true)).await;
    page(&app, &cookie, "privacy", json!("حریم خصوصی"), json!(true)).await;

    let (nav, _) = chrome(&app).await;
    let about = nav.find(r#"<a href="/about">دربارهٔ ما</a>"#);
    let services = nav.find(r#"<a href="/services">خدمات</a>"#);
    assert!(
        about.is_some() && services.is_some(),
        "published pages: {nav}"
    );
    assert!(about < services, "oldest first: {nav}");
    for absent in [r#"href="/draft""#, r#"href="/home""#, r#"href="/privacy""#] {
        assert!(!nav.contains(absent), "{absent} is not a menu entry: {nav}");
    }
}
