//! `Instagram` against a fake Graph API served by axum on 127.0.0.1: the messenger contract,
//! error mapping, and that the token never leaks.

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::messenger_suite;
use karb_core::capability::{CapabilityError, MessengerProvider};
use karb_provider_instagram::{Instagram, MAX_TEXT_BYTES};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "IGAA-token-do-not-leak";

type Calls = Arc<Mutex<Vec<(String, Value)>>>;

fn err(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"error": {"message": message}}))).into_response()
}

async fn send(
    State(calls): State<Calls>,
    Path(version): Path<String>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Response {
    calls.lock().unwrap().push((version, body.clone()));
    let auth = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if auth != format!("Bearer {TOKEN}") {
        return err(StatusCode::UNAUTHORIZED, &format!("bad token {auth}"));
    }
    match body["recipient"]["id"].as_str().unwrap_or("") {
        "777" => Json(json!({"recipient_id": "777", "message_id": "mid.1"})).into_response(),
        "429" => err(StatusCode::TOO_MANY_REQUESTS, "slow down"),
        "502" => (StatusCode::BAD_GATEWAY, "bad gateway").into_response(),
        "888" => err(
            StatusCode::BAD_REQUEST,
            "Recipient not available outside the window",
        ),
        "999" => err(StatusCode::BAD_REQUEST, "Unsupported post request"),
        "666" => Json(json!({"recipient_id": "666"})).into_response(),
        _ => err(StatusCode::NOT_FOUND, "user not found"),
    }
}

async fn serve() -> (url::Url, Calls) {
    let calls: Calls = Arc::default();
    let app = Router::new()
        .route("/{version}/me/messages", post(send))
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = url::Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, calls)
}

#[tokio::test]
async fn instagram_passes_the_messenger_contract() {
    let (base, _) = serve().await;
    let ig = Instagram::new(TOKEN, base, "v25.0").unwrap();
    messenger_suite(&ig, "777").await;
}

#[tokio::test]
async fn a_send_posts_the_recipient_and_text_under_the_version() {
    let (base, calls) = serve().await;
    let ig = Instagram::new(TOKEN, base, "v25.0").unwrap();
    assert_eq!(ig.send("777", "salam").await.unwrap(), "mid.1");
    let calls = calls.lock().unwrap();
    assert_eq!(calls[0].0, "v25.0");
    assert_eq!(calls[0].1["message"]["text"], "salam");
}

#[tokio::test]
async fn errors_map_to_capability_errors() {
    let (base, _) = serve().await;
    let ig = Instagram::new(TOKEN, base.clone(), "v25.0").unwrap();
    assert!(matches!(
        ig.send("429", "x").await,
        Err(CapabilityError::Quota)
    ));
    assert!(matches!(
        ig.send("502", "x").await,
        Err(CapabilityError::Unavailable(_))
    ));
    assert!(matches!(
        ig.send("888", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        ig.send("404", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        ig.send("999", "x").await,
        Err(CapabilityError::Other(_))
    ));
    assert!(matches!(
        ig.send("666", "x").await,
        Err(CapabilityError::Other(_))
    ));
    let bad = Instagram::new("wrong", base, "v25.0").unwrap();
    assert!(matches!(
        bad.send("777", "x").await,
        Err(CapabilityError::Auth)
    ));
}

#[tokio::test]
async fn bad_input_never_reaches_the_network() {
    let (base, calls) = serve().await;
    let ig = Instagram::new(TOKEN, base, "v25.0").unwrap();
    assert!(matches!(
        ig.send("", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        ig.send("12/../x", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        ig.send("777", &"a".repeat(MAX_TEXT_BYTES + 1)).await,
        Err(CapabilityError::Other(_))
    ));
    assert!(calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn the_token_is_not_in_debug_or_in_errors() {
    let (base, _) = serve().await;
    let ig = Instagram::new(TOKEN, base, "v25.0").unwrap();
    assert!(!format!("{ig:?}").contains(TOKEN));
    // A bad token makes the fake echo the header back in its message: it must be scrubbed.
    let bad = Instagram::new(
        TOKEN.to_owned() + "x",
        url::Url::parse("http://127.0.0.1:1/").unwrap(),
        "v25.0",
    )
    .unwrap();
    let e = bad.send("777", "x").await.unwrap_err();
    assert!(!format!("{e:?} {e}").contains("do-not-leak"));
}

#[test]
fn construction_is_checked() {
    let base = Instagram::default_api_base();
    assert!(Instagram::new("  ", base.clone(), "v25.0").is_err());
    assert!(Instagram::new(TOKEN, base.clone(), "25").is_err());
    assert!(Instagram::new(TOKEN, base.clone(), "v25/../x").is_err());
    assert!(Instagram::new(TOKEN, base, "v25.0").is_ok());
}

#[tokio::test]
async fn updates_are_always_empty() {
    let (base, _) = serve().await;
    let ig = Instagram::new(TOKEN, base, "v25.0").unwrap();
    assert!(ig.updates(0).await.unwrap().is_empty());
}
