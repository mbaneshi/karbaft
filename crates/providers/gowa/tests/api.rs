//! `Gowa` against a fake bridge served by axum on 127.0.0.1.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::messenger_suite;
use karb_core::capability::{CapabilityError, MessengerProvider};
use karb_provider_gowa::{Gowa, MAX_TEXT_CHARS};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

type Calls = Arc<Mutex<Vec<(Value, Option<String>, Option<String>)>>>;

fn fail(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"code": "ERROR", "message": message}))).into_response()
}

async fn send(State(calls): State<Calls>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    let get = |n: &str| {
        headers
            .get(n)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    calls
        .lock()
        .unwrap()
        .push((body.clone(), get("authorization"), get("x-device-id")));
    if get("authorization").as_deref() != Some("Basic dXNlcjpwYXNzLWRvLW5vdC1sZWFr") {
        return fail(StatusCode::UNAUTHORIZED, "bad login");
    }
    match body["phone"].as_str().unwrap_or("") {
        "971500000001" | "971500000001@s.whatsapp.net" => {
            Json(json!({"code": "SUCCESS", "results": {"message_id": "3EB0A"}})).into_response()
        }
        "971500000429" => fail(StatusCode::TOO_MANY_REQUESTS, "slow"),
        "971500000500" => fail(StatusCode::INTERNAL_SERVER_ERROR, "device offline"),
        "971500000000" => fail(StatusCode::BAD_REQUEST, "invalid jid"),
        "971500000600" => Json(json!({"code": "SUCCESS", "results": {}})).into_response(),
        _ => fail(StatusCode::NOT_FOUND, "pass-do-not-leak"),
    }
}

async fn serve() -> (url::Url, Calls) {
    let calls: Calls = Arc::default();
    let app = Router::new()
        .route("/send/message", post(send))
        .with_state(calls.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = url::Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (base, calls)
}

fn login() -> Option<(String, String)> {
    Some(("user".into(), "pass-do-not-leak".into()))
}

#[tokio::test]
async fn gowa_passes_the_messenger_contract() {
    let (base, _) = serve().await;
    let g = Gowa::new(base, login(), None).unwrap();
    messenger_suite(&g, "971500000001").await;
}

#[tokio::test]
async fn a_send_carries_the_login_the_device_and_a_bare_number() {
    let (base, calls) = serve().await;
    let g = Gowa::new(base, login(), Some("dev1".into())).unwrap();
    assert_eq!(g.send("+971500000001", "salam").await.unwrap(), "3EB0A");
    let calls = calls.lock().unwrap();
    assert_eq!(
        calls[0].0["phone"], "971500000001",
        "a leading + is dropped"
    );
    assert_eq!(calls[0].0["message"], "salam");
    assert_eq!(calls[0].2.as_deref(), Some("dev1"));
}

#[tokio::test]
async fn a_jid_is_passed_as_it_is() {
    let (base, _) = serve().await;
    let g = Gowa::new(base, login(), None).unwrap();
    assert_eq!(
        g.send("971500000001@s.whatsapp.net", "x").await.unwrap(),
        "3EB0A"
    );
}

#[tokio::test]
async fn errors_map_to_capability_errors() {
    let (base, _) = serve().await;
    let g = Gowa::new(base.clone(), login(), None).unwrap();
    assert!(matches!(
        g.send("971500000429", "x").await,
        Err(CapabilityError::Quota)
    ));
    assert!(matches!(
        g.send("971500000500", "x").await,
        Err(CapabilityError::Unavailable(_))
    ));
    assert!(matches!(
        g.send("971500000000", "x").await,
        Err(CapabilityError::InvalidRecipient)
    ));
    assert!(matches!(
        g.send("971500000600", "x").await,
        Err(CapabilityError::Other(_))
    ));
    let none = Gowa::new(base, None, None).unwrap();
    assert!(matches!(
        none.send("971500000001", "x").await,
        Err(CapabilityError::Auth)
    ));
}

#[tokio::test]
async fn the_bridge_being_down_is_unavailable_and_leaks_nothing() {
    let g = Gowa::new(
        url::Url::parse("http://127.0.0.1:1/").unwrap(),
        login(),
        None,
    )
    .unwrap();
    let e = g.send("971500000001", "x").await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)));
    assert!(!format!("{e:?} {e}").contains("do-not-leak"));
}

#[tokio::test]
async fn an_answer_that_echoes_the_password_is_scrubbed() {
    let (base, _) = serve().await;
    let g = Gowa::new(base, login(), None).unwrap();
    let e = g.send("971500000999", "x").await.unwrap_err();
    assert!(!format!("{e:?} {e}").contains("do-not-leak"));
}

#[tokio::test]
async fn bad_input_never_reaches_the_bridge() {
    let (base, calls) = serve().await;
    let g = Gowa::new(base, login(), None).unwrap();
    for bad in [
        "",
        "+",
        "12 34",
        "../x",
        "1@evil.example",
        "a/b",
        "@s.whatsapp.net",
    ] {
        assert!(
            matches!(
                g.send(bad, "x").await,
                Err(CapabilityError::InvalidRecipient)
            ),
            "{bad:?}"
        );
    }
    assert!(matches!(
        g.send("971500000001", &"a".repeat(MAX_TEXT_CHARS + 1))
            .await,
        Err(CapabilityError::Other(_))
    ));
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn debug_hides_the_login_and_the_base_must_be_http() {
    let g = Gowa::new(
        url::Url::parse("http://127.0.0.1:41827/").unwrap(),
        login(),
        None,
    )
    .unwrap();
    assert!(!format!("{g:?}").contains("do-not-leak"));
    assert!(Gowa::new(url::Url::parse("file:///x").unwrap(), None, None).is_err());
}

#[tokio::test]
async fn updates_are_always_empty() {
    let (base, _) = serve().await;
    let g = Gowa::new(base, login(), None).unwrap();
    assert!(g.updates(0).await.unwrap().is_empty());
}
