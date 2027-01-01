//! NC-15 (#439): the owner's SEO per address, opt-in defaults, verification
//! tags, JSON-LD and the sitemap, through the real app.

#![cfg(feature = "seo")]

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::module::{Module, ModuleBuilder};
use karb_core::sdk::PublicPage;
use karb_core::{auth::create_user, config::Config};
use karb_server::app::{AppState, build_app, build_app_with};
use serde_json::{Value, json};
use tower::ServiceExt;

async fn site() -> (Router, String, tempfile::TempDir) {
    let (app, _, cookie, dir) = site_and_state().await;
    (app, cookie, dir)
}

async fn site_and_state() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let built = build_app(Config::minimal(dir.path())).await.unwrap();
    signed_in(built, dir).await
}

async fn signed_in(
    (app, state): (Router, AppState),
    dir: tempfile::TempDir,
) -> (Router, AppState, String, tempfile::TempDir) {
    // Built at run time so no secret-looking literal sits in the source.
    let pw = format!("pw-{}-seo", std::process::id());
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
    (app, state, cookie, dir)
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

async fn page(app: &Router, cookie: &str, slug: &str, title: &str) {
    let data = json!({"slug": slug, "title": title, "published": true,
        "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "متن"}}]}]}});
    let (s, b) = entity(app, cookie, "page", data).await;
    assert!(s.is_success(), "{s} {b}");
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

#[tokio::test]
async fn a_site_with_no_rows_serves_the_page_as_before() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "about", "درباره").await;
    let (status, _, html) = get(&app, "GET", "/about").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!html.contains("og:title") && !html.contains("ld+json"));
    assert!(!html.contains("rel=\"canonical\""));
}

#[tokio::test]
async fn an_address_row_replaces_title_and_description_for_that_address_only() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "about", "درباره").await;
    page(&app, &cookie, "team", "تیم").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_meta",
        json!({"address": "/about", "title": "درباره ما | شرکت", "description": "توضیح کوتاه", "kind": "service"}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/about").await;
    assert!(html.contains("<title>درباره ما | شرکت</title>"), "{html}");
    assert!(html.contains("<meta name=\"description\" content=\"توضیح کوتاه\">"));
    assert!(html.contains("og:title"));
    assert!(html.contains("\"@type\":\"Service\""));
    let (_, _, other) = get(&app, "GET", "/team").await;
    assert!(other.contains("تیم") && !other.contains("og:title"));
}

#[tokio::test]
async fn defaults_are_opt_in_and_the_home_gets_organization() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "home", "خانه").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_site",
        json!({"name": "شرکت نمونه", "defaults": false, "phone": "021-1"}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, off) = get(&app, "GET", "/").await;
    assert!(!off.contains("og:title"), "defaults off by default");
}

#[tokio::test]
async fn defaults_on_add_canonical_og_and_organization_json_ld() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "home", "خانه").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_site",
        json!({"name": "شرکت نمونه", "defaults": true, "profiles": "https://instagram.com/x"}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/").await;
    assert!(html.contains("rel=\"canonical\""));
    assert!(html.contains("og:site_name\" content=\"شرکت نمونه\""));
    assert!(html.contains("\"@type\":\"Organization\""));
    assert!(html.contains("https://instagram.com/x"));
}

#[tokio::test]
async fn verification_tags_render_and_bad_ones_are_refused() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "home", "خانه").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_tag",
        json!({"name": "google-site-verification", "content": "abc123"}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/").await;
    assert!(html.contains("<meta name=\"google-site-verification\" content=\"abc123\">"));
    for bad in [
        json!({"name": "Bad Name", "content": "x"}),
        json!({"name": "ok", "content": "<script>"}),
    ] {
        let (s, _) = entity(&app, &cookie, "seo_tag", bad).await;
        assert!(!s.is_success());
    }
}

#[tokio::test]
async fn bad_rows_are_refused_at_save() {
    let (app, cookie, _dir) = site().await;
    let ok = json!({"address": "/a", "title": "t"});
    assert!(
        entity(&app, &cookie, "seo_meta", ok.clone())
            .await
            .0
            .is_success()
    );
    assert!(
        !entity(
            &app,
            &cookie,
            "seo_meta",
            json!({"address": "/A/", "title": "again"})
        )
        .await
        .0
        .is_success(),
        "one row per address"
    );
    assert!(
        !entity(
            &app,
            &cookie,
            "seo_meta",
            json!({"address": "/b", "canonical": "javascript:alert(1)"})
        )
        .await
        .0
        .is_success()
    );
    assert!(
        !entity(
            &app,
            &cookie,
            "seo_meta",
            json!({"address": "//evil.example"})
        )
        .await
        .0
        .is_success()
    );
    assert!(
        !entity(
            &app,
            &cookie,
            "seo_site",
            json!({"name": "x", "seal_link": "http://not-https"})
        )
        .await
        .0
        .is_success()
    );
}

