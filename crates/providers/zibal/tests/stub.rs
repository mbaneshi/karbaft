//! `Zibal` against a stub gateway on 127.0.0.1 that answers with responses
//! recorded from Zibal's published OpenAPI examples (tests/fixtures), plus
//! the payments contract suite. The sandbox test at the end talks to the real
//! gateway with the shared `zibal` merchant and is ignored by default.

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use ground_core::capability::contract::payments_suite;
use ground_core::capability::{Inquiry, PaymentError, PaymentProvider};
use ground_provider_zibal::{SANDBOX_MERCHANT, Zibal, default_api_base};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Track ids the stub knows:
const PAID: i64 = 1; // paid; first verify 100, later 201 (no amount)
const UNPAID: i64 = 2; // verify 202
const PAID_UNVERIFIED: i64 = 4; // inquiry status 2
const CANCELLED: i64 = 5; // inquiry status 3
const DOWN: i64 = 7; // HTTP 500

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[derive(Clone, Default)]
struct Stub {
    seen: Arc<Mutex<Vec<(String, Value)>>>,
    verified: Arc<Mutex<HashMap<i64, bool>>>,
}

impl Stub {
    fn record(&self, path: &str, body: &Value) {
        self.seen
            .lock()
            .unwrap()
            .push((path.to_owned(), body.clone()));
    }
}

async fn request(State(s): State<Stub>, Json(body): Json<Value>) -> Response {
    s.record("request", &body);
    let name = match (body["merchant"].as_str(), body["amount"].as_i64()) {
        (Some("bad"), _) => "request_unknown_merchant",
        (_, Some(a)) if a <= 1_000 => "request_low_amount",
        _ => "request_ok",
    };
    Json(fixture(name)).into_response()
}

async fn verify(State(s): State<Stub>, Json(body): Json<Value>) -> Response {
    s.record("verify", &body);
    let id = body["trackId"].as_i64().unwrap_or(0);
    let name = match id {
        PAID => {
            let mut v = s.verified.lock().unwrap();
            if v.insert(PAID, true).is_some() {
                "verify_already"
            } else {
                "verify_ok"
            }
        }
        UNPAID | CANCELLED => "verify_not_paid",
        DOWN => return (StatusCode::INTERNAL_SERVER_ERROR, "down").into_response(),
        _ => "verify_bad_track",
    };
    Json(fixture(name)).into_response()
}

async fn inquiry(State(s): State<Stub>, Json(body): Json<Value>) -> Response {
    s.record("inquiry", &body);
    let name = match body["trackId"].as_i64().unwrap_or(0) {
        PAID => "inquiry_verified",
        UNPAID => "inquiry_pending",
        PAID_UNVERIFIED => "inquiry_paid",
        CANCELLED => "inquiry_cancelled",
        DOWN => return (StatusCode::BAD_GATEWAY, "down").into_response(),
        _ => "verify_bad_track",
    };
    Json(fixture(name)).into_response()
}

async fn stub() -> (url::Url, Stub) {
    let s = Stub::default();
    let app = Router::new()
        .route("/v1/request", post(request))
        .route("/v1/verify", post(verify))
        .route("/v1/inquiry", post(inquiry))
        .with_state(s.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), s)
}

fn zibal(base: url::Url, merchant: &str) -> Zibal {
    Zibal::new(merchant.into(), base, Duration::from_secs(2)).unwrap()
}

fn callback() -> url::Url {
    "https://site.example/pay/callback".parse().unwrap()
}

#[tokio::test]
async fn passes_the_payments_contract() {
    let (base, _) = stub().await;
    let z = zibal(base, "m-1");
    payments_suite(&z, &PAID.to_string(), &UNPAID.to_string()).await;
}

#[tokio::test]
async fn request_sends_merchant_amount_callback_and_order_id() {
    let (base, s) = stub().await;
    let z = zibal(base.clone(), "m-1");
    let start = z.request(160_000, &callback(), "topup:abc").await.unwrap();
    assert_eq!(start.track_id, "15966442233311");
    assert_eq!(
        start.redirect_url.as_str(),
        format!("{base}start/15966442233311")
    );
    let seen = s.seen.lock().unwrap();
    let (path, body) = &seen[0];
    assert_eq!(path, "request");
    assert_eq!(body["merchant"], "m-1");
    assert_eq!(body["amount"], 160_000);
    assert_eq!(body["callbackUrl"], "https://site.example/pay/callback");
    assert_eq!(body["orderId"], "topup:abc");
}

