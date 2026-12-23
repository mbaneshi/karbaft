use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn setup() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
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
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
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
    (app, state, cookie, dir)
}

async fn create(app: &Router, cookie: &str, type_: &str, data: Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/v1/entities/{type_}"))
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": data}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(
        status.is_success(),
        "create {type_}: {status} {}",
        String::from_utf8_lossy(&body)
    );
}

async fn get(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn page(slug: &str, published: bool, blocks: Value) -> Value {
    json!({"slug": slug, "title": format!("صفحه {slug}"), "published": published,
           "doc": {"sections": [{"blocks": blocks}]}})
}

fn hero(id: &str, title: &str) -> Value {
    json!({"id": id, "type": "hero", "props": {"title": title}})
}

fn post(slug: &str, at: Option<&str>) -> Value {
    json!({"slug": slug, "title": format!("نوشته {slug}"), "body": "متن", "published": true,
           "published_at": at})
}

#[tokio::test]
async fn home_page_renders_blocks() {
    let (app, _s, c, _d) = setup().await;
    create(
        &app,
        &c,
        "page",
        page("home", true, json!([hero("h1", "دفتر مهندسی نقشه‌برداری")])),
    )
    .await;
    let (status, body) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("دفتر مهندسی نقشه‌برداری"));
    // The derived tokens of the default theme (Orosi): its exact primary is
    // the inverse fill.
    assert!(body.contains("--color-surface-inverse:#16235a;"));
    assert!(body.contains("prefers-color-scheme: dark"));
    assert!(!body.contains("--primary:"));
}

#[tokio::test]
async fn slug_page_renders_and_unpublished_is_404() {
    let (app, _s, c, _d) = setup().await;
    create(
        &app,
        &c,
        "page",
        page("about", true, json!([hero("a", "درباره")])),
    )
    .await;
    create(
        &app,
        &c,
        "page",
        page("draft", false, json!([hero("a", "پیش‌نویس")])),
    )
    .await;
    let (status, body) = get(&app, "/about").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("درباره"));
    let (status, body) = get(&app, "/draft").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("پیش‌نویس"));
}

#[tokio::test]
async fn unknown_slug_is_404_persian() {
    let (app, _s, _c, _d) = setup().await;
    let (status, body) = get(&app, "/nope").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.contains("صفحه پیدا نشد"));
}

#[tokio::test]
async fn bad_block_is_skipped_not_500() {
    let (app, state, _c, _d) = setup().await;
    let data = page(
        "mixed",
        true,
        json!([
            {"id": "x", "type": "nope", "props": {}},
            {"id": "y", "type": "hero", "props": {"title": 5}},
            hero("z", "عنوان سالم")
        ]),
    );
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES ('p1', ?, 1, 'mixed', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(data.to_string())
    .execute(&state.pool)
    .await
    .unwrap();
    let (status, body) = get(&app, "/mixed").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("عنوان سالم"));
}

#[tokio::test]
async fn markdown_escapes_html() {
    let (app, _s, c, _d) = setup().await;
    let t = json!({"id": "t", "type": "text", "props": {"markdown": "<script>alert(1)</script>\n\nسلام **دنیا**"}});
    create(&app, &c, "page", page("md", true, json!([t]))).await;
    let (status, body) = get(&app, "/md").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("<script>"));
    assert!(body.contains("<strong>دنیا</strong>"));
}

#[tokio::test]
async fn zwnj_survives_render() {
    let (app, _s, c, _d) = setup().await;
    let t = json!({"id": "t", "type": "text", "props": {"markdown": "می‌خواهم"}});
    create(&app, &c, "page", page("zw", true, json!([t]))).await;
    let (_, body) = get(&app, "/zw").await;
    assert!(body.contains("می‌خواهم"));
}

