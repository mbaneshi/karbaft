//! Runs the SMS contract suite against `Kavenegar`, pointed at a fake
//! Kavenegar API served by axum on 127.0.0.1, with recorded-shape replies.

use axum::Form;
use axum::extract::{Path, RawQuery};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::sms_contract;
use karb_core::capability::{CapabilityError, Delivery, SmsProvider};
use karb_provider_kavenegar::Kavenegar;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

const KEY: &str = "SECRETKEY-do-not-leak";

fn reply(http: StatusCode, status: u16, message: &str, entries: Value) -> Response {
    (
        http,
        Json(json!({"return": {"status": status, "message": message}, "entries": entries})),
    )
        .into_response()
}

fn ok_entry(id: u64) -> Value {
    json!([{"messageid": id, "message": "x", "status": 1, "statustext": "در صف ارسال",
            "sender": "10004346", "receptor": "09121234567", "cost": 120}])
}

fn outcome(receptor: &str) -> Response {
    match receptor {
        "09121234567" => reply(StatusCode::OK, 200, "تایید شد", ok_entry(8792343)),
        "09120000418" => reply(
            StatusCode::IM_A_TEAPOT,
            418,
            "اعتبار حساب شما کافی نیست",
            json!(null),
        ),
        "09120000500" => reply(
            StatusCode::INTERNAL_SERVER_ERROR,
            500,
            "خطای داخلی",
            json!(null),
        ),
        "09120000403" => reply(StatusCode::OK, 403, "کلید نامعتبر", json!(null)),
        "09120000422" => reply(StatusCode::OK, 422, "کاراکتر نامعتبر", json!(null)),
        "09120000502" => (StatusCode::BAD_GATEWAY, "bad gateway").into_response(),
        _ => reply(
            StatusCode::PRECONDITION_FAILED,
            411,
            "گیرنده نامعتبر",
            json!(null),
        ),
    }
}

async fn send(
    Path(key): Path<String>,
    RawQuery(query): RawQuery,
    Form(q): Form<HashMap<String, String>>,
) -> Response {
    assert!(
        query.is_none(),
        "message must not travel in the URL: {query:?}"
    );
    if key != KEY {
        return reply(StatusCode::FORBIDDEN, 403, "apikey نامعتبر", json!(null));
    }
    assert!(q.contains_key("message"));
    outcome(q.get("receptor").map(String::as_str).unwrap_or(""))
}

async fn lookup(
    Path(key): Path<String>,
    RawQuery(query): RawQuery,
    Form(q): Form<HashMap<String, String>>,
) -> Response {
    assert!(
        query.is_none(),
        "tokens must not travel in the URL: {query:?}"
    );
    if key != KEY {
        return reply(StatusCode::FORBIDDEN, 403, "apikey نامعتبر", json!(null));
    }
    if q.get("template").map(String::as_str) == Some("nocredit") {
        return reply(
            StatusCode::BAD_REQUEST,
            418,
            "اعتبار کافی نیست",
            json!(null),
        );
    }
    if q.get("template").map(String::as_str) != Some("otp") {
        return reply(StatusCode::BAD_REQUEST, 424, "قالب یافت نشد", json!(null));
    }
    let tokens = format!(
        "{}|{}|{}",
        q.get("token").map(String::as_str).unwrap_or(""),
        q.get("token2").map(String::as_str).unwrap_or(""),
        q.get("token3").map(String::as_str).unwrap_or("")
    );
    // message id derived from tokens so the test can see they arrived
    if tokens == "123456||" {
        outcome(q.get("receptor").map(String::as_str).unwrap_or(""))
    } else if tokens == "a|b|c" {
        reply(StatusCode::OK, 200, "ok", json!([{"messageid": "str-77"}]))
    } else {
        reply(StatusCode::BAD_REQUEST, 428, "token", json!(null))
    }
}

