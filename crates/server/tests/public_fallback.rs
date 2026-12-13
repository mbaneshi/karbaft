//! #214: a public address that matches no route still gets a real answer:
//! a trailing slash redirects to the address without it, and anything else
//! renders the styled not-found page instead of an empty 404.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::config::Config;
use karb_server::app::build_app;
use tower::ServiceExt;

async fn app() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, _state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (app, dir)
}

/// Status, `Location` (if any) and body of one request.
async fn send(app: &Router, method: &str, uri: &str) -> (StatusCode, Option<String>, String) {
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
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        location,
        String::from_utf8_lossy(&body).into_owned(),
    )
}

const NOT_FOUND_TEXT: &str = "صفحه پیدا نشد";

#[tokio::test]
async fn unknown_single_segment_keeps_the_styled_page() {
    let (app, _dir) = app().await;
    let (status, location, body) = send(&app, "GET", "/nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(location, None);
    assert!(body.contains(NOT_FOUND_TEXT), "styled not-found page");
}

#[tokio::test]
async fn unknown_nested_path_renders_the_styled_page() {
    let (app, _dir) = app().await;
    for uri in ["/a/b/c", "/blog/x/y", "/nope/deeper"] {
        let (status, location, body) = send(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(location, None, "{uri}");
        assert!(
            body.contains(NOT_FOUND_TEXT),
            "{uri}: styled not-found page"
        );
    }
}

#[tokio::test]
async fn trailing_slash_redirects_to_the_address_without_it() {
    let (app, _dir) = app().await;
    for (uri, to) in [
        ("/about/", "/about"),
        ("/blog/", "/blog"),
        ("/blog/some-post/", "/blog/some-post"),
        ("/about///", "/about"),
        ("/about/?sent=1", "/about?sent=1"),
    ] {
        let (status, location, _) = send(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::MOVED_PERMANENTLY, "{uri}");
        assert_eq!(location.as_deref(), Some(to), "{uri}");
    }
}

#[tokio::test]
async fn head_follows_get() {
    let (app, _dir) = app().await;
    let (status, location, _) = send(&app, "HEAD", "/about/").await;
    assert_eq!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location.as_deref(), Some("/about"));
}

/// `Location: //host` is a protocol-relative address: a redirect built from
/// such a path would send the visitor to another site.
#[tokio::test]
async fn never_redirects_off_site() {
    let (app, _dir) = app().await;
    for uri in [
        "//evil.example/",
        "//evil.example/x/",
        "/a//b/",
        "/%5Cevil.example/",
    ] {
        let (status, location, _) = send(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(location, None, "{uri}");
    }
}

#[tokio::test]
async fn only_reads_are_redirected() {
    let (app, _dir) = app().await;
    let (status, location, _) = send(&app, "POST", "/about/").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(location, None);
}

/// The API and the dashboard keep their own answers: no HTML page and no
/// redirect for a client that expects JSON or a file.
#[tokio::test]
async fn api_admin_and_static_are_untouched() {
    let (app, _dir) = app().await;
    for uri in ["/v1/nope", "/v1/nope/", "/v1/a/b/", "/admin/nope/x/"] {
        let (status, location, body) = send(&app, "GET", uri).await;
        assert_eq!(location, None, "{uri}");
        assert!(!body.contains(NOT_FOUND_TEXT), "{uri}: not the public page");
        assert_ne!(status, StatusCode::MOVED_PERMANENTLY, "{uri}");
    }
    let (status, location, body) = send(&app, "GET", "/static/nope.css").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(location, None);
    assert!(!body.contains(NOT_FOUND_TEXT));
}

#[tokio::test]
async fn the_home_page_is_not_a_redirect() {
    let (app, _dir) = app().await;
    let (status, location, _) = send(&app, "GET", "/").await;
    assert_ne!(status, StatusCode::MOVED_PERMANENTLY);
    assert_eq!(location, None);
}
