//! Maintenance mode: a switch file closes the site for an upgrade, the smoke
//! test passes by the file's one-time value, and nothing held is lost.

use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{HeaderMap, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakePayments},
    clock,
    config::Config,
    module::Module,
};
use karb_server::app::{AppState, build_app_with};
use karb_server::health::PROBE_MAX_AGE;
use karb_server::maintenance::{FILE, HEADER, SENTENCE};
use karb_site::SiteModule;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tower::ServiceExt;

/// One password for the run, made here: no secret literal in the source.
fn password() -> &'static str {
    static PASSWORD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PASSWORD.get_or_init(|| format!("pw-{:016x}", rand::random::<u64>()))
}

const PASS: &str = "4f1c9a7e2b8d40f6a1c3e5d7b9f02468";

struct T {
    app: Router,
    state: AppState,
    gateway: Arc<FakePayments>,
    dir: tempfile::TempDir,
}

/// A site started with the switch holding `switch`, or without one.
async fn setup(switch: Option<&str>) -> T {
    let dir = tempfile::tempdir().unwrap();
    if let Some(text) = switch {
        std::fs::write(dir.path().join(FILE), text).unwrap();
    }
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let gateway = Arc::new(FakePayments::default());
    let caps = Capabilities::default().with_payments(gateway.clone());
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    create_user(&state.pool, "admin", password(), "admin")
        .await
        .unwrap();
    T {
        app,
        state,
        gateway,
        dir,
    }
}

async fn send(
    t: &T,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> (StatusCode, HeaderMap, String) {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let mut req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    // From this host: the address alone must open nothing.
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([127, 0, 0, 1], 5000))));
    let res = t.app.clone().oneshot(req).await.unwrap();
    let (status, headers) = (res.status(), res.headers().clone());
    let body = res.into_body().collect().await.unwrap().to_bytes();
    (status, headers, String::from_utf8_lossy(&body).into_owned())
}

async fn count(t: &T, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn without_the_switch_nothing_changes() {
    let t = setup(None).await;
    let (status, headers, _) = send(&t, "GET", "/", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!headers.contains_key(HEADER) && !headers.contains_key(header::RETRY_AFTER));
    let (status, _, body) = send(&t, "GET", "/healthz", &[], None).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "ok"));
}

