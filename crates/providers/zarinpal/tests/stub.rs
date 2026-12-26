//! `Zarinpal` against a stub gateway on 127.0.0.1 (no network, fake merchant
//! id), plus the payments contract suite.

use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::payments_suite;
use karb_core::capability::{Inquiry, PaymentError, PaymentProvider};
use karb_provider_zarinpal::Zarinpal;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const PAID: &str = "A00000000000000000000000000000000001"; // 100 then 101
const UNPAID: &str = "A00000000000000000000000000000000002"; // -51
const GHOST: &str = "A00000000000000000000000000000000003"; // -54
const DOWN: &str = "A00000000000000000000000000000000004"; // HTTP 500
const SECOND: &str = "A00000000000000000000000000000000005"; // PAID but request() unknown: via unVerified
const REAL_AMOUNT_AT_GATEWAY: i64 = 160_000;

#[derive(Clone, Default)]
struct Stub {
    seen: Arc<Mutex<Vec<(String, Value)>>>,
    verified: Arc<Mutex<bool>>,
    /// What the next `request` returns as authority.
    next_authority: Arc<Mutex<String>>,
}

fn err(code: i64) -> Response {
    (
        axum::http::StatusCode::BAD_REQUEST,
        Json(json!({"data": [], "errors": {"code": code, "message": "x", "validations": []}})),
    )
        .into_response()
}

async fn request(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    s.seen.lock().unwrap().push(("request".into(), b.clone()));
    match (b["merchant_id"].as_str(), b["amount"].as_i64()) {
        (Some("bad"), _) => err(-10),
        (_, Some(a)) if a < 1_000 => err(-9),
        _ => Json(json!({"data": {"code": 100, "message": "Success",
            "authority": s.next_authority.lock().unwrap().clone(), "fee_type": "Merchant", "fee": 10},
            "errors": []}))
        .into_response(),
    }
}

async fn verify(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    s.seen.lock().unwrap().push(("verify".into(), b.clone()));
    let amount = b["amount"].as_i64().unwrap_or(0);
    match b["authority"].as_str().unwrap_or("") {
        PAID | SECOND => {
            if amount != REAL_AMOUNT_AT_GATEWAY {
                return err(-50);
            }
            let mut v = s.verified.lock().unwrap();
            let code = if *v { 101 } else { 100 };
            *v = true;
            Json(
                json!({"data": {"code": code, "message": "Verified", "card_hash": "h",
                "card_pan": "502229******5995", "ref_id": 201, "fee_type": "Merchant", "fee": 0},
                "errors": []}),
            )
            .into_response()
        }
        UNPAID => err(-51),
        DOWN => (axum::http::StatusCode::INTERNAL_SERVER_ERROR, "down").into_response(),
        _ => err(-54),
    }
}

async fn inquiry(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    s.seen.lock().unwrap().push(("inquiry".into(), b.clone()));
    let status = match b["authority"].as_str().unwrap_or("") {
        PAID => {
            if *s.verified.lock().unwrap() {
                "VERIFIED"
            } else {
                "PAID"
            }
        }
        UNPAID => "IN_BANK",
        SECOND => "FAILED",
        _ => return err(-54),
    };
    Json(json!({"data": {"code": 100, "message": "Success", "status": status}, "errors": []}))
        .into_response()
}

async fn unverified(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    s.seen.lock().unwrap().push(("unVerified".into(), b));
    Json(json!({"data": {"code": 100, "message": "Success", "authorities": [
        {"authority": SECOND, "amount": REAL_AMOUNT_AT_GATEWAY, "callback_url": "x", "referer": "y", "date": "z"}
    ]}, "errors": []}))
    .into_response()
}

async fn stub() -> (url::Url, Stub) {
    let s = Stub::default();
    *s.next_authority.lock().unwrap() = PAID.to_owned();
    let app = Router::new()
        .route("/pg/v4/payment/request.json", post(request))
        .route("/pg/v4/payment/verify.json", post(verify))
        .route("/pg/v4/payment/inquiry.json", post(inquiry))
        .route("/pg/v4/payment/unVerified.json", post(unverified))
        .with_state(s.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), s)
}

