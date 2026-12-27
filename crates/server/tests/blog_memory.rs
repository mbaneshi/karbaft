//! Peak memory of the public blog pages on a site with many long posts.
//! Measured by hand, not in CI: build the test binary, then for each page
//!
//! `K_DIR=/tmp/x K_BUILD=1 K_POSTS=2000 K_BODY_KB=40 <binary> --ignored --exact peak_memory_of_one_page`
//! once (writes the site into `K_DIR`), then
//! `K_DIR=/tmp/x K_URL=/blog/p1000 /usr/bin/time -l <binary> --ignored --exact peak_memory_of_one_page`
//!
//! with `K_URL` one of `/blog/p1000` (one post), `/latest` (a page with a
//! "latest 3" posts block) and `/blog` (the list), and in English
//! `/en/blog/p1000`, `/en/latest` and `/en/blog` (English is switched on,
//! with two translated posts, p1000 and p1001). The same file run on the
//! tree before the change gives the "before" numbers.

use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use karb_core::auth::create_user;
use karb_core::config::Config;
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, Module};
use karb_core::site::SiteModule;
use karb_server::app::build_app_with;
use serde_json::json;
use tower::ServiceExt;

fn env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[tokio::test]
#[ignore = "measured by hand; builds a site with many long posts"]
async fn peak_memory_of_one_page() {
    let posts = env("K_POSTS", 2000);
    let body_kb = env("K_BODY_KB", 40);
    let url = std::env::var("K_URL").unwrap_or_else(|_| "/blog/p1000".to_owned());
    let dir = std::path::PathBuf::from(std::env::var("K_DIR").expect("K_DIR: the site's folder"));
    std::fs::create_dir_all(&dir).unwrap();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(Config::minimal(&dir), modules, Capabilities::default())
        .await
        .unwrap();
    if std::env::var("K_BUILD").is_err() {
        drop(state);
        return serve(app, &url).await;
    }
    let body = "متن نوشته. ".repeat(body_kb * 1024 / 20);
    let mut tx = state.pool.begin().await.unwrap();
    for n in 0..posts {
        let data = json!({"slug": format!("p{n}"), "title": format!("نوشته {n}"),
                          "body": format!("<!--excerpt: خلاصه {n} -->\n{body}"),
                          "published": true,
                          "published_at": format!("2026-{:02}-{:02}T08:00:00.000Z", 1 + n % 12, 1 + n % 28)});
        sqlx::query(
            "INSERT INTO site_post (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
        )
        .bind(format!("id{n}"))
        .bind(data.to_string())
        .execute(&mut *tx)
        .await
        .unwrap();
    }
    // A home page: a second language is ready only with it translated.
    let home = json!({"slug": "home", "title": "خانه", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "h1", "type": "text", "props": {"markdown": "سلام"}}]}]}});
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('home', ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
    )
    .bind(home.to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    let page = json!({"slug": "latest", "title": "تازه‌ها", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "news", "type": "posts", "props": {"count": 3}}]}]}});
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('latest', ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
    )
    .bind(page.to_string())
    .execute(&mut *tx)
    .await
    .unwrap();
    tx.commit().await.unwrap();

    // English switched on and ready: the site's name, the menu, the page
    // and two posts translated.
    let owner = Ctx::system(
        create_user(&state.pool, "owner", "k-blog-memory-pw", "admin")
            .await
            .unwrap(),
    );
    let run = |command: &'static str, input: serde_json::Value| {
        let state = state.clone();
        let owner = owner.clone();
        async move {
            state
                .commands
                .run(&owner, command, input)
                .await
                .unwrap_or_else(|e| panic!("{command}: {e:?}"))
        }
    };
    for (group, value) in [
        ("languages", json!({"base": "fa", "enabled": ["en"]})),
        (
            "site",
            json!({"name": "نمونه", "tagline": "", "primary_color": "#16235A", "show_tagline": true}),
        ),
        (
            "chrome",
            json!({"menu": [{"label": "وبلاگ", "href": "/blog"}]}),
        ),
    ] {
        run(
            "settings.update",
            json!({"group": group, "version": 0, "value": value}),
        )
        .await;
    }
    for (target, fields) in [
        (("settings", "site"), json!({"name": "Sample"})),
        (("settings", "chrome"), json!({"menu:/blog/label": "Blog"})),
        (
            ("page", "home"),
            json!({"title": "Home", "block:h1/markdown": "Hello"}),
        ),
        (("page", "latest"), json!({"title": "Latest"})),
        (
            ("post", "id1000"),
            json!({"title": "Post 1000", "body": "Text 1000"}),
        ),
        (
            ("post", "id1001"),
            json!({"title": "Post 1001", "body": "Text 1001"}),
        ),
    ] {
        run(
            "translation.set",
            json!({"target_type": target.0, "target_id": target.1, "lang": "en",
                   "fields": fields, "published": true}),
        )
        .await;
    }
    println!(
        "built {posts} posts of {body_kb} KB, English with 2, in {}",
        dir.display()
    );
}

async fn serve(app: axum::Router, url: &str) {
    let started = std::time::Instant::now();
    let res = app
        .oneshot(Request::get(url).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let html = res.into_body().collect().await.unwrap().to_bytes();
    println!(
        "url {url} status {status} html {} KB in {:?}",
        html.len() / 1024,
        started.elapsed()
    );
    assert!(status.is_success(), "{status}");
}
