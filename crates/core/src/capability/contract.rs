//! Contract suites: every provider of a capability must pass its suite.

use super::ai::{AiProvider, AiRequest, Message, ToolSpec};
use super::messenger::MessengerProvider;
use super::sms::{CapabilityError, SmsProvider};
use std::sync::Arc;

pub async fn sms_contract(make: impl Fn() -> Arc<dyn SmsProvider>) {
    let p = make();
    let id = p.id();
    assert!(!id.is_empty(), "provider id must be non-empty");
    assert_eq!(id, make().id(), "provider id must be stable");

    match p.send("12345", "hello").await {
        Err(CapabilityError::InvalidRecipient) => {}
        other => panic!("invalid recipient must give InvalidRecipient, got {other:?}"),
    }

    let msg_id = p
        .send("09121234567", "hello")
        .await
        .expect("valid number must send");
    assert!(!msg_id.is_empty(), "message id must be non-empty");
}

/// Chat id `"0"` never exists, so it must give `InvalidRecipient`;
/// `valid_chat` must accept a message. `updates(0)` must succeed, with ids in
/// ascending order, and `updates` past the last id must return none of them.
pub async fn messenger_suite(p: &dyn MessengerProvider, valid_chat: &str) {
    let id = p.id();
    assert!(!id.is_empty(), "provider id must be non-empty");
    assert_eq!(id, p.id(), "provider id must be stable");

    match p.send("0", "hello").await {
        Err(CapabilityError::InvalidRecipient) => {}
        other => panic!("unknown chat must give InvalidRecipient, got {other:?}"),
    }

    let msg_id = p
        .send(valid_chat, "سلام")
        .await
        .expect("valid chat must send");
    assert!(!msg_id.is_empty(), "message id must be non-empty");

    let ups = p.updates(0).await.expect("updates(0) must succeed");
    assert!(
        ups.windows(2).all(|w| w[0].update_id < w[1].update_id),
        "updates must be in ascending update_id order"
    );
    if let Some(last) = ups.last() {
        let after = p
            .updates(last.update_id + 1)
            .await
            .expect("updates(offset) must succeed");
        assert!(
            after.iter().all(|u| u.update_id > last.update_id),
            "updates must respect the offset"
        );
    }
}

/// The provider must already be pointed at a mock that follows this script:
/// - a request with no tools (one user message) returns non-empty `content`;
/// - a request with one tool (`ping`) returns `tool_calls[0].name ==
///   tools[0].name` and `arguments` that parse as a JSON object.
pub async fn ai_suite(p: &dyn AiProvider) {
    let id = p.id();
    assert!(!id.is_empty(), "provider id must be non-empty");
    assert_eq!(id, p.id(), "provider id must be stable");

    let plain = AiRequest {
        messages: vec![Message::user("سلام")],
        tools: vec![],
    };
    let r = p
        .complete(&plain)
        .await
        .expect("plain request must succeed");
    assert!(!r.content.is_empty(), "plain request must return content");

    let tool = ToolSpec {
        name: "ping".into(),
        description: "Ping.".into(),
        parameters: serde_json::json!({"type": "object", "properties": {}}),
    };
    let with_tool = AiRequest {
        messages: vec![Message::user("ping را صدا بزن")],
        tools: vec![tool.clone()],
    };
    let r = p
        .complete(&with_tool)
        .await
        .expect("tool request must succeed");
    let c = r
        .tool_calls
        .first()
        .expect("tool request must return a tool call");
    assert_eq!(c.name, tool.name, "tool call must name the offered tool");
    let args: serde_json::Value =
        serde_json::from_str(&c.arguments).expect("arguments must be JSON");
    assert!(args.is_object(), "arguments must be a JSON object");
}
