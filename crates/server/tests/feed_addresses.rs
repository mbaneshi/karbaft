//! The addresses in `/robots.txt`, `/sitemap.xml` and `/rss.xml`: on a site in
//! a sub-folder, and with posts written in a second language.

#![cfg(feature = "seo")]

use axum::{Router, body::Body, http::Request};
use http_body_util::BodyExt;
use karb_core::{
    auth::{Actor, ActorKind},
    config::Config,
    ctx::Ctx,
};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    _dir: tempfile::TempDir,
}

async fn site(base: &str) -> T {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.base_url = base.parse().unwrap();
    let (app, state) = build_app(config).await.unwrap();
    let t = T {
        app,
        state,
        _dir: dir,
    };
    row(
        &t,
        "site_page",
        "h",
        json!({"title": "خانه", "slug": "home", "sections": [], "published": true}),
    )
    .await;
    row(
        &t,
        "site_page",
        "a",
        json!({"title": "درباره", "slug": "about", "sections": [], "published": true}),
    )
    .await;
    row(
        &t,
        "site_page",
        "s",
        json!({"title": "پنهان", "slug": "secret", "sections": [], "published": true}),
    )
    .await;
    row(&t, "site_post", "p1", post("first")).await;
    command(
        &t,
        "seo_meta.create",
        json!({"data": {"address": "/secret", "noindex": true}}),
    )
    .await;
    t
}

fn post(slug: &str) -> Value {
    json!({"title": slug, "slug": slug, "body": "متن", "published": true,
           "published_at": "2026-12-01T08:00:00Z"})
}

async fn row(t: &T, table: &str, id: &str, data: Value) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, '', '2026-12-02T00:00:00Z', '2026-12-02T00:00:00Z')"
    )))
    .bind(id)
    .bind(data.to_string())
    .execute(&t.state.pool)
    .await
    .unwrap();
}

async fn command(t: &T, name: &str, input: Value) {
    let owner = Ctx::system(Actor {
        sub: "owner".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: ActorKind::Human,
    });
    t.state.commands.run(&owner, name, input).await.unwrap();
}

async fn get(t: &T, uri: &str) -> (u16, String) {
    let req = Request::get(uri).body(Body::empty()).unwrap();
    let res = t.app.clone().oneshot(req).await.unwrap();
    let status = res.status().as_u16();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

/// No sub-folder, one language: the three files, to the byte.
#[tokio::test]
async fn a_site_at_the_root_with_one_language_is_answered_as_before() {
    let t = site("http://shop.test/").await;
    assert_eq!(
        get(&t, "/robots.txt").await.1,
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /v1/\nDisallow: /f/\n\n\
         Sitemap: http://shop.test/sitemap.xml\n"
    );
    let loc = |path: &str| {
        format!("<url><loc>http://shop.test/{path}</loc><lastmod>2026-12-02</lastmod></url>\n")
    };
    assert_eq!(
        get(&t, "/sitemap.xml").await.1,
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}{}{}{}</urlset>\n",
            loc(""),
            loc("about"),
            loc("blog"),
            loc("blog/first"),
        )
    );
    let title = t.state.settings.get("site").await.unwrap().0["name"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert_eq!(
        get(&t, "/rss.xml").await.1,
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel>\n\
             <title>{title}</title>\n<link>http://shop.test/blog</link>\n\
             <description>{title}</description>\n\
             <item><title>first</title><link>http://shop.test/blog/first</link>\
             <guid isPermaLink=\"true\">http://shop.test/blog/first</guid>\
             <pubDate>Tue, 1 Dec 2026 08:00:00 +0000</pubDate></item>\n</channel></rss>\n"
        )
    );
}

#[tokio::test]
async fn a_sub_folder_is_kept_with_or_without_its_closing_slash() {
    for base in ["http://host.test/shop", "http://host.test/shop/"] {
        let t = site(base).await;
        let (_, xml) = get(&t, "/sitemap.xml").await;
        for path in ["", "about", "blog", "blog/first"] {
            let loc = format!("<loc>http://host.test/shop/{path}</loc>");
            assert!(xml.contains(&loc), "{base}: {loc} in {xml}");
        }
        assert_eq!(xml.matches("<url>").count(), 4, "{base}: {xml}");
        assert!(!xml.contains("secret"), "not in search: {base}: {xml}");
        let (_, robots) = get(&t, "/robots.txt").await;
        assert!(
            robots.ends_with("Sitemap: http://host.test/shop/sitemap.xml\n"),
            "{base}: {robots}"
        );
    }
}

/// The feed is in the base language: a post written in another one has no
/// `/blog/<slug>`.
#[tokio::test]
async fn the_feed_leaves_out_the_posts_of_another_language() {
    let t = site("http://shop.test/").await;
    command(
        &t,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    for (id, slug) in [("p2", "english"), ("p3", "english-hidden")] {
        row(&t, "site_post", id, post(slug)).await;
        sqlx::query("INSERT INTO record_language (target_id, lang) VALUES (?, 'en')")
            .bind(id)
            .execute(&t.state.pool)
            .await
            .unwrap();
    }
    command(
        &t,
        "seo_meta.create",
        json!({"data": {"address": "/en/blog/english-hidden", "noindex": true}}),
    )
    .await;
    assert_eq!(get(&t, "/blog/english").await.0, 404);
    let (_, xml) = get(&t, "/rss.xml").await;
    assert!(xml.contains("http://shop.test/blog/first<"), "{xml}");
    assert!(!xml.contains("english"), "{xml}");
    assert_eq!(xml.matches("<item>").count(), 1, "{xml}");
}
