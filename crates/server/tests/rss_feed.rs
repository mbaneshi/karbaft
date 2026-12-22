//! `/rss.xml`: the feed of published posts (content slice 1, #387).

use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::config::Config;
use karb_server::app::build_app;
use serde_json::json;
use tower::ServiceExt;

#[tokio::test]
async fn the_feed_lists_published_posts_only_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    for (id, data) in [
        (
            "p1",
            json!({"title": "اول & دوم", "slug": "first", "body": "<!--excerpt: خلاصهٔ اول -->\nمتن کامل اول",
                   "published": true, "published_at": "2026-12-01T08:00:00Z"}),
        ),
        (
            "p2",
            json!({"title": "تازه", "slug": "newer", "body": "متن",
                   "published": true, "published_at": "2026-12-10T08:00:00Z"}),
        ),
        (
            "p4",
            json!({"title": "روز\u{000B}تنها <b>", "slug": "day-only", "body": "متن",
                   "published": true, "published_at": "2026-11-20"}),
        ),
        (
            "p3",
            json!({"title": "پیش‌نویس", "slug": "draft", "body": "متن",
                   "published": false, "published_at": null}),
        ),
    ] {
        sqlx::query(
            "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z')",
        )
        .bind(id)
        .bind(data.to_string())
        .execute(&state.pool)
        .await
        .unwrap();
    }

    let res = app
        .oneshot(Request::get("/rss.xml").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    assert_eq!(
        res.headers()["content-type"],
        "application/rss+xml; charset=utf-8"
    );
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let xml = String::from_utf8(body.to_vec()).unwrap();

    assert!(xml.starts_with("<?xml"), "{xml}");
    let newer = xml.find("/blog/newer").expect("the newer post");
    let first = xml.find("/blog/first").expect("the first post");
    assert!(newer < first, "newest first: {xml}");
    assert!(!xml.contains("/blog/draft"), "a draft is not in the feed");
    assert!(xml.contains("<title>روزتنها &lt;b&gt;</title>"), "{xml}");
    assert!(
        xml.contains("<pubDate>Fri, 20 Nov 2026 00:00:00 +0000</pubDate>"),
        "a bare day gets a date: {xml}"
    );
    assert!(xml.contains("<title>اول &amp; دوم</title>"), "{xml}");
    assert!(xml.contains("<description>خلاصهٔ اول</description>"), "{xml}");
    assert!(!xml.contains("متن کامل اول"), "the body is not in the feed");
    assert!(
        xml.contains("<pubDate>Tue, 1 Dec 2026 08:00:00 +0000</pubDate>"),
        "{xml}"
    );
}
