//! #92 over HTTP, with the real Zibal adapter against an in-process gateway
//! that answers like Zibal's sandbox: an end user buys a plan, the gateway
//! calls back, the entitlement is granted once; receipts, refunds and the
//! dashboard API. The end user's subject comes from a stub source (the real
//! one is end-user sign-in, #91).

use async_trait::async_trait;
use axum::{
    Json, Router,
    body::Body,
    extract::State,
    http::{HeaderMap, Request, Response, StatusCode, header},
    routing::post,
};
use ground_core::{
    auth::create_user, capability::Capabilities, config::Config, module::Module, site::SiteModule,
};
use ground_provider_zibal::{SANDBOX_MERCHANT, Zibal};
use ground_server::app::{AppState, build_app_with};
use ground_server::plans::SubjectSource;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tower::ServiceExt;

// ------------------------------------------------- a sandbox-like gateway

#[derive(Clone, Debug)]
struct Payment {
    amount: i64,
    order_id: String,
    /// Zibal's inquiry status: -1 waiting, 2 paid, 1 verified, 3 cancelled.
    status: i64,
    /// What the gateway reports as paid (a test may make it differ).
    paid: i64,
}

#[derive(Clone, Default)]
struct Sandbox {
    payments: Arc<Mutex<HashMap<i64, Payment>>>,
    next: Arc<AtomicI64>,
    verifies: Arc<AtomicUsize>,
}

impl Sandbox {
    fn with(&self, track: &str, f: impl FnOnce(&mut Payment)) {
        let id: i64 = track.parse().unwrap();
        f(self.payments.lock().unwrap().get_mut(&id).unwrap());
    }
    fn pay(&self, track: &str) {
        self.with(track, |p| p.status = 2);
    }
}

fn merchant_ok(body: &Value) -> bool {
    body["merchant"] == SANDBOX_MERCHANT
}

async fn z_request(State(s): State<Sandbox>, Json(b): Json<Value>) -> Json<Value> {
    if !merchant_ok(&b) {
        return Json(json!({"result": 102, "message": "merchant یافت نشد."}));
    }
    let amount = b["amount"].as_i64().unwrap_or(0);
    if amount < 1_000 {
        return Json(json!({"result": 105, "message": "amount بایستی بزرگتر از 1,000 ریال باشد."}));
    }
    let id = 15_966_442_233_000 + s.next.fetch_add(1, Ordering::SeqCst);
    s.payments.lock().unwrap().insert(
        id,
        Payment {
            amount,
            order_id: b["orderId"].as_str().unwrap_or("").to_owned(),
            status: -1,
            paid: amount,
        },
    );
    Json(json!({"trackId": id, "result": 100, "message": "success"}))
}

fn settled(id: i64, p: &Payment) -> Value {
    json!({"paidAt": "2026-12-07T13:43:01.053000", "amount": p.paid, "result": 100,
           "status": 1, "refNumber": 12000 + id % 1000, "cardNumber": "62741****44",
           "orderId": p.order_id, "message": "success"})
}

async fn z_verify(State(s): State<Sandbox>, Json(b): Json<Value>) -> Json<Value> {
    s.verifies.fetch_add(1, Ordering::SeqCst);
    if !merchant_ok(&b) {
        return Json(json!({"result": 102}));
    }
    let id = b["trackId"].as_i64().unwrap_or(0);
    let mut m = s.payments.lock().unwrap();
    let Some(p) = m.get_mut(&id) else {
        return Json(json!({"result": 203, "message": "trackId نامعتبر می‌باشد."}));
    };
    Json(match p.status {
        2 => {
            p.status = 1;
            settled(id, p)
        }
        1 => json!({"result": 201, "message": "قبلا تایید شده"}),
        _ => {
            json!({"result": 202, "status": 3, "message": "سفارش پرداخت نشده یا ناموفق بوده است."})
        }
    })
}

