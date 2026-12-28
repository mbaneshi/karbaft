//! Bazdid (visitor analytics v2): privacy guarantees, the beacon's limits,
//! retention, and the read API shapes.

#[path = "common/wait.rs"]
mod wait;
use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use http_body_util::BodyExt;
use karb_core::{auth::create_user, clock::FixedClock, config::Config};
use karb_server::api::bazdid::{
    ClickKind, ClickRow, Devices, Live, Overview, PageRow, Paths, PlaceRow, Report, SourceKind,
    SourceRow,
};
use karb_server::app::{AppState, build_app};
use karb_server::bazdid::View;
use serde_json::json;
use std::sync::Arc;
use tower::ServiceExt;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0";

async fn setup() -> (Router, AppState, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = Config::minimal(dir.path());
    config.trust_proxy = true;
    let (app, state) = build_app(config).await.unwrap();
    (app, state, dir)
}

async fn login(app: &Router, state: &AppState) -> String {
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let res = app
        .clone()
        .oneshot(
            Request::post("/v1/auth/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    json!({"username": "admin", "password": "pw-123456"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn send(app: &Router, req: Request<Body>) -> (StatusCode, String) {
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let b = res.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8_lossy(&b).into_owned())
}

/// A page view from `ip` (through our proxy) with `ua` and extra headers.
async fn visit(app: &Router, path: &str, ip: &str, ua: &str, extra: &[(&str, &str)]) -> String {
    let mut r = Request::get(path)
        .header(header::USER_AGENT, ua)
        .header("x-forwarded-for", ip);
    for (k, v) in extra {
        r = r.header(*k, *v);
    }
    let (s, body) = send(app, r.body(Body::empty()).unwrap()).await;
    assert_eq!(s, StatusCode::OK, "{path}");
    body
}

async fn beacon(
    app: &Router,
    ip: &str,
    ua: &str,
    body: &str,
    extra: &[(&str, &str)],
) -> StatusCode {
    let mut r = Request::post("/a/e")
        .header(header::USER_AGENT, ua)
        .header(header::CONTENT_TYPE, "text/plain;charset=UTF-8")
        .header("x-forwarded-for", ip);
    for (k, v) in extra {
        r = r.header(*k, *v);
    }
    send(app, r.body(Body::from(body.to_owned())).unwrap())
        .await
        .0
}

async fn scalar(state: &AppState, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(&state.pool)
        .await
        .unwrap()
}

async fn flush(state: &AppState) {
    state.analytics.flush(&state.pool).await.unwrap();
    state
        .bazdid
        .flush(&state.pool, state.clock.now())
        .await
        .unwrap();
}

/// Every `visit_*` row count, summed.
async fn visit_rows(state: &AppState) -> i64 {
    let mut n = 0;
    for t in [
        "visit_session",
        "visit_daily_page",
        "visit_daily_source",
        "visit_daily_dim",
        "visit_daily_place",
        "visit_daily_click",
        "visit_daily_flow",
    ] {
        n += scalar(state, &format!("SELECT COUNT(*) FROM {t}")).await;
    }
    n + scalar(
        state,
        "SELECT COALESCE(SUM(visitors + sessions), 0) FROM visit_daily",
    )
    .await
}

fn files_under(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files_under(&p, out);
        } else {
            out.push(p);
        }
    }
}

