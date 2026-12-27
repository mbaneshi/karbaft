//! Runs the SMS contract suite against `SmsGate`, pointed at a fake SMSGate
//! local server (axum on 127.0.0.1), plus the safeguards: timeout, daily cap,
//! cooldown, the failing-since record and failover in both orders.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use karb_core::capability::contract::sms_contract;
use karb_core::capability::{CapabilityError, Delivery, SmsProvider, SmsSender};
use karb_provider_kavenegar::Kavenegar;
use karb_provider_smsgate::{Limits, SmsGate};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const USER: &str = "karb";
const PASS: &str = "SECRETPASS-do-not-leak";
/// `base64("karb:SECRETPASS-do-not-leak")`.
const BASIC: &str = "Basic a2FyYjpTRUNSRVRQQVNTLWRvLW5vdC1sZWFr";

#[derive(Default)]
struct Stub {
    /// Every `phoneNumbers` list the stub received, in order.
    got: Mutex<Vec<Vec<String>>>,
    calls: AtomicUsize,
    /// When set, every send answers 500.
    down: AtomicBool,
}

async fn send(State(s): State<Arc<Stub>>, headers: HeaderMap, Json(b): Json<Value>) -> Response {
    s.calls.fetch_add(1, Ordering::SeqCst);
    if headers.get("authorization").and_then(|v| v.to_str().ok()) != Some(BASIC) {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    assert!(b["textMessage"]["text"].is_string(), "{b}");
    let phones: Vec<String> = b["phoneNumbers"]
        .as_array()
        .expect("phoneNumbers")
        .iter()
        .map(|p| p.as_str().unwrap().to_owned())
        .collect();
    s.got.lock().unwrap().push(phones.clone());
    if s.down.load(Ordering::SeqCst) {
        return (StatusCode::INTERNAL_SERVER_ERROR, "boom").into_response();
    }
    match phones.first().map(String::as_str) {
        Some("+989120000400") => (
            StatusCode::BAD_REQUEST,
            Json(json!({"message": "invalid phone number"})),
        )
            .into_response(),
        Some("+989120000418") => (StatusCode::BAD_REQUEST, "bad body").into_response(),
        Some(p) if p.starts_with("+989") && p.len() == 13 => (
            StatusCode::ACCEPTED,
            Json(json!({"id": "msg-1", "state": "Pending", "recipients": []})),
        )
            .into_response(),
        _ => (StatusCode::BAD_REQUEST, "invalid phone number").into_response(),
    }
}

async fn state(Path(id): Path<String>, headers: HeaderMap) -> Response {
    if headers.get("authorization").and_then(|v| v.to_str().ok()) != Some(BASIC) {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    match id.as_str() {
        "msg-1" => Json(json!({"id": "msg-1", "state": "Delivered"})).into_response(),
        "Pending" | "Processed" | "Sent" | "Failed" => {
            Json(json!({"id": id, "state": id})).into_response()
        }
        "boom" => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn fake() -> (url::Url, Arc<Stub>) {
    let stub = Arc::new(Stub::default());
    let app = Router::new()
        .route("/message", post(send))
        .route("/message/{id}", get(state))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}").parse().unwrap(), stub)
}

/// No cooldown, so one failure does not hide the next case.
fn no_cooldown() -> Limits {
    Limits {
        cooldown: Duration::ZERO,
        ..Limits::default()
    }
}

fn gate(base: &url::Url, limits: Limits) -> SmsGate {
    SmsGate::new(base.clone(), USER, PASS, limits).unwrap()
}

fn assert_no_secret(e: &CapabilityError) {
    let shown = format!("{e} {e:?} {e:#}");
    assert!(!shown.contains("SECRET"), "password leaked: {shown}");
}

#[test]
fn defaults_match_the_production_client() {
    let l = Limits::default();
    // 15 s since #355: a sleeping phone takes a few seconds to wake.
    assert_eq!(l.timeout, Duration::from_secs(15));
    assert_eq!(l.daily_cap, 20);
    assert_eq!(l.cooldown, Duration::from_secs(600));
}

#[tokio::test]
async fn smsgate_passes_sms_contract() {
    let (base, _) = fake().await;
    sms_contract(move || Arc::new(gate(&base, no_cooldown()))).await;
}

#[tokio::test]
async fn send_converts_to_plus98_and_returns_the_id() {
    let (base, stub) = fake().await;
    let g = gate(&base, Limits::default());
    assert_eq!(g.id(), "smsgate");
    assert_eq!(g.send("09121234567", "سلام").await.unwrap(), "msg-1");
    assert_eq!(*stub.got.lock().unwrap(), vec![vec!["+989121234567"]]);
    assert_eq!(
        g.delivery_state("msg-1").await.unwrap().as_deref(),
        Some("Delivered")
    );
}

#[tokio::test]
async fn status_mapping() {
    let (base, stub) = fake().await;
    let g = gate(&base, no_cooldown());
    // never reaches the phone
    let e = g.send("12345", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 0);
    // a 4xx about the number
    let e = g.send("09120000400", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");
    // any other 4xx is the gateway's problem: fail over
    let e = g.send("09120000418", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    stub.down.store(true, Ordering::SeqCst);
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_secret(&e);

    let wrong = SmsGate::new(base.clone(), USER, "WRONG", no_cooldown()).unwrap();
    let e = wrong.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
}

#[tokio::test]
async fn connect_error_is_unavailable_and_hides_the_password() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let g = gate(
        &format!("http://{addr}").parse().unwrap(),
        Limits::default(),
    );
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_secret(&e);
}

/// #355: a phone that cannot be connected to is tried once more; nothing
/// reached it the first time, so the retry cannot send a second copy.
#[tokio::test]
async fn a_refused_connection_is_tried_once_more() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let stub = Arc::new(Stub::default());
    let app = Router::new()
        .route("/message", post(send))
        .with_state(stub.clone());
    // The phone "wakes" while the provider pauses before its retry.
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap()
    });
    let g = gate(
        &format!("http://{addr}").parse().unwrap(),
        Limits::default(),
    );
    assert_eq!(g.send("09121234567", "hi").await.unwrap(), "msg-1");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 1);
    assert!(g.failing_since().is_none());
}

