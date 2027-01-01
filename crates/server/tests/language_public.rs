//! The public site in more than one language (language layer, slice 2a).
//!
//! `persian_site_renders_unchanged` is the guard for the whole slice: a site
//! that never turns a second language on must render byte for byte as before.
//! Refresh the golden files deliberately with `UPDATE_GOLDEN=1`.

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

/// A Persian site with a `home` and an `about` page, signed in as an admin.
/// Returns the router, the state, the admin cookie and the data directory.
/// An empty site and its admin's session cookie.
async fn empty_site() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let (app, state) = build_app(config).await.unwrap();
    let pw = format!(
        "pw-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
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

async fn persian_site() -> (Router, AppState, String, tempfile::TempDir) {
    let (app, state, cookie, dir) = empty_site().await;
    create_page(
        &app,
        &cookie,
        "home",
        "خانه",
        json!([
            {"id": "h1", "type": "hero", "props": {"title": "دفتر مهندسی نقشه‌برداری", "subtitle": "دقت در هر متر"}},
            {"id": "t1", "type": "text", "props": {"markdown": "سلام **دنیا**"}}
        ]),
    )
    .await;
    create_page(
        &app,
        &cookie,
        "about",
        "درباره",
        json!([{"id": "t2", "type": "text", "props": {"markdown": "درباره ما"}}]),
    )
    .await;
    (app, state, cookie, dir)
}

async fn create_page(app: &Router, cookie: &str, slug: &str, title: &str, blocks: Value) {
    let data = json!({"slug": slug, "title": title, "published": true,
                      "doc": {"sections": [{"blocks": blocks}]}});
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/page")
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
        "create page {slug}: {status} {}",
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

fn golden(name: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{name}.html",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(body, want, "{name} changed; refresh only on purpose");
}

#[tokio::test]
async fn persian_site_renders_unchanged() {
    let (app, _state, _cookie, _dir) = persian_site().await;
    let (status, home) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    golden("home", &home);
    let (status, about) = get(&app, "/about").await;
    assert_eq!(status, StatusCode::OK);
    golden("page", &about);
    let (status, missing) = get(&app, "/no-such-page").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    golden("not_found", &missing);
}

fn owner_ctx() -> karb_core::ctx::Ctx {
    karb_core::ctx::Ctx::system(karb_core::auth::Actor {
        sub: "owner-1".into(),
        username: "owner".into(),
        perms: vec!["*:*".into()],
        kind: karb_core::auth::ActorKind::Human,
    })
}

async fn run(state: &AppState, command: &str, input: Value) -> Value {
    state
        .commands
        .run(&owner_ctx(), command, input)
        .await
        .unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

async fn page_id(state: &AppState, slug: &str) -> String {
    sqlx::query_scalar("SELECT id FROM site_page WHERE json_extract(data, '$.slug') = ?")
        .bind(slug)
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn translate(state: &AppState, target: (&str, &str), fields: Value, published: bool) {
    translate_in(state, "en", target, fields, published).await;
}

async fn translate_in(
    state: &AppState,
    lang: &str,
    target: (&str, &str),
    fields: Value,
    published: bool,
) {
    run(
        state,
        "translation.set",
        json!({"target_type": target.0, "target_id": target.1, "lang": lang,
               "fields": fields, "published": published}),
    )
    .await;
}

/// Switches English on and saves the site name and the menu (untranslated).
async fn prepare_settings(state: &AppState) {
    run(
        state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرزانیکا", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    run(
        state,
        "settings.update",
        json!({"group": "chrome", "version": 0, "value": {"menu": [
            {"label": "خانه", "href": "/"}, {"label": "درباره", "href": "/about"}]}}),
    )
    .await;
}

/// [`prepare_settings`], then translates the site name, the menu and both pages.
async fn enable_english(state: &AppState) {
    prepare_settings(state).await;
    translate(
        state,
        ("settings", "site"),
        json!({"name": "Farzanica"}),
        true,
    )
    .await;
    translate(
        state,
        ("settings", "chrome"),
        json!({"menu://label": "Home", "menu:/about/label": "About"}),
        true,
    )
    .await;
    let home = page_id(state, "home").await;
    translate(
        state,
        ("page", &home),
        json!({"title": "Home", "block:h1/title": "Land surveying office",
               "block:h1/subtitle": "Accuracy in every metre",
               "block:t1/markdown": "Read [about us](/about) first"}),
        true,
    )
    .await;
    let about = page_id(state, "about").await;
    translate(
        state,
        ("page", &about),
        json!({"title": "About", "block:t2/markdown": "About us"}),
        true,
    )
    .await;
}

#[tokio::test]
async fn english_home_is_served_ltr_with_a_switcher() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (status, body) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains(r#"<html lang="en" dir="ltr">"#), "{body}");
    assert!(body.contains("Land surveying office"));
    assert!(body.contains("Farzanica"));
    assert!(
        body.contains(r#"href="/" hreflang="fa""#),
        "a link back to Persian: {}",
        &body[body.find("<body").unwrap_or(0)..]
    );
    assert!(!body.contains("/ar"), "no link to a language that is off");
    let (status, fa) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        fa.contains(r#"href="/en" hreflang="en""#),
        "Persian page links to English"
    );
    assert!(fa.contains(r#"<html lang="fa" dir="rtl">"#));
}

#[tokio::test]
async fn a_language_that_is_not_complete_is_404_and_unlisted() {
    let (app, state, _c, _d) = persian_site().await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    let (status, _) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, fa) = get(&app, "/").await;
    assert!(
        !fa.contains("hreflang"),
        "no switcher while English is not ready"
    );
}

#[tokio::test]
async fn internal_links_keep_the_language() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (_, body) = get(&app, "/en").await;
    assert!(
        body.contains(r#"href="/en/about""#),
        "markdown link: {body}"
    );
    assert!(
        body.contains(r#"<a href="/en/about">About</a>"#),
        "menu link"
    );
    let (status, about) = get(&app, "/en/about").await;
    assert_eq!(status, StatusCode::OK);
    assert!(about.contains("About us"));
}

#[tokio::test]
async fn markdown_in_a_translation_is_sanitised() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let about = page_id(&state, "about").await;
    translate(
        &state,
        ("page", &about),
        json!({"block:t2/markdown": "<script>alert(1)</script>\n\nHello"}),
        true,
    )
    .await;
    let (_, body) = get(&app, "/en/about").await;
    assert!(!body.contains("<script>alert(1)"));
    assert!(body.contains("Hello"));
}

#[tokio::test]
async fn a_slug_named_like_a_language_is_refused() {
    let (app, _state, cookie, _d) = persian_site().await;
    for slug in ["en", "ar", "fa"] {
        let data = json!({"slug": slug, "title": "x", "published": true,
                          "doc": {"sections": [{"blocks": []}]}});
        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/entities/page")
                    .header(header::COOKIE, &cookie)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"data": data}).to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(res.status().is_client_error(), "{slug}: {}", res.status());
    }
}

fn abs(state: &AppState, path: &str) -> String {
    state.config.base_url.join(path).unwrap().to_string()
}

#[tokio::test]
async fn head_has_hreflang_for_available_languages() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (_, fa) = get(&app, "/about").await;
    let fa_url = abs(&state, "about");
    let en_url = abs(&state, "en/about");
    assert!(
        fa.contains(&format!(r#"<link rel="canonical" href="{fa_url}">"#)),
        "{fa}"
    );
    assert!(fa.contains(&format!(r#"hreflang="fa" href="{fa_url}""#)));
    assert!(fa.contains(&format!(r#"hreflang="en" href="{en_url}""#)));
    assert!(fa.contains(&format!(r#"hreflang="x-default" href="{fa_url}""#)));
    let (_, en) = get(&app, "/en/about").await;
    assert!(en.contains(&format!(r#"<link rel="canonical" href="{en_url}">"#)));
    assert!(en.contains(&format!(r#"hreflang="x-default" href="{fa_url}""#)));
}

#[tokio::test]
async fn persian_only_site_has_no_hreflang() {
    let (app, _state, _c, _d) = persian_site().await;
    let (_, body) = get(&app, "/about").await;
    assert!(!body.contains("hreflang"));
    assert!(!body.contains("canonical"));
}

#[tokio::test]
async fn sitemap_lists_each_available_language_once() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (_, xml) = get(&app, "/sitemap.xml").await;
    for path in ["", "about", "en", "en/about"] {
        let loc = format!("<loc>{}</loc>", abs(&state, path));
        assert_eq!(xml.matches(&loc).count(), 1, "{path}: {xml}");
    }
}

#[tokio::test]
async fn a_language_switched_off_redirects_to_the_base_page() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 1, "value": {"base": "fa", "enabled": []}}),
    )
    .await;
    let res = app
        .clone()
        .oneshot(Request::get("/en/about").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::MOVED_PERMANENTLY);
    assert_eq!(res.headers()[header::LOCATION], "/about");
    let (_, fa) = get(&app, "/about").await;
    assert!(!fa.contains(r#"hreflang="en""#));
    let res = app
        .oneshot(Request::get("/en").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.headers()[header::LOCATION], "/");
}

fn import_file() -> String {
    json!([
        {"target": "settings:site", "lang": "en", "published": true,
         "fields": {"name": "Farzanica"}},
        {"target": "settings:chrome", "lang": "en", "published": true,
         "fields": {"menu://label": "Home", "menu:/about/label": "About"}},
        {"target": "page:home", "lang": "en", "published": true,
         "fields": {"title": "Home", "block:h1/title": "Land surveying office",
                    "block:h1/subtitle": "Accuracy", "block:t1/markdown": "Hello"}},
        {"target": "page:about", "lang": "en", "published": true,
         "fields": {"title": "About", "block:t2/markdown": "About us"}}
    ])
    .to_string()
}

async fn translation_rows(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM translation")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn set_events(state: &AppState) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM event_log WHERE event = 'translation.set'")
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn import_applies_and_is_idempotent() {
    let (app, state, _c, _d) = persian_site().await;
    prepare_settings(&state).await;
    let ctx = owner_ctx();
    let first = karb_server::translations_import::run(&state, &ctx, &import_file(), false)
        .await
        .unwrap();
    assert_eq!((first.changed, first.unchanged), (4, 0));
    let (status, body) = get(&app, "/en/about").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("About us"));
    let before = set_events(&state).await;
    let again = karb_server::translations_import::run(&state, &ctx, &import_file(), false)
        .await
        .unwrap();
    assert_eq!((again.changed, again.unchanged), (0, 4));
    assert_eq!(
        set_events(&state).await,
        before,
        "a second run writes nothing"
    );
}

#[tokio::test]
async fn dry_run_writes_nothing() {
    let (_app, state, _c, _d) = persian_site().await;
    prepare_settings(&state).await;
    let r = karb_server::translations_import::run(&state, &owner_ctx(), &import_file(), true)
        .await
        .unwrap();
    assert_eq!(r.changed, 4);
    assert_eq!(translation_rows(&state).await, 0);
}

#[tokio::test]
async fn import_reports_every_bad_row_before_writing() {
    let (_app, state, _c, _d) = persian_site().await;
    prepare_settings(&state).await;
    let mut rows: Vec<Value> = serde_json::from_str(&import_file()).unwrap();
    rows.push(
        json!({"target": "page:no-such-page", "lang": "en", "published": false,
                     "fields": {"title": "x"}}),
    );
    rows.push(
        json!({"target": "page:home", "lang": "en", "published": false,
                     "fields": {"block:nope/title": "x"}}),
    );
    let file = Value::Array(rows).to_string();
    let err = karb_server::translations_import::run(&state, &owner_ctx(), &file, false)
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("row 5") && err.contains("row 6"), "{err}");
    assert_eq!(translation_rows(&state).await, 0, "nothing applied");
}

async fn status_and_location(
    app: &Router,
    method: &str,
    uri: &str,
) -> (StatusCode, Option<String>) {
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
    let loc = res
        .headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_owned());
    (res.status(), loc)
}

#[tokio::test]
async fn bilingual_site_survives_concurrent_page_requests() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let mut set = tokio::task::JoinSet::new();
    for i in 0..32 {
        let app = app.clone();
        let uri = if i % 2 == 0 { "/about" } else { "/en/about" };
        set.spawn(async move { get(&app, uri).await.0 });
    }
    let all = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut v = vec![];
        while let Some(r) = set.join_next().await {
            v.push(r.unwrap());
        }
        v
    })
    .await
    .expect("32 requests finish in 10 s (no pool starvation)");
    assert!(all.iter().all(|s| *s == StatusCode::OK), "{all:?}");
}

#[tokio::test]
async fn a_retired_language_never_redirects_off_the_site() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 1, "value": {"base": "fa", "enabled": []}}),
    )
    .await;
    for uri in ["/en/%2Fevil.example", "/en/%5Cevil.example", "/en/x%0Ay"] {
        let (status, loc) = status_and_location(&app, "GET", uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}: {loc:?}");
    }
}

#[tokio::test]
async fn a_made_up_address_never_reaches_a_switcher_link() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    for uri in ["/en/%2Fevil.example", "/en/https:%2F%2Fevil.example"] {
        let (_, body) = get(&app, uri).await;
        assert!(!body.contains("evil.example"), "{uri}: {body}");
    }
}

#[tokio::test]
async fn non_page_routes_do_not_claim_the_home_page_as_canonical() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    for uri in ["/blog", "/no-such-page", "/en/no-such-page"] {
        let (_, body) = get(&app, uri).await;
        assert!(!body.contains("canonical"), "{uri}");
        assert!(!body.contains(r#"<link rel="alternate""#), "{uri}");
    }
}

#[tokio::test]
async fn a_page_without_a_translation_goes_to_the_base_page_not_a_404() {
    let (app, state, cookie, _d) = persian_site().await;
    create_page(
        &app,
        &cookie,
        "extra",
        "اضافه",
        json!([{"id": "t9", "type": "text", "props": {"markdown": "متن"}}]),
    )
    .await;
    enable_english(&state).await;
    let (status, loc) = status_and_location(&app, "GET", "/en/extra").await;
    assert_eq!(
        (status, loc.as_deref()),
        (StatusCode::FOUND, Some("/extra"))
    );
    let (status, _) = get(&app, "/en/zzz").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, body) = get(&app, "/extra").await;
    assert!(
        !body.contains(r#"<link rel="alternate" hreflang="en""#),
        "hreflang names only languages the page has"
    );
}

#[tokio::test]
async fn english_pages_link_to_english_pages() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (_, body) = get(&app, "/en").await;
    assert!(body.contains(r#"<a class="brand" href="/en">"#), "{body}");
    let (_, nf) = get(&app, "/en/zzz").await;
    assert!(
        nf.contains(r#"<a href="/en">Back to the home page</a>"#),
        "{nf}"
    );
}

#[tokio::test]
async fn the_automatic_menu_of_a_second_language_lists_translated_pages() {
    let (app, state, _c, _d) = persian_site().await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرزانیکا", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    translate(
        &state,
        ("settings", "site"),
        json!({"name": "Farzanica"}),
        true,
    )
    .await;
    translate(&state, ("settings", "chrome"), json!({}), true).await;
    let home = page_id(&state, "home").await;
    translate(&state, ("page", &home),
        json!({"title": "Home", "block:h1/title": "H", "block:h1/subtitle": "S", "block:t1/markdown": "x"}), true).await;
    let about = page_id(&state, "about").await;
    translate(
        &state,
        ("page", &about),
        json!({"title": "About", "block:t2/markdown": "y"}),
        true,
    )
    .await;
    let (_, body) = get(&app, "/en").await;
    assert!(body.contains(r#"<a href="/en/about">About</a>"#), "{body}");
    assert!(
        !body.contains("درباره"),
        "no Persian title in the English menu"
    );
}

#[tokio::test]
async fn editing_the_persian_chrome_does_not_take_english_down() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    run(
        &state,
        "settings.update",
        json!({"group": "chrome", "version": 1, "value": {"footer_note": "یادداشت",
               "menu": [{"label": "خانه", "href": "/"}, {"label": "درباره", "href": "/about"}]}}),
    )
    .await;
    let (status, _) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn an_existing_page_named_en_still_serves_when_no_language_claims_it() {
    let (app, state, _c, _d) = persian_site().await;
    let data = json!({"slug": "en", "title": "انگلیسی", "published": true,
        "doc": {"sections": [{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "قدیمی"}}]}]}});
    sqlx::query("INSERT INTO site_page (id, data, version, search_key, created_at, updated_at) VALUES ('old-en', ?, 1, 'x', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')")
        .bind(data.to_string())
        .execute(&state.pool)
        .await
        .unwrap();
    let (status, body) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("قدیمی"));
}

#[tokio::test]
async fn a_wrong_method_on_a_two_segment_path_is_still_a_404() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let (status, _) = status_and_location(&app, "POST", "/foo/bar").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_language_needs_a_published_chrome_row_even_without_labels() {
    // Otherwise adding a footer note later would take a live language down.
    let (app, state, _c, _d) = persian_site().await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرزانیکا", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    translate(
        &state,
        ("settings", "site"),
        json!({"name": "Farzanica"}),
        true,
    )
    .await;
    let home = page_id(&state, "home").await;
    translate(&state, ("page", &home),
        json!({"title": "Home", "block:h1/title": "H", "block:h1/subtitle": "S", "block:t1/markdown": "x"}), true).await;
    let (status, _) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn import_without_published_keeps_what_is_live() {
    let (app, state, _c, _d) = persian_site().await;
    prepare_settings(&state).await;
    let ctx = owner_ctx();
    karb_server::translations_import::run(&state, &ctx, &import_file(), false)
        .await
        .unwrap();
    let file =
        json!([{"target": "settings:site", "lang": "en", "fields": {"name": "Farzanica 2"}}])
            .to_string();
    karb_server::translations_import::run(&state, &ctx, &file, false)
        .await
        .unwrap();
    let (status, _) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::OK, "still live");
}

#[tokio::test]
async fn list_items_are_translated_and_reorder_safe() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    let items = |first: &str, second: &str| {
        json!([{"id": "f1", "type": "faq", "props": {"title": "پرسش‌ها",
            "items": [{"question": first, "answer": "پاسخ ۱"},
                      {"question": second, "answer": "پاسخ ۲"}]}}])
    };
    create_page(&app, &cookie, "faq", "پرسش‌ها", items("چرا؟", "چگونه؟")).await;
    let id = page_id(&state, "faq").await;
    let h = karb_site::translation::source_hash;
    let fields = json!({
        "title": "FAQ", "block:f1/title": "Questions",
        format!("block:f1/items/question#{}", h("چرا؟")): "Why?",
        format!("block:f1/items/question#{}", h("چگونه؟")): "How?",
        format!("block:f1/items/answer#{}", h("پاسخ ۱")): "Answer one",
        format!("block:f1/items/answer#{}", h("پاسخ ۲")): "Answer two",
    });
    translate(&state, ("page", &id), fields, true).await;
    let (status, body) = get(&app, "/en/faq").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (why, how) = (body.find("Why?").unwrap(), body.find("How?").unwrap());
    assert!(why < how && body.contains("Answer one") && body.contains("Answer two"));
    assert!(!body.contains("چرا؟"), "no Persian question is left");
    // The Persian page is untouched.
    let (_, fa) = get(&app, "/faq").await;
    assert!(fa.contains("چرا؟") && !fa.contains("Why?"));
    // Swap the two questions in the base page: each keeps its own translation.
    run(
        &state,
        "page.update",
        json!({"id": id, "version": 1, "data": {"slug": "faq", "title": "پرسش‌ها", "published": true,
            "doc": {"sections": [{"blocks": items("چگونه؟", "چرا؟")}]}}}),
    )
    .await;
    let (_, body) = get(&app, "/en/faq").await;
    let (how, why) = (body.find("How?").unwrap(), body.find("Why?").unwrap());
    assert!(how < why, "order follows the base page: {body}");
}

async fn call(app: &Router, cookie: &str, uri: &str) -> (StatusCode, Value) {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .header(header::COOKIE, cookie)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

#[tokio::test]
async fn the_dashboard_view_lists_missing_done_and_orphan_fields() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    let blocks = json!([{"id": "f1", "type": "faq", "props": {"title": "پرسش‌ها",
        "items": [{"question": "چرا؟", "answer": "چون"}]}}]);
    create_page(&app, &cookie, "faq", "پرسش‌ها", blocks).await;
    let id = page_id(&state, "faq").await;
    let h = karb_site::translation::source_hash;
    let old = format!("block:f1/items/question#{}", h("قدیم"));
    translate(
        &state,
        ("page", &id),
        json!({"title": "FAQ", format!("block:f1/items/question#{}", h("چرا؟")): "Why?"}),
        false,
    )
    .await;
    // an orphan: a translation whose base text has since changed
    sqlx::query("UPDATE translation SET data = json_set(data, ?, json_object('text','Old','source_hash',?)) WHERE target_id = ?")
        .bind(format!("$.\"{old}\""))
        .bind(h("قدیم"))
        .bind(&id)
        .execute(&state.pool)
        .await
        .unwrap();
    let (status, v) = call(&app, &cookie, &format!("/v1/translations/en/page/{id}")).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(v["published"], json!(false));
    let rows = v["fields"].as_array().unwrap();
    let state_of = |p: &str| {
        rows.iter()
            .find(|r| r["path"] == p)
            .map(|r| r["state"].as_str().unwrap().to_owned())
    };
    assert_eq!(state_of("title").as_deref(), Some("done"));
    assert_eq!(state_of("block:f1/title").as_deref(), Some("missing"));
    assert_eq!(state_of(&old).as_deref(), Some("orphan"));
    let why = rows
        .iter()
        .find(|r| r["base"] == "چرا؟")
        .expect("the base text is shown");
    assert_eq!(why["text"], "Why?");
    assert_eq!(why["state"], "done");
    // no session, no view
    let (status, _) = call(&app, "", &format!("/v1/translations/en/page/{id}")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    // a language that is not enabled has no view
    let (status, _) = call(&app, &cookie, &format!("/v1/translations/ar/page/{id}")).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn the_missing_template_is_a_valid_import_file() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    let blocks = json!([{"id": "f1", "type": "faq", "props": {"title": "پرسش‌ها",
        "items": [{"question": "چرا؟", "answer": "چون"}]}}]);
    create_page(&app, &cookie, "faq", "پرسش‌ها", blocks).await;
    let rows = karb_site::translation_view::missing(&state.pool, karb_core::text::Lang::En)
        .await
        .unwrap();
    let faq = rows
        .iter()
        .find(|r| r["target"] == "page:faq")
        .expect("the untranslated page is listed");
    assert_eq!(faq["lang"], "en");
    assert_eq!(faq["fields"]["title"], "پرسش‌ها", "base text to translate");
    assert!(
        rows.iter().all(|r| r["target"] != "page:home"),
        "a fully translated page is not listed"
    );
    // Filled in (here: left as is) the file imports cleanly.
    let ctx = owner_ctx();
    let r = karb_server::translations_import::run(
        &state,
        &ctx,
        &serde_json::to_string(&rows).unwrap(),
        true,
    )
    .await
    .unwrap();
    assert!(r.changed >= 1);
}

// --- slice 2c: the lead form in the visitor's language, foreign numbers ---

#[cfg(any(feature = "leads", feature = "shop"))]
fn urlenc(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// POSTs the form of block `c1` on page `contact`; returns status, location, body.
#[cfg(feature = "leads")]
async fn post_form(app: &Router, fields: &[(&str, &str)]) -> (StatusCode, Option<String>, String) {
    post_to(app, "/f/contact/c1", fields).await
}

#[cfg(any(feature = "leads", feature = "shop"))]
async fn post_to(
    app: &Router,
    uri: &str,
    fields: &[(&str, &str)],
) -> (StatusCode, Option<String>, String) {
    let peer: std::net::SocketAddr = "203.0.113.7:40000".parse().unwrap();
    let body = fields
        .iter()
        .map(|(k, v)| format!("{k}={}", urlenc(v)))
        .collect::<Vec<_>>()
        .join("&");
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .extension(axum::extract::ConnectInfo(peer))
                .body(Body::from(body))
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
    (status, location, String::from_utf8(bytes.to_vec()).unwrap())
}

/// A `contact` page with a lead form, translated and published in English.
#[cfg(feature = "leads")]
async fn english_contact_page(app: &Router, state: &AppState, cookie: &str) {
    create_page(
        app,
        cookie,
        "contact",
        "تماس",
        json!([{"id": "c1", "type": "form", "props": {"target": "lead"}}]),
    )
    .await;
    let id = page_id(state, "contact").await;
    translate(state, ("page", &id), json!({"title": "Contact"}), true).await;
}

#[cfg(feature = "leads")]
async fn leads(state: &AppState) -> Vec<Value> {
    let rows: Vec<String> = sqlx::query_scalar("SELECT data FROM leads_lead")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    rows.iter()
        .map(|r| serde_json::from_str(r).unwrap())
        .collect()
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn the_english_form_speaks_english_and_carries_its_language() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    english_contact_page(&app, &state, &cookie).await;
    let (status, en) = get(&app, "/en/contact").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    assert!(en.contains(r#"name="lang" value="en""#), "{en}");
    for word in [
        "<label>Name<input",
        "<label>Phone<input",
        "<label>Message<textarea",
        ">Send</button>",
    ] {
        assert!(en.contains(word), "{word}: {en}");
    }
    assert!(!en.contains("نام<input"), "no Persian label left");
    let (_, fa) = get(&app, "/contact").await;
    assert!(
        !fa.contains(r#"name="lang""#),
        "the Persian form is unchanged"
    );
    assert!(fa.contains("نام<input") && fa.contains("تلفن<input"));
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn a_foreign_number_is_accepted_on_the_english_form() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    english_contact_page(&app, &state, &cookie).await;
    let (status, location, body) = post_form(
        &app,
        &[
            ("lang", "en"),
            ("name", "Ada"),
            ("phone", "+44 20 7946 0958"),
            ("message", "hello"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(location.as_deref(), Some("/en/contact?sent=1#c1"));
    let all = leads(&state).await;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0]["phone"], "+442079460958");
    let lang: Option<String> = sqlx::query_scalar(
        "SELECT lang FROM record_language WHERE target_id IN (SELECT id FROM leads_lead)",
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert_eq!(
        lang.as_deref(),
        Some("en"),
        "the lead remembers its language"
    );
    let sms: i64 = sqlx::query_scalar("SELECT count(*) FROM outbox WHERE recipient LIKE '%7946%'")
        .fetch_one(&state.pool)
        .await
        .unwrap();
    assert_eq!(sms, 0, "nothing is sent to a foreign number");
    // The thank-you note is English.
    let (_, thanks) = get(&app, "/en/contact?sent=1").await;
    assert!(
        thanks.contains("Thank you") || thanks.contains("received"),
        "{thanks}"
    );
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn a_bad_number_on_the_english_form_is_refused_in_english() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    english_contact_page(&app, &state, &cookie).await;
    let (status, _, body) = post_form(
        &app,
        &[("lang", "en"), ("name", "Ada"), ("phone", "+44 20")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains(r#"<html lang="en" dir="ltr">"#), "{body}");
    assert!(body.contains("valid phone number"), "{body}");
    assert!(body.contains(r#"value="+44 20""#), "what was typed is kept");
    assert!(leads(&state).await.is_empty());
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn a_persian_only_site_still_refuses_foreign_numbers() {
    let (app, state, cookie, _d) = persian_site().await;
    create_page(
        &app,
        &cookie,
        "contact",
        "تماس",
        json!([{"id": "c1", "type": "form", "props": {"target": "lead"}}]),
    )
    .await;
    let (status, _, body) =
        post_form(&app, &[("name", "Ada"), ("phone", "+44 20 7946 0958")]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("شمارهٔ موبایل درست نیست."), "{body}");
    assert!(leads(&state).await.is_empty());
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn a_language_that_is_off_is_ignored_by_the_form() {
    let (app, state, cookie, _d) = persian_site().await;
    enable_english(&state).await;
    english_contact_page(&app, &state, &cookie).await;
    let (status, location, body) = post_form(
        &app,
        &[("lang", "ar"), ("name", "Ada"), ("phone", "09123456789")],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(
        location.as_deref(),
        Some("/contact?sent=1#c1"),
        "Arabic is off: back to Persian"
    );
}

// --- slice 3: blog posts in a second language ---

async fn create_post(app: &Router, cookie: &str, slug: &str, title: &str, body: &str) -> String {
    let data = json!({"slug": slug, "title": title, "body": body, "published": true,
                      "published_at": "2026-12-01T08:00:00.000Z"});
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1/entities/post")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(json!({"data": data}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert!(
        status.is_success(),
        "create post {slug}: {}",
        String::from_utf8_lossy(&bytes)
    );
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    v["id"].as_str().unwrap().to_owned()
}

/// Two published posts; only `first` is translated (and published) in English.
async fn blog_in_english(app: &Router, state: &AppState, cookie: &str) -> (String, String) {
    enable_english(state).await;
    let first = create_post(app, cookie, "first", "نخستین نوشته", "متن **اول**").await;
    let second = create_post(app, cookie, "second", "نوشتهٔ دوم", "متن دوم").await;
    translate(
        state,
        ("post", &first),
        json!({"title": "The first post", "body": "Text with **bold** and [home](/)"}),
        true,
    )
    .await;
    (first, second)
}

#[tokio::test]
async fn the_english_blog_lists_only_translated_posts() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    let (status, en) = get(&app, "/en/blog").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    assert!(en.contains(r#"<html lang="en" dir="ltr">"#));
    assert!(
        en.contains(r#"href="/en/blog/first""#) && en.contains("The first post"),
        "{en}"
    );
    assert!(!en.contains("second") && !en.contains("نوشتهٔ دوم"), "{en}");
    assert!(en.contains("<h1>Blog</h1>"), "{en}");
    // Persian blog unchanged: both posts, Persian heading.
    let (_, fa) = get(&app, "/blog").await;
    assert!(
        fa.contains("نخستین نوشته") && fa.contains("نوشتهٔ دوم") && fa.contains("<h1>وبلاگ</h1>")
    );
}

#[tokio::test]
async fn an_english_post_is_served_translated_or_not_at_all() {
    let (app, state, cookie, _d) = persian_site().await;
    let (first, _second) = blog_in_english(&app, &state, &cookie).await;
    let (status, post) = get(&app, "/en/blog/first").await;
    assert_eq!(status, StatusCode::OK, "{post}");
    assert!(post.contains("<h1>The first post</h1>") && post.contains("<strong>bold</strong>"));
    assert!(
        post.contains(r#"href="/en""#),
        "internal links keep the language: {post}"
    );
    assert_eq!(get(&app, "/en/blog/second").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/en/blog/nope").await.0, StatusCode::NOT_FOUND);
    // A translation that is not published is not shown.
    translate(&state, ("post", &first), json!({}), false).await;
    assert_eq!(get(&app, "/en/blog/first").await.0, StatusCode::NOT_FOUND);
    // The Persian post is untouched.
    assert_eq!(get(&app, "/blog/first").await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_switcher_on_a_post_goes_to_the_same_post() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    let (_, en) = get(&app, "/en/blog/first").await;
    assert!(en.contains(r#"href="/blog/first" hreflang="fa""#), "{en}");
    let (_, fa) = get(&app, "/blog/first").await;
    assert!(
        fa.contains(r#"href="/en/blog/first" hreflang="en""#),
        "{fa}"
    );
    // A post with no English goes to the English blog, not a dead link.
    let (_, fa2) = get(&app, "/blog/second").await;
    assert!(fa2.contains(r#"href="/en/blog" hreflang="en""#), "{fa2}");
}

#[tokio::test]
async fn a_posts_block_on_an_english_page_lists_translated_posts() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    create_page(
        &app,
        &cookie,
        "news",
        "اخبار",
        json!([{"id": "p1", "type": "posts", "props": {"title": "آخرین‌ها", "count": 3}}]),
    )
    .await;
    let id = page_id(&state, "news").await;
    translate(
        &state,
        ("page", &id),
        json!({"title": "News", "block:p1/title": "Latest"}),
        true,
    )
    .await;
    let (status, en) = get(&app, "/en/news").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    assert!(en.contains(r#"href="/en/blog/first""#) && en.contains("The first post"));
    assert!(!en.contains("نوشتهٔ دوم"));
    assert!(
        en.contains("2026-12-01") && !en.contains("۱۴۰۵"),
        "plain date, not Jalali"
    );
}

#[tokio::test]
async fn the_sitemap_lists_translated_posts_and_the_english_blog() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    let (status, xml) = get(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    let count = |needle: &str| {
        xml.matches(&format!("<loc>{}</loc>", abs(&state, needle)))
            .count()
    };
    assert_eq!(count("/en/blog/first"), 1, "{xml}");
    assert_eq!(count("/en/blog"), 1, "{xml}");
    assert_eq!(
        count("/en/blog/second"),
        0,
        "an untranslated post is not listed"
    );
    assert_eq!(count("/blog/second"), 1, "the Persian post still is");
}

/// A visitor who follows a language that is not ready is sent back to the base
/// page, so the sitemap must not send a search engine there.
#[tokio::test]
async fn the_sitemap_leaves_out_a_language_that_is_not_ready() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    let (_, ready) = get(&app, "/sitemap.xml").await;
    let english = format!("<loc>{}/", abs(&state, "/en"));
    assert!(ready.contains(&english), "ready, so listed: {ready}");

    // The pages and the post stay translated; the menu's translation is taken back.
    let menu = json!({"menu://label": "Home", "menu:/about/label": "About"});
    translate(&state, ("settings", "chrome"), menu, false).await;
    let (status, xml) = get(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!xml.contains(&abs(&state, "/en")), "{xml}");
    for path in ["/about", "/blog/first"] {
        let loc = format!("<loc>{}</loc>", abs(&state, path));
        assert_eq!(xml.matches(&loc).count(), 1, "{path}: {xml}");
    }
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn missing_and_import_cover_posts() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    let rows = karb_site::translation_view::missing(&state.pool, karb_core::text::Lang::En)
        .await
        .unwrap();
    assert!(
        rows.iter().all(|r| r["target"] != "post:first"),
        "translated: not listed"
    );
    let second = rows
        .iter()
        .find(|r| r["target"] == "post:second")
        .expect("an untranslated post is listed");
    assert_eq!(second["fields"]["title"], "نوشتهٔ دوم");
    // Fill it in and import it, published.
    let file = json!([{"target": "post:second", "lang": "en", "published": true,
        "fields": {"title": "The second post", "body": "Second text"}}]);
    let r = karb_server::translations_import::run(&state, &owner_ctx(), &file.to_string(), false)
        .await
        .unwrap();
    assert_eq!(r.changed, 1);
    assert_eq!(get(&app, "/en/blog/second").await.0, StatusCode::OK);
    let bad = json!([{"target": "post:nope", "lang": "en", "fields": {"title": "x"}}]);
    assert!(
        karb_server::translations_import::run(&state, &owner_ctx(), &bad.to_string(), false)
            .await
            .is_err()
    );
}

// --- slice 4: shop pages in the visitor's language ---

/// One category and one product (Persian records) on an English-ready site.
#[cfg(feature = "shop")]
async fn english_shop(state: &AppState) -> String {
    enable_english(state).await;
    let cat = run(
        state,
        "shop_category.create",
        json!({"data": {"name": "گوشی", "slug": "phones", "position": 1,
            "attributes": [], "published": true}}),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let product = |name: &str, slug: &str, price: i64| {
        json!({"data": {"name": name, "slug": slug, "code": slug.to_uppercase(),
            "category": cat, "price_rial": price, "in_stock": true, "photos": [],
            "description": "توضیح", "attributes": [], "published": true}})
    };
    let id = run(
        state,
        "shop_product.create",
        product("گلکسی", "galaxy", 150_000_000),
    )
    .await["id"]
        .as_str()
        .unwrap()
        .to_owned();
    run(
        state,
        "shop_product.create",
        product("بدون قیمت", "nopirce", 0),
    )
    .await;
    id
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn the_english_catalogue_speaks_english() {
    let (app, state, _c, _d) = persian_site().await;
    english_shop(&state).await;
    let (status, en) = get(&app, "/en/products").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    assert!(en.contains(r#"<html lang="en" dir="ltr">"#), "{en}");
    assert!(en.contains("<h1>Products</h1>"), "{en}");
    assert!(
        en.contains(r#"href="/en/products/galaxy""#),
        "links keep the language: {en}"
    );
    assert!(
        en.contains("15,000,000 Toman"),
        "price in the page's language: {en}"
    );
    assert!(en.contains("Contact us"), "{en}");
    assert!(!en.contains("محصولات<"), "no Persian heading left");
    // The Persian catalogue is unchanged.
    let (_, fa) = get(&app, "/products").await;
    assert!(fa.contains("<h1>محصولات</h1>") && fa.contains("تماس بگیرید") && fa.contains("تومان"));
    // A language that is not ready has no shop pages.
    assert_eq!(get(&app, "/ar/products").await.0, StatusCode::NOT_FOUND);
}

#[tokio::test]
#[cfg(feature = "shop")]
async fn an_english_request_to_buy_is_saved_with_its_language() {
    let (app, state, _c, _d) = persian_site().await;
    let product = english_shop(&state).await;
    let (status, page) = get(&app, "/en/products/galaxy").await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert!(page.contains(r#"action="/en/products/galaxy""#), "{page}");
    assert!(page.contains("Request to buy"), "{page}");
    let (status, location, body) = post_to(
        &app,
        "/en/products/galaxy",
        &[
            ("name", "Ada"),
            ("phone", "+44 20 7946 0958"),
            ("product", &product),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(location.as_deref(), Some("/en/products/galaxy?sent=1"));
    let lang: Option<String> = sqlx::query_scalar(
        "SELECT lang FROM record_language WHERE target_id IN (SELECT id FROM shop_shop_request)",
    )
    .fetch_optional(&state.pool)
    .await
    .unwrap();
    assert_eq!(lang.as_deref(), Some("en"));
    let (_, thanks) = get(&app, "/en/products/galaxy?sent=1").await;
    assert!(thanks.contains("we received your request"), "{thanks}");
    // A bad number is refused in English, on the English address.
    let (status, _, body) = post_to(
        &app,
        "/en/products/galaxy",
        &[("name", "Ada"), ("phone", "+44 20"), ("product", &product)],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body.contains("valid phone number") && body.contains(r#"<html lang="en" dir="ltr">"#));
}

/// An English-first site (English at the root) with Persian switched on and
/// its two pages, its name and its menu translated and published.
async fn english_first_site() -> (Router, AppState, String, tempfile::TempDir) {
    let (app, state, cookie, dir) = empty_site().await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "en", "enabled": ["fa"]}}),
    )
    .await;
    create_page(
        &app,
        &cookie,
        "home",
        "Home",
        json!([
            {"id": "h1", "type": "hero", "props": {"title": "Land surveying office", "subtitle": "Accuracy in every metre"}},
            {"id": "t1", "type": "text", "props": {"markdown": "Read [about us](/about) first"}}
        ]),
    )
    .await;
    create_page(
        &app,
        &cookie,
        "about",
        "About",
        json!([{"id": "t2", "type": "text", "props": {"markdown": "About us"}}]),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "Farzanica", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "chrome", "version": 0, "value": {"menu": [
            {"label": "Home", "href": "/"}, {"label": "About", "href": "/about"}]}}),
    )
    .await;
    translate_in(
        &state,
        "fa",
        ("settings", "site"),
        json!({"name": "فرزانیکا"}),
        true,
    )
    .await;
    translate_in(
        &state,
        "fa",
        ("settings", "chrome"),
        json!({"menu://label": "خانه", "menu:/about/label": "درباره"}),
        true,
    )
    .await;
    let home = page_id(&state, "home").await;
    translate_in(
        &state,
        "fa",
        ("page", &home),
        json!({"title": "خانه", "block:h1/title": "دفتر مهندسی نقشه‌برداری",
               "block:h1/subtitle": "دقت در هر متر",
               "block:t1/markdown": "اول [دربارهٔ ما](/about) را بخوانید"}),
        true,
    )
    .await;
    let about = page_id(&state, "about").await;
    translate_in(
        &state,
        "fa",
        ("page", &about),
        json!({"title": "درباره", "block:t2/markdown": "درباره ما"}),
        true,
    )
    .await;
    (app, state, cookie, dir)
}

#[tokio::test]
async fn an_english_first_site_serves_persian_under_fa() {
    let (app, _state, _c, _d) = english_first_site().await;
    let (status, fa) = get(&app, "/fa").await;
    assert_eq!(status, StatusCode::OK, "{fa}");
    assert!(fa.contains(r#"<html lang="fa" dir="rtl">"#), "{fa}");
    assert!(fa.contains("دفتر مهندسی نقشه‌برداری") && fa.contains("فرزانیکا"));
    assert!(
        fa.contains(r#"href="/" hreflang="en""#),
        "a link back to English: {}",
        &fa[fa.find("<body").unwrap_or(0)..]
    );
    assert!(
        fa.contains(r#"href="/fa/about""#),
        "links stay in Persian: {fa}"
    );
    let (status, en) = get(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert!(en.contains(r#"<html lang="en" dir="ltr">"#));
    assert!(
        en.contains(r#"href="/fa" hreflang="fa""#),
        "the English page links to Persian"
    );
    let (status, about) = get(&app, "/fa/about").await;
    assert_eq!(status, StatusCode::OK, "{about}");
    assert!(about.contains("درباره ما") && about.contains(r#"<html lang="fa" dir="rtl">"#));
}

#[tokio::test]
async fn a_persian_site_has_no_fa_address() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    for uri in ["/fa", "/fa/about", "/fa/blog", "/fa/blog/first"] {
        let (status, _) = get(&app, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn the_persian_blog_of_an_english_first_site() {
    let (app, state, cookie, _d) = english_first_site().await;
    let first = create_post(&app, &cookie, "first", "The first post", "Text **one**").await;
    create_post(&app, &cookie, "second", "The second post", "Text two").await;
    translate_in(
        &state,
        "fa",
        ("post", &first),
        json!({"title": "نخستین نوشته", "body": "متن **اول** و [خانه](/)"}),
        true,
    )
    .await;
    let (status, fa) = get(&app, "/fa/blog").await;
    assert_eq!(status, StatusCode::OK, "{fa}");
    assert!(fa.contains(r#"<html lang="fa" dir="rtl">"#));
    assert!(
        fa.contains(r#"href="/fa/blog/first""#) && fa.contains("نخستین نوشته"),
        "{fa}"
    );
    assert!(!fa.contains("The second post"), "{fa}");
    assert!(fa.contains("<h1>وبلاگ</h1>"), "{fa}");
    let (status, post) = get(&app, "/fa/blog/first").await;
    assert_eq!(status, StatusCode::OK, "{post}");
    assert!(post.contains("<h1>نخستین نوشته</h1>") && post.contains("<strong>اول</strong>"));
    assert!(post.contains(r#"href="/fa""#), "its links stay in Persian");
    // The English blog at the root is unchanged: both posts, the English heading.
    let (_, en) = get(&app, "/blog").await;
    assert!(en.contains("The first post") && en.contains("The second post"));
    assert!(en.contains("<h1>Blog</h1>"), "{en}");
    // A posts block on a Persian page links into the Persian blog.
    create_page(
        &app,
        &cookie,
        "news",
        "News",
        json!([{"id": "p1", "type": "posts", "props": {"title": "Latest", "count": 3}}]),
    )
    .await;
    let id = page_id(&state, "news").await;
    translate_in(
        &state,
        "fa",
        ("page", &id),
        json!({"title": "اخبار", "block:p1/title": "آخرین‌ها"}),
        true,
    )
    .await;
    let (status, news) = get(&app, "/fa/news").await;
    assert_eq!(status, StatusCode::OK, "{news}");
    assert!(
        news.contains(r#"href="/fa/blog/first""#) && news.contains("نخستین نوشته"),
        "{news}"
    );
    assert!(!news.contains("The second post"));
    assert!(news.contains("۱۴۰۵"), "the Jalali day on a Persian page");
}

#[tokio::test]
async fn the_sitemap_of_an_english_first_site_lists_persian() {
    let (app, state, _c, _d) = english_first_site().await;
    let (status, xml) = get(&app, "/sitemap.xml").await;
    assert_eq!(status, StatusCode::OK);
    let count = |needle: &str| {
        xml.matches(&format!("<loc>{}</loc>", abs(&state, needle)))
            .count()
    };
    assert_eq!(count("/fa"), 1, "{xml}");
    assert_eq!(count("/fa/about"), 1, "{xml}");
    assert_eq!(count("/about"), 1, "{xml}");
}

#[tokio::test]
#[cfg(feature = "leads")]
async fn the_persian_form_of_an_english_first_site_speaks_persian() {
    let (app, state, cookie, _d) = english_first_site().await;
    create_page(
        &app,
        &cookie,
        "contact",
        "Contact",
        json!([{"id": "c1", "type": "form", "props": {"target": "lead"}}]),
    )
    .await;
    let id = page_id(&state, "contact").await;
    translate_in(&state, "fa", ("page", &id), json!({"title": "تماس"}), true).await;
    let (status, fa) = get(&app, "/fa/contact").await;
    assert_eq!(status, StatusCode::OK, "{fa}");
    assert!(fa.contains(r#"name="lang" value="fa""#), "{fa}");
    assert!(
        fa.contains("نام<input") && fa.contains("تلفن<input"),
        "{fa}"
    );
    // Sent: back to the Persian page.
    let (status, location, body) = post_form(
        &app,
        &[
            ("lang", "fa"),
            ("name", "آدا"),
            ("phone", "09121234567"),
            ("message", "سلام"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::SEE_OTHER, "{body}");
    assert_eq!(location.as_deref(), Some("/fa/contact?sent=1#c1"));
    // Refused: the Persian page again, with the Persian message.
    let (_, _, body) = post_form(
        &app,
        &[
            ("lang", "fa"),
            ("name", "آدا"),
            ("phone", "12"),
            ("message", "سلام"),
        ],
    )
    .await;
    assert!(body.contains(r#"<html lang="fa" dir="rtl">"#), "{body}");
    assert!(body.contains("شمارهٔ موبایل درست نیست."), "{body}");
}

// --- A post written in a second language (no base-language version).

/// A published post written in English on a Persian site that has English on.
async fn english_only_post(state: &AppState) {
    let ctx = karb_core::ctx::Ctx {
        lang: Some(karb_core::text::Lang::En),
        ..owner_ctx()
    };
    state
        .commands
        .run(
            &ctx,
            "post.create",
            json!({"data": {"slug": "only-english", "title": "Only in English",
                "body": "Written in **English**, see [about](/about).", "published": true,
                "published_at": "2026-12-02T08:00:00.000Z"}}),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn a_post_written_in_a_second_language_lives_only_there() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    english_only_post(&state).await;
    // The Persian blog keeps its two posts and does not list the English one.
    let (_, fa) = get(&app, "/blog").await;
    assert!(
        fa.contains("نخستین نوشته") && fa.contains("نوشتهٔ دوم"),
        "{fa}"
    );
    assert!(
        !fa.contains("Only in English") && !fa.contains("only-english"),
        "{fa}"
    );
    assert_eq!(
        get(&app, "/blog/only-english").await.0,
        StatusCode::NOT_FOUND
    );
    // The English blog lists it beside the translated post, newest first.
    let (status, en) = get(&app, "/en/blog").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    let (own, translated) = (
        en.find(r#"href="/en/blog/only-english""#),
        en.find(r#"href="/en/blog/first""#),
    );
    assert!(
        own.is_some() && translated.is_some() && own < translated,
        "{en}"
    );
    assert!(
        en.contains("Only in English") && !en.contains("second"),
        "{en}"
    );
    // It is served as written; its links stay in English.
    let (status, post) = get(&app, "/en/blog/only-english").await;
    assert_eq!(status, StatusCode::OK, "{post}");
    assert!(post.contains(r#"<html lang="en" dir="ltr">"#), "{post}");
    assert!(post.contains("<h1>Only in English</h1>") && post.contains("<strong>English</strong>"));
    assert!(post.contains(r#"href="/en/about""#), "{post}");
    // Its switcher goes to the Persian blog, not to a post that is not there.
    assert!(post.contains(r#"href="/blog" hreflang="fa""#), "{post}");
    assert!(!post.contains(r#"href="/blog/only-english""#), "{post}");
}

#[tokio::test]
async fn the_sitemap_and_the_posts_block_follow_a_posts_own_language() {
    let (app, state, cookie, _d) = persian_site().await;
    blog_in_english(&app, &state, &cookie).await;
    english_only_post(&state).await;
    let (_, xml) = get(&app, "/sitemap.xml").await;
    let count = |needle: &str| {
        xml.matches(&format!("<loc>{}</loc>", abs(&state, needle)))
            .count()
    };
    assert_eq!(count("/en/blog/only-english"), 1, "{xml}");
    assert_eq!(count("/blog/only-english"), 0, "{xml}");
    assert_eq!(count("/en/blog"), 1, "{xml}");
    assert_eq!(count("/en/blog/first"), 1, "{xml}");
    // A posts block lists it on the English page only.
    create_page(
        &app,
        &cookie,
        "news",
        "اخبار",
        json!([{"id": "p1", "type": "posts", "props": {"title": "آخرین‌ها", "count": 3}}]),
    )
    .await;
    let id = page_id(&state, "news").await;
    translate(
        &state,
        ("page", &id),
        json!({"title": "News", "block:p1/title": "Latest"}),
        true,
    )
    .await;
    let (_, fa) = get(&app, "/news").await;
    assert!(!fa.contains("Only in English"), "{fa}");
    let (_, en) = get(&app, "/en/news").await;
    assert!(en.contains(r#"href="/en/blog/only-english""#), "{en}");
}

#[tokio::test]
async fn a_site_whose_only_english_posts_are_written_in_english_still_has_an_english_blog() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    english_only_post(&state).await;
    // No Persian post at all: the Persian blog is empty, the English one is not.
    let (status, en) = get(&app, "/en/blog").await;
    assert_eq!(status, StatusCode::OK, "{en}");
    assert!(en.contains("Only in English"), "{en}");
    let (_, fa) = get(&app, "/blog").await;
    assert!(!fa.contains("Only in English"), "{fa}");
}

#[tokio::test]
async fn a_pack_seeds_posts_in_a_second_language() {
    let (app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let dir = tempfile::tempdir().unwrap();
    let write = |pack: Value| {
        std::fs::write(dir.path().join("pack.json"), pack.to_string()).unwrap();
        karb_server::pack::load(dir.path().to_str().unwrap()).unwrap()
    };
    let theme = json!({"preset": "custom", "primary": "#16235A", "accent": "#C8553D",
        "type_pair": "vazirmatn", "roundness": "soft", "density": "comfortable",
        "motion": "subtle", "derivation_version": 1});
    let post = json!({"slug": "from-a-pack", "title": "From a pack", "body": "English text.",
        "published": true, "published_at": "2026-12-03T08:00:00.000Z"});
    // A language the site does not offer is refused before anything is written.
    let wrong = write(
        json!({"id": "t", "version": 1, "theme": theme, "pages": [], "posts": [],
        "posts_in": {"ar": [post]}}),
    );
    let err = karb_server::pack::apply(
        &state,
        &wrong,
        &karb_server::pack::PackVars::default(),
        false,
    )
    .await
    .unwrap_err();
    assert!(
        err.to_string()
            .contains("not one of this site's extra languages"),
        "{err}"
    );
    let (_, en) = get(&app, "/en/blog").await;
    assert!(!en.contains("From a pack"));
    // In a language the site offers, it lands under that language only.
    let right = write(
        json!({"id": "t", "version": 1, "theme": theme, "pages": [], "posts": [],
        "posts_in": {"en": [post]}}),
    );
    karb_server::pack::apply(
        &state,
        &right,
        &karb_server::pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    let (status, post) = get(&app, "/en/blog/from-a-pack").await;
    assert_eq!(status, StatusCode::OK, "{post}");
    assert_eq!(
        get(&app, "/blog/from-a-pack").await.0,
        StatusCode::NOT_FOUND
    );
    // Applying it again adds nothing.
    let again = karb_server::pack::apply(
        &state,
        &right,
        &karb_server::pack::PackVars::default(),
        false,
    )
    .await
    .unwrap();
    assert!(
        again
            .iter()
            .all(|c| !matches!(c, karb_server::pack::PackChange::Added { .. })),
        "{again:?}"
    );
}

#[tokio::test]
async fn a_persian_post_of_an_english_first_site_lives_only_under_fa() {
    let (app, state, _c, _d) = english_first_site().await;
    let ctx = karb_core::ctx::Ctx {
        lang: Some(karb_core::text::Lang::Fa),
        ..owner_ctx()
    };
    state
        .commands
        .run(
            &ctx,
            "post.create",
            json!({"data": {"slug": "only-persian", "title": "فقط فارسی",
                "body": "متن، [دربارهٔ ما](/about).", "published": true,
                "published_at": "2026-12-02T08:00:00.000Z"}}),
        )
        .await
        .unwrap();
    let (status, post) = get(&app, "/fa/blog/only-persian").await;
    assert_eq!(status, StatusCode::OK, "{post}");
    assert!(post.contains(r#"<html lang="fa" dir="rtl">"#), "{post}");
    assert!(post.contains(r#"href="/fa/about""#), "{post}");
    let (_, fa) = get(&app, "/fa/blog").await;
    assert!(fa.contains(r#"href="/fa/blog/only-persian""#), "{fa}");
    assert_eq!(
        get(&app, "/blog/only-persian").await.0,
        StatusCode::NOT_FOUND
    );
    let (_, xml) = get(&app, "/sitemap.xml").await;
    let count = |needle: &str| {
        xml.matches(&format!("<loc>{}</loc>", abs(&state, needle)))
            .count()
    };
    assert_eq!(count("/fa/blog/only-persian"), 1, "{xml}");
    assert_eq!(count("/blog/only-persian"), 0, "{xml}");
}

#[tokio::test]
async fn a_translation_of_a_post_written_in_a_third_language_is_no_blog() {
    let (_app, state, _c, _d) = persian_site().await;
    enable_english(&state).await;
    let ctx = karb_core::ctx::Ctx {
        lang: Some(karb_core::text::Lang::Ar),
        ..owner_ctx()
    };
    let post = state
        .commands
        .run(
            &ctx,
            "post.create",
            json!({"data": {"slug": "only-arabic", "title": "مقال", "body": "نص",
                "published": true, "published_at": "2026-12-02T08:00:00.000Z"}}),
        )
        .await
        .unwrap();
    let id = post["id"].as_str().expect("the new post's id").to_owned();
    translate(
        &state,
        ("post", &id),
        json!({"title": "An article", "body": "Text"}),
        true,
    )
    .await;
    // The English list leaves it out, so the menu must not link to a blog.
    assert!(!karb_server::language::has_translated_post(&state, karb_core::text::Lang::En).await);
    assert!(karb_server::language::has_translated_post(&state, karb_core::text::Lang::Ar).await);
}

/// The menu of a second language reads only the title of each translation: a
/// long page is listed like a short one, one translated without a title keeps
/// its own, and a row that cannot be read leaves only its page out.
#[tokio::test]
async fn the_menu_takes_a_title_from_long_and_broken_translations() {
    let (app, state, cookie, _dir) = persian_site().await;
    let long = "متن بلند ".repeat(20_000);
    let block = |id: &str| json!([{"id": id, "type": "text", "props": {"markdown": long}}]);
    create_page(&app, &cookie, "long", "بلند", block("l1")).await;
    create_page(&app, &cookie, "broken", "خراب", block("b1")).await;
    run(
        &state,
        "settings.update",
        json!({"group": "languages", "version": 0, "value": {"base": "fa", "enabled": ["en"]}}),
    )
    .await;
    run(
        &state,
        "settings.update",
        json!({"group": "site", "version": 0, "value": {"name": "فرزانیکا", "tagline": "",
               "primary_color": "#16235A", "show_tagline": true}}),
    )
    .await;
    translate(
        &state,
        ("settings", "site"),
        json!({"name": "Farzanica"}),
        true,
    )
    .await;
    // The menu stays the automatic one: a language needs the row, even empty.
    translate(&state, ("settings", "chrome"), json!({}), true).await;
    let words = "long words ".repeat(20_000);
    let pages = [
        (
            "home",
            json!({"title": "Home", "block:h1/title": "Office", "block:h1/subtitle": "s",
                   "block:t1/markdown": "t"}),
        ),
        (
            "about",
            json!({"title": "About", "block:t2/markdown": "us"}),
        ),
        (
            "long",
            json!({"title": "Long page", "block:l1/markdown": words}),
        ),
        (
            "broken",
            json!({"title": "Broken", "block:b1/markdown": "x"}),
        ),
    ];
    for (slug, fields) in pages {
        let id = page_id(&state, slug).await;
        translate(&state, ("page", &id), fields, true).await;
    }
    let about = page_id(&state, "about").await;
    sqlx::query("UPDATE translation SET data = json_remove(data, '$.title') WHERE target_id = ?")
        .bind(&about)
        .execute(&state.pool)
        .await
        .unwrap();
    let broken = page_id(&state, "broken").await;
    sqlx::query("UPDATE translation SET data = '{' WHERE target_id = ?")
        .bind(&broken)
        .execute(&state.pool)
        .await
        .unwrap();

    let (status, body) = get(&app, "/en").await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body.contains(r#"<a href="/en/long">Long page</a>"#),
        "{body}"
    );
    assert!(body.contains(r#"<a href="/en/about">درباره</a>"#), "{body}");
    assert!(!body.contains(r#"href="/en/broken""#), "{body}");
}
