//! `Stripe` against a fake server on 127.0.0.1. The response shapes are the ones the
//! adapter assumes (a test account settles them). The keys are made at run time;
//! nothing touches the real service.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::contract::payments_suite;
use karb_core::capability::{Inquiry, PaymentError, PaymentEvent, PaymentProvider};
use karb_core::money::{Currency, Money};
use karb_provider_stripe::{Config, Stripe, TOLERANCE_SECS};
use serde_json::{Value, json};
use sha2::Sha256;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
struct Stub {
    seen: Arc<Mutex<Vec<Call>>>,
}

#[derive(Clone, Debug)]
struct Call {
    path: String,
    form: HashMap<String, String>,
    auth: String,
    version: String,
    idem: String,
}

fn headers_of(path: &str, form: HashMap<String, String>, h: &HeaderMap) -> Call {
    let get = |n: &str| {
        h.get(n)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned()
    };
    Call {
        path: path.into(),
        form,
        auth: get("authorization"),
        version: get("stripe-version"),
        idem: get("idempotency-key"),
    }
}

fn session(id: &str) -> Response {
    let (status, pay) = match id {
        "cs_paid" => ("complete", "paid"),
        "cs_open" => ("open", "unpaid"),
        "cs_async" => ("complete", "unpaid"),
        "cs_expired" => ("expired", "unpaid"),
        "cs_free" => ("complete", "no_payment_required"),
        "cs_down" => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        "cs_missing" => return StatusCode::NOT_FOUND.into_response(),
        _ => return StatusCode::NOT_FOUND.into_response(),
    };
    Json(json!({
        "id": id, "status": status, "payment_status": pay,
        "amount_total": 4500, "currency": "eur",
        "payment_intent": "pi_1", "client_reference_id": "order:7",
    }))
    .into_response()
}

async fn create(
    State(s): State<Stub>,
    h: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let call = headers_of("POST /v1/checkout/sessions", f.clone(), &h);
    let wrong = call.auth.contains("wrongkey");
    s.seen.lock().unwrap().push(call);
    if wrong {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if f.get("client_reference_id").map(String::as_str) == Some("rejected") {
        return (
            StatusCode::BAD_REQUEST,
            Json(
                json!({"error":{"type":"invalid_request_error","code":"amount_too_small",
                "message":"SECRET-LEAK-MESSAGE sk_test_leak"}}),
            ),
        )
            .into_response();
    }
    Json(json!({"id":"cs_new1","url":"https://checkout.stripe.test/c/pay/cs_new1"})).into_response()
}

async fn read(State(s): State<Stub>, h: HeaderMap, Path(id): Path<String>) -> Response {
    s.seen.lock().unwrap().push(headers_of(
        &format!("GET /v1/checkout/sessions/{id}"),
        HashMap::new(),
        &h,
    ));
    session(&id)
}

async fn refunds(
    State(s): State<Stub>,
    h: HeaderMap,
    Form(f): Form<HashMap<String, String>>,
) -> Response {
    let fail = f.get("amount").map(String::as_str) == Some("77");
    s.seen
        .lock()
        .unwrap()
        .push(headers_of("POST /v1/refunds", f, &h));
    Json(json!({"id":"re_1","status": if fail {"failed"} else {"succeeded"}})).into_response()
}

async fn serve() -> (url::Url, Stub) {
    let stub = Stub::default();
    let app = Router::new()
        .route("/v1/checkout/sessions", post(create))
        .route("/v1/checkout/sessions/{id}", get(read))
        .route("/v1/refunds", post(refunds))
        .with_state(stub.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), stub)
}

fn rand_tail() -> String {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("{n:x}")
}

fn keys() -> (String, String) {
    (
        format!("sk_test_{}", rand_tail()),
        format!("whsec_{}", rand_tail()),
    )
}

