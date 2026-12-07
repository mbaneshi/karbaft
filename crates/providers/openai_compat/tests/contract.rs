//! Runs the ai contract suite against `OpenAiCompat`, pointed at a fake
//! `/chat/completions` served by axum on 127.0.0.1.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use ground_core::capability::contract::ai_suite;
use ground_core::capability::{AiProvider, AiRequest, CapabilityError, Message};
use ground_provider_openai_compat::OpenAiCompat;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A chat-completions body in AvalAI's documented shape: `usage` plus a
/// top-level `estimated_cost` whose `irt` is toman.
const AVALAI_RECORDED: &str = r#"{
  "id": "chatcmpl-rec1",
  "object": "chat.completion",
  "created": 1796600000,
  "model": "gpt-4o-mini",
  "choices": [{"index": 0, "finish_reason": "stop",
               "message": {"role": "assistant", "content": "ok"}}],
  "usage": {"prompt_tokens": 900, "completion_tokens": 100, "total_tokens": 1000},
  "estimated_cost": {"unit": "0.0002200000", "irt": 25.5, "exchange_rate": 115250}
}"#;

type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;

#[derive(Clone)]
struct Mock {
    seen: Seen,
    /// The status to answer with, taken from the first user message when it
    /// is one of "401", "403", "429", "500", "418", "slow".
    ok: bool,
}

async fn chat(State(m): State<Mock>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    m.seen.lock().unwrap().push((headers, body.clone()));
    let text = body["messages"][0]["content"].as_str().unwrap_or("");
    match text {
        "slow" => {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        "401" | "403" | "429" | "500" | "418" => {
            let code: u16 = text.parse().unwrap();
            return (
                StatusCode::from_u16(code).unwrap(),
                "body with SECRET prompt",
            )
                .into_response();
        }
        "usage" => {
            return (
                [(axum::http::header::CONTENT_TYPE, "application/json")],
                AVALAI_RECORDED,
            )
                .into_response();
        }
        _ => {}
    }
    assert!(m.ok);
    if body["tools"].is_array() {
        let name = body["tools"][0]["function"]["name"].clone();
        return Json(json!({"choices": [{"message": {
            "role": "assistant", "content": null,
            "tool_calls": [{"id": "c1", "type": "function",
                "function": {"name": name, "arguments": "{\"a\":1}"}}]
        }}]}))
        .into_response();
    }
    Json(json!({"choices": [{"message": {"role": "assistant", "content": "سلام!"}}]}))
        .into_response()
}

async fn mock() -> (url::Url, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/v1/chat/completions", post(chat))
        .with_state(Mock {
            seen: seen.clone(),
            ok: true,
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (format!("http://{addr}/v1").parse().unwrap(), seen)
}

fn provider(base: url::Url, token: Option<&str>, timeout: Duration) -> OpenAiCompat {
    OpenAiCompat::new(
        "avalai".into(),
        base,
        token.map(str::to_owned),
        "m".into(),
        timeout,
    )
    .unwrap()
}

fn ask(text: &str) -> AiRequest {
    AiRequest {
        messages: vec![Message::user(text)],
        tools: vec![],
    }
}

#[tokio::test]
async fn passes_ai_contract() {
    let (base, _) = mock().await;
    ai_suite(&provider(base, Some("t"), Duration::from_secs(5))).await;
}

async fn err_for(text: &str) -> CapabilityError {
    let (base, _) = mock().await;
    let p = provider(base, Some("t"), Duration::from_secs(5));
    let e = p.complete(&ask(text)).await.unwrap_err();
    let shown = format!("{e} {e:?}");
    assert!(
        !shown.contains("SECRET") && !shown.contains("Bearer"),
        "{shown}"
    );
    e
}

#[tokio::test]
async fn maps_401_to_auth() {
    assert!(matches!(err_for("401").await, CapabilityError::Auth));
    assert!(matches!(err_for("403").await, CapabilityError::Auth));
}

#[tokio::test]
async fn maps_429_to_quota() {
    assert!(matches!(err_for("429").await, CapabilityError::Quota));
}

#[tokio::test]
async fn maps_500_and_timeout_to_unavailable() {
    assert!(matches!(
        err_for("500").await,
        CapabilityError::Unavailable(_)
    ));
    let (base, _) = mock().await;
    let p = provider(base, Some("t"), Duration::from_millis(200));
    let e = p.complete(&ask("slow")).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
}

#[tokio::test]
async fn other_status_is_other_with_status_only() {
    let e = err_for("418").await;
    assert!(matches!(&e, CapabilityError::Other(_)), "{e:?}");
    assert!(format!("{e}").contains("418"));
}

#[tokio::test]
async fn connect_error_is_unavailable() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = l.local_addr().unwrap();
    drop(l);
    let p = provider(
        format!("http://{addr}/v1").parse().unwrap(),
        Some("t"),
        Duration::from_secs(2),
    );
    let e = p.complete(&ask("hi")).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Unavailable(_)), "{e:?}");
}

#[tokio::test]
async fn request_has_bearer_and_model() {
    let (base, seen) = mock().await;
    let p = provider(base, Some("t"), Duration::from_secs(5));
    p.complete(&ask("hi")).await.unwrap();
    let seen = seen.lock().unwrap();
    let (h, body) = &seen[0];
    assert_eq!(h["authorization"], "Bearer t");
    assert_eq!(body["model"], "m");
    assert_eq!(body["messages"][0]["role"], "user");
    assert!(body.get("tools").is_none());
}

#[tokio::test]
async fn local_without_token_sends_no_auth_header() {
    let (base, seen) = mock().await;
    let p = provider(base, None, Duration::from_secs(5));
    p.complete(&ask("hi")).await.unwrap();
    assert!(!seen.lock().unwrap()[0].0.contains_key("authorization"));
}

#[test]
fn debug_hides_token() {
    let p = provider(
        "http://h/v1".parse().unwrap(),
        Some("sk-SECRET"),
        Duration::from_secs(1),
    );
    assert!(!format!("{p:?}").contains("SECRET"));
}

#[tokio::test]
async fn reports_usage_and_avalai_cost_in_rial() {
    let (base, _) = mock().await;
    let p = provider(base.clone(), Some("t"), Duration::from_secs(5));
    let r = p.complete(&ask("usage")).await.unwrap();
    let u = r.usage.expect("usage parsed");
    assert_eq!((u.prompt_tokens, u.completion_tokens), (900, 100));
    assert_eq!(u.cost_rial, Some(255));
    assert_eq!(u.model, "gpt-4o-mini");
    // a body without `usage` reports none
    let r = p.complete(&ask("hi")).await.unwrap();
    assert!(r.usage.is_none());
}