/// Each id is answered with itself as its status, so a test asks for the
/// state it wants; id 7 is one the reply says nothing about.
async fn status(
    Path(key): Path<String>,
    RawQuery(query): RawQuery,
    Form(q): Form<HashMap<String, String>>,
) -> Response {
    assert!(query.is_none(), "{query:?}");
    if key != KEY {
        return reply(StatusCode::FORBIDDEN, 403, "apikey نامعتبر", json!(null));
    }
    let entries: Vec<Value> = q["messageid"]
        .split(',')
        .filter(|id| *id != "7")
        .map(|id| {
            let n: u64 = id.parse().unwrap();
            json!({"messageid": n, "status": n, "statustext": "x"})
        })
        .collect();
    reply(StatusCode::OK, 200, "تایید شد", json!(entries))
}

async fn fake() -> url::Url {
    let app = Router::new()
        .route("/v1/{key}/sms/status.json", post(status))
        .route("/v1/{key}/sms/send.json", post(send))
        .route("/v1/{key}/verify/lookup.json", post(lookup));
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

async fn client() -> Kavenegar {
    Kavenegar::new(KEY, fake().await, Some("10004346".into()), None).unwrap()
}

#[tokio::test]
async fn kavenegar_passes_sms_contract() {
    let base = fake().await;
    sms_contract(move || Arc::new(Kavenegar::new(KEY, base.clone(), None, None).unwrap())).await;
}

#[tokio::test]
async fn send_returns_message_id() {
    let k = client().await;
    assert_eq!(k.id(), "kavenegar");
    assert_eq!(k.send("09121234567", "سلام").await.unwrap(), "8792343");
}

#[tokio::test]
async fn status_mapping() {
    let k = client().await;
    let e = k.send("09120000418", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Quota), "{e:?}");
    let e = k.send("09120000500", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_key(&e);
    let e = k.send("09120000502", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    let e = k.send("09120000403", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
    let e = k.send("09120000422", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
    assert_no_key(&e);
    let e = k.send("12345", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");

    // wrong key: HTTP 403
    let wrong = Kavenegar::new("WRONG", fake().await, None, None).unwrap();
    let e = wrong.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
}

#[tokio::test]
async fn template_sends_tokens() {
    let k = client().await;
    assert_eq!(
        k.send_template("09121234567", "otp", &["123456"])
            .await
            .unwrap(),
        "8792343"
    );
    assert_eq!(
        k.send_template("09121234567", "otp", &["a", "b", "c"])
            .await
            .unwrap(),
        "str-77"
    );
    // 424: template missing or not approved is a configuration fault.
    let e = k
        .send_template("09121234567", "nope", &["1"])
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
    assert_no_key(&e);
    // 418: no credit.
    let e = k
        .send_template("09121234567", "nocredit", &["1"])
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::Quota), "{e:?}");
    // 428 (unexpected token set) stays a per-message error.
    let e = k
        .send_template("09121234567", "otp", &["zz"])
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
    let e = k
        .send_template("09121234567", "otp", &[])
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::Other(_)), "{e:?}");
    let e = k
        .send_template("12345", "otp", &["123456"])
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::InvalidRecipient), "{e:?}");
}

#[tokio::test]
async fn send_code_uses_the_template_route_and_only_the_code() {
    // The fake's lookup route accepts only template `otp` with token `123456`;
    // its send route would assert a `message`, so a wrong route fails loudly.
    let k = client().await.with_template("otp");
    let id = k
        .send_code("09121234567", "123456", "کد ورود: 123456 secret-text")
        .await
        .unwrap();
    assert_eq!(id, "8792343");
    // Bad tokens are refused before any request (the fake would answer 428).
    for bad in [
        "",
        "12 34",
        "12-34",
        "12_34",
        "12\n34",
        "12.34",
        "کد12",
        &"1".repeat(101),
    ] {
        let e = k.send_code("09121234567", bad, "t").await.unwrap_err();
        assert!(matches!(e, CapabilityError::Other(_)), "{bad}: {e:?}");
        assert_no_key(&e);
    }
    // Wrong key: Auth, and nothing leaks.
    let wrong = Kavenegar::new("OTHER-KEY", fake().await, None, None)
        .unwrap()
        .with_template("otp");
    let e = wrong
        .send_code("09121234567", "123456", "t")
        .await
        .unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
    assert_no_key(&e);
    assert!(!format!("{k:?}").contains(KEY));
}

