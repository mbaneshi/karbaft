//! No secret reaches the logs: the bot token, the link code and the prompt
//! text are absent from every `tracing` line across the whole chat link
//! flow. Its own test binary, so no other test shares tracing's
//! process-wide callsite cache with the capturing subscriber.

mod bot_common;

use axum::http::StatusCode;
use bot_common::*;
use serde_json::json;
use std::sync::{Arc, Mutex};
/// A wrong link code sent during the flow.
const MISS: &str = "127-999999";

/// A `tracing` writer into a shared buffer.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn bot_token_never_in_logs() {
    let logs = Captured::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // Global (this binary holds this one test): every thread's lines,
    // spawned tasks and blocking pools included, reach the buffer.
    tracing::subscriber::set_global_default(subscriber).unwrap();

    let t = setup().await;
    fund(&t.state, 10_000_000).await;
    let code = issue(&t, &t.admin).await;
    for _ in 0..6 {
        redeem(&t, MISS, "ext:x").await;
    }
    let (status, body) = redeem(&t, &code, "ext:1").await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["token"].as_str().unwrap().to_owned();
    let prompt = "SECRETWORD 09121234567";
    script_set_block(&t);
    let (status, body) = chat(&t, &token, json!({"text": prompt, "turn_ref": "r1"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    chat(&t, &token, json!({"text": prompt, "turn_ref": "r1"})).await;
    chat(&t, "wrong-token", json!({"text": prompt, "turn_ref": "r2"})).await;
    let (_, links) = send(
        &t.app,
        "GET",
        "/v1/bot/links",
        Call {
            cookie: Some(&t.admin),
            ..Call::default()
        },
    )
    .await;
    let link_id = links["links"][0]["id"].as_str().unwrap().to_owned();
    send(
        &t.app,
        "DELETE",
        &format!("/v1/bot/links/{link_id}"),
        Call {
            cookie: Some(&t.admin),
            ..Call::default()
        },
    )
    .await;
    chat(&t, &token, json!({"text": prompt, "turn_ref": "r3"})).await;

    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(!text.is_empty(), "the subscriber captured nothing");
    for secret in [
        token.as_str(),
        code.as_str(),
        MISS,
        "SECRETWORD",
        "09121234567",
    ] {
        assert!(!text.contains(secret), "{secret} in logs");
    }
}