#[tokio::test]
async fn form_block_has_default_label_honeypot_and_sent_state() {
    let (app, _s, c, _d) = setup().await;
    let f = json!({"id": "f1", "type": "form", "props": {"target": "lead"}});
    create(&app, &c, "page", page("contact", true, json!([f]))).await;
    let (_, body) = get(&app, "/contact").await;
    assert!(body.contains(r#"action="/f/contact/f1""#));
    assert!(body.contains(r#"id="f1""#));
    assert!(body.contains(">ارسال<"));
    assert!(body.contains(r#"name="website""#) && body.contains(r#"tabindex="-1""#));
    let (_, sent) = get(&app, "/contact?sent=1").await;
    assert!(sent.contains("پیام شما رسید؛ به‌زودی تماس می‌گیریم."));
    assert!(!sent.contains("<form"));
}

#[tokio::test]
async fn blog_lists_newest_first_and_tolerates_bad_dates() {
    let (app, _s, c, _d) = setup().await;
    create(&app, &c, "post", post("old", Some("2026-01-01T10:00:00Z"))).await;
    create(&app, &c, "post", post("new", Some("2026-06-01T10:00:00Z"))).await;
    create(&app, &c, "post", post("nodate", None)).await;
    create(&app, &c, "post", post("junk", Some("not a date"))).await;
    let (status, body) = get(&app, "/blog").await;
    assert_eq!(status, StatusCode::OK);
    let pos = |s: &str| body.find(&format!("/blog/{s}\"")).unwrap();
    assert!(pos("new") < pos("old"));
    assert!(pos("old") < pos("nodate") && pos("old") < pos("junk"));
    let (status, body) = get(&app, "/blog/new").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("نوشته new"));
    assert_eq!(get(&app, "/blog/missing").await.0, StatusCode::NOT_FOUND);
}

async fn insert_page_row(state: &AppState, id: &str, data: Value) {
    sqlx::query(
        "INSERT INTO site_page (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 1, 'x', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .bind(id)
    .bind(data.to_string())
    .execute(&state.pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn javascript_cta_href_is_rejected_by_api() {
    let (app, _s, c, _d) = setup().await;
    let h = json!({"id": "h", "type": "hero",
        "props": {"title": "x", "cta_label": "go", "cta_href": "javascript:alert(1)"}});
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
                .header(header::COOKIE, &c)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"data": page("evil", true, json!([h]))}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn stored_javascript_cta_href_is_not_rendered() {
    let (app, state, _c, _d) = setup().await;
    let h = json!({"id": "h", "type": "hero",
        "props": {"title": "عنوان", "cta_label": "برو", "cta_href": "javascript:alert(1)"}});
    insert_page_row(&state, "p2", page("evil", true, json!([h]))).await;
    let (status, body) = get(&app, "/evil").await;
    assert_eq!(status, StatusCode::OK);
    // The render-time schema check now drops the whole block; either way the
    // script URL never reaches the page.
    assert!(!body.contains("javascript"));
}

#[tokio::test]
async fn malformed_block_shape_is_skipped_not_500() {
    let (app, state, _c, _d) = setup().await;
    let data = page(
        "shape",
        true,
        json!([{"type": 5}, {"type": "hero"}, hero("z", "عنوان سالم")]),
    );
    insert_page_row(&state, "p3", data).await;
    let (status, body) = get(&app, "/shape").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("عنوان سالم"));
}

async fn get_typed(app: &Router, uri: &str) -> (StatusCode, String, String) {
    let res = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = res.status();
    let ctype = res
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_owned())
        .unwrap_or_default();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, ctype, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn sitemap_lists_published_pages_and_posts_only() {
    let (app, _state, cookie, _dir) = setup().await;
    let doc = json!({"sections": []});
    for (slug, published) in [
        ("home", true),
        ("services", true),
        ("about-us", true),
        ("secret", false),
    ] {
        create(
            &app,
            &cookie,
            "page",
            json!({"slug": slug, "title": slug, "published": published, "doc": doc}),
        )
        .await;
    }
    create(
        &app,
        &cookie,
        "post",
        json!({"slug": "hello", "title": "سلام", "body": "x",
        "published": true, "published_at": "2026-12-01"}),
    )
    .await;
    create(
        &app,
        &cookie,
        "post",
        json!({"slug": "draft-post", "title": "پیش‌نویس", "body": "x",
        "published": false}),
    )
    .await;

    let (status, ctype, xml) = get_typed(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    assert!(ctype.starts_with("application/xml"), "{ctype}");
    assert!(
        xml.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#),
        "{xml}"
    );
    assert!(xml.contains(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#));
    for loc in [
        "http://127.0.0.1/",
        "http://127.0.0.1/services",
        "http://127.0.0.1/about-us",
        "http://127.0.0.1/blog",
        "http://127.0.0.1/blog/hello",
    ] {
        assert!(
            xml.contains(&format!("<loc>{loc}</loc>")),
            "missing {loc}: {xml}"
        );
    }
    for absent in ["secret", "draft-post", "/home<"] {
        assert!(!xml.contains(absent), "{absent} must not be listed: {xml}");
    }
    assert_eq!(xml.matches("<url>").count(), 5);
    assert_eq!(xml.matches("<lastmod>").count(), 5, "{xml}");
}

#[tokio::test]
async fn robots_txt_points_to_the_sitemap_and_hides_private_paths() {
    let (app, _state, _cookie, _dir) = setup().await;
    let (status, ctype, body) = get_typed(&app, "/robots.txt").await;
    assert_eq!(status, StatusCode::OK);
    assert!(ctype.starts_with("text/plain"), "{ctype}");
    for line in [
        "User-agent: *",
        "Disallow: /admin",
        "Disallow: /v1/",
        "Disallow: /f/",
        "Sitemap: http://127.0.0.1/sitemap.xml",
    ] {
        assert!(body.lines().any(|l| l == line), "missing {line:?}: {body}");
    }
}

#[tokio::test]
async fn menu_lists_published_pages_and_footer_links_privacy_and_sign_in() {
    let (app, _s, c, _d) = setup().await;
    for (slug, published) in [
        ("home", true),
        ("about", true),
        ("privacy", true),
        ("draft", false),
    ] {
        create(
            &app,
            &c,
            "page",
            page(slug, published, json!([hero("a", "x")])),
        )
        .await;
    }
    // The blog joins the automatic menu once it has a published post (#188).
    create(&app, &c, "post", post("first", Some("2026-01-01"))).await;
    let (_, body) = get(&app, "/").await;
    let nav = &body[body.find("<nav").unwrap()..body.find("</nav>").unwrap()];
    assert!(nav.contains(r#"href="/about""#), "{nav}");
    assert!(nav.contains(r#"href="/blog""#), "{nav}");
    assert!(!nav.contains(r#"href="/draft""#), "{nav}");
    assert!(!nav.contains(r#"href="/home""#), "{nav}");
    assert!(!nav.contains(r#"href="/privacy""#), "{nav}");
    let footer = &body[body.find("<footer").unwrap()..body.find("</footer>").unwrap()];
    assert!(footer.contains(r#"href="/privacy""#), "{footer}");
    assert!(footer.contains(r#"href="/admin/""#), "{footer}");
    assert!(body.contains(r#"rel="preload" href="/static/vazirmatn.woff2""#));
}

/// A fresh site holds its privacy notice as a draft until the owner has read
/// it. Until then nothing links it, so no visitor lands on "not found"; the
/// link appears with the page.
#[tokio::test]
async fn the_privacy_notice_is_linked_only_once_it_is_published() {
    let (app, _s, c, _d) = setup().await;
    create(
        &app,
        &c,
        "page",
        page("home", true, json!([hero("a", "x")])),
    )
    .await;
    create(
        &app,
        &c,
        "page",
        page("privacy", false, json!([hero("p", "x")])),
    )
    .await;
    let (status, _) = get(&app, "/privacy").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for path in ["/", "/no-such-page"] {
        let (_, body) = get(&app, path).await;
        assert!(!body.contains(r#"href="/privacy""#), "{path}");
        assert!(body.contains(r#"href="/admin/""#), "{path}");
    }
}

#[tokio::test]
async fn static_files_are_cached_and_revalidated() {
    let (app, _s, _c, _d) = setup().await;
    let res = app
        .clone()
        .oneshot(
            Request::get("/static/vazirmatn.woff2")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers()[header::CACHE_CONTROL],
        "public, max-age=86400"
    );
    let etag = res.headers()[header::ETAG].to_str().unwrap().to_owned();
    assert!(etag.starts_with('"') && etag.ends_with('"'), "{etag}");
    let res = app
        .clone()
        .oneshot(
            Request::get("/static/vazirmatn.woff2")
                .header(header::IF_NONE_MATCH, &etag)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_MODIFIED);
    assert!(
        res.into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .is_empty()
    );
}

// --- #188: anchors on blocks, the site's own logo -------------------------

/// A one-page site's menu links to `/#services`: every block's outer element
/// must carry the block's id, or the link leads nowhere.
#[tokio::test]
async fn a_block_is_an_anchor_by_its_id() {
    let (app, _s, c, _d) = setup().await;
    create(
        &app,
        &c,
        "page",
        page("home", true, json!([hero("services", "خدمات ما")])),
    )
    .await;
    let (status, body) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains(r#"<div id="services" class="block hero"#),
        "the hero's outer element is the anchor"
    );
}

/// Every page block template anchors its outer element, so a new block type
/// cannot forget it. (The header and footer are site chrome, not page blocks.)
#[test]
fn every_block_template_anchors_its_outer_element() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/default/blocks");
    let mut checked = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if name == "header.html" || name == "footer.html" {
            continue;
        }
        let src = std::fs::read_to_string(&path).unwrap();
        let outer = src.matches(r#" class="block"#).count();
        let anchored = src.matches(r#" id="{{ block.id }}" class="block"#).count();
        assert!(outer > 0, "{name}: no outer `block` element found");
        assert_eq!(
            outer, anchored,
            "{name}: every outer element carries the block id"
        );
        checked += 1;
    }
    assert!(checked >= 15, "checked {checked} block templates");
}

async fn set_site(app: &Router, cookie: &str, key: &str, value: Value) {
    let res = app
        .clone()
        .oneshot(
            Request::get("/v1/settings/site")
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let got: Value =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let mut site = got["value"].clone();
    site[key] = value;
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/v1/settings/site")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"value": site, "version": got["version"]}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "set site.{key}");
}

/// The public site reads the `site` settings from a copy that a background
/// task refreshes after a change (`live.rs`), so the first page after a
/// change may still show the old value: ask again until the new one shows.
async fn page_eventually_contains(app: &Router, uri: &str, needle: &str) -> String {
    for _ in 0..100 {
        let (_, body) = get(app, uri).await;
        if body.contains(needle) {
            return body;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    panic!("{uri} never showed {needle:?}");
}

/// The header and footer show the site's own logo once one is set; until
/// then they show the site's name alone, never a picture that is not the
/// site's.
#[tokio::test]
async fn the_brand_shows_the_sites_own_logo() {
    let (app, _s, c, _d) = setup().await;
    let builtin = r#"<img class="brand-mark" src="/admin/favicon.svg""#;
    let own = r#"<img class="brand-mark brand-logo" src="/media/logo-1?w=240""#;

    let (_, body) = get(&app, "/blog").await;
    assert!(!body.contains(builtin), "no picture before a logo is set");
    assert!(!body.contains("brand-logo\" src"));
    assert_eq!(
        body.matches(r#"<a class="brand" href="/">سایت من</a>"#)
            .count(),
        2,
        "header and footer, the name alone"
    );

    set_site(&app, &c, "logo_file", json!("logo-1")).await;
    let body = page_eventually_contains(&app, "/blog", own).await;
    assert_eq!(
        body.matches(own).count(),
        2,
        "header and footer, the site's logo"
    );
    assert!(!body.contains(builtin));
}