#[tokio::test]
async fn no_address_or_user_agent_reaches_disk() {
    let (app, state, dir) = setup().await;
    let mut needles = Vec::new();
    for i in 0..40 {
        let ip = format!("2.57.3.{}", 100 + i);
        let ua = format!("{UA} uamarker{i:03}q");
        visit(&app, "/", &ip, &ua, &[]).await;
        visit(&app, "/blog", &ip, &ua, &[("referer", "https://t.me/c/1")]).await;
        let b = r#"{"p":"/blog","s":7,"f":1,"w":390,"c":[["l","/"],["b","تماس"],["t","call"]]}"#;
        assert_eq!(beacon(&app, &ip, &ua, b, &[]).await, StatusCode::NO_CONTENT);
        needles.push(ip);
        needles.push(format!("uamarker{i:03}q"));
    }
    flush(&state).await;
    // Close the sessions too, so their final rows and flows are written.
    state
        .bazdid
        .flush(&state.pool, Utc::now() + Duration::minutes(31))
        .await
        .unwrap();
    assert_eq!(
        scalar(&state, "SELECT COUNT(*) FROM visit_session").await,
        40
    );
    assert_eq!(
        scalar(
            &state,
            "SELECT COUNT(*) FROM visit_session WHERE closed = 1"
        )
        .await,
        40
    );
    sqlx::query("PRAGMA wal_checkpoint(TRUNCATE)")
        .execute(&state.pool)
        .await
        .unwrap();

    let mut files = Vec::new();
    files_under(dir.path(), &mut files);
    assert!(!files.is_empty());
    for f in files {
        let bytes = std::fs::read(&f).unwrap();
        for n in &needles {
            assert!(
                !bytes.windows(n.len()).any(|w| w == n.as_bytes()),
                "{n} found in {}",
                f.display()
            );
        }
    }
    // The full user agent is not there either (its families are).
    let browsers: Vec<String> =
        sqlx::query_scalar("SELECT key FROM visit_daily_dim WHERE dim = 'browser'")
            .fetch_all(&state.pool)
            .await
            .unwrap();
    assert_eq!(browsers, ["firefox"]);
}

#[tokio::test]
async fn gpc_and_dnt_give_counts_only() {
    let (app, state, _d) = setup().await;
    visit(&app, "/", "2.57.3.1", UA, &[("sec-gpc", "1")]).await;
    visit(&app, "/blog", "2.57.3.2", UA, &[("dnt", "1")]).await;
    let b = r#"{"p":"/blog","s":5,"f":1,"w":1400}"#;
    assert_eq!(
        beacon(&app, "2.57.3.2", UA, b, &[("dnt", "1")]).await,
        StatusCode::NO_CONTENT
    );
    assert_eq!(state.bazdid.live(Utc::now()).0, 0);
    flush(&state).await;
    assert_eq!(
        scalar(&state, "SELECT COUNT(*) FROM visit_session").await,
        0
    );
    assert_eq!(
        scalar(&state, "SELECT COALESCE(SUM(visitors), 0) FROM visit_daily").await,
        0
    );
    assert_eq!(
        scalar(&state, "SELECT SUM(views) FROM visit_daily_page").await,
        2
    );
    assert_eq!(
        scalar(&state, "SELECT SUM(seconds) FROM visit_daily_page").await,
        5
    );
    assert_eq!(
        scalar(
            &state,
            "SELECT COALESCE(SUM(visitors), 0) FROM visit_daily_page"
        )
        .await,
        0
    );
}

