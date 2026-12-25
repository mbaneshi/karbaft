//! `Ifthenpay` against a fake server on 127.0.0.1. The response shapes here are
//! the ones the adapter assumes (see the crate docs: they are unconfirmed until
//! the provider's collection or a test account is read). The keys are made at
//! run time; nothing touches the real service.

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use karb_core::capability::contract::payments_suite;
use karb_core::capability::{Inquiry, PaymentError, PaymentEvent, PaymentProvider};
use karb_core::money::{Currency, Money};
use karb_provider_ifthenpay::{Ifthenpay, Keys};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
struct Stub {
    seen: Arc<Mutex<Vec<(String, Value)>>>,
}

fn rec(s: &Stub, what: &str, v: Value) {
    s.seen.lock().unwrap().push((what.into(), v));
}

async fn mbway_start(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    rec(&s, "mbway", b.clone());
    if b["mbWayKey"] == "wrong" {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    if b["orderId"] == "refused" {
        return Json(json!({"Status":"999","Message":"refused","RequestId":""})).into_response();
    }
    Json(json!({"Amount":b["amount"],"Message":"ok","OrderId":b["orderId"],"RequestId":"req-1","Status":"0"}))
        .into_response()
}

async fn mbway_status(Query(q): Query<HashMap<String, String>>) -> Response {
    let status = match q.get("requestId").map(String::as_str) {
        Some("paid") => "000",
        Some("refused") => "020",
        Some("expired") => "101",
        Some("down") => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        _ => "123",
    };
    Json(json!({"RequestId": q["requestId"], "Status": status, "Message": "x"})).into_response()
}

async fn multibanco(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    rec(&s, "mb", b.clone());
    Json(json!({"Amount":b["amount"],"Entity":"11202","ExpiryDate":"2027-01-10","OrderId":b["orderId"],"Reference":"123456789","RequestId":"mbreq-1","Status":"0"}))
        .into_response()
}

async fn refund(State(s): State<Stub>, Json(b): Json<Value>) -> Response {
    rec(&s, "refund", b.clone());
    let code = match b["amount"].as_str() {
        Some("99.00") => "-1",
        Some("98.00") => "0",
        _ => "1",
    };
    Json(json!({"Code": code, "Message": "x"})).into_response()
}

fn rand_key() -> String {
    use std::hash::{BuildHasher, Hasher};
    let h = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    format!("k{h:016x}")
}

fn keys() -> Keys {
    Keys {
        mbway: Some(rand_key()),
        multibanco: Some(rand_key()),
        backoffice: Some(rand_key()),
        callback: Some(rand_key()),
    }
}

async fn up(k: Keys) -> (Ifthenpay, Stub, Keys) {
    let stub = Stub::default();
    let app = Router::new()
        .route("/spg/payment/mbway", post(mbway_start))
        .route("/spg/payment/mbway/status", get(mbway_status))
        .route("/multibanco/reference/init", post(multibanco))
        .route("/api/endpoint/payments/refund", post(refund))
        .with_state(stub.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base: url::Url = format!("http://{}/", l.local_addr().unwrap())
        .parse()
        .unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    let p = Ifthenpay::new(k.clone(), base.clone(), base, Duration::from_secs(5)).unwrap();
    (p, stub, k)
}

fn eur(c: i64) -> Money {
    Money::new(c, Currency::EUR)
}

#[tokio::test]
async fn passes_the_payments_contract() {
    let (p, ..) = up(keys()).await;
    payments_suite(&p, "mbway:paid:1250", "mbway:other:1250").await;
}

#[tokio::test]
async fn mbway_start_sends_the_key_phone_and_amount_and_returns_a_track_id() {
    let (p, s, k) = up(keys()).await;
    let t = p
        .start_mbway(&eur(1250), "ORD-1", "351912345678")
        .await
        .unwrap();
    assert_eq!(t, "mbway:req-1:1250");
    let seen = s.seen.lock().unwrap();
    let b = &seen[0].1;
    assert_eq!(b["mbWayKey"], k.mbway.clone().unwrap());
    assert_eq!(b["amount"], "12.50");
    assert_eq!(b["mobileNumber"], "351#912345678");
}

#[tokio::test]
async fn mbway_start_refuses_bad_input_before_any_call() {
    let (p, s, _) = up(keys()).await;
    for (m, o, ph) in [
        (eur(0), "A", "351912345678"),
        (Money::new(100, Currency::USD), "A", "351912345678"),
        (eur(100), "", "351912345678"),
        (eur(100), "0123456789012345", "351912345678"),
        (eur(100), "A", "912345678"),
        (eur(100), "A", "12"),
    ] {
        assert!(p.start_mbway(&m, o, ph).await.is_err());
    }
    assert!(s.seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_refused_start_and_a_bad_key_map_to_typed_errors() {
    let (p, ..) = up(keys()).await;
    assert!(matches!(
        p.start_mbway(&eur(100), "refused", "351912345678").await,
        Err(PaymentError::Rejected(_))
    ));
    let (p, ..) = up(Keys {
        mbway: Some("wrong".into()),
        ..keys()
    })
    .await;
    assert!(matches!(
        p.start_mbway(&eur(100), "A", "351912345678").await,
        Err(PaymentError::Auth)
    ));
}

#[tokio::test]
async fn status_codes_map_to_inquiries() {
    let (p, ..) = up(keys()).await;
    assert!(
        matches!(p.inquire("mbway:paid:100").await, Ok(Inquiry::Verified(v)) if v.amount_rial == 100)
    );
    assert_eq!(
        p.inquire("mbway:refused:100").await.unwrap(),
        Inquiry::Failed(20)
    );
    assert_eq!(
        p.inquire("mbway:expired:100").await.unwrap(),
        Inquiry::Failed(101)
    );
    assert_eq!(p.inquire("mbway:wait:100").await.unwrap(), Inquiry::Pending);
    assert!(matches!(
        p.inquire("mbway:down:100").await,
        Err(PaymentError::Unavailable(_))
    ));
    assert!(matches!(
        p.verify("mbway:refused:100").await,
        Err(PaymentError::NotPaid)
    ));
    for bad in [
        "",
        "x",
        "mbway:",
        "mbway:a",
        "mbway:a:0",
        "mbway:a:1:2",
        "card:a:1",
        "mbway:a/b:1",
    ] {
        assert!(
            matches!(p.inquire(bad).await, Err(PaymentError::UnknownTrack)),
            "{bad}"
        );
    }
}

#[tokio::test]
async fn multibanco_gives_entity_and_reference_but_has_no_status_read() {
    let (p, s, _) = up(keys()).await;
    let r = p
        .start_multibanco(&eur(9900), "ORD-2", Some(3))
        .await
        .unwrap();
    assert_eq!(
        (r.entity.as_str(), r.reference.as_str()),
        ("11202", "123456789")
    );
    assert_eq!(r.track_id, "mb:mbreq-1:9900");
    assert_eq!(s.seen.lock().unwrap()[0].1["expiryDays"], "3");
    assert!(matches!(
        p.verify(&r.track_id).await,
        Err(PaymentError::Unsupported(_))
    ));
}

#[tokio::test]
async fn contract_start_is_unsupported_and_euro_is_the_only_currency() {
    let (p, ..) = up(keys()).await;
    assert_eq!(p.currencies(), &[Currency::EUR]);
    let cb: url::Url = "https://site.example/cb".parse().unwrap();
    assert!(matches!(
        p.request(100, &cb, "o").await,
        Err(PaymentError::Unsupported(_))
    ));
    assert!(matches!(
        p.request_money(&eur(100), &cb, "o").await,
        Err(PaymentError::Unsupported(_))
    ));
}

#[tokio::test]
async fn refund_maps_codes_and_repeats_are_safe() {
    let (p, s, _) = up(keys()).await;
    let a = p.refund("mbway:req-1:5000", &eur(500), "k1").await.unwrap();
    let b = p.refund("mbway:req-1:5000", &eur(500), "k1").await.unwrap();
    assert_eq!(a, b);
    let calls = s
        .seen
        .lock()
        .unwrap()
        .iter()
        .filter(|x| x.0 == "refund")
        .count();
    assert_eq!(calls, 1);
    assert!(matches!(
        p.refund("mbway:req-1:5000", &eur(600), "k1").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("mbway:req-1:9900", &eur(9900), "k2").await,
        Err(PaymentError::Rejected(m)) if m.contains("insufficient")
    ));
    assert!(matches!(
        p.refund("mbway:req-1:9900", &eur(9800), "k3").await,
        Err(PaymentError::Rejected(_))
    ));
    assert!(matches!(
        p.refund("mb:r:100", &eur(100), "k4").await,
        Err(PaymentError::Unsupported(_))
    ));
    assert!(matches!(
        p.refund("mbway:r:100", &eur(100), "").await,
        Err(PaymentError::Rejected(_))
    ));
}

#[tokio::test]
async fn callback_needs_the_shared_key_and_reads_the_amount() {
    let (p, _, k) = up(keys()).await;
    let key = k.callback.unwrap();
    let ok = format!("key={key}&orderId=ORD-1&amount=12.5&requestId=req-1&payment_datetime=x");
    assert_eq!(
        p.parse_event(&[], ok.as_bytes()).unwrap(),
        PaymentEvent::Paid {
            track_id: "mbway:req-1:1250".into(),
            amount: eur(1250),
            order_id: Some("ORD-1".into())
        }
    );
    let mb = format!("key={key}&orderId=O&amount=99&requestId=r2&entity=11202&reference=123456789");
    assert!(matches!(
        p.parse_event(&[], mb.as_bytes()).unwrap(),
        PaymentEvent::Paid { track_id, amount, .. } if track_id == "mb:r2:9900" && amount == eur(9900)
    ));
    for bad in [
        "",
        "orderId=O&amount=1&requestId=r",
        "key=nope&orderId=O&amount=1&requestId=r",
    ] {
        assert!(
            matches!(p.parse_event(&[], bad.as_bytes()), Err(PaymentError::Auth)),
            "{bad}"
        );
    }
    for bad in [
        "amount=1",
        "requestId=r",
        "requestId=r&amount=abc",
        "requestId=r&amount=1.234",
        "requestId=r&amount=-1",
        "requestId=r&amount=1e3",
    ] {
        let q = format!("key={key}&{bad}");
        assert!(
            matches!(
                p.parse_event(&[], q.as_bytes()),
                Err(PaymentError::Rejected(_))
            ),
            "{bad}"
        );
    }
}

#[tokio::test]
async fn no_key_reaches_an_error_or_debug() {
    let (p, _, k) = up(keys()).await;
    let secrets = [k.mbway, k.multibanco, k.backoffice, k.callback].map(Option::unwrap);
    let mut text = format!("{p:?}");
    text += &format!(
        "{:?}",
        p.start_mbway(&eur(100), "refused", "351912345678").await
    );
    text += &format!("{:?}", p.refund("mbway:r:100", &eur(9800), "z").await);
    text += &format!("{:?}", p.parse_event(&[], b"key=bad&requestId=r&amount=1"));
    for s in secrets {
        assert!(!text.contains(&s));
    }
    let base: url::Url = "https://a.invalid/".parse().unwrap();
    let blank = Keys {
        mbway: Some(" ".into()),
        ..Keys::default()
    };
    assert!(Ifthenpay::new(blank, base.clone(), base, Duration::from_secs(1)).is_err());
}

#[tokio::test]
async fn a_missing_key_is_unsupported_not_a_panic() {
    let (p, ..) = up(Keys::default()).await;
    assert!(matches!(
        p.start_mbway(&eur(100), "A", "351912345678").await,
        Err(PaymentError::Unsupported(_))
    ));
    assert!(matches!(
        p.parse_event(&[], b"key=x&requestId=r&amount=1"),
        Err(PaymentError::Unsupported(_))
    ));
}