#[tokio::test]
async fn send_code_without_a_template_is_a_plain_send() {
    // `send` asserts a `message` field and no query string; success proves
    // the plain route was used, with the sender line as before.
    let k = client().await;
    assert_eq!(
        k.send_code("09121234567", "123456", "hello").await.unwrap(),
        "8792343"
    );
}

#[tokio::test]
async fn connect_error_is_unavailable_and_hides_key() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let k = Kavenegar::new(KEY, format!("http://{addr}/").parse().unwrap(), None, None).unwrap();
    let e = k.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_key(&e);
}

#[tokio::test]
async fn timeout_is_unavailable() {
    async fn slow() -> Response {
        tokio::time::sleep(Duration::from_secs(5)).await;
        StatusCode::OK.into_response()
    }
    let app = Router::new().route("/v1/{key}/sms/send.json", post(slow));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let k = Kavenegar::new(
        KEY,
        format!("http://{addr}/").parse().unwrap(),
        None,
        Some(Duration::from_millis(100)),
    )
    .unwrap();
    let e = k.send("09121234567", "hi").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
    assert_no_key(&e);
}

#[test]
fn debug_hides_key_and_empty_key_rejected() {
    let k = Kavenegar::new(KEY, Kavenegar::default_api_base(), None, None).unwrap();
    let shown = format!("{k:?}");
    assert!(!shown.contains("SECRET"), "{shown}");
    assert!(shown.contains("api.kavenegar.com"), "{shown}");
    assert!(Kavenegar::new("  ", Kavenegar::default_api_base(), None, None).is_err());
}

/// Real API: `KAVENEGAR_API_KEY` and `KAVENEGAR_TEST_RECEPTOR` (a number you own).
#[tokio::test]
#[ignore = "calls the real Kavenegar API and sends an SMS"]
async fn real_api_smoke() {
    let key = std::env::var("KAVENEGAR_API_KEY").expect("KAVENEGAR_API_KEY");
    let to = std::env::var("KAVENEGAR_TEST_RECEPTOR").expect("KAVENEGAR_TEST_RECEPTOR");
    let k = Kavenegar::new(key, Kavenegar::default_api_base(), None, None).unwrap();
    let id = k.send(&to, "karb smoke test").await.unwrap();
    assert!(!id.is_empty());
}

/// Kavenegar's table 2 of message states.
#[tokio::test]
async fn reports_read_the_state_table() {
    let k = client().await;
    assert_eq!(k.report_batch(), 500);
    let ids: Vec<String> = [1, 2, 4, 5, 6, 7, 10, 11, 13, 14, 100]
        .map(|n: u64| n.to_string())
        .to_vec();
    let got: Vec<(String, Delivery)> = k
        .reports(&ids)
        .await
        .unwrap()
        .into_iter()
        .map(|r| {
            assert_eq!(r.id, r.code);
            (r.id, r.state)
        })
        .collect();
    use Delivery::*;
    let want = [
        ("1", Awaiting),
        ("2", Awaiting),
        ("4", Awaiting),
        ("5", Awaiting),
        ("6", Undelivered),
        ("10", Delivered),
        ("11", Undelivered),
        ("13", Undelivered),
        ("14", Undelivered),
        ("100", Unknown),
    ];
    assert_eq!(got, want.map(|(id, s)| (id.to_owned(), s)));

    let wrong = Kavenegar::new("WRONG", fake().await, None, None).unwrap();
    let e = wrong.reports(&ids).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Auth), "{e:?}");
}

/// Real API, reads only and sends nothing: `KAVENEGAR_API_KEY`.
#[tokio::test]
#[ignore = "calls the real Kavenegar API"]
async fn real_api_status() {
    let key = std::env::var("KAVENEGAR_API_KEY").expect("KAVENEGAR_API_KEY");
    let k = Kavenegar::new(key, Kavenegar::default_api_base(), None, None).unwrap();
    // An id that is not ours: the account answers 100, "not known".
    let r = k.reports(&["1".to_owned()]).await.unwrap();
    assert_eq!((r[0].state, r[0].code.as_str()), (Delivery::Unknown, "100"));
}
