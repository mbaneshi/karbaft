//! The gateway's callback (`GET /pay/callback`), five cases as today's code
//! answers them: paid, not paid, twice, unknown, the gateway silent. Each
//! holds the address the payer is sent to, the wallet, the intent's state and
//! the events. The fake gateway; every value is made up.

use axum::{
    Router,
    body::Body,
    http::{Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use karb_core::{
    auth::create_user,
    capability::{Capabilities, FakePayments},
    config::Config,
    module::Module,
    site::SiteModule,
};
use karb_server::app::{AppState, build_app_with};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tower::ServiceExt;

struct T {
    app: Router,
    state: AppState,
    gateway: Arc<FakePayments>,
    _dir: tempfile::TempDir,
}

async fn setup(with_gateway: bool) -> T {
    let dir = tempfile::tempdir().unwrap();
    let config = Config::minimal(dir.path());
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let gateway = Arc::new(FakePayments::default());
    let caps = if with_gateway {
        Capabilities::default().with_payments(gateway.clone())
    } else {
        Capabilities::default()
    };
    let (app, state) = build_app_with(config, modules, caps).await.unwrap();
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    T {
        app,
        state,
        gateway,
        _dir: dir,
    }
}

/// The real wallet's balance: the callback credits the wallet primitive.
async fn balance(t: &T) -> i64 {
    karb_core::wallet::status(&t.state.pool)
        .await
        .unwrap()
        .balance_rial
}

async fn topups(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM ledger_entry WHERE kind = 'topup'")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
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

async fn json_of(res: Response<Body>) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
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
    res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned()
}

async fn topup(t: &T, cookie: Option<&str>, amount: i64) -> Response<Body> {
    t.app
        .clone()
        .oneshot(req(
            "POST",
            "/v1/wallet/topup",
            cookie,
            Some(json!({"amount_rial": amount})),
        ))
        .await
        .unwrap()
}

async fn callback(t: &T, query: &str) -> String {
    let res = t
        .app
        .clone()
        .oneshot(req("GET", &format!("/pay/callback?{query}"), None, None))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    res.headers()[header::LOCATION].to_str().unwrap().to_owned()
}

/// Opens a top-up of 500,000 rial as the owner: its track id.
async fn opened(t: &T) -> String {
    let cookie = login(&t.app).await;
    let start = json_of(topup(t, Some(&cookie), 500_000).await).await;
    start["track_id"].as_str().unwrap().to_owned()
}

/// What the site holds after a callback: the wallet's balance, the intent's
/// state, and the intent's events in order.
async fn held(t: &T) -> (i64, String, Vec<String>) {
    let state = sqlx::query_scalar("SELECT state FROM payment_intent")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    let events = sqlx::query_scalar(
        "SELECT event FROM event_log WHERE entity_type = 'payment_intent' ORDER BY seq",
    )
    .fetch_all(&t.state.pool)
    .await
    .unwrap();
    (balance(t).await, state, events)
}

fn verifies(t: &T) -> usize {
    t.gateway.verifies.load(Ordering::SeqCst)
}

#[tokio::test]
async fn paid_is_credited_and_sent_to_ok() {
    let t = setup(true).await;
    let track = opened(&t).await;
    let before = held(&t).await;
    assert_eq!((before.0, before.1.as_str()), (0, "redirected"));
    t.gateway.pay(&track);
    let to = callback(&t, &format!("trackId={track}")).await;
    assert_eq!(to, "/admin/wallet?topup=ok");
    let (rial, state, events) = held(&t).await;
    assert_eq!((rial, state.as_str()), (500_000, "verified"));
    assert_eq!(events.len(), before.2.len() + 1, "{events:?}");
    assert_eq!(topups(&t).await, 1);
}

#[tokio::test]
async fn not_paid_is_closed_whatever_the_address_claims() {
    let t = setup(true).await;
    let track = opened(&t).await;
    let before = held(&t).await;
    let to = callback(&t, &format!("trackId={track}&success=1&status=2")).await;
    assert_eq!(to, "/admin/wallet?topup=failed");
    let (rial, state, events) = held(&t).await;
    assert_eq!((rial, state.as_str()), (0, "failed"));
    assert_eq!(events.len(), before.2.len() + 1, "{events:?}");
    assert_eq!(events.last().unwrap(), "payment_intent.not_paid");
    assert_eq!(topups(&t).await, 0);
}

#[tokio::test]
async fn twice_credits_once_and_answers_the_same() {
    let t = setup(true).await;
    let track = opened(&t).await;
    t.gateway.pay(&track);
    let query = format!("trackId={track}");
    let first = callback(&t, &query).await;
    let after_one = held(&t).await;
    let asked = verifies(&t);
    let second = callback(&t, &query).await;
    assert_eq!(first, second);
    assert_eq!(held(&t).await, after_one);
    assert_eq!(verifies(&t), asked, "a settled intent is not asked again");

    // Both at once, on a second top-up: credited once.
    let track = {
        let cookie = login(&t.app).await;
        let start = json_of(topup(&t, Some(&cookie), 500_000).await).await;
        start["track_id"].as_str().unwrap().to_owned()
    };
    t.gateway.pay(&track);
    let query = format!("trackId={track}");
    let (a, b) = tokio::join!(callback(&t, &query), callback(&t, &query));
    for to in [a, b] {
        assert!(
            to == "/admin/wallet?topup=ok" || to == "/admin/wallet?topup=pending",
            "{to}"
        );
    }
    assert_eq!(balance(&t).await, 1_000_000);
    assert_eq!(topups(&t).await, 2);
}

#[tokio::test]
async fn unknown_touches_nothing_and_asks_nobody() {
    let t = setup(true).await;
    let track = opened(&t).await;
    t.gateway.pay(&track);
    let before = held(&t).await;
    for query in ["trackId=424242", "trackId=", "success=1", ""] {
        let to = callback(&t, query).await;
        assert_eq!(to, "/admin/wallet?topup=unknown", "{query:?}");
    }
    assert_eq!(held(&t).await, before);
    assert_eq!(verifies(&t), 0);
}

#[tokio::test]
async fn a_silent_gateway_leaves_it_open_for_later() {
    let t = setup(true).await;
    let track = opened(&t).await;
    t.gateway.pay(&track);
    let before = held(&t).await;
    t.gateway.down.store(true, Ordering::SeqCst);
    let to = callback(&t, &format!("trackId={track}")).await;
    assert_eq!(to, "/admin/wallet?topup=pending");
    assert_eq!(held(&t).await, before);

    // The gateway answers again: the same address settles it.
    t.gateway.down.store(false, Ordering::SeqCst);
    let to = callback(&t, &format!("trackId={track}")).await;
    assert_eq!(to, "/admin/wallet?topup=ok");
    assert_eq!(balance(&t).await, 500_000);
}
