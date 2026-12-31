//! `Resend` against a fake server on 127.0.0.1. The answer shapes here are the
//! ones the adapter assumes (see the crate docs: unconfirmed until a test
//! account is read). The key is made at run time; nothing touches the real
//! service, and no address here is real.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_provider_resend::{Mail, Resend, SendError, SetupError};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Default)]
struct Stub {
    seen: Arc<Mutex<Vec<(HeaderMap, Value)>>>,
}

/// The subject of a message picks the fake's answer.
async fn emails(State(s): State<Stub>, headers: HeaderMap, Json(b): Json<Value>) -> Response {
    s.seen.lock().unwrap().push((headers, b.clone()));
    let err = |code: u16, name: &str| {
        (
            StatusCode::from_u16(code).unwrap(),
            Json(json!({"statusCode": code, "name": name, "message": "text with a@b.pt in it"})),
        )
            .into_response()
    };
    match b["subject"].as_str().unwrap_or("") {
        "ok" => Json(json!({"id": "id-1"})).into_response(),
        "no-id" => Json(json!({})).into_response(),
        "bad-key" => err(401, "validation_error"),
        "restricted" => err(403, "restricted_api_key"),
        "domain" => err(403, "validation_error"),
        "field" => err(422, "missing_required_field"),
        "daily" => err(429, "daily_quota_exceeded"),
        "rate" => err(429, "rate_limit_exceeded"),
        "busy" => err(409, "concurrent_idempotent_requests"),
        "reused" => err(409, "invalid_idempotent_request"),
        "down" => err(500, "application_error"),
        "odd-name" => err(403, "has a space & <tags>"),
        "slow" => {
            tokio::time::sleep(Duration::from_millis(800)).await;
            Json(json!({"id": "late"})).into_response()
        }
        "moved" => (StatusCode::TEMPORARY_REDIRECT, [("location", "/emails")]).into_response(),
        "huge" => Json(json!({"id": "x".repeat(70 * 1024)})).into_response(),
        _ => err(400, "validation_error"),
    }
}

async fn serve(stub: Stub) -> url::Url {
    let app = Router::new()
        .route("/emails", post(emails))
        .with_state(stub);
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    url::Url::parse(&format!("http://{addr}/")).unwrap()
}

fn rand_key() -> String {
    use std::hash::{BuildHasher, Hasher};
    let h = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    format!("re_{h:016x}")
}

fn mail<'a>(subject: &'a str, to: &'a str) -> Mail<'a> {
    Mail {
        from: "Site <hello@mail.example.pt>",
        to,
        subject,
        text: "body text",
        html: None,
        reply_to: None,
    }
}

async fn client(timeout: Duration) -> (Resend, Stub, String) {
    let stub = Stub::default();
    let base = serve(stub.clone()).await;
    let key = rand_key();
    (Resend::new(key.clone(), base, timeout).unwrap(), stub, key)
}

#[tokio::test]
async fn a_send_carries_key_idempotency_and_fields() {
    let (r, stub, key) = client(Duration::from_secs(5)).await;
    let id = r.send(&mail("ok", "x@y.pt"), "row-1").await.unwrap();
    assert_eq!(id, "id-1");
    let seen = stub.seen.lock().unwrap();
    let (h, b) = &seen[0];
    assert_eq!(h["authorization"], format!("Bearer {key}").as_str());
    assert_eq!(h["idempotency-key"], "row-1");
    assert_eq!(b["to"], json!(["x@y.pt"]));
    assert_eq!(b["from"], "Site <hello@mail.example.pt>");
    assert_eq!(b["text"], "body text");
    assert!(b.get("html").is_none() && b.get("reply_to").is_none());
}

#[tokio::test]
async fn html_and_reply_to_go_when_given() {
    let (r, stub, _) = client(Duration::from_secs(5)).await;
    let m = Mail {
        html: Some("<p>hi</p>"),
        reply_to: Some("owner@y.pt"),
        ..mail("ok", "x@y.pt")
    };
    r.send(&m, "row-2").await.unwrap();
    let b = stub.seen.lock().unwrap()[0].1.clone();
    assert_eq!(b["html"], "<p>hi</p>");
    assert_eq!(b["reply_to"], "owner@y.pt");
}

#[tokio::test]
async fn answers_map_to_the_kinds() {
    let (r, _, _) = client(Duration::from_secs(5)).await;
    let go = |s: &'static str| {
        let r = &r;
        async move { r.send(&mail(s, "x@y.pt"), "k").await.unwrap_err() }
    };
    assert_eq!(go("bad-key").await, SendError::Auth);
    assert_eq!(go("restricted").await, SendError::Auth);
    assert_eq!(
        go("domain").await,
        SendError::Rejected("validation_error".into())
    );
    assert_eq!(
        go("field").await,
        SendError::Rejected("missing_required_field".into())
    );
    assert_eq!(go("daily").await, SendError::Quota);
    assert!(matches!(go("rate").await, SendError::Unavailable(_)));
    assert!(matches!(go("busy").await, SendError::Unknown(_)));
    assert_eq!(
        go("reused").await,
        SendError::Rejected("invalid_idempotent_request".into())
    );
    assert!(matches!(go("down").await, SendError::Unavailable(_)));
    assert!(matches!(go("no-id").await, SendError::Unknown(_)));
}

