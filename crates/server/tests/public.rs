use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, config::Config};
use karb_server::{
    app::{AppState, build_app},
    render::Renderer,
};
use serde_json::{Value, json};
use std::time::Duration;
use tower::ServiceExt;

const RUNAWAY: &str =
    "{% for i in range(100000) %}{% for j in range(100000) %}{{ j }}{% endfor %}{% endfor %}";

fn config_in(dir: &tempfile::TempDir) -> Config {
    Config::minimal(dir.path())
}

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(config_in(&dir)).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    (app, state, dir)
}

fn req(method: &str, uri: &str, cookie: Option<&str>, body: Option<Value>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

async fn text_of(res: Response<Body>) -> String {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}

async fn get_page(app: &Router, uri: &str) -> (StatusCode, String) {
    let res = app
        .clone()
        .oneshot(req("GET", uri, None, None))
        .await
        .unwrap();
    let status = res.status();
    (status, text_of(res).await)
}

async fn login(app: &Router) -> String {
    let res = app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/auth/login",
            None,
            Some(json!({"username": "admin", "password": "pw-123456"})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let set = res.headers()[header::SET_COOKIE].to_str().unwrap();
    set.split(';').next().unwrap().to_owned()
}

async fn rename(app: &Router, cookie: &str, name: &str) {
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(cookie), None))
        .await
        .unwrap();
    let got: Value = serde_json::from_str(&text_of(res).await).unwrap();
    let version = got["version"].as_i64().unwrap();
    let mut value = got["value"].clone();
    value["name"] = json!(name);
    let res = app
        .clone()
        .oneshot(req(
            "PUT",
            "/v1/settings/site",
            Some(cookie),
            Some(json!({"value": value, "version": version})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

/// Polls `GET /` for up to 1 s until the body contains `needle`.
async fn page_eventually_contains(app: &Router, needle: &str) -> String {
    let mut body = String::new();
    for _ in 0..20 {
        let (status, b) = get_page(app, "/").await;
        assert_eq!(status, StatusCode::OK);
        body = b;
        if body.contains(needle) {
            return body;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("page never contained {needle:?}; last body:\n{body}");
}

#[tokio::test]
async fn home_shows_default_name() {
    let (app, _s, _d) = setup().await;
    let res = app
        .clone()
        .oneshot(req("GET", "/", None, None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    let body = text_of(res).await;
    assert!(body.contains("سایت من"));
    assert!(body.contains(r#"<html lang="fa" dir="rtl">"#));
}

#[tokio::test]
async fn rename_updates_page_without_restart() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    rename(&app, &cookie, "دفتر نقشه‌برداری").await;
    let body = page_eventually_contains(&app, "دفتر نقشه‌برداری").await;
    assert!(!body.contains("سایت من"));
}

#[tokio::test]
async fn persian_name_roundtrips_to_page() {
    let (app, _s, _d) = setup().await;
    let cookie = login(&app).await;
    let name = "سامانهٔ تست‌ها for Shiraz ۱۴۰۵ <b>";
    assert!(name.contains('\u{200C}'));
    rename(&app, &cookie, name).await;

    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got: Value = serde_json::from_str(&text_of(res).await).unwrap();
    assert_eq!(got["value"]["name"].as_str().unwrap(), name);

    let body = page_eventually_contains(&app, "Shiraz").await;
    assert!(body.contains("تست‌ها"));
    assert!(body.contains("&lt;b&gt;"));
    assert!(!body.contains("<b>"));
}

#[tokio::test]
async fn runaway_template_hits_fuel_limit() {
    // (a) the renderer itself refuses a runaway loop.
    let themes = tempfile::tempdir().unwrap();
    std::fs::write(themes.path().join("home.html"), RUNAWAY).unwrap();
    let renderer = Renderer::new(Some(themes.path().to_path_buf()));
    let err = renderer
        .render("home.html", minijinja::Value::UNDEFINED)
        .unwrap_err();
    assert_eq!(err.kind(), minijinja::ErrorKind::OutOfFuel);

    // (b) through the app: 500, no hang, and the server keeps serving.
    let dir = tempfile::tempdir().unwrap();
    let active = dir.path().join("themes/active");
    std::fs::create_dir_all(&active).unwrap();
    std::fs::write(active.join("home.html"), RUNAWAY).unwrap();
    let (app, _state) = build_app(config_in(&dir)).await.unwrap();

    let res = tokio::time::timeout(
        Duration::from_secs(5),
        app.clone().oneshot(req("GET", "/", None, None)),
    )
    .await
    .expect("runaway render must not hang")
    .unwrap();
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );

    let res = app
        .clone()
        .oneshot(req("GET", "/static/vazirmatn.woff2", None, None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "font/woff2");
    assert_eq!(res.headers()["x-content-type-options"], "nosniff");
    let (status, _) = get_page(&app, "/static/nope.css").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = get_page(&app, "/static/..%2F..%2Fkarb.db").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn no_foreign_hosts_in_page() {
    let (app, state, _d) = setup().await;
    let (status, body) = get_page(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    let base = state.config.base_url.as_str().to_owned();
    // The developer credit is a plain outbound link (nothing is loaded
    // from it); it is the one other origin a default page names.
    let credit = "https://mbaneshi.ir\" rel=\"noopener\"";
    for scheme in ["http://", "https://"] {
        for (idx, _) in body.match_indices(scheme) {
            assert!(
                body[idx..].starts_with(&base) || body[idx..].starts_with(credit),
                "foreign origin in page at {idx}"
            );
        }
    }
}

#[tokio::test]
async fn hostile_error_template_cannot_stall_the_500_path() {
    let dir = tempfile::tempdir().unwrap();
    let active = dir.path().join("themes/active");
    std::fs::create_dir_all(&active).unwrap();
    std::fs::write(active.join("home.html"), RUNAWAY).unwrap();
    std::fs::write(active.join("error.html"), RUNAWAY).unwrap();
    let (app, _state) = build_app(config_in(&dir)).await.unwrap();

    let res = tokio::time::timeout(
        Duration::from_secs(5),
        app.clone().oneshot(req("GET", "/", None, None)),
    )
    .await
    .expect("error page must not hang")
    .unwrap();
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = text_of(res).await;
    assert!(body.contains("خطای داخلی"));
    assert!(!body.contains("99999"));
}

#[tokio::test]
async fn healthz_is_ok_when_db_answers() {
    let (app, _state, _dir) = setup().await;
    let (status, body) = get_page(&app, "/healthz").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "ok");
}

#[tokio::test]
async fn public_chrome_icon_switch_and_script_budget() {
    let (app, _state, _d) = setup().await;
    let (status, body) = get_page(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    // The site icon is a same-origin file (never a data: placeholder).
    assert!(body.contains("<link rel=\"icon\" href=\"/admin/favicon.svg\""));
    assert!(!body.contains("href=\"data:"));
    // The name links home, in the header and the footer; with no logo
    // uploaded there is no picture beside it.
    let brand = "<a class=\"brand\" href=\"/\">";
    assert!(body.matches(brand).count() >= 2);
    assert!(!body.contains("<img class=\"brand-mark\""));
    // The light/dark switch is hidden until the script shows it (no JS:
    // the OS decides).
    assert!(body.contains("data-mode-switch aria-label=\"حالت تیره\" hidden>"));
    // The footer repeats the menu. A new site has no posts, so its automatic
    // menu has no blog link yet (#188; `auto_menu.rs` covers the rest).
    let footer = &body[body.find("<footer").unwrap()..];
    assert!(!footer.contains("href=\"/blog\""));
    assert!(footer.contains("href=\"/admin/\""));
    // Decorative script (everything but the analytics beacon) stays far
    // below the 2 KiB gzipped budget: even uncompressed it is under 2 KiB.
    let decorative: usize = body
        .split("<script")
        .skip(1)
        .filter(|s| !s.starts_with(" data-bazdid"))
        .map(|s| s.find("</script>").unwrap())
        .sum();
    assert!(decorative < 2048, "decorative script is {decorative} bytes");
    // One tab-title separator for the site and the dashboard: «·».
    let (_, blog) = get_page(&app, "/blog").await;
    assert!(blog.contains("<title>وبلاگ · "));
}

#[tokio::test]
async fn tagline_becomes_meta_description_escaped() {
    let (app, _s, _d) = setup().await;
    // A new site has no tagline, so no empty description tag either.
    let (_, before) = get_page(&app, "/").await;
    assert!(!before.contains("name=\"description\""));

    let cookie = login(&app).await;
    let res = app
        .clone()
        .oneshot(req("GET", "/v1/settings/site", Some(&cookie), None))
        .await
        .unwrap();
    let got: Value = serde_json::from_str(&text_of(res).await).unwrap();
    let version = got["version"].as_i64().unwrap();
    let mut value = got["value"].clone();
    value["tagline"] = json!("نوبت‌دهی آنلاین برای کلینیک \"آرت\" <b>");
    let res = app
        .clone()
        .oneshot(req(
            "PUT",
            "/v1/settings/site",
            Some(&cookie),
            Some(json!({"value": value, "version": version})),
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = page_eventually_contains(&app, "name=\"description\"").await;
    assert!(body.contains("content=\"نوبت‌دهی آنلاین برای کلینیک &quot;آرت&quot; &lt;b&gt;\""));
    // Inner pages carry it too.
    let (_, blog) = get_page(&app, "/blog").await;
    assert!(blog.contains("name=\"description\""));
}

#[tokio::test]
async fn a_header_that_stays_writes_its_rule_and_a_site_without_it_gets_todays_bytes() {
    let (app, _state, _d) = setup().await;
    let cookie = login(&app).await;
    let (_, never) = get_page(&app, "/").await;
    assert!(!never.contains("data-stay") && !never.contains("scroll-padding"));
    let set = async |stay: bool, version: i64| {
        let res = app
            .clone()
            .oneshot(req(
                "PUT",
                "/v1/settings/chrome",
                Some(&cookie),
                Some(json!({"value": {"header_stay": stay}, "version": version})),
            ))
            .await
            .unwrap();
        let status = res.status();
        assert!(status.is_success(), "{status} {}", text_of(res).await);
    };
    set(true, 0).await;
    let (_, on) = get_page(&app, "/").await;
    assert!(
        on.contains("<nav class=\"site-nav\" data-stay aria-label="),
        "{on}"
    );
    // The one rule, from the tablet screen up, on a screen at least as tall.
    assert!(
        on.contains("@media (min-width:40rem) and (min-height:40rem){.site-nav[data-stay]{position:sticky;inset-block-start:0;z-index:10}html:has(.site-nav[data-stay]){scroll-padding-block-start:5rem}"),
        "{on}"
    );
    // Set back, the page is byte for byte what it was.
    set(false, 1).await;
    let (_, off) = get_page(&app, "/").await;
    assert_eq!(off, never);
}