fn cfg(key: &str, hook: Option<&str>) -> Config {
    Config {
        secret_key: key.into(),
        webhook_secret: hook.map(str::to_owned),
        api_version: "2000-01-01.test".into(),
        allow_live: false,
    }
}

async fn client() -> (Stripe, Stub, String, String) {
    let (base, stub) = serve().await;
    let (key, hook) = keys();
    let p = Stripe::new(cfg(&key, Some(&hook)), base, Duration::from_secs(5)).unwrap();
    (p, stub, key, hook)
}

fn cb() -> url::Url {
    "https://site.example/pay/callback".parse().unwrap()
}

fn eur(c: i64) -> Money {
    Money::new(c, Currency::EUR)
}

fn sign(secret: &str, ts: i64, body: &[u8]) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(ts.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    let hex: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    hex
}

fn hdr(v: String) -> Vec<(String, String)> {
    vec![("Stripe-Signature".into(), v)]
}

const NOW: i64 = 1_800_000_000;

fn event(kind: &str, obj: Value, live: bool) -> Vec<u8> {
    serde_json::to_vec(&json!({"id":"evt_1","type":kind,"livemode":live,"data":{"object":obj}}))
        .unwrap()
}

fn paid_obj() -> Value {
    json!({"id":"cs_paid","payment_status":"paid","amount_total":4500,"currency":"eur","client_reference_id":"order:7"})
}

#[tokio::test]
async fn passes_the_payment_contract_suite() {
    let (p, ..) = client().await;
    payments_suite(&p, "cs_paid", "cs_open").await;
}

#[tokio::test]
async fn starts_a_hosted_checkout_with_the_right_shape() {
    let (p, stub, key, _) = client().await;
    let start = p.request_money(&eur(4500), &cb(), "order:7").await.unwrap();
    assert_eq!(start.track_id, "cs_new1");
    assert_eq!(start.redirect_url.host_str(), Some("checkout.stripe.test"));
    let calls = stub.seen.lock().unwrap();
    let c = &calls[0];
    assert_eq!(c.auth, format!("Bearer {key}"));
    assert_eq!(c.version, "2000-01-01.test");
    assert!(c.idem.starts_with("karb-") && c.idem.len() > 20);
    let f = &c.form;
    assert_eq!(f["mode"], "payment");
    assert_eq!(f["client_reference_id"], "order:7");
    assert_eq!(f["line_items[0][price_data][currency]"], "eur");
    assert_eq!(f["line_items[0][price_data][unit_amount]"], "4500");
    assert_eq!(f["line_items[0][quantity]"], "1");
    assert_eq!(
        f["success_url"],
        "https://site.example/pay/callback?session_id={CHECKOUT_SESSION_ID}"
    );
    assert!(f["cancel_url"].contains("cancelled=1"));
}

#[tokio::test]
async fn the_same_request_has_the_same_key_and_a_changed_one_has_another() {
    let (p, stub, ..) = client().await;
    p.request_money(&eur(4500), &cb(), "order:7").await.unwrap();
    p.request_money(&eur(4500), &cb(), "order:7").await.unwrap();
    p.request_money(&eur(4600), &cb(), "order:7").await.unwrap();
    let calls = stub.seen.lock().unwrap();
    assert_eq!(calls[0].idem, calls[1].idem);
    assert_ne!(calls[0].idem, calls[2].idem);
}

