//! OpenRouter through `OpenAiCompat`, against a fake server at `/api/v1/chat/completions`.
//! Shows what config alone covers (base address, vendor-prefixed model, bearer key, the
//! contract suite) and what the two small additions cover (privacy settings in the body,
//! 402 as out of credit). No real call is made; the one real call is the owner's, with his key.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::contract::ai_suite;
use karb_core::capability::{AiProvider, AiRequest, CapabilityError, Message};
use karb_provider_openai_compat::OpenAiCompat;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

type Seen = Arc<Mutex<Vec<(HeaderMap, Value)>>>;

async fn chat(State(seen): State<Seen>, headers: HeaderMap, Json(body): Json<Value>) -> Response {
    seen.lock().unwrap().push((headers, body.clone()));
    let text = body["messages"][0]["content"].as_str().unwrap_or("");
    if text == "no credit" {
        return (
            StatusCode::PAYMENT_REQUIRED,
            Json(json!({"error": {"code": 402, "message": "SECRET prompt echoed"}})),
        )
            .into_response();
    }
    if body["tools"].is_array() {
        let name = body["tools"][0]["function"]["name"].clone();
        return Json(
            json!({"choices": [{"message": {"role": "assistant", "content": null,
            "tool_calls": [{"id": "c1", "type": "function",
                "function": {"name": name, "arguments": "{\"a\":1}"}}]}}]}),
        )
        .into_response();
    }
    // OpenRouter names the model that answered, which can differ from the one asked.
    Json(json!({
        "model": "anthropic/claude-fallback",
        "choices": [{"message": {"role": "assistant", "content": "olá"}}],
        "usage": {"prompt_tokens": 12, "completion_tokens": 3, "cost": 0.0004}
    }))
    .into_response()
}

async fn fake() -> (url::Url, Seen) {
    let seen = Seen::default();
    let app = Router::new()
        .route("/api/v1/chat/completions", post(chat))
        .with_state(seen.clone());
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1/", l.local_addr().unwrap())
        .parse()
        .unwrap();
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (base, seen)
}

fn or(base: url::Url) -> OpenAiCompat {
    OpenAiCompat::new(
        "openrouter".into(),
        base,
        Some("sk-or-test".into()),
        "openai/gpt-4o-mini".into(),
        Duration::from_secs(5),
    )
    .unwrap()
}

fn ask(text: &str) -> AiRequest {
    AiRequest {
        messages: vec![Message::user(text)],
        ..Default::default()
    }
}

#[tokio::test]
async fn config_alone_passes_the_ai_contract_with_a_vendor_model_and_a_bearer_key() {
    let (base, seen) = fake().await;
    let p = or(base);
    ai_suite(&p).await;
    let s = seen.lock().unwrap();
    assert_eq!(s[0].1["model"], "openai/gpt-4o-mini");
    assert_eq!(s[0].0["authorization"], "Bearer sk-or-test");
}

#[tokio::test]
async fn the_answering_model_is_reported_as_openrouter_names_it() {
    let (base, _) = fake().await;
    let r = or(base).complete(&ask("hi")).await.unwrap();
    let u = r.usage.expect("usage is reported");
    assert_eq!((u.prompt_tokens, u.completion_tokens), (12, 3));
    assert_eq!(u.model, "anthropic/claude-fallback");
}

#[tokio::test]
async fn privacy_settings_ride_in_every_request_body() {
    let (base, seen) = fake().await;
    let p = or(base)
        .extra_body(json!({"provider": {"zdr": true, "data_collection": "deny"}}))
        .unwrap();
    p.complete(&ask("hi")).await.unwrap();
    let s = seen.lock().unwrap();
    assert_eq!(
        s[0].1["provider"],
        json!({"zdr": true, "data_collection": "deny"})
    );
    assert_eq!(s[0].1["model"], "openai/gpt-4o-mini");
}

#[tokio::test]
async fn an_extra_body_cannot_change_what_is_asked() {
    let (base, _) = fake().await;
    for bad in [
        json!({"model": "x"}),
        json!({"messages": []}),
        json!({"tools": []}),
        json!({"response_format": {}}),
        json!({"stream": true}),
        json!("not an object"),
        json!([1]),
    ] {
        assert!(or(base.clone()).extra_body(bad).is_err());
    }
    assert!(or(base).extra_body(json!({})).is_ok());
}

#[tokio::test]
async fn out_of_credit_is_a_quota_error_that_never_quotes_the_body() {
    let (base, _) = fake().await;
    let e = or(base).complete(&ask("no credit")).await.unwrap_err();
    assert!(matches!(e, CapabilityError::Quota), "{e:?}");
    assert!(!format!("{e} {e:?}").contains("SECRET"));
}

#[tokio::test]
async fn the_key_stays_out_of_debug() {
    let (base, _) = fake().await;
    assert!(!format!("{:?}", or(base)).contains("sk-or-test"));
}