#[tokio::test]
async fn every_door_answers_503_until_the_switch_is_gone() {
    let t = setup(None).await;
    std::fs::write(t.dir.path().join(FILE), PASS).unwrap();
    let (events, sessions) = (count(&t, "event_log").await, count(&t, "sessions").await);
    let login = json!({"username": "admin", "password": password()});
    for (method, uri) in [
        ("GET", "/"),
        ("GET", "/blog"),
        ("GET", "/admin"),
        ("GET", "/static/none.css"),
        ("GET", "/v1/pages"),
        ("POST", "/v1/auth/login"),
        ("POST", "/v1/bot/chat"),
        ("POST", "/v1/mcp"),
        ("POST", "/v1/wallet/topup"),
        ("POST", "/f/contact"),
        ("GET", "/pay/callback?trackId=1"),
        ("DELETE", "/no/such/thing"),
    ] {
        let body = (method == "POST").then(|| login.clone());
        let (status, headers, text) = send(&t, method, uri, &[], body).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{method} {uri}");
        assert_eq!(headers[header::RETRY_AFTER], "120", "{method} {uri}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(headers[HEADER], "on");
        assert_eq!(text, SENTENCE);
    }
    let (_, headers, page) = send(&t, "GET", "/", &[("accept", "text/html")], None).await;
    assert!(
        headers[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    assert!(page.contains(SENTENCE) && page.contains("dir=\"rtl\""));
    assert_eq!(count(&t, "event_log").await, events);
    assert_eq!(count(&t, "sessions").await, sessions);

    let (status, _, body) = send(&t, "GET", "/healthz", &[], None).await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "maintenance"));
    let (_, headers, body) = send(&t, "GET", "/readyz", &[], None).await;
    assert!(!headers.contains_key(HEADER), "{body}");
    assert!(body.contains("\"checks\""), "{body}");

    std::fs::remove_file(t.dir.path().join(FILE)).unwrap();
    let (status, _, _) = send(&t, "GET", "/", &[], None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn only_the_one_time_value_lets_a_request_through() {
    let t = setup(Some(&format!("{PASS}\n"))).await;
    let (status, _, _) = send(&t, "GET", "/", &[(HEADER, PASS)], None).await;
    assert_eq!(status, StatusCode::OK);
    let longer = format!("{PASS}0");
    for wrong in ["", "on", &PASS[..31], longer.as_str()] {
        let (status, _, _) = send(&t, "GET", "/", &[(HEADER, wrong)], None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{wrong:?}");
    }
    let (status, _, _) = send(&t, "GET", "/", &[], None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    // An empty or too short value in the file opens to nobody.
    for weak in ["", "short"] {
        std::fs::write(t.dir.path().join(FILE), weak).unwrap();
        let (status, _, _) = send(&t, "GET", "/", &[(HEADER, weak)], None).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{weak:?}");
    }
}

#[tokio::test]
async fn a_callback_while_closed_is_found_by_the_payment_check_after() {
    let t = setup(Some(PASS)).await;
    // The smoke pass opens a top-up, as a payer did just before the upgrade.
    let (status, headers, _) = send(
        &t,
        "POST",
        "/v1/auth/login",
        &[(HEADER, PASS)],
        Some(json!({"username": "admin", "password": password()})),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let cookie = headers[header::SET_COOKIE].to_str().unwrap();
    let cookie = cookie.split(';').next().unwrap();
    let (status, _, body) = send(
        &t,
        "POST",
        "/v1/wallet/topup",
        &[(HEADER, PASS), ("cookie", cookie)],
        Some(json!({"amount_rial": 500_000})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let start: Value = serde_json::from_str(&body).unwrap();
    let track = start["track_id"].as_str().unwrap().to_owned();
    sqlx::query("UPDATE payment_intent SET at = ?")
        .bind(clock::to_db(
            clock::now_utc() - chrono::Duration::minutes(20),
        ))
        .execute(&t.state.pool)
        .await
        .unwrap();
    t.gateway.pay(&track);

    let (status, _, _) = send(
        &t,
        "GET",
        &format!("/pay/callback?trackId={track}"),
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let balance = async || {
        karb_core::wallet::status(&t.state.pool)
            .await
            .unwrap()
            .balance_rial
    };
    assert_eq!(balance().await, 0, "the payment check waits");

    std::fs::remove_file(t.dir.path().join(FILE)).unwrap();
    for _ in 0..200 {
        if balance().await != 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert_eq!(balance().await, 500_000);
}

#[tokio::test]
async fn the_page_of_a_get_reloads_itself() {
    let t = setup(Some(PASS)).await;
    let html = [("accept", "text/html")];
    let reload = "<meta http-equiv=\"refresh\" content=\"20\">";
    let (status, _, page) = send(&t, "GET", "/pay/callback?trackId=1", &html, None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(page.contains(reload), "{page}");
    // A reload after a POST would not send the form again.
    let (status, _, page) = send(&t, "POST", "/f/contact", &html, None).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        page.contains(SENTENCE) && !page.contains("http-equiv"),
        "{page}"
    );
}

#[tokio::test]
async fn a_long_closure_leaves_the_site_ready() {
    let t = setup(Some(PASS)).await;
    let ready = async || send(&t, "GET", "/readyz", &[], None).await;
    let until_ready = async || {
        for _ in 0..200 {
            if ready().await.0 == StatusCode::OK {
                return;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        panic!("not ready: {}", ready().await.2);
    };
    until_ready().await;
    // As after a closure longer than the probe may be old: the last probe is
    // stale, and only one made while closed can make the site ready again.
    let past = PROBE_MAX_AGE + Duration::from_secs(1);
    t.state
        .readiness
        .set_last_probe_ok(std::time::Instant::now().checked_sub(past));
    assert_eq!(ready().await.0, StatusCode::SERVICE_UNAVAILABLE);
    tokio::time::pause();
    tokio::time::advance(past).await;
    tokio::time::resume();
    until_ready().await;
    let (_, _, body) = send(&t, "GET", "/healthz", &[], None).await;
    assert_eq!(body, "maintenance");
}