fn zp(base: url::Url, merchant: &str) -> Zarinpal {
    Zarinpal::new(merchant.into(), base, Duration::from_secs(2)).unwrap()
}

fn callback() -> url::Url {
    "https://site.example/pay/callback".parse().unwrap()
}

#[tokio::test]
async fn request_sends_rial_and_redirects_to_startpay() {
    let (base, s) = stub().await;
    let z = zp(base.clone(), "m-1").named("KarBaft");
    let start = z
        .request(REAL_AMOUNT_AT_GATEWAY, &callback(), "topup:abc")
        .await
        .unwrap();
    assert_eq!(start.track_id, PAID);
    assert_eq!(
        start.redirect_url.as_str(),
        format!("{base}pg/StartPay/{PAID}")
    );
    let seen = s.seen.lock().unwrap();
    let b = &seen[0].1;
    assert_eq!(b["merchant_id"], "m-1");
    // Rial in, rial out: no toman conversion, and the unit is explicit.
    assert_eq!(b["amount"], 160_000);
    assert_eq!(b["currency"], "IRR");
    assert_eq!(b["callback_url"], "https://site.example/pay/callback");
    assert_eq!(b["metadata"]["order_id"], "topup:abc");
    // What the payer reads on the gateway page.
    assert_eq!(b["description"], "KarBaft payment");
}

#[tokio::test]
async fn request_maps_failures() {
    let (base, _) = stub().await;
    assert!(matches!(
        zp(base.clone(), "bad")
            .request(160_000, &callback(), "r")
            .await,
        Err(PaymentError::Auth)
    ));
    assert!(matches!(
        zp(base, "m-1").request(500, &callback(), "r").await,
        Err(PaymentError::Rejected(_))
    ));
}

#[tokio::test]
async fn verify_100_then_101_is_idempotent_and_sends_our_rial_amount() {
    let (base, s) = stub().await;
    let z = zp(base, "m-1");
    z.request(REAL_AMOUNT_AT_GATEWAY, &callback(), "topup:abc")
        .await
        .unwrap();
    let v = z.verify(PAID).await.unwrap(); // 100
    assert_eq!(v.amount_rial, REAL_AMOUNT_AT_GATEWAY);
    assert_eq!(v.ref_number, "201");
    assert_eq!(v.card_mask.as_deref(), Some("502229******5995"));
    assert_eq!(v.order_id.as_deref(), Some("topup:abc"));
    let again = z.verify(PAID).await.unwrap(); // 101
    assert_eq!(v, again);
    let seen = s.seen.lock().unwrap();
    let verifies: Vec<_> = seen.iter().filter(|(p, _)| p == "verify").collect();
    assert_eq!(verifies.len(), 2);
    assert_eq!(verifies[0].1["amount"], 160_000);
    assert_eq!(verifies[0].1["authority"], PAID);
}

#[tokio::test]
async fn a_tampered_amount_is_refused_and_never_returned_as_paid() {
    // The intent asked for 100_000; the gateway holds 160_000: verify with
    // OUR amount gets -50 and no `Verified` comes back.
    let (base, _) = stub().await;
    let z = zp(base, "m-1");
    z.request(100_000, &callback(), "topup:abc").await.unwrap();
    assert!(matches!(
        z.verify(PAID).await,
        Err(PaymentError::Rejected(_))
    ));
}

#[tokio::test]
async fn verify_after_a_restart_reads_the_amount_from_unverified() {
    let (base, s) = stub().await;
    let z = zp(base, "m-1"); // fresh adapter: nothing in memory
    let v = z.verify(SECOND).await.unwrap();
    assert_eq!(v.amount_rial, REAL_AMOUNT_AT_GATEWAY);
    assert_eq!(v.order_id, None);
    let paths: Vec<String> = s
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|(p, _)| p.clone())
        .collect();
    assert_eq!(paths, ["unVerified", "verify"]);
}