#[tokio::test]
async fn request_maps_result_codes() {
    let (base, _) = stub().await;
    assert!(matches!(
        zibal(base.clone(), "bad")
            .request(160_000, &callback(), "r")
            .await,
        Err(PaymentError::Auth)
    ));
    assert!(matches!(
        zibal(base, "m-1").request(500, &callback(), "r").await,
        Err(PaymentError::Rejected(_))
    ));
}

#[tokio::test]
async fn verify_reads_the_settled_payment_and_201_is_idempotent() {
    let (base, s) = stub().await;
    let z = zibal(base, "m-1");
    let v = z.verify("1").await.unwrap();
    assert_eq!(v.amount_rial, 1600);
    assert_eq!(v.ref_number, "12312");
    assert_eq!(v.card_mask.as_deref(), Some("62741****44"));
    // The order id Zibal holds is read back, so the intent can check it.
    assert_eq!(v.order_id.as_deref(), Some("2211"));
    // 201 without an amount: completed from an inquiry, same answer.
    assert_eq!(z.verify("1").await.unwrap(), v);
    let paths: Vec<String> = s
        .seen
        .lock()
        .unwrap()
        .iter()
        .map(|(p, _)| p.clone())
        .collect();
    assert_eq!(paths, ["verify", "verify", "inquiry"]);
    assert_eq!(s.seen.lock().unwrap()[0].1["trackId"], 1);
}

#[tokio::test]
async fn verify_maps_failures() {
    let (base, _) = stub().await;
    let z = zibal(base, "m-1");
    assert!(matches!(z.verify("2").await, Err(PaymentError::NotPaid)));
    assert!(matches!(
        z.verify("99").await,
        Err(PaymentError::UnknownTrack)
    ));
    assert!(matches!(
        z.verify("not-a-number").await,
        Err(PaymentError::UnknownTrack)
    ));
    assert!(matches!(
        z.verify("7").await,
        Err(PaymentError::Unavailable(_))
    ));
}

#[tokio::test]
async fn inquiry_maps_statuses() {
    let (base, _) = stub().await;
    let z = zibal(base, "m-1");
    assert_eq!(z.inquire("2").await.unwrap(), Inquiry::Pending);
    match z.inquire("4").await.unwrap() {
        Inquiry::Paid(v) => assert_eq!((v.amount_rial, v.ref_number.as_str()), (5000, "12399")),
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        z.inquire("1").await.unwrap(),
        Inquiry::Verified(_)
    ));
    assert_eq!(z.inquire("5").await.unwrap(), Inquiry::Failed(3));
    assert!(matches!(
        z.inquire("99").await,
        Err(PaymentError::UnknownTrack)
    ));
    assert!(matches!(
        z.inquire("7").await,
        Err(PaymentError::Unavailable(_))
    ));
}

#[tokio::test]
async fn unreachable_gateway_is_unavailable_and_errors_hide_the_merchant() {
    // Nothing listens on port 9 of loopback.
    let z = zibal("http://127.0.0.1:9/".parse().unwrap(), "m-SECRET");
    let e = z.request(160_000, &callback(), "r").await.unwrap_err();
    assert!(matches!(e, PaymentError::Unavailable(_)), "{e:?}");
    assert!(!format!("{e} {e:?}").contains("SECRET"));
}

/// Real sandbox: opens a payment with the shared `zibal` merchant (no money
/// moves) and checks an unpaid one is refused. Needs an Iranian egress IP.
#[tokio::test]
#[ignore = "talks to the real Zibal sandbox"]
async fn sandbox_request_and_unpaid_verify() {
    let z = Zibal::new(
        SANDBOX_MERCHANT.into(),
        default_api_base(),
        Duration::from_secs(15),
    )
    .unwrap();
    let start = z
        .request(10_000, &callback(), "ground-sandbox")
        .await
        .unwrap();
    assert!(start.redirect_url.as_str().contains(&start.track_id));
    assert!(matches!(
        z.verify(&start.track_id).await,
        Err(PaymentError::NotPaid)
    ));
    assert_eq!(z.inquire(&start.track_id).await.unwrap(), Inquiry::Pending);
}