#[tokio::test]
async fn a_redirect_is_not_followed() {
    let (r, stub, _) = client(Duration::from_secs(5)).await;
    let e = r.send(&mail("moved", "x@y.pt"), "k").await.unwrap_err();
    assert!(matches!(e, SendError::Rejected(_)), "{e:?}");
    assert_eq!(stub.seen.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn an_oversized_answer_is_not_read() {
    let (r, _, _) = client(Duration::from_secs(5)).await;
    let e = r.send(&mail("huge", "x@y.pt"), "k").await.unwrap_err();
    assert!(matches!(e, SendError::Unknown(_)), "{e:?}");
}

#[tokio::test]
async fn a_slow_answer_is_unknown_not_a_failure() {
    let (r, _, _) = client(Duration::from_millis(100)).await;
    let e = r.send(&mail("slow", "x@y.pt"), "k").await.unwrap_err();
    assert!(matches!(e, SendError::Unknown(_)), "{e:?}");
}

#[tokio::test]
async fn nothing_listening_is_unavailable() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = url::Url::parse(&format!("http://{}/", l.local_addr().unwrap())).unwrap();
    drop(l);
    let r = Resend::new(rand_key(), base, Duration::from_secs(2)).unwrap();
    let e = r.send(&mail("ok", "x@y.pt"), "k").await.unwrap_err();
    assert!(matches!(e, SendError::Unavailable(_)), "{e:?}");
}

#[tokio::test]
async fn a_bad_recipient_or_field_is_refused_before_any_request() {
    let (r, stub, _) = client(Duration::from_secs(5)).await;
    for to in [
        "",
        "no-at",
        "a@b",
        "a b@c.pt",
        "a@b.pt,c@d.pt",
        "a@b.pt\r\nBcc: z@z.pt",
        "<a@b.pt>",
        "@b.pt",
    ] {
        assert_eq!(
            r.send(&mail("ok", to), "k").await.unwrap_err(),
            SendError::InvalidRecipient,
            "{to:?}"
        );
    }
    let bad_subject = mail("line\r\nBcc: z@z.pt", "x@y.pt");
    assert_eq!(
        r.send(&bad_subject, "k").await.unwrap_err(),
        SendError::InvalidRecipient
    );
    let empty = Mail {
        text: "  ",
        ..mail("ok", "x@y.pt")
    };
    assert_eq!(
        r.send(&empty, "k").await.unwrap_err(),
        SendError::InvalidRecipient
    );
    assert_eq!(
        r.send(&mail("ok", "x@y.pt"), "").await.unwrap_err(),
        SendError::InvalidRecipient
    );
    assert!(stub.seen.lock().unwrap().is_empty(), "no request was made");
}

#[tokio::test]
async fn no_key_address_or_body_text_reaches_an_error_or_debug() {
    let (r, _, key) = client(Duration::from_secs(5)).await;
    assert!(!format!("{r:?}").contains(&key));
    for s in ["domain", "field", "daily", "rate", "down", "odd-name"] {
        let e = r.send(&mail(s, "x@y.pt"), "k").await.unwrap_err();
        let shown = format!("{e} {e:?}");
        assert!(!shown.contains(&key), "{s}");
        assert!(
            !shown.contains("x@y.pt") && !shown.contains("a@b.pt"),
            "{s}: {shown}"
        );
        assert!(!shown.contains("text with"), "{s}: {shown}");
    }
    // A name with odd characters is not echoed.
    let e = r.send(&mail("odd-name", "x@y.pt"), "k").await.unwrap_err();
    assert_eq!(e, SendError::Rejected("unnamed".into()));
}

#[test]
fn setup_refuses_a_bad_key_or_base() {
    let base = url::Url::parse("http://127.0.0.1:1/").unwrap();
    let t = Duration::from_secs(1);
    assert_eq!(
        Resend::new("".into(), base.clone(), t).unwrap_err(),
        SetupError::Key
    );
    assert_eq!(
        Resend::new("a b".into(), base.clone(), t).unwrap_err(),
        SetupError::Key
    );
    let mailto = url::Url::parse("mailto:a@b.pt").unwrap();
    assert_eq!(
        Resend::new("k".into(), mailto, t).unwrap_err(),
        SetupError::Base
    );
    let ftp = url::Url::parse("ftp://127.0.0.1/").unwrap();
    assert_eq!(
        Resend::new("k".into(), ftp, t).unwrap_err(),
        SetupError::Base
    );
}