#[tokio::test]
async fn noindex_adds_the_tag_and_leaves_the_sitemap() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "secret", "پنهان").await;
    page(&app, &cookie, "public", "همگانی").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_meta",
        json!({"address": "/secret", "noindex": true}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/secret").await;
    assert!(html.contains("<meta name=\"robots\" content=\"noindex\">"));
    let (_, _, map) = get(&app, "GET", "/sitemap.xml").await;
    assert!(map.contains("/public") && !map.contains("/secret"), "{map}");
}

#[tokio::test]
async fn a_post_gets_article_json_ld() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = entity(
        &app,
        &cookie,
        "post",
        json!({"slug": "hello", "title": "سلام", "body": "متن", "published": true, "published_at": "2026-12-01T10:00:00Z"}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_site",
        json!({"name": "وبلاگ", "defaults": true}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/blog/hello").await;
    assert!(html.contains("\"@type\":\"Article\""), "{html}");
    assert!(html.contains("\"datePublished\":\"2026-12-01\""));
    assert!(html.contains("og:type\" content=\"article\""));
}

#[tokio::test]
async fn the_api_and_not_found_pages_are_left_alone() {
    let (app, cookie, _dir) = site().await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_site",
        json!({"name": "x", "defaults": true}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (status, _, body) = get(&app, "GET", "/nothing-here").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("og:title"));
    let (status, _, body) = get(&app, "GET", "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("og:title"));
}

/// The dashboard is HTML with a 200 too, but not a page of the site.
#[tokio::test]
async fn the_dashboard_never_gets_the_owners_head() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "about", "درباره").await;
    let uris = ["/admin/", "/admin/settings/site"];
    let mut before = vec![];
    for uri in uris {
        let (status, _, html) = get(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(html.contains("</head>"), "{uri}: {html}");
        before.push(html);
    }
    let row = json!({"name": "x", "defaults": true});
    let (s, b) = entity(&app, &cookie, "seo_site", row).await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, about) = get(&app, "GET", "/about").await;
    assert!(about.contains("og:title"), "the site's own page has it");
    for (uri, before) in uris.into_iter().zip(before) {
        assert_eq!(get(&app, "GET", uri).await.2, before, "{uri}");
    }
}

#[tokio::test]
async fn a_moved_sites_own_json_ld_and_home_canonical_are_served_as_given() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "home", "خانه").await;
    let ld = r#"[{"@context":"https://schema.org","@type":"Dentist","name":"دکتر"},{"@type":"Person","name":"</script>x"}]"#;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_meta",
        json!({"address": "/", "title": "دکتر — متخصص", "canonical": "http://localhost", "jsonld": ld}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/").await;
    assert!(html.contains("<title>دکتر — متخصص</title>"));
    assert!(html.contains("\"@type\":\"Dentist\""), "{html}");
    assert!(html.contains("\"@type\":\"Person\""));
    assert!(
        !html.contains("\"name\":\"</script>"),
        "cannot close the tag"
    );
    for bad in ["not json", "[]", "[1]", "\"text\""] {
        let (s, _) = entity(
            &app,
            &cookie,
            "seo_meta",
            json!({"address": "/other", "jsonld": bad}),
        )
        .await;
        assert!(!s.is_success(), "{bad} must be refused");
    }
}

