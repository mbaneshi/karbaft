//! `Retry-After` on 429/503: honoured once, only when it is a whole number of
//! seconds no greater than 10.

use axum::extract::State;
use axum::http::{HeaderValue, StatusCode, header::RETRY_AFTER};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use karb_core::capability::{AiProvider, AiRequest, CapabilityError, Message};
use karb_provider_openai_compat::OpenAiCompat;
use serde_json::json;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Clone)]
struct Stub {
    hits: Arc<AtomicUsize>,
    /// Status for the first `fail_first` hits; every later hit succeeds.
    fail_first: usize,
    status: StatusCode,
    retry_after: &'static str,
}

async fn chat(State(s): State<Stub>) -> Response {
    let n = s.hits.fetch_add(1, Ordering::SeqCst);
    if n < s.fail_first {
        let mut r = s.status.into_response();
        r.headers_mut()
            .insert(RETRY_AFTER, HeaderValue::from_static(s.retry_after));
        return r;
    }
    Json(json!({"choices": [{"message": {"role": "assistant", "content": "ok"}}]})).into_response()
}

async fn run(stub: Stub) -> (Result<String, CapabilityError>, usize) {
    let hits = stub.hits.clone();
    let app = Router::new()
        .route("/v1/chat/completions", post(chat))
        .with_state(stub);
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
    let req = AiRequest {
        messages: vec![Message::user("hi")],
        tools: vec![],
        ..Default::default()
    };
    let r = p.complete(&req).await.map(|r| r.content);
    (r, hits.load(Ordering::SeqCst))
}

fn stub(fail_first: usize, status: u16, retry_after: &'static str) -> Stub {
    Stub {
        hits: Arc::default(),
        fail_first,
        status: StatusCode::from_u16(status).unwrap(),
        retry_after,
    }
}

#[tokio::test]
async fn retry_after_honoured_once() {
    // 429 then success: one retry inside complete
    let (r, hits) = run(stub(1, 429, "1")).await;
    assert_eq!(r.unwrap(), "ok");
    assert_eq!(hits, 2);
    // 503 with 0 seconds works too
    let (r, hits) = run(stub(1, 503, "0")).await;
    assert_eq!(r.unwrap(), "ok");
    assert_eq!(hits, 2);
    // only once: a second 429 is mapped, not retried again
    let (r, hits) = run(stub(2, 429, "0")).await;
    assert!(matches!(r, Err(CapabilityError::Quota)));
    assert_eq!(hits, 2);
    let (r, hits) = run(stub(2, 503, "0")).await;
    assert!(matches!(r, Err(CapabilityError::Unavailable(_))));
    assert_eq!(hits, 2);
}

#[tokio::test]
async fn retry_after_ignored_when_missing_large_or_not_seconds() {
    for ra in [
        "11",
        "3600",
        "Wed, 21 Oct 2026 07:28:00 GMT",
        "-1",
        "1.5",
        "",
    ] {
        let (r, hits) = run(stub(1, 429, ra)).await;
        assert!(matches!(r, Err(CapabilityError::Quota)), "{ra:?}");
        assert_eq!(hits, 1, "{ra:?} must not retry");
    }
    let (r, hits) = run(stub(1, 503, "99")).await;
    assert!(matches!(r, Err(CapabilityError::Unavailable(_))));
    assert_eq!(hits, 1);
}
