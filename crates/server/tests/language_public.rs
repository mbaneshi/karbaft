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
async fn persian_site() -> (Router, AppState, String, tempfile::TempDir) {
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
    run(
        state,
        "translation.set",
        json!({"target_type": target.0, "target_id": target.1, "lang": "en",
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
    for slug in ["en", "ar"] {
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
    let h = karb_core::translation::source_hash;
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
    let h = karb_core::translation::source_hash;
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
    let rows = karb_server::translations_view::missing(&state, karb_core::text::Lang::En)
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