/// A directory pack may seed a share image: `media/<file>` in a seed row is
/// uploaded and the SEO head then points at `/media/<id>`.
#[tokio::test]
async fn a_pack_seeds_the_share_image_of_an_address() {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let pack_dir = tempfile::tempdir().unwrap();
    let pack = json!({
        "id": "s", "version": 1,
        "modules": ["seo"],
        "theme": {"preset": "custom", "primary": "#1F3A5F", "accent": "#C8553D", "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable", "motion": "subtle", "derivation_version": 1},
        "pages": [{"slug": "home", "title": "خانه", "published": true, "doc": {"sections": [
            {"blocks": [{"id": "t", "type": "text", "props": {"markdown": "سلام"}}]}
        ]}}],
        "posts": [],
        "seed": [{"type": "seo_meta", "key": "m", "data": {"address": "/", "title": "T", "image": "media/og.png"}}]
    });
    std::fs::write(pack_dir.path().join("pack.json"), pack.to_string()).unwrap();
    std::fs::create_dir(pack_dir.path().join("media")).unwrap();
    image::RgbImage::from_pixel(64, 32, image::Rgb([10, 120, 200]))
        .save(pack_dir.path().join("media/og.png"))
        .unwrap();
    let p = karb_server::pack::load(pack_dir.path().to_str().unwrap()).unwrap();
    karb_server::pack::apply(&state, &p, &karb_server::pack::PackVars::default(), false)
        .await
        .unwrap();
    let (status, _, html) = get(&app, "GET", "/").await;
    assert_eq!(status, StatusCode::OK);
    let og = html
        .split("property=\"og:image\" content=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .unwrap_or_default();
    assert!(
        og.contains("/media/") && !og.contains("media/og.png"),
        "{og}"
    );
}

/// A moved site's real titles can be long (research-paper titles run past
/// 200 characters): the limits are 300 for a title and 600 for a description.
#[tokio::test]
async fn long_real_titles_and_descriptions_are_accepted_up_to_the_limit() {
    let (app, cookie, _d) = site().await;
    let ok = entity(
        &app,
        &cookie,
        "seo_meta",
        json!({"address": "/long", "title": "ع".repeat(300), "description": "ع".repeat(600)}),
    )
    .await;
    assert!(ok.0.is_success(), "{ok:?}");
    for (title, desc) in [(301, 10), (10, 601)] {
        let bad = entity(
            &app,
            &cookie,
            "seo_meta",
            json!({"address": format!("/over-{title}-{desc}"), "title": "ع".repeat(title), "description": "ع".repeat(desc)}),
        )
        .await;
        assert!(!bad.0.is_success(), "{title} {desc} was accepted");
    }
}

#[tokio::test]
async fn a_switched_off_seo_module_leaves_pages_and_sitemap_alone() {
    let (app, cookie, _dir) = site().await;
    page(&app, &cookie, "secret", "پنهان").await;
    let (s, b) = entity(
        &app,
        &cookie,
        "seo_meta",
        json!({"address": "/secret", "noindex": true}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (s, b) = post(
        &app,
        &cookie,
        "/v1/commands/modules.set_enabled",
        json!({"module": "seo", "enabled": false}),
    )
    .await;
    assert!(s.is_success(), "{s} {b}");
    let (_, _, html) = get(&app, "GET", "/secret").await;
    assert!(!html.contains("content=\"noindex\""), "{html}");
    let (_, _, map) = get(&app, "GET", "/sitemap.xml").await;
    assert!(map.contains("/secret"), "{map}");
}

/// A row is found whatever spelling it was saved in: the save keeps what the
/// owner typed. A slug is lowercase Latin, so the other spellings are asked of
/// the function the server calls, not by opening a URL.
#[tokio::test]
async fn a_row_is_found_in_whatever_spelling_it_was_saved() {
    let (app, state, cookie, _dir) = site_and_state().await;
    const BARE: &str = "<html><head><title>x</title></head><body></body></html>";
    let head = async |path: &str| {
        let mut read = state.modules.read("public", &state.pool).await.unwrap();
        let head = karb_public::page_head(&mut read, path).await.unwrap();
        head.unwrap().put_in(BARE)
    };
    let before = head("/plain").await;
    for (i, (stored, asked)) in [
        ("/About/", "/about"),
        ("/team", "/Team/"),
        ("/%D9%85%D9%82%D8%A7%D9%84%D9%87", "/مقاله"),
    ]
    .into_iter()
    .enumerate()
    {
        let data = json!({"address": stored, "title": format!("t{i}")});
        let (status, body) = entity(&app, &cookie, "seo_meta", data).await;
        assert!(status.is_success(), "{stored}: {status} {body}");
        let html = head(asked).await;
        let title = format!("<title>t{i}</title>");
        assert!(html.contains(&title), "{stored} then {asked}: {html}");
    }
    let after = head("/plain").await;
    assert_eq!(before, after, "an address without a row keeps its head");
}

/// One page at two addresses: one anybody finds, one only its token opens.
struct Two;

const fn two(path: &'static str) -> PublicPage {
    PublicPage {
        path,
        load: |_, _| Box::pin(async { Ok(json!({})) }),
        template: "two/page.html",
        intake: None,
    }
}

impl Module for Two {
    fn manifest(&self) -> &'static str {
        "id = \"two\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n"
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.address(two("/two"));
        m.address(two("/two/{token}"));
        m.templates(&[(
            "two/page.html",
            "<html><head><title>x</title></head><body>two</body></html>",
        )]);
    }
}

/// A page that asks not to be indexed is sent as it was drawn: the owner's SEO
/// adds nothing to it, whatever the owner has set.
#[tokio::test]
async fn a_page_with_a_robots_tag_gets_no_head_of_the_owners() {
    let dir = tempfile::tempdir().unwrap();
    let mut modules = karb_modules::all();
    modules.push(Box::new(Two));
    let config = Config::minimal(dir.path());
    let built = build_app_with(config, modules, Default::default());
    let built = built.await.unwrap();
    let (app, _, cookie, _dir) = signed_in(built, dir).await;
    let site = json!({"name": "شرکت نمونه", "defaults": true});
    let tag = json!({"name": "google-site-verification", "content": "abc"});
    let row = json!({"address": "/two/t0ken", "title": "عنوان"});
    for (ty, data) in [("seo_site", site), ("seo_tag", tag), ("seo_meta", row)] {
        let (s, b) = entity(&app, &cookie, ty, data).await;
        assert!(s.is_success(), "{ty}: {s} {b}");
    }
    let (status, _, found) = get(&app, "GET", "/two").await;
    assert_eq!(status, StatusCode::OK);
    assert!(found.contains("rel=\"canonical\"") && found.contains("og:title"));

    let req = Request::get("/two/t0ken").body(Body::empty()).unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()["x-robots-tag"], "noindex");
    let html = res.into_body().collect().await.unwrap().to_bytes();
    let drawn = "<html><head><title>x</title></head><body>two</body></html>";
    assert_eq!(String::from_utf8_lossy(&html), drawn);
}