async fn z_inquiry(State(s): State<Sandbox>, Json(b): Json<Value>) -> Json<Value> {
    let id = b["trackId"].as_i64().unwrap_or(0);
    let m = s.payments.lock().unwrap();
    let Some(p) = m.get(&id) else {
        return Json(json!({"result": 203}));
    };
    let mut v = settled(id, p);
    v["status"] = json!(p.status);
    if p.status == -1 {
        v["amount"] = json!(p.amount);
    }
    Json(v)
}

async fn sandbox() -> (url::Url, Sandbox) {
    let s = Sandbox::default();
    let app = Router::new()
        .route("/v1/request", post(z_request))
        .route("/v1/verify", post(z_verify))
        .route("/v1/inquiry", post(z_inquiry))
        .with_state(s.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), s)
}

// ------------------------------------------------- the site

/// Test stand-in for end-user sign-in (#91): the subject is a header.
struct HeaderSubject;

#[async_trait]
impl SubjectSource for HeaderSubject {
    async fn subject(&self, headers: &HeaderMap) -> Option<String> {
        headers
            .get("x-test-subject")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    }
}

struct T {
    app: Router,
    state: AppState,
    gateway: Sandbox,
    cookie: String,
    _dir: tempfile::TempDir,
}

async fn setup() -> T {
    let dir = tempfile::tempdir().unwrap();
    let (base, gateway) = sandbox().await;
    let zibal = Zibal::new(SANDBOX_MERCHANT.into(), base, Duration::from_secs(5)).unwrap();
    let caps = Capabilities::default().with_payments(Arc::new(zibal));
    let modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    let (app, state) = build_app_with(Config::minimal(dir.path()), modules, caps)
        .await
        .unwrap();
    assert!(state.plans.set_subjects(Arc::new(HeaderSubject)));
    create_user(&state.pool, "admin", "pw-123456", "admin")
        .await
        .unwrap();
    let mut t = T {
        app,
        state,
        gateway,
        cookie: String::new(),
        _dir: dir,
    };
    let res = send(
        &t,
        "POST",
        "/v1/auth/login",
        &[],
        Some(json!({"username": "admin", "password": "pw-123456"})),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    t.cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_owned();
    t
}

async fn send(
    t: &T,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> Response<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let req = match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    };
    t.app.clone().oneshot(req).await.unwrap()
}

