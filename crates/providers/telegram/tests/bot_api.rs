//! `Telegram` against a fake Bot API served by axum on 127.0.0.1: the messenger contract, error
//! mapping, the webhook call, and that neither the token nor the webhook address leaks.

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::messenger_suite;
use karb_core::capability::{CapabilityError, MessengerProvider};
use karb_provider_telegram::{MAX_TEXT_CHARS, Telegram};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "123456:SECRET-token-do-not-leak";
const HOOK_URL: &str = "https://example.org/hooks/telegram/PATH-SECRET-do-not-leak";
const HOOK_TOKEN: &str = "hook-secret_token-1";

type Calls = Arc<Mutex<Vec<(String, Value)>>>;

fn err(status: StatusCode, description: &str) -> Response {
    (
        status,
        Json(json!({"ok": false, "error_code": status.as_u16(), "description": description})),
    )
        .into_response()
}

async fn method(
    State(calls): State<Calls>,
    Path((bot, method)): Path<(String, String)>,
    Json(body): Json<Value>,
) -> Response {
    calls.lock().unwrap().push((method.clone(), body.clone()));
    if bot != format!("bot{TOKEN}") {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized");
    }
    match method.as_str() {
        "sendMessage" => {
            let chat = match &body["chat_id"] {
                Value::Number(n) => n.to_string(),
                Value::String(s) => s.clone(),
                _ => return err(StatusCode::BAD_REQUEST, "Bad Request: chat_id is required"),
            };
            match chat.as_str() {
                "777" => Json(json!({"ok": true, "result": {"message_id": 42}})).into_response(),
                "-100" => Json(json!({"ok": true, "result": {"message_id": 43}})).into_response(),
                "429" => err(
                    StatusCode::TOO_MANY_REQUESTS,
                    "Too Many Requests: retry after 5",
                ),
                "502" => (StatusCode::BAD_GATEWAY, "bad gateway").into_response(),
                "blocked" => err(
                    StatusCode::FORBIDDEN,
                    "Forbidden: bot was blocked by the user",
                ),
                "silent" => Json(json!({"ok": true, "result": {}})).into_response(),
                _ => err(StatusCode::BAD_REQUEST, "Bad Request: chat not found"),
            }
        }
        "setWebhook" => {
            let echoes = format!("Bad Request: bad webhook: {} {}", TOKEN, body["url"]);
            if body["url"].as_str() == Some("https://example.org/refused") {
                return err(StatusCode::BAD_REQUEST, &echoes);
            }
            Json(json!({"ok": true, "result": true, "description": "Webhook was set"}))
                .into_response()
        }
        "deleteWebhook" => Json(json!({"ok": true, "result": true})).into_response(),
        _ => err(StatusCode::NOT_FOUND, "Not Found"),
    }
}

async fn fake_telegram() -> (url::Url, Calls) {
    let calls: Calls = Arc::default();
    let app = Router::new()
        .route("/{bot}/{method}", post(method))
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/").parse().unwrap(), calls)
}

async fn bot() -> (Telegram, Calls) {
    let (base, calls) = fake_telegram().await;
    (Telegram::new(TOKEN, base).unwrap(), calls)
}

fn assert_no_secret(e: &CapabilityError) {
    let shown = format!("{e} {e:?} {e:#}");
    for secret in [TOKEN, "SECRET-token", "PATH-SECRET", HOOK_TOKEN] {
        assert!(!shown.contains(secret), "{secret} leaked: {shown}");
    }
}

#[tokio::test]
async fn telegram_passes_the_messenger_contract() {
    let (t, _) = bot().await;
    messenger_suite(&t, "777").await;
}

#[tokio::test]
async fn a_group_chat_id_is_negative_and_goes_as_a_number() {
    let (t, calls) = bot().await;
    assert_eq!(t.send("-100", "hello").await.unwrap(), "43");
    let sent = calls.lock().unwrap()[0].1.clone();
    assert_eq!(sent["chat_id"], json!(-100));
    assert_eq!(sent["text"], "hello");
}