/// A call that was sent and then timed out is not repeated: the phone may
/// already hold the message.
#[tokio::test]
async fn a_timed_out_send_is_not_repeated() {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let app = Router::new().route(
        "/message",
        post(move || {
            let seen = seen.clone();
            async move {
                seen.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_secs(5)).await;
                StatusCode::ACCEPTED
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let g = gate(&format!("http://{addr}").parse().unwrap(), fast_timeout());
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
    tokio::time::sleep(Duration::from_millis(700)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

async fn slow_gateway() -> url::Url {
    async fn slow() -> Response {
        tokio::time::sleep(Duration::from_secs(5)).await;
        StatusCode::ACCEPTED.into_response()
    }
    let app = Router::new().route("/message", post(slow));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}").parse().unwrap()
}

fn fast_timeout() -> Limits {
    Limits {
        timeout: Duration::from_millis(100),
        ..Limits::default()
    }
}

#[tokio::test]
async fn timeout_may_have_arrived() {
    let g = gate(&slow_gateway().await, fast_timeout());
    let started = std::time::Instant::now();
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_no_secret(&e);
}

#[tokio::test]
async fn daily_cap_gives_quota_without_calling_the_phone() {
    let (base, stub) = fake().await;
    let g = gate(
        &base,
        Limits {
            daily_cap: 2,
            ..Limits::default()
        },
    );
    g.send("09121234567", "1").await.unwrap();
    g.send("09121234567", "2").await.unwrap();
    let e = g.send("09121234567", "3").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Quota), "{e:?}");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 2);
    // the cap is not a gateway failure
    assert!(g.failing_since().is_none());
}

#[tokio::test]
async fn cooldown_skips_the_phone_after_a_failure() {
    let (base, stub) = fake().await;
    let g = gate(
        &base,
        Limits {
            cooldown: Duration::from_millis(300),
            ..Limits::default()
        },
    );
    stub.down.store(true, Ordering::SeqCst);
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    let since = g.failing_since().expect("a failure is recorded");
    stub.down.store(false, Ordering::SeqCst);

    // within the cooldown: skipped, no call, still failing since the first one
    let e = g.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 1);
    assert_eq!(g.failing_since(), Some(since));

    // after it: tried again, and a success clears the record
    tokio::time::sleep(Duration::from_millis(350)).await;
    assert!(g.last_ok().is_none());
    assert_eq!(g.send("09121234567", "hi").await.unwrap(), "msg-1");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 2);
    assert!(g.failing_since().is_none());
    assert!(g.last_ok().is_some_and(|ok| ok > since));
}