async fn owner(t: &T, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let res = send(t, method, uri, &[("cookie", &t.cookie)], body).await;
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn text(res: Response<Body>) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

fn location(res: &Response<Body>) -> String {
    res.headers()[header::LOCATION].to_str().unwrap().to_owned()
}

async fn create_plan(t: &T) {
    let (s, plan) = owner(
        t,
        "POST",
        "/v1/plans",
        Some(
            json!({"slug": "pro", "name": "حرفه‌ای", "description": "برای تیم‌ها",
                    "price_rial": 1_500_000, "duration_days": 30,
                    "quotas": {"storage_bytes": 10_000_000_000i64}}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{plan}");
    assert_eq!(plan["version"], 1);
}

/// Buys `pro` as `subject`; returns the gateway track id.
async fn buy(t: &T, subject: &str) -> String {
    let res = send(
        t,
        "POST",
        "/plans/pro/buy",
        &[
            ("x-test-subject", subject),
            ("sec-fetch-site", "same-origin"),
        ],
        None,
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let to = location(&res);
    let track = to.rsplit('/').next().unwrap().to_owned();
    assert!(to.ends_with(&format!("/start/{track}")), "{to}");
    track
}

async fn callback(t: &T, track: &str) -> String {
    let res = send(
        t,
        "GET",
        &format!("/pay/callback?trackId={track}&success=1&status=2"),
        &[],
        None,
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    location(&res)
}

async fn entitlements(t: &T) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM entitlement")
        .fetch_one(&t.state.pool)
        .await
        .unwrap()
}

// ------------------------------------------------- tests

#[tokio::test]
async fn an_end_user_buys_a_plan_and_replays_grant_once() {
    let t = setup().await;
    create_plan(&t).await;

    // The public page lists the plan in toman; signed out, there is no buy button.
    let page = text(send(&t, "GET", "/plans", &[], None).await).await;
    assert!(
        page.contains("حرفه‌ای") && page.contains("۱۵۰٬۰۰۰ تومان"),
        "{page}"
    );
    assert!(page.contains("۱۰ گیگابایت") && page.contains("۳۰ روز"));
    assert!(!page.contains("/plans/pro/buy"));
    let page = text(send(&t, "GET", "/plans", &[("x-test-subject", "s-1")], None).await).await;
    assert!(page.contains(r#"action="/plans/pro/buy""#));

    // Signed out, checkout is refused; nothing is written.
    let res = send(&t, "POST", "/plans/pro/buy", &[], None).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    let track = buy(&t, "s-1").await;
    // The gateway was given the purchase as its order id.
    let order = t.gateway.payments.lock().unwrap()[&track.parse::<i64>().unwrap()]
        .order_id
        .clone();
    assert!(order.starts_with("purchase:"), "{order}");
    let purchase_id = order.trim_start_matches("purchase:").to_owned();

    t.gateway.pay(&track);
    let receipt = format!("/plans/receipt/{purchase_id}?pay=ok");
    assert_eq!(callback(&t, &track).await, receipt);
    // Replays land on the same receipt and grant nothing more.
    for _ in 0..3 {
        assert_eq!(callback(&t, &track).await, receipt);
    }
    assert_eq!(entitlements(&t).await, 1);
    assert_eq!(t.gateway.verifies.load(Ordering::SeqCst), 1);
    // A second verify straight at the gateway is "already verified" (201),
    // completed by an inquiry; settling again still grants nothing.
    let n = t
        .state
        .payments
        .reconcile(
            &ground_core::ctx::Ctx::system(ground_core::auth::Actor::system()),
            chrono::Duration::minutes(-1),
        )
        .await
        .unwrap();
    assert_eq!(n, Default::default());

    // The receipt, for its buyer only.
    let res = send(&t, "GET", &receipt, &[("x-test-subject", "s-1")], None).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CACHE_CONTROL], "no-store");
    let html = text(res).await;
    assert!(html.contains("پرداخت تأیید شد"), "{html}");
    assert!(html.contains("شمارهٔ رسید") && html.contains("۱۵۰٬۰۰۰ تومان"));
    assert!(html.contains(r#"data-status="paid""#));
    let res = send(&t, "GET", &receipt, &[("x-test-subject", "s-2")], None).await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let res = send(&t, "GET", &receipt, &[], None).await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    // What other capabilities read.
    let held = ground_core::plans::entitlements_for(&t.state.pool, "s-1", t.state.clock.now())
        .await
        .unwrap();
    assert_eq!(
        held.quota(ground_core::plans::quota::STORAGE_BYTES),
        Some(10_000_000_000)
    );
}

#[tokio::test]
async fn mismatched_payments_grant_nothing() {
    let t = setup().await;
    create_plan(&t).await;
    // Paid a different amount.
    let a = buy(&t, "s-1").await;
    t.gateway.with(&a, |p| {
        p.status = 2;
        p.paid = 10_000;
    });
    assert!(callback(&t, &a).await.ends_with("?pay=mismatch"));
    // The gateway's record names another order.
    let b = buy(&t, "s-1").await;
    t.gateway.with(&b, |p| {
        p.status = 2;
        p.order_id = "purchase:another".into();
    });
    assert!(callback(&t, &b).await.ends_with("?pay=mismatch"));
    // Cancelled on the gateway page.
    let c = buy(&t, "s-1").await;
    t.gateway.with(&c, |p| p.status = 3);
    assert!(callback(&t, &c).await.ends_with("?pay=failed"));
    // Unknown track ids go to the wallet's unknown status.
    assert_eq!(callback(&t, "424242").await, "/admin/wallet?topup=unknown");
    assert_eq!(entitlements(&t).await, 0);
    let (_, list) = owner(&t, "GET", "/v1/plans/purchases", None).await;
    let statuses: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["status"].as_str().unwrap())
        .collect();
    assert_eq!(statuses, ["failed", "failed", "failed"]);
    let (_, paid) = owner(&t, "GET", "/v1/plans/purchases?paid=1", None).await;
    assert!(paid["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn the_owner_lists_refunds_and_looks_up_a_subject() {
    let t = setup().await;
    create_plan(&t).await;
    for _ in 0..3 {
        let track = buy(&t, "s-1").await;
        t.gateway.pay(&track);
        assert!(callback(&t, &track).await.ends_with("?pay=ok"));
    }
    // Paged, newest first, receipts numbered in order.
    let (s, page1) = owner(&t, "GET", "/v1/plans/purchases?limit=2", None).await;
    assert_eq!(s, StatusCode::OK);
    let items = page1["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["receipt_no"], 3);
    let next = page1["next"].as_str().unwrap();
    let (_, page2) = owner(
        &t,
        "GET",
        &format!("/v1/plans/purchases?limit=2&before={}", urlencode(next)),
        None,
    )
    .await;
    assert_eq!(page2["items"][0]["receipt_no"], 1);
    assert!(page2["next"].is_null());

    let (_, held) = owner(&t, "GET", "/v1/plans/entitlements?subject=s-1", None).await;
    assert_eq!(held["items"].as_array().unwrap().len(), 1, "{held}");
    assert_eq!(held["purchases"].as_array().unwrap().len(), 3);

    // Refund every purchase by hand: nothing is held any more.
    for p in held["purchases"].as_array().unwrap() {
        let (s, out) = owner(
            &t,
            "POST",
            &format!("/v1/plans/purchases/{}/refund", p["id"].as_str().unwrap()),
            Some(json!({"amount_rial": 1_500_000, "note": "کارت به کارت"})),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{out}");
        assert_eq!(out["status"], "refunded");
    }
    let (_, held) = owner(&t, "GET", "/v1/plans/entitlements?subject=s-1", None).await;
    assert!(held["items"].as_array().unwrap().is_empty());
    // Twice is refused.
    let id = held["purchases"][0]["id"].as_str().unwrap();
    let (s, out) = owner(
        &t,
        "POST",
        &format!("/v1/plans/purchases/{id}/refund"),
        Some(json!({"amount_rial": 10})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(out["error_codes"][""], "refunded");
}

#[tokio::test]
async fn plan_api_needs_an_owner_and_checkout_needs_the_same_origin() {
    let t = setup().await;
    let res = send(&t, "GET", "/v1/plans", &[], None).await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    create_plan(&t).await;
    let (s, list) = owner(&t, "GET", "/v1/plans", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        list["items"][0]["quotas"]["storage_bytes"],
        10_000_000_000i64
    );
    let (s, bad) = owner(
        &t,
        "POST",
        "/v1/plans",
        Some(json!({"slug": "x", "name": "x", "price_rial": 5, "duration_days": 1})),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad["error_codes"]["/price_rial"], "minimum");

    let res = send(
        &t,
        "POST",
        "/plans/pro/buy",
        &[("x-test-subject", "s-1"), ("sec-fetch-site", "cross-site")],
        None,
    )
    .await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let res = send(
        &t,
        "POST",
        "/plans/nope/buy",
        &[("x-test-subject", "s-1")],
        None,
    )
    .await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM payment_intent")
        .fetch_one(&t.state.pool)
        .await
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn a_page_cannot_take_the_plans_path() {
    let t = setup().await;
    let (s, out) = owner(
        &t,
        "POST",
        "/v1/commands/page.create",
        Some(
            json!({"data": {"slug": "plans", "title": "x", "published": true,
                              "doc": {"sections": []}}}),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY, "{out}");
    assert_eq!(out["error_codes"]["/data/slug"], "slug");
}

fn urlencode(s: &str) -> String {
    s.replace(':', "%3A").replace('~', "%7E")
}