#[tokio::test]
async fn the_beacon_is_rate_limited_capped_and_same_origin() {
    let (app, _state, _d) = setup().await;
    let ok = r#"{"p":"/","s":1}"#;
    for _ in 0..60 {
        assert_eq!(
            beacon(&app, "2.57.3.9", UA, ok, &[]).await,
            StatusCode::NO_CONTENT
        );
    }
    assert_eq!(
        beacon(&app, "2.57.3.9", UA, ok, &[]).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    // Another address has its own budget.
    assert_eq!(
        beacon(&app, "2.57.3.10", UA, ok, &[]).await,
        StatusCode::NO_CONTENT
    );

    let big = format!(r#"{{"p":"/","s":1,"c":[["b","{}"]]}}"#, "x".repeat(3000));
    assert_eq!(
        beacon(&app, "2.57.3.11", UA, &big, &[]).await,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        beacon(&app, "2.57.3.11", UA, "nope", &[]).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        beacon(
            &app,
            "2.57.3.11",
            UA,
            ok,
            &[("sec-fetch-site", "cross-site")]
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        beacon(
            &app,
            "2.57.3.11",
            UA,
            ok,
            &[("origin", "https://evil.example"), ("host", "example.ir")]
        )
        .await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        beacon(
            &app,
            "2.57.3.11",
            UA,
            ok,
            &[("sec-fetch-site", "same-origin")]
        )
        .await,
        StatusCode::NO_CONTENT
    );
}

#[tokio::test]
async fn bots_are_ignored() {
    let (app, state, _d) = setup().await;
    for ua in [
        "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
        "curl/8.0",
    ] {
        visit(&app, "/", "2.57.3.1", ua, &[]).await;
        let b = r#"{"p":"/","s":9,"f":1,"w":800,"c":[["t","call"]]}"#;
        assert_eq!(
            beacon(&app, "2.57.3.1", ua, b, &[]).await,
            StatusCode::NO_CONTENT
        );
    }
    flush(&state).await;
    assert_eq!(visit_rows(&state).await, 0);
    assert_eq!(state.bazdid.live(Utc::now()).0, 0);
}

#[tokio::test]
async fn retention_removes_old_sessions_and_keeps_aggregates() {
    let (_app, state, _d) = setup().await;
    let now = Utc::now();
    let old = now - Duration::days(40);
    let view = |client: &'static str| View {
        path: "/",
        source: None,
        user_agent: Some(UA),
        client,
        ip: None,
        private: false,
    };
    state.bazdid.view(&view("2.57.3.1"), old);
    state.bazdid.flush(&state.pool, old).await.unwrap();
    state
        .bazdid
        .flush(&state.pool, old + Duration::minutes(31))
        .await
        .unwrap();
    state.bazdid.view(&view("2.57.3.2"), now);
    state.bazdid.flush(&state.pool, now).await.unwrap();
    // 2, or 1 if the app's start-up sweep already ran (it races this test).
    let before = scalar(&state, "SELECT COUNT(*) FROM visit_session").await;
    assert!((1..=2).contains(&before), "{before}");

    let defs = state.modules.retained_entities();
    let r = karb_core::retention::sweep(&state.pool, &defs, Arc::new(FixedClock(now)))
        .await
        .unwrap();
    // The app's own start-up sweep may have removed the old row first, so
    // check the end state rather than which sweep did the delete.
    assert!(r.visit_sessions <= 1, "{}", r.visit_sessions);
    let left: Vec<String> = sqlx::query_scalar("SELECT day FROM visit_session")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(left, [state.bazdid.day_of(now)]);
    // The old day's aggregates stay.
    let old_day = state.bazdid.day_of(old);
    let (views, entries, sessions): (i64, i64, i64) = sqlx::query_as(
        "SELECT p.views, p.entries, d.sessions FROM visit_daily_page p \
         JOIN visit_daily d ON d.day = p.day WHERE p.day = ? AND p.path = '/'",
    )
    .bind(&old_day)
    .fetch_one(&state.pool)
    .await
    .unwrap();
    assert_eq!((views, entries, sessions), (1, 1, 1));
    assert_eq!(
        scalar(
            &state,
            &format!("SELECT COUNT(*) FROM visit_daily_flow WHERE day = '{old_day}'")
        )
        .await,
        1
    );
}

#[tokio::test]
async fn a_restart_closes_sessions_left_open() {
    let (_app, state, d) = setup().await;
    let now = Utc::now();
    state.bazdid.view(
        &View {
            path: "/",
            source: None,
            user_agent: Some(UA),
            client: "2.57.3.1",
            ip: None,
            private: false,
        },
        now,
    );
    state.bazdid.flush(&state.pool, now).await.unwrap();
    assert_eq!(
        scalar(
            &state,
            "SELECT COUNT(*) FROM visit_session WHERE closed = 0"
        )
        .await,
        1
    );
    // A fresh process on the same data: the old row is closed into the
    // aggregates on its first flush.
    let mut config = Config::minimal(d.path());
    config.trust_proxy = true;
    let (_app2, state2) = build_app(config).await.unwrap();
    state2.bazdid.flush(&state2.pool, now).await.unwrap();
    assert_eq!(
        scalar(
            &state2,
            "SELECT COUNT(*) FROM visit_session WHERE closed = 0"
        )
        .await,
        0
    );
    assert_eq!(
        scalar(
            &state2,
            "SELECT COALESCE(SUM(sessions), 0) FROM visit_daily"
        )
        .await,
        1
    );
}

async fn get<T: serde::de::DeserializeOwned>(app: &Router, cookie: &str, uri: &str) -> T {
    let (s, b) = send(
        app,
        Request::get(uri)
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{uri}: {b}");
    serde_json::from_str(&b).unwrap_or_else(|e| panic!("{uri}: {e}: {b}"))
}

#[tokio::test]
async fn the_read_apis_return_the_contract_shapes() {
    let (app, state, _d) = setup().await;
    let cookie = login(&app, &state).await;
    // One visitor through two proxies: only our proxy's (last) entry counts,
    // so the differing first hop does not split them (ruling 6).
    let phone = "Mozilla/5.0 (Linux; Android 14; SM-S918B) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0 Mobile Safari/537.36";
    visit(
        &app,
        "/",
        "198.51.100.1, 2.182.214.10",
        phone,
        &[("referer", "https://www.google.com/")],
    )
    .await;
    visit(
        &app,
        "/blog",
        "198.51.100.2, 2.182.214.10",
        phone,
        &[("referer", "http://example.ir/"), ("host", "example.ir")],
    )
    .await;
    let b = r#"{"p":"/blog","s":20,"f":1,"w":390,"c":[["t","call"],["l","/"]]}"#;
    assert_eq!(
        beacon(&app, "2.182.214.10", phone, b, &[]).await,
        StatusCode::NO_CONTENT
    );
    // A second visitor, desktop, abroad.
    visit(&app, "/", "8.8.8.8", UA, &[]).await;

    let live: Live = get(&app, &cookie, "/v1/bazdid/live").await;
    assert_eq!(live.visitors, 2);
    assert_eq!(live.pages.len(), 2);
    // the latest view, to the minute only
    assert!(
        live.last_seen
            .as_deref()
            .is_some_and(|t| t.ends_with(":00Z"))
    );

    // Close the sessions so entries, exits and flows are counted.
    flush(&state).await;
    state
        .bazdid
        .flush(&state.pool, Utc::now() + Duration::minutes(31))
        .await
        .unwrap();

    let today = state.bazdid.day_of(Utc::now());
    let q = format!("from={today}&to={today}");

    let o: Overview = get(
        &app,
        &cookie,
        &format!("/v1/bazdid/overview?{q}&compare=true"),
    )
    .await;
    assert_eq!((o.totals.visitors, o.totals.views), (2, 3));
    assert_eq!(o.totals.avg_seconds, 20.0);
    assert_eq!(o.totals.bounce_rate, 0.5);
    assert_eq!(o.trend.len(), 1);
    assert_eq!(o.previous.unwrap().views, 0);

    let p: Report<PageRow> = get(&app, &cookie, &format!("/v1/bazdid/pages?{q}")).await;
    let root = p.rows.iter().find(|r| r.path == "/").unwrap();
    assert_eq!(
        (root.views, root.visitors, root.entries, root.exits),
        (2, 2, 2, 1)
    );
    let blog = p.rows.iter().find(|r| r.path == "/blog").unwrap();
    assert_eq!((blog.avg_seconds, blog.exits), (20.0, 1));
    let one: Report<PageRow> = get(&app, &cookie, &format!("/v1/bazdid/pages?{q}&limit=1")).await;
    assert_eq!((one.rows.len(), one.more), (1, 1));

    let s: Report<SourceRow> = get(&app, &cookie, &format!("/v1/bazdid/sources?{q}")).await;
    let kinds: Vec<_> = s.rows.iter().map(|r| (r.host.as_str(), r.kind)).collect();
    assert!(kinds.contains(&("www.google.com", SourceKind::Search)));
    assert!(kinds.contains(&("", SourceKind::Direct)));
    assert!(
        !kinds.iter().any(|k| k.0 == "example.ir"),
        "internal is not a source"
    );

    let d: Devices = get(&app, &cookie, &format!("/v1/bazdid/devices?{q}")).await;
    let key = |v: &[karb_server::api::bazdid::Count], k: &str| {
        v.iter().find(|c| c.key == k).map(|c| (c.views, c.visitors))
    };
    assert_eq!(key(&d.classes, "phone"), Some((2, 1)));
    assert_eq!(key(&d.classes, "desktop"), Some((1, 1)));
    assert_eq!(key(&d.os, "android"), Some((2, 1)));
    assert_eq!(key(&d.browsers, "chrome"), Some((2, 1)));
    assert_eq!(key(&d.screens, "360-479"), Some((1, 1)));

    let pl: Report<PlaceRow> = get(&app, &cookie, &format!("/v1/bazdid/places?{q}")).await;
    let shiraz = pl
        .rows
        .iter()
        .find(|r| r.city.as_deref() == Some("شیراز"))
        .unwrap();
    assert_eq!(
        (
            shiraz.province.as_str(),
            shiraz.country.as_str(),
            shiraz.views
        ),
        ("IR-07", "IR", 2)
    );
    assert!(
        pl.rows
            .iter()
            .any(|r| r.province == "IR-07" && r.city.is_none())
    );
    assert!(
        pl.rows
            .iter()
            .any(|r| r.country == "US" && r.city.is_none())
    );

    let c: Report<ClickRow> = get(&app, &cookie, &format!("/v1/bazdid/clicks?{q}")).await;
    assert!(
        c.rows
            .iter()
            .any(|r| r.kind == ClickKind::Tracked && r.target == "call" && r.path == "/blog")
    );
    assert!(
        c.rows
            .iter()
            .any(|r| r.kind == ClickKind::Link && r.target == "/")
    );

    let paths: Paths = get(&app, &cookie, &format!("/v1/bazdid/paths?{q}")).await;
    assert_eq!(paths.sessions, 2);
    assert_eq!(paths.avg_session_seconds, 10.0);
    assert!(
        paths
            .flows
            .iter()
            .any(|f| f.steps == ["/", "/blog"] && f.sessions == 1)
    );
    assert!(
        paths
            .flows
            .iter()
            .any(|f| f.steps == ["/"] && f.sessions == 1)
    );

    // Bad ranges are refused; reports need a session.
    let (s, _) = send(
        &app,
        Request::get(format!("/v1/bazdid/pages?from={today}&to=2000-01-01"))
            .header(header::COOKIE, &cookie)
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    let (s, _) = send(
        &app,
        Request::get(format!("/v1/bazdid/pages?{q}"))
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn public_pages_carry_the_beacon() {
    let (app, _state, _d) = setup().await;
    let body = visit(&app, "/", "2.57.3.1", UA, &[]).await;
    assert!(body.contains("<script data-bazdid>"));
    assert!(body.contains("sendBeacon('/a/e'"));
    // The beacon itself stores nothing in the browser.
    let beacon = &body[body.find("<script data-bazdid>").unwrap()..];
    let beacon = &beacon[..beacon.find("</script>").unwrap()];
    assert!(!beacon.contains("localStorage") && !beacon.contains("cookie"));
    // The only browser storage on a public page is the visitor's own
    // light/dark choice, written when they press the switch; no cookie.
    assert_eq!(body.matches("localStorage.setItem").count(), 1);
    assert!(!body.contains("cookie"));
}

#[tokio::test]
async fn a_full_beacon_limit_tells_the_wait_that_is_left() {
    let (app, state, _d) = setup().await;
    let ago = karb_core::clock::Clock::now(state.clock.as_ref()) - chrono::Duration::seconds(15);
    for _ in 0..60 {
        state.beacon_limiter.record("2.57.3.11", ago);
    }
    let req = Request::post("/a/e")
        .header(header::USER_AGENT, UA)
        .header("x-forwarded-for", "2.57.3.11")
        .body(Body::from(r#"{"p":"/","s":1}"#))
        .unwrap();
    let res = app.oneshot(req).await.unwrap();
    wait::told_of(res.status(), res.headers(), 60, 15);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    assert!(body.is_empty(), "the header only");
}