#[tokio::test]
async fn errors_map_to_what_a_caller_can_act_on() {
    let (t, _) = bot().await;
    assert!(matches!(
        t.send("nobody", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        t.send("blocked", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        t.send("429", "x").await,
        Err(CapabilityError::Quota)
    ));
    assert!(matches!(
        t.send("502", "x").await,
        Err(CapabilityError::Unavailable(_))
    ));
    assert!(matches!(
        t.send("silent", "x").await,
        Err(CapabilityError::Unknown(_))
    ));
    // A wrong token is a 401: the caller holds its queue.
    let (base, _) = fake_telegram().await;
    let wrong = Telegram::new("1:wrong", base).unwrap();
    assert!(matches!(
        wrong.send("777", "x").await,
        Err(CapabilityError::Auth)
    ));
}

#[tokio::test]
async fn a_message_over_the_limit_is_refused_before_any_call() {
    let (t, calls) = bot().await;
    let long = "ا".repeat(MAX_TEXT_CHARS + 1);
    assert!(matches!(
        t.send("777", &long).await,
        Err(CapabilityError::Other(_))
    ));
    assert!(calls.lock().unwrap().is_empty(), "nothing was sent");
    let ok = "ا".repeat(MAX_TEXT_CHARS);
    assert!(
        t.send("777", &ok).await.is_ok(),
        "the limit counts characters, not bytes"
    );
}

#[tokio::test]
async fn updates_are_empty_because_events_arrive_by_webhook() {
    let (t, calls) = bot().await;
    assert!(t.updates(0).await.unwrap().is_empty());
    assert!(calls.lock().unwrap().is_empty(), "no call is made");
}

#[tokio::test]
async fn set_webhook_sends_the_address_the_secret_token_and_only_message_updates() {
    let (t, calls) = bot().await;
    t.set_webhook(HOOK_URL, HOOK_TOKEN).await.unwrap();
    let (name, body) = calls.lock().unwrap()[0].clone();
    assert_eq!(name, "setWebhook");
    assert_eq!(body["url"], HOOK_URL);
    assert_eq!(body["secret_token"], HOOK_TOKEN);
    assert_eq!(
        body["allowed_updates"],
        json!(["message", "edited_message"])
    );
    t.delete_webhook().await.unwrap();
}

#[tokio::test]
async fn set_webhook_refuses_a_plain_address_and_a_bad_secret_token_before_any_call() {
    let (t, calls) = bot().await;
    assert!(
        t.set_webhook("http://example.org/hook", HOOK_TOKEN)
            .await
            .is_err()
    );
    assert!(t.set_webhook(HOOK_URL, "has spaces").await.is_err());
    assert!(t.set_webhook(HOOK_URL, "").await.is_err());
    assert!(t.set_webhook(HOOK_URL, &"a".repeat(257)).await.is_err());
    assert!(calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn neither_the_token_nor_the_webhook_address_leaks_into_an_error() {
    let (t, _) = bot().await;
    // The fake echoes the token and the address in its refusal.
    let e = t
        .set_webhook("https://example.org/refused", HOOK_TOKEN)
        .await
        .unwrap_err();
    assert_no_secret(&e);
    let e = t.send("nobody", "x").await.unwrap_err();
    assert_no_secret(&e);
    let dbg = format!("{t:?}");
    assert!(!dbg.contains(TOKEN) && !dbg.contains("SECRET"), "{dbg}");
}

/// A stand-in that reads each request and writes `answer` (nothing at all when empty), counting
/// the requests.
async fn raw_server(answer: String) -> (url::Url, Arc<std::sync::atomic::AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = hits.clone();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf).await;
            let _ = s.write_all(answer.as_bytes()).await;
        }
    });
    (base.parse().unwrap(), hits)
}

/// An answer of 200 with no stated length, longer than the adapter reads.
fn endless(body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{body}")
}

const MOVED: &str = "HTTP/1.1 307 Temporary Redirect\r\nLocation: /again\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

#[tokio::test]
async fn no_answer_after_the_request_may_have_arrived() {
    let huge = format!(
        r#"{{"ok":true,"result":{{"message_id":1}},"pad":"{}"}}"#,
        "x".repeat(70 * 1024)
    );
    for answer in [
        String::new(),
        endless(&huge),
        "HTTP/1.1 504 Gateway Timeout\r\nContent-Length: 0\r\n\r\n".into(),
    ] {
        let (base, hits) = raw_server(answer).await;
        let e = Telegram::new(TOKEN, base)
            .unwrap()
            .send("777", "x")
            .await
            .unwrap_err();
        assert!(matches!(e, CapabilityError::Unknown(_)), "{e:?}");
        assert_no_secret(&e);
        assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}

#[tokio::test]
async fn a_redirect_is_not_followed() {
    let (base, hits) = raw_server(MOVED.into()).await;
    assert!(
        Telegram::new(TOKEN, base)
            .unwrap()
            .send("777", "x")
            .await
            .is_err()
    );
    assert_eq!(hits.load(std::sync::atomic::Ordering::SeqCst), 1);
}

#[test]
fn a_base_that_is_not_http_is_refused() {
    let ftp = "ftp://127.0.0.1/".parse().unwrap();
    assert!(Telegram::new(TOKEN, ftp).is_err());
}

#[test]
fn an_empty_token_is_rejected() {
    assert!(Telegram::new(" ", Telegram::default_api_base()).is_err());
}
