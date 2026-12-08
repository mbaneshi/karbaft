use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use ground_core::{auth::create_user, config::Config};
use ground_server::app::{AppState, build_app};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) Firefox/130.0";

async fn setup() -> (Router, AppState, String, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        bind: "127.0.0.1:0".parse().unwrap(),
        base_url: "http://127.0.0.1/".parse().unwrap(),
        key_file: None,
        timezone: "Asia/Tehran".into(),
        bale: None,
        ai: vec![],
        trust_proxy: false,
        sms: vec![],
        wallet: None,
        zibal: None,
    };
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

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let b = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(b.to_vec()).unwrap())
}

async fn visit(app: &Router, uri: &str, ua: &str, referer: Option<&str>) -> StatusCode {
    let mut r = Request::get(uri).header(header::USER_AGENT, ua);
    if let Some(r_) = referer {
        r = r.header(header::REFERER, r_);
    }
    send(app, r.body(Body::empty()).unwrap()).await.0
}

async fn report(app: &Router, cookie: &str, q: &str) -> (StatusCode, Value) {
    let (s, b) = send(
        app,
        Request::get(format!("/v1/analytics{q}"))
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    (s, serde_json::from_str(&b).unwrap_or(Value::Null))
}

#[tokio::test]
async fn only_successful_public_html_views_are_counted() {
    let (app, state, cookie, _d) = setup().await;
    // Counted: the built-in home page and the blog list (two paths).
    assert_eq!(
        visit(&app, "/?utm=1", UA, Some("https://t.me/chan/12?x=1")).await,
        StatusCode::OK
    );
    assert_eq!(visit(&app, "/blog", UA, None).await, StatusCode::OK);
    // Not counted: 404, bot, no user agent, asset, robots, dashboard API.
    assert_eq!(visit(&app, "/nope", UA, None).await, StatusCode::NOT_FOUND);
    visit(&app, "/", "Googlebot/2.1", None).await;
    send(&app, Request::get("/").body(Body::empty()).unwrap()).await;
    visit(&app, "/static/missing.css", UA, None).await;
    visit(&app, "/robots.txt", UA, None).await;
    send(
        &app,
        Request::get("/v1/auth/me")
            .header(header::COOKIE, &cookie)
            .header(header::USER_AGENT, UA)
            .body(Body::empty())
            .unwrap(),
    )
    .await;

    assert_eq!(state.analytics.buffered_keys(), 2);
    let (status, r) = report(&app, &cookie, "?days=7").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(r["total"], 2);
    let pages: Vec<(&str, i64)> = r["top_pages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["path"].as_str().unwrap(), p["views"].as_i64().unwrap()))
        .collect();
    assert_eq!(pages, [("/", 1), ("/blog", 1)]);
    assert_eq!(
        r["top_referrers"],
        json!([{"host": "t.me", "views": 1}]),
        "host only: no path, no query"
    );
}

#[tokio::test]
async fn report_has_a_zero_filled_day_per_day_and_dropped_count() {
    let (app, _s, cookie, _d) = setup().await;
    visit(&app, "/", UA, None).await;
    for (days, n) in [(7, 7), (30, 30), (90, 90)] {
        let (status, r) = report(&app, &cookie, &format!("?days={days}")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(r["days"], days);
        assert_eq!(r["per_day"].as_array().unwrap().len(), n);
        assert_eq!(r["per_day"][n - 1]["views"], 1, "today is last");
        assert_eq!(r["per_day"][0]["views"], 0);
        assert_eq!(r["dropped"], 0);
    }
    // Default window is 30 days.
    assert_eq!(report(&app, &cookie, "").await.1["days"], 30);
}

#[tokio::test]
async fn flush_adds_to_existing_rows() {
    let (app, state, cookie, _d) = setup().await;
    visit(&app, "/", UA, None).await;
    visit(&app, "/", UA, None).await;
    assert_eq!(state.analytics.flush(&state.pool).await.unwrap(), 1);
    visit(&app, "/", UA, None).await;
    assert_eq!(state.analytics.flush(&state.pool).await.unwrap(), 1);
    assert_eq!(state.analytics.flush(&state.pool).await.unwrap(), 0);
    let rows: Vec<(String, String, String, i64)> =
        sqlx::query_as("SELECT day, path, referrer_host, views FROM pageview_daily")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1, "one row per (day, path, referrer)");
    assert_eq!(
        (rows[0].1.as_str(), rows[0].2.as_str(), rows[0].3),
        ("/", "", 3)
    );
    assert_eq!(report(&app, &cookie, "?days=7").await.1["total"], 3);
}

#[tokio::test]
async fn the_api_needs_a_session_and_a_valid_window() {
    let (app, _s, cookie, _d) = setup().await;
    let (status, _) = send(
        &app,
        Request::get("/v1/analytics").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = report(&app, &cookie, "?days=5").await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}