#[tokio::test]
async fn verify_maps_failures() {
    let (base, _) = stub().await;
    let z = zp(base, "m-1");
    z.request(REAL_AMOUNT_AT_GATEWAY, &callback(), "r")
        .await
        .unwrap();
    // UNPAID / DOWN are not in memory and not in the unverified list: the
    // amount is unknown, which is an error, never a grant.
    assert!(z.verify(UNPAID).await.is_err());
    assert!(matches!(
        z.verify("not-valid!").await,
        Err(PaymentError::UnknownTrack)
    ));
}

#[tokio::test]
async fn verify_status_codes_not_paid_unknown_and_down() {
    let (base, s) = stub().await;
    let z = zp(base, "m-1");
    for a in [UNPAID, GHOST, DOWN] {
        *s.next_authority.lock().unwrap() = a.to_owned();
        z.request(REAL_AMOUNT_AT_GATEWAY, &callback(), "r")
            .await
            .unwrap();
    }
    assert!(matches!(z.verify(UNPAID).await, Err(PaymentError::NotPaid)));
    assert!(matches!(
        z.verify(GHOST).await,
        Err(PaymentError::UnknownTrack)
    ));
    assert!(matches!(
        z.verify(DOWN).await,
        Err(PaymentError::Unavailable(_))
    ));
}

#[tokio::test]
async fn inquiry_maps_statuses() {
    let (base, s) = stub().await;
    let z = zp(base, "m-1");
    for a in [PAID, UNPAID, SECOND] {
        *s.next_authority.lock().unwrap() = a.to_owned();
        z.request(REAL_AMOUNT_AT_GATEWAY, &callback(), "r")
            .await
            .unwrap();
    }
    assert!(matches!(z.inquire(PAID).await.unwrap(), Inquiry::Paid(_)));
    assert_eq!(z.inquire(UNPAID).await.unwrap(), Inquiry::Pending);
    assert!(matches!(
        z.inquire(SECOND).await.unwrap(),
        Inquiry::Failed(_)
    ));
    z.verify(PAID).await.unwrap();
    assert!(matches!(
        z.inquire(PAID).await.unwrap(),
        Inquiry::Verified(_)
    ));
    assert!(matches!(
        z.inquire(GHOST).await,
        Err(PaymentError::UnknownTrack)
    ));
}

#[tokio::test]
async fn passes_the_payments_contract() {
    let (base, s) = stub().await;
    let z = zp(base, "m-1");
    for a in [PAID, UNPAID] {
        *s.next_authority.lock().unwrap() = a.to_owned();
        z.request(REAL_AMOUNT_AT_GATEWAY, &callback(), "r")
            .await
            .unwrap();
    }
    payments_suite(&z, PAID, UNPAID).await;
}

#[tokio::test]
async fn errors_and_debug_never_show_the_merchant() {
    let (base, _) = stub().await;
    let z = zp(base, "m-SECRET-bad");
    let e = z.verify(GHOST).await.unwrap_err();
    assert!(!format!("{e} {e:?} {z:?}").contains("SECRET"));
}

/// Hand-run only, with a sandbox merchant id in `ZARINPAL_SANDBOX_MERCHANT`.
#[tokio::test]
#[ignore]
async fn sandbox_request_works() {
    let m = std::env::var("ZARINPAL_SANDBOX_MERCHANT").expect("set ZARINPAL_SANDBOX_MERCHANT");
    let z = Zarinpal::new(
        m,
        karb_provider_zarinpal::sandbox_api_base(),
        Duration::from_secs(20),
    )
    .unwrap();
    let start = z.request(10_000, &callback(), "smoke").await.unwrap();
    assert!(start.redirect_url.as_str().contains("/pg/StartPay/"));
}
