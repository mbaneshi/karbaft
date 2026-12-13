//! Structured output and fuller usage capture, against a local stub server.

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::{AiProvider, AiRequest, Message};
use karb_provider_openai_compat::OpenAiCompat;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone)]
struct Stub {
    bodies: Arc<Mutex<Vec<Value>>>,
    reply: Value,
    headers: Vec<(&'static str, &'static str)>,
}

async fn chat(State(s): State<Stub>, Json(body): Json<Value>) -> Response {
    s.bodies.lock().unwrap().push(body);
    let mut h = HeaderMap::new();
    for (k, v) in &s.headers {
        h.insert(*k, v.parse().unwrap());
    }
    (h, Json(s.reply.clone())).into_response()
}

async fn serve(reply: Value, headers: Vec<(&'static str, &'static str)>) -> (OpenAiCompat, Stub) {
    let stub = Stub {
        bodies: Arc::default(),
        reply,
        headers,
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(chat))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let p = OpenAiCompat::new(
        "avalai".into(),
        format!("http://{addr}/v1").parse().unwrap(),
        None,
        "m".into(),
        Duration::from_secs(5),
    )
    .unwrap();
    (p, stub)
}

fn ok(usage: Value) -> Value {
    json!({"model": "m", "usage": usage,
           "choices": [{"message": {"role": "assistant", "content": "{}"}}]})
}

fn ask(format: Option<Value>) -> AiRequest {
    AiRequest {
        messages: vec![Message::user("hi")],
        response_format: format,
        ..Default::default()
    }
}

#[tokio::test]
async fn response_format_is_sent_when_set() {
    let (p, stub) = serve(ok(json!({})), vec![]).await;
    let fmt = json!({"type": "json_schema", "json_schema": {
        "name": "out", "strict": true,
        "schema": {"type": "object", "properties": {"a": {"type": "string"}}}}});
    p.complete(&ask(Some(fmt.clone()))).await.unwrap();
    p.complete(&ask(None)).await.unwrap();
    let bodies = stub.bodies.lock().unwrap();
    assert_eq!(bodies[0]["response_format"], fmt);
    assert!(bodies[1].get("response_format").is_none(), "{}", bodies[1]);
}

#[tokio::test]
async fn cached_and_reasoning_tokens_parsed() {
    let usage = json!({"prompt_tokens": 900, "completion_tokens": 100,
        "prompt_tokens_details": {"cached_tokens": 640},
        "completion_tokens_details": {"reasoning_tokens": 55}});
    let (p, _) = serve(ok(usage), vec![]).await;
    let u = p.complete(&ask(None)).await.unwrap().usage.unwrap();
    assert_eq!((u.cached_tokens, u.reasoning_tokens), (640, 55));
    assert_eq!((u.prompt_tokens, u.completion_tokens), (900, 100));

    // missing detail objects mean zero, and the response still parses
    let (p, _) = serve(
        ok(json!({"prompt_tokens": 3, "completion_tokens": 1})),
        vec![],
    )
    .await;
    let u = p.complete(&ask(None)).await.unwrap().usage.unwrap();
    assert_eq!(
        (u.cached_tokens, u.reasoning_tokens, u.request_id),
        (0, 0, None)
    );
}

#[tokio::test]
async fn avalai_request_id_header_captured() {
    let (p, _) = serve(
        ok(json!({})),
        vec![
            ("avalai-request-id", "aval-1"),
            ("x-request-id", "generic-2"),
        ],
    )
    .await;
    let u = p.complete(&ask(None)).await.unwrap().usage.unwrap();
    assert_eq!(u.request_id.as_deref(), Some("aval-1"));

    let (p, _) = serve(ok(json!({})), vec![("x-request-id", "generic-2")]).await;
    let u = p.complete(&ask(None)).await.unwrap().usage.unwrap();
    assert_eq!(u.request_id.as_deref(), Some("generic-2"));

    let (p, _) = serve(ok(json!({})), vec![]).await;
    let u = p.complete(&ask(None)).await.unwrap().usage.unwrap();
    assert_eq!(u.request_id, None);
}