#[tokio::test]
async fn a_bad_number_is_not_a_gateway_failure() {
    let (base, _) = fake().await;
    let g = gate(&base, Limits::default());
    let e = g.send("09120000400", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");
    assert!(g.failing_since().is_none());
    // and starts no cooldown
    assert_eq!(g.send("09121234567", "hi").await.unwrap(), "msg-1");
}

#[test]
fn debug_hides_the_password_and_blanks_are_rejected() {
    let base: url::Url = "http://127.0.0.1:8080".parse().unwrap();
    let g = gate(&base, Limits::default());
    let shown = format!("{g:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("127.0.0.1:8080"), "{shown}");
    assert!(SmsGate::new(base.clone(), USER, "  ", Limits::default()).is_err());
    assert!(SmsGate::new(base.clone(), " ", PASS, Limits::default()).is_err());
    let zero = Limits {
        daily_cap: 0,
        ..Limits::default()
    };
    assert!(SmsGate::new(base, USER, PASS, zero).is_err());
}

// --- failover through the core sender, both orders ---

const KV_KEY: &str = "kv-key";

/// A Kavenegar API that accepts every send.
async fn fake_kavenegar() -> (url::Url, Arc<AtomicUsize>) {
    let n = Arc::new(AtomicUsize::new(0));
    let seen = n.clone();
    let app = Router::new().route(
        "/v1/{key}/sms/send.json",
        post(move || {
            let seen = seen.clone();
            async move {
                seen.fetch_add(1, Ordering::SeqCst);
                Json(json!({"return": {"status": 200, "message": "ok"},
                            "entries": [{"messageid": 77}]}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), n)
}

#[tokio::test]
async fn smsgate_times_out_and_kavenegar_sends() {
    let (kv_base, kv_calls) = fake_kavenegar().await;
    let g = Arc::new(gate(&slow_gateway().await, fast_timeout()));
    let kv = Arc::new(Kavenegar::new(KV_KEY, kv_base, None, None).unwrap());
    let sender = SmsSender::new(vec![g.clone(), kv]);
    // The phone got the message and did not answer: it may have arrived, so
    // an ordinary message is not sent again through Kavenegar.
    let e = sender.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
    assert_eq!(kv_calls.load(Ordering::SeqCst), 0);
    assert!(g.failing_since().is_some());
    // During the cooldown the phone is skipped at once. The best of five: a
    // busy machine may be slow in one, but a call to the phone never takes
    // less than its timeout.
    let mut best = Duration::MAX;
    for _ in 0..5 {
        let started = std::time::Instant::now();
        assert_eq!(sender.send("09121234567", "hi").await.unwrap(), "77");
        best = best.min(started.elapsed());
    }
    assert!(best < fast_timeout().timeout, "{best:?}");
}

#[tokio::test]
async fn kavenegar_down_and_smsgate_sends() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let dead = listener.local_addr().unwrap();
    drop(listener);
    let kv = Arc::new(
        Kavenegar::new(
            KV_KEY,
            format!("http://{dead}/").parse().unwrap(),
            None,
            None,
        )
        .unwrap(),
    );
    let (base, stub) = fake().await;
    let sender = SmsSender::new(vec![kv, Arc::new(gate(&base, Limits::default()))]);
    assert_eq!(sender.send("+989121234567", "hi").await.unwrap(), "msg-1");
    assert_eq!(stub.calls.load(Ordering::SeqCst), 1);
}

/// Real phone: `SMSGATE_API_BASE`, `SMSGATE_USER`, `SMSGATE_PASSWORD` and
/// `SMSGATE_TEST_RECEPTOR` (a number you own).
#[tokio::test]
#[ignore = "sends a real SMS through a phone gateway"]
async fn real_gateway_smoke() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let g = SmsGate::new(
        var("SMSGATE_API_BASE").parse().unwrap(),
        var("SMSGATE_USER"),
        var("SMSGATE_PASSWORD"),
        Limits::default(),
    )
    .unwrap();
    let id = g
        .send(&var("SMSGATE_TEST_RECEPTOR"), "karb smoke test")
        .await
        .unwrap();
    assert!(!id.is_empty());
}

#[tokio::test]
async fn reports_ask_message_by_message() {
    let (base, _) = fake().await;
    let g = gate(&base, Limits::default());
    let ids = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let got = g
        .reports(&ids(&[
            "Pending",
            "Processed",
            "Sent",
            "msg-1",
            "Failed",
            "gone",
        ]))
        .await
        .unwrap();
    use Delivery::*;
    let want = [
        ("Pending", Awaiting, "Pending"),
        ("Processed", Awaiting, "Processed"),
        ("Sent", Awaiting, "Sent"),
        ("msg-1", Delivered, "Delivered"),
        ("Failed", Undelivered, "Failed"),
        ("gone", Unknown, "404"),
    ];
    let got: Vec<_> = got
        .iter()
        .map(|r| (r.id.as_str(), r.state, r.code.as_str()))
        .collect();
    assert_eq!(got, want);

    // A message the phone has no usable answer about is left out, wherever
    // it stands, and the others are asked about.
    for list in [["boom", "msg-1", "Failed"], ["msg-1", "boom", "Failed"]] {
        let some = g.reports(&ids(&list)).await.unwrap();
        let some: Vec<_> = some.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(some, ["msg-1", "Failed"]);
    }
    let e = g.reports(&ids(&["boom"])).await.unwrap_err();
    assert!(e.to_string().contains("500"), "{e}");
    // An unanswered question does not keep the phone from sending.
    assert!(g.failing_since().is_none());
    g.send("09121234567", "سلام").await.unwrap();
}

#[tokio::test]
async fn a_phone_that_is_being_skipped_is_not_asked() {
    let (base, stub) = fake().await;
    let g = gate(&base, Limits::default());
    stub.down.store(true, Ordering::SeqCst);
    g.send("09121234567", "hi").await.unwrap_err();
    let e = g.reports(&["msg-1".to_owned()]).await.unwrap_err();
    assert!(format!("{e}").contains("cooling down"), "{e}");
}

/// A one-time code is different: a missing code is worse than two, so when
/// the phone does not answer the code goes on to Kavenegar.
#[tokio::test]
async fn a_code_goes_on_to_kavenegar_when_smsgate_does_not_answer() {
    let (kv_base, kv_calls) = fake_kavenegar().await;
    let g = Arc::new(gate(&slow_gateway().await, fast_timeout()));
    let kv = Arc::new(Kavenegar::new(KV_KEY, kv_base, None, None).unwrap());
    let sender = SmsSender::new(vec![g, kv]);
    let id = sender
        .send_code("09121234567", "123456", "code 123456")
        .await
        .unwrap();
    assert_eq!(id, "77");
    assert_eq!(kv_calls.load(Ordering::SeqCst), 1);
}
