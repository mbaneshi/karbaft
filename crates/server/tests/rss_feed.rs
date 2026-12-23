//! `/rss.xml`: the feed of published posts (content slice 1, #387).

use axum::{
    Router,
    body::Body,
    http::{Request, header},
    response::Response,
};
use chrono::{Days, Utc};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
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
            json!({"title": "تازه\u{FFFE}\u{FFFF}", "slug": "newer", "body": "متن",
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
    assert!(!xml.contains(['\u{FFFE}', '\u{FFFF}']), "{xml}");
    assert!(xml.contains("<title>تازه</title>"), "{xml}");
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

async fn site_at(base: Option<&str>) -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    if let Some(base) = base {
        config.base_url = base.parse().unwrap();
    }
    let (app, state) = build_app(config).await.unwrap();
    (app, state, dir)
}

async fn add(state: &AppState, slug: &str, title: &str, at: Option<&str>, body: &str) {
    let data = json!({"title": title, "slug": slug, "body": body,
                      "published": true, "published_at": at});
    sqlx::query(
        "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-01T00:00:00Z', '2026-12-01T00:00:00Z')",
    )
    .bind(slug)
    .bind(data.to_string())
    .execute(&state.pool)
    .await
    .unwrap();
}

async fn fetch(app: &Router, uri: &str, if_none_match: Option<&str>) -> Response {
    let mut req = Request::get(uri);
    if let Some(tag) = if_none_match {
        req = req.header(header::IF_NONE_MATCH, tag);
    }
    app.clone()
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn text(res: Response) -> String {
    let body = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(body.to_vec()).unwrap()
}

async fn feed(app: &Router) -> String {
    let res = fetch(app, "/rss.xml", None).await;
    assert_eq!(res.status(), 200);
    text(res).await
}

async fn command(state: &AppState, name: &str, input: Value) {
    let ctx = Ctx::system(Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    state
        .commands
        .run(&ctx, name, input)
        .await
        .unwrap_or_else(|e| panic!("{name}: {e:?}"));
}

#[tokio::test]
async fn a_character_xml_forbids_in_the_site_name_is_dropped() {
    let (app, state, _dir) = site_at(None).await;
    command(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرز\u{FFFF}انه\u{FFFE}",
               "tagline": "", "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    let xml = feed(&app).await;
    assert!(xml.contains("<title>فرزانه</title>"), "{xml}");
    assert!(!xml.contains(['\u{FFFE}', '\u{FFFF}']), "{xml}");
}

#[cfg(feature = "seo")]
#[tokio::test]
async fn a_noindex_post_stays_out_and_the_feed_still_fills_up() {
    let (app, state, _dir) = site_at(None).await;
    for n in 0..52 {
        let at = format!("2026-01-01T10:{n:02}:00Z");
        add(&state, &format!("post-{n:02}"), "عنوان", Some(&at), "متن").await;
    }
    command(
        &state,
        "seo_meta.create",
        json!({"data": {"address": "/blog/post-51", "noindex": true}}),
    )
    .await;
    let xml = feed(&app).await;
    assert!(!xml.contains("/blog/post-51<"), "{xml}");
    assert_eq!(xml.matches("<item>").count(), 50, "{xml}");
    assert!(xml.contains("/blog/post-01<"), "{xml}");
}

#[tokio::test]
async fn the_feed_holds_the_50_newest_posts() {
    let (app, state, _dir) = site_at(None).await;
    for n in 0..51 {
        let at = format!("2026-01-01T10:{n:02}:00Z");
        add(&state, &format!("post-{n:02}"), "عنوان", Some(&at), "متن").await;
    }
    let xml = feed(&app).await;
    assert_eq!(xml.matches("<item>").count(), 50, "{xml}");
    assert!(xml.contains("/blog/post-50<"), "{xml}");
    assert!(!xml.contains("/blog/post-00<"), "{xml}");
}

#[tokio::test]
async fn links_follow_the_host_and_path_of_base_url() {
    for (base, want) in [
        ("https://example.ir", "https://example.ir/blog/a"),
        ("https://example.ir/site/", "https://example.ir/site/blog/a"),
        ("https://example.ir/site", "https://example.ir/site/blog/a"),
    ] {
        let (app, state, _dir) = site_at(Some(base)).await;
        add(&state, "a", "عنوان", Some("2026-01-01"), "متن").await;
        let xml = feed(&app).await;
        assert!(xml.contains(&format!("<link>{want}</link>")), "{xml}");
        assert!(
            xml.contains(&format!("<guid isPermaLink=\"true\">{want}</guid>")),
            "{xml}"
        );
    }
}

#[tokio::test]
async fn a_changed_title_keeps_the_guid_and_changes_the_etag() {
    let (app, state, _dir) = site_at(None).await;
    add(&state, "a", "پیشین", Some("2026-01-01"), "متن").await;
    let guid = |xml: &str| {
        let from = xml.find("<guid").unwrap();
        xml[from..xml.find("</guid>").unwrap()].to_owned()
    };
    let res = fetch(&app, "/rss.xml", None).await;
    assert_eq!(res.headers()[header::CACHE_CONTROL], "public, max-age=300");
    let tag = res.headers()[header::ETAG].to_str().unwrap().to_owned();
    let before = text(res).await;

    for sent in [tag.clone(), format!("\"other\", W/{tag}")] {
        let res = fetch(&app, "/rss.xml", Some(&sent)).await;
        assert_eq!(res.status(), 304, "{sent}");
        assert_eq!(res.headers()[header::ETAG], tag.as_str());
        assert_eq!(res.headers()[header::CACHE_CONTROL], "public, max-age=300");
        assert_eq!(text(res).await, "");
    }

    sqlx::query("UPDATE site_post SET data = json_set(data, '$.title', 'تازه') WHERE id = 'a'")
        .execute(&state.pool)
        .await
        .unwrap();
    let res = fetch(&app, "/rss.xml", Some(&tag)).await;
    assert_eq!(res.status(), 200, "the old tag no longer matches");
    let after = text(res).await;
    assert!(after.contains("<title>تازه</title>"), "{after}");
    assert_eq!(guid(&before), guid(&after));
}

#[tokio::test]
async fn there_is_one_feed_and_none_under_a_language_prefix() {
    let (app, state, _dir) = site_at(None).await;
    command(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    add(&state, "a", "عنوان", Some("2026-01-01"), "متن").await;
    feed(&app).await;
    for uri in ["/en/rss.xml", "/fa/rss.xml"] {
        assert_eq!(fetch(&app, uri, None).await.status(), 404, "{uri}");
    }
}

#[tokio::test]
async fn a_long_excerpt_is_cut_between_characters() {
    let (app, state, _dir) = site_at(None).await;
    let body = format!("<!--excerpt: {} -->\nمتن", "ژ".repeat(600));
    add(&state, "a", "عنوان", Some("2026-01-01"), &body).await;
    let xml = feed(&app).await;
    let want = format!("<description>{}…</description>", "ژ".repeat(500));
    assert!(xml.contains(&want), "{xml}");
}

#[tokio::test]
async fn a_post_waits_for_its_day_in_the_site_timezone() {
    let (app, state, _dir) = site_at(None).await;
    let today = Utc::now().with_timezone(&state.config.tz()).date_naive();
    let later = today + Days::new(2);
    let today = today.to_string();
    add(&state, "today", "عنوان", Some(&today), "متن").await;
    add(
        &state,
        "later-day",
        "عنوان",
        Some(&later.to_string()),
        "متن",
    )
    .await;
    add(
        &state,
        "later-time",
        "عنوان",
        Some(&format!("{later}T12:00:00Z")),
        "متن",
    )
    .await;
    add(&state, "undated", "عنوان", None, "متن").await;
    let xml = feed(&app).await;
    assert!(xml.contains("/blog/today<"), "{xml}");
    assert!(xml.contains("/blog/undated<"), "{xml}");
    assert!(!xml.contains("/blog/later-"), "{xml}");
}

#[tokio::test]
async fn a_time_without_a_zone_is_read_as_utc() {
    let (app, state, _dir) = site_at(None).await;
    add(&state, "a", "عنوان", Some("2026-01-01T08:30:00"), "متن").await;
    add(&state, "b", "عنوان", Some("2026-01-02 09:15"), "متن").await;
    let xml = feed(&app).await;
    for want in [
        "<pubDate>Thu, 1 Jan 2026 08:30:00 +0000</pubDate>",
        "<pubDate>Fri, 2 Jan 2026 09:15:00 +0000</pubDate>",
    ] {
        assert!(xml.contains(want), "{xml}");
    }
}
