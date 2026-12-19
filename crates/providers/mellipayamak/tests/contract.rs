//! Runs the SMS contract suite against `MelliPayamak`, pointed at a fake
//! Melli Payamak REST API served by axum on 127.0.0.1.

use axum::extract::RawQuery;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Form, Json, Router};
use karb_core::capability::contract::sms_contract;
use karb_core::capability::{CapabilityError, SmsProvider};
use karb_provider_mellipayamak::MelliPayamak;
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

const KEY: &str = "SECRETKEY-do-not-leak";

fn value(v: &str) -> Response {
    Json(json!({"Value": v, "RetStatus": 1, "StrRetStatus": "Ok"})).into_response()
}

async fn send(RawQuery(query): RawQuery, Form(q): Form<HashMap<String, String>>) -> Response {
    assert!(query.is_none(), "message must not travel in the URL");
    if q.get("password").map(String::as_str) != Some(KEY) {
        return value("0");
    }
    assert!(q.contains_key("text") && q.contains_key("from") && q.contains_key("username"));
    let to = q.get("to").map(String::as_str).unwrap_or("");
    match to {
        "09121234567" => value("2373636358668479"),
        "09120000002" => value("2"),
        "09120000003" => value("3"),
        "09120000004" => value("4"),
        "09120000110" => value("110"),
        "09120000109" => value("109"),
        "09120000018" => value("18"),
        "09120000016" => value("16"),
        "09120000006" => value("6"),
        "09120000011" => value("11"),
        "09120000035" => value("35"),
        "09120000005" => value("5"),
        "09120000007" => value("7"),
        "09120000009" => value("9"),
        "09120000010" => value("10"),
        "09120000012" => value("12"),
        "09120000014" => value("14"),
        "09120000017" => value("17"),
        "09120000500" => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        "09120000502" => (StatusCode::BAD_GATEWAY, "bad gateway").into_response(),
        "09120000097" => Json(json!({
            "Value": "", "RetStatus": 0, "StrRetStatus": "UserNameAndPasswordFailed"
        }))
        .into_response(),
        "09120000096" => Json(json!({
            "Value": "", "RetStatus": 0, "StrRetStatus": "SomethingElse"
        }))
        .into_response(),
        "09120000099" => "2373636358668479".into_response(), // bare number
        "09120000098" => "<html>oops</html>".into_response(),
        _ => value("18"),
    }
}

async fn fake() -> url::Url {
    let app = Router::new().route("/api/SendSMS/SendSMS", post(send));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{addr}/").parse().unwrap()
}

fn assert_no_key(e: &CapabilityError) {
    let shown = format!("{e} {e:?} {e:#}");
    assert!(!shown.contains(KEY), "key leaked: {shown}");
    assert!(!shown.contains("SECRET"), "key leaked: {shown}");
}

fn make(base: url::Url) -> MelliPayamak {
    MelliPayamak::new("user", KEY, "5000100", base, None).unwrap()
}

#[tokio::test]
async fn mellipayamak_passes_sms_contract() {
    let base = fake().await;
    sms_contract(move || Arc::new(make(base.clone()))).await;
}

#[tokio::test]
async fn send_returns_record_id() {
    let m = make(fake().await);
    assert_eq!(m.id(), "mellipayamak");
    assert_eq!(
        m.send("09121234567", "سلام").await.unwrap(),
        "2373636358668479"
    );
    assert_eq!(
        m.send("09120000099", "hi").await.unwrap(),
        "2373636358668479"
    );
}

async fn code(to: &str) -> CapabilityError {
    let e = make(fake().await).send(to, "hi").await.unwrap_err();
    assert_no_key(&e);
    e
}

#[tokio::test]
async fn auth_codes() {
    for to in ["09120000110", "09120000109"] {
        assert!(matches!(code(to).await, CapabilityError::Auth));
    }
    // wrong login: code 0
    let wrong = MelliPayamak::new("u", "WRONG", "5000100", fake().await, None).unwrap();
    let e = wrong.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
}

#[tokio::test]
async fn failed_login_status_string_is_auth() {
    // `Value` is empty; only RetStatus 0 + StrRetStatus says the login failed.
    assert!(matches!(code("09120000097").await, CapabilityError::Auth));
    // any other status string with an empty value stays an unreadable reply
    assert!(matches!(
        code("09120000096").await,
        CapabilityError::Other(_)
    ));
}

#[tokio::test]
async fn quota_codes() {
    for to in ["09120000002", "09120000003", "09120000004"] {
        assert!(matches!(code(to).await, CapabilityError::Quota), "{to}");
    }
}

#[tokio::test]
async fn recipient_codes() {
    for to in ["09120000018", "09120000016"] {
        assert!(matches!(code(to).await, CapabilityError::InvalidRecipient));
    }
}

#[tokio::test]
async fn message_or_account_faults_are_other() {
    for to in [
        "09120000005",
        "09120000007",
        "09120000009",
        "09120000010",
        "09120000012",
        "09120000014",
        "09120000017",
        "09120000098",
    ] {
        assert!(matches!(code(to).await, CapabilityError::Other(_)), "{to}");
    }
}

#[tokio::test]
async fn transient_codes_are_unavailable() {
    for to in [
        "09120000006",
        "09120000011",
        "09120000035",
        "09120000500",
        "09120000502",
    ] {
        assert!(
            matches!(code(to).await, CapabilityError::Unavailable(_)),
            "{to}"
        );
    }
}

#[tokio::test]
async fn connect_error_is_unavailable_and_hides_key() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let m = make(format!("http://{addr}/").parse().unwrap());
    let e = m.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_key(&e);
}

#[tokio::test]
async fn timeout_is_unavailable() {
    async fn slow() -> Response {
        tokio::time::sleep(Duration::from_secs(5)).await;
        StatusCode::OK.into_response()
    }
    let app = Router::new().route("/api/SendSMS/SendSMS", post(slow));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let m = MelliPayamak::new(
        "u",
        KEY,
        "5000100",
        format!("http://{addr}/").parse().unwrap(),
        Some(Duration::from_millis(100)),
    )
    .unwrap();
    let e = m.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_key(&e);
}

#[test]
fn debug_hides_key_and_bad_config_rejected() {
    let m = make(MelliPayamak::default_api_base());
    let shown = format!("{m:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("rest.payamak-panel.com"), "{shown}");
    let b = MelliPayamak::default_api_base();
    assert!(MelliPayamak::new("u", "  ", "1", b.clone(), None).is_err());
    assert!(MelliPayamak::new("", "k", "1", b.clone(), None).is_err());
    assert!(MelliPayamak::new("u", "k", " ", b, None).is_err());
}

/// Real API: `MELLIPAYAMAK_USER`, `MELLIPAYAMAK_KEY`, `MELLIPAYAMAK_SENDER`,
/// `MELLIPAYAMAK_TEST_RECEPTOR` (a number you own).
#[tokio::test]
#[ignore = "calls the real Melli Payamak API and sends an SMS"]
async fn real_api_smoke() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let m = MelliPayamak::new(
        var("MELLIPAYAMAK_USER"),
        var("MELLIPAYAMAK_KEY"),
        var("MELLIPAYAMAK_SENDER"),
        MelliPayamak::default_api_base(),
        None,
    )
    .unwrap();
    let id = m
        .send(&var("MELLIPAYAMAK_TEST_RECEPTOR"), "karb smoke test")
        .await
        .unwrap();
    assert!(!id.is_empty());
}