#[tokio::test]
async fn bad_requests_are_refused_before_any_call() {
    let (p, stub, ..) = client().await;
    for (m, r) in [
        (Money::rial(1000), "order:1"),
        (eur(0), "order:1"),
        (eur(100_000_000), "order:1"),
        (eur(100), ""),
        (eur(100), &"x".repeat(201)),
    ] {
        let e = p.request_money(&m, &cb(), r).await.unwrap_err();
        assert!(
            matches!(e, PaymentError::Unsupported(_) | PaymentError::Rejected(_)),
            "{e:?}"
        );
    }
    assert!(matches!(
        p.request(1000, &cb(), "order:1").await,
        Err(PaymentError::Unsupported(_))
    ));
    assert!(stub.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_live_key_needs_the_switch_and_a_bad_key_is_refused() {
    let (base, _) = serve().await;
    let live = format!("sk_live_{}", rand_tail());
    assert!(Stripe::new(cfg(&live, None), base.clone(), Duration::from_secs(1)).is_err());
    let mut c = cfg(&live, None);
    c.allow_live = true;
    let p = Stripe::new(c, base.clone(), Duration::from_secs(1)).unwrap();
    assert!(!format!("{p:?}").contains(&live));
    for bad in ["", "pk_test_abc", "sk_test_a b", "token"] {
        assert!(
            Stripe::new(cfg(bad, None), base.clone(), Duration::from_secs(1)).is_err(),
            "{bad}"
        );
    }
    let mut c = cfg(&format!("sk_test_{}", rand_tail()), Some("nope"));
    c.api_version = "v".into();
    assert!(Stripe::new(c, base, Duration::from_secs(1)).is_err());
}

#[tokio::test]
async fn reads_the_state_of_a_session() {
    let (p, stub, ..) = client().await;
    assert!(matches!(p.inquire("cs_open").await, Ok(Inquiry::Pending)));
    assert!(matches!(p.inquire("cs_async").await, Ok(Inquiry::Pending)));
    assert!(matches!(
        p.inquire("cs_expired").await,
        Ok(Inquiry::Failed(1))
    ));
    assert!(matches!(p.inquire("cs_free").await, Ok(Inquiry::Failed(3))));
    assert!(matches!(
        p.verify("cs_async").await,
        Err(PaymentError::NotPaid)
    ));
    assert!(matches!(
        p.verify("cs_missing").await,
        Err(PaymentError::UnknownTrack)
    ));
    let before = stub.seen.lock().unwrap().len();
    for bad in ["", "pi_1", "cs_a/../b", "cs_a b"] {
        assert!(
            matches!(p.verify(bad).await, Err(PaymentError::UnknownTrack)),
            "{bad}"
        );
    }
    assert_eq!(
        stub.seen.lock().unwrap().len(),
        before,
        "no call for a malformed id"
    );
}

#[tokio::test]
async fn settles_in_the_sessions_own_currency() {
    let (p, ..) = client().await;
    let s = p.verify_money("cs_paid").await.unwrap();
    assert_eq!(s.amount, eur(4500));
    assert_eq!(s.ref_number, "pi_1");
    assert_eq!(s.order_id.as_deref(), Some("order:7"));
}

#[tokio::test]
async fn refunds_the_payment_with_an_idempotency_key() {
    let (p, stub, ..) = client().await;
    let r = p.refund("cs_paid", &eur(1000), "ref-key-1").await.unwrap();
    assert_eq!(r.refund_id, "re_1");
    assert_eq!(r.amount, eur(1000));
    {
        let calls = stub.seen.lock().unwrap();
        let c = calls.iter().find(|c| c.path == "POST /v1/refunds").unwrap();
        assert_eq!(c.form["payment_intent"], "pi_1");
        assert_eq!(c.form["amount"], "1000");
        assert_eq!(c.form["metadata[karb_track]"], "cs_paid");
        assert!(c.idem.starts_with("karb-"));
    }
    p.refund("cs_paid", &eur(1000), "ref-key-1").await.unwrap();
    let calls = stub.seen.lock().unwrap();
    let keys: Vec<_> = calls
        .iter()
        .filter(|c| c.path == "POST /v1/refunds")
        .map(|c| c.idem.clone())
        .collect();
    assert_eq!(keys[0], keys[1]);
}

#[tokio::test]
async fn refuses_a_refund_that_does_not_fit() {
    let (p, stub, ..) = client().await;
    assert!(matches!(
        p.refund("cs_open", &eur(100), "k").await,
        Err(PaymentError::NotPaid)
    ));
    assert!(matches!(
        p.refund("cs_paid", &eur(4501), "k").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("cs_paid", &eur(0), "k").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("cs_paid", &Money::new(100, Currency::USD), "k")
            .await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("cs_paid", &eur(100), "").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("cs_paid", &eur(77), "k").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(
        !stub
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.path == "POST /v1/refunds" && c.form["amount"] != "77")
    );
}

#[tokio::test]
async fn errors_are_typed_and_leak_nothing() {
    let (base, _) = serve().await;
    let p = Stripe::new(cfg("sk_test_wrongkey", None), base, Duration::from_secs(5)).unwrap();
    assert!(matches!(
        p.request_money(&eur(100), &cb(), "order:1").await,
        Err(PaymentError::Auth)
    ));

    let (p, ..) = client().await;
    assert!(matches!(
        p.verify("cs_down").await,
        Err(PaymentError::Unavailable(_))
    ));
    let e = p
        .request_money(&eur(100), &cb(), "rejected")
        .await
        .unwrap_err();
    let text = format!("{e} {e:?}");
    assert!(matches!(e, PaymentError::Rejected(_)));
    assert!(text.contains("amount_too_small"), "{text}");
    assert!(
        !text.contains("SECRET-LEAK") && !text.contains("sk_test_"),
        "{text}"
    );
}

#[tokio::test]
async fn maps_checkout_events_after_a_good_signature() {
    let (p, _, _, hook) = client().await;
    let at = |kind: &str, obj: Value| {
        let body = event(kind, obj, false);
        let h = hdr(format!("t={NOW},v1={}", sign(&hook, NOW, &body)));
        p.parse_event_at(&h, &body, NOW)
    };
    match at("checkout.session.completed", paid_obj()).unwrap() {
        PaymentEvent::Paid {
            track_id,
            amount,
            order_id,
        } => {
            assert_eq!(track_id, "cs_paid");
            assert_eq!(amount, eur(4500));
            assert_eq!(order_id.as_deref(), Some("order:7"));
        }
        other => panic!("{other:?}"),
    }
    assert!(matches!(
        at("checkout.session.async_payment_succeeded", paid_obj()).unwrap(),
        PaymentEvent::Paid { .. }
    ));
    // A voucher was issued (Multibanco): completed but not paid yet.
    let mut unpaid = paid_obj();
    unpaid["payment_status"] = json!("unpaid");
    assert!(matches!(
        at("checkout.session.completed", unpaid).unwrap(),
        PaymentEvent::Ignored
    ));
    for k in [
        "checkout.session.async_payment_failed",
        "checkout.session.expired",
    ] {
        assert!(
            matches!(at(k, paid_obj()).unwrap(), PaymentEvent::Failed { .. }),
            "{k}"
        );
    }
    for k in ["charge.refunded", "customer.created"] {
        assert!(
            matches!(at(k, json!({"id":"re_1"})).unwrap(), PaymentEvent::Ignored),
            "{k}"
        );
    }
}

#[tokio::test]
async fn refuses_a_bad_signature_a_stale_one_and_the_wrong_mode() {
    let (p, _, _, hook) = client().await;
    let body = event("checkout.session.completed", paid_obj(), false);
    let good = format!("t={NOW},v1={}", sign(&hook, NOW, &body));

    assert!(p.parse_event_at(&hdr(good.clone()), &body, NOW).is_ok());
    // Header name is case-insensitive.
    assert!(
        p.parse_event_at(&[("stripe-signature".into(), good.clone())], &body, NOW)
            .is_ok()
    );
    // Any one of several v1 values may match; unknown entries are skipped.
    let multi = format!(
        "t={NOW},v0=ab,v1={},v1={}",
        "0".repeat(64),
        sign(&hook, NOW, &body)
    );
    assert!(p.parse_event_at(&hdr(multi), &body, NOW).is_ok());

    let mut tampered = body.clone();
    tampered.push(b' ');
    for (h, b) in [
        (hdr(good.clone()), &tampered),
        (vec![], &body),
        (hdr(format!("t={NOW}")), &body),
        (hdr(format!("t={NOW},v1=zz")), &body),
        (hdr(format!("v1={}", sign(&hook, NOW, &body))), &body),
        (
            hdr(format!("t={NOW},v1={}", sign("whsec_other", NOW, &body))),
            &body,
        ),
    ] {
        assert!(matches!(
            p.parse_event_at(&h, b, NOW),
            Err(PaymentError::Auth)
        ));
    }
    // Too old and too far ahead, both outside the tolerance.
    for now in [NOW + TOLERANCE_SECS + 1, NOW - TOLERANCE_SECS - 1] {
        assert!(matches!(
            p.parse_event_at(&hdr(good.clone()), &body, now),
            Err(PaymentError::Auth)
        ));
    }
    assert!(
        p.parse_event_at(&hdr(good), &body, NOW + TOLERANCE_SECS)
            .is_ok()
    );

    // Signed, but a live-mode event reaching a test-mode site.
    let live = event("checkout.session.completed", paid_obj(), true);
    let h = hdr(format!("t={NOW},v1={}", sign(&hook, NOW, &live)));
    assert!(matches!(
        p.parse_event_at(&h, &live, NOW),
        Err(PaymentError::Rejected(_))
    ));
    // Signed, but not json.
    let junk = b"not json".to_vec();
    let h = hdr(format!("t={NOW},v1={}", sign(&hook, NOW, &junk)));
    assert!(matches!(
        p.parse_event_at(&h, &junk, NOW),
        Err(PaymentError::Rejected(_))
    ));
}

#[tokio::test]
async fn without_a_webhook_secret_events_are_unsupported() {
    let (base, _) = serve().await;
    let (key, _) = keys();
    let p = Stripe::new(cfg(&key, None), base, Duration::from_secs(1)).unwrap();
    assert!(matches!(
        p.parse_event(&[], b"{}"),
        Err(PaymentError::Unsupported(_))
    ));
}

#[tokio::test]
async fn a_refund_event_is_never_silently_dropped() {
    let (p, _, _, hook) = client().await;
    let at = |kind: &str, obj: Value| {
        let body = event(kind, obj, false);
        let h = hdr(format!("t={NOW},v1={}", sign(&hook, NOW, &body)));
        p.parse_event_at(&h, &body, NOW)
    };
    let refund = |status: &str, meta: Value| {
        json!({"id":"re_1","status":status,"amount":1000,"currency":"eur",
               "payment_intent":"pi_1","metadata":meta})
    };
    let ours = json!({"karb_track":"cs_paid"});
    for k in ["refund.created", "refund.updated"] {
        match at(k, refund("succeeded", ours.clone())).unwrap() {
            PaymentEvent::Refunded { track_id, amount } => {
                assert_eq!(track_id, "cs_paid");
                assert_eq!(amount, eur(1000));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            at(k, refund("pending", ours.clone())).unwrap(),
            PaymentEvent::Ignored
        ));
        for bad in ["failed", "canceled"] {
            assert!(
                matches!(
                    at(k, refund(bad, ours.clone())),
                    Err(PaymentError::Rejected(_))
                ),
                "{bad}"
            );
        }
        // A refund made elsewhere (the dashboard) has no marker: loud, not dropped.
        assert!(matches!(
            at(k, refund("succeeded", json!({}))),
            Err(PaymentError::Rejected(_))
        ));
        assert!(matches!(
            at(k, refund("succeeded", json!({"karb_track":"pi_1"}))),
            Err(PaymentError::Rejected(_))
        ));
    }
    assert!(matches!(
        at("refund.failed", refund("failed", ours)),
        Err(PaymentError::Rejected(_))
    ));
}
