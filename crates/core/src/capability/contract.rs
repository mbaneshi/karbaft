//! Contract suites: every provider of a capability must pass its suite.

use super::ai::{AiProvider, AiRequest, Message, ToolSpec};
use super::inbound::{Headers, InboundProvider, Refusal, SecretSet};
use super::messenger::MessengerProvider;
use super::payments::{Inquiry, PaymentError, PaymentProvider};
use super::sms::{CapabilityError, SmsProvider};
use crate::money::{Currency, Money};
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

    // One-time codes: same recipient rules, and an id on success.
    match p.send_code("12345", "123456", "code 123456").await {
        Err(CapabilityError::InvalidRecipient) => {}
        other => panic!("send_code to a bad number must give InvalidRecipient, got {other:?}"),
    }
    let code_id = p
        .send_code("09121234567", "123456", "code 123456")
        .await
        .expect("valid number must take a code");
    assert!(!code_id.is_empty(), "message id must be non-empty");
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
        ..Default::default()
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
        ..Default::default()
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

/// `paid_track` must be a payment the gateway reports as paid in full and
/// `unpaid_track` one it reports as not paid. `verify` must settle the paid
/// one and settle it again with the same result (idempotent), and refuse the
/// unpaid one with `NotPaid`; `inquire` must report the paid one as verified
/// afterwards.
pub async fn payments_suite(p: &dyn PaymentProvider, paid_track: &str, unpaid_track: &str) {
    let id = p.id();
    assert!(!id.is_empty(), "provider id must be non-empty");
    assert_eq!(id, p.id(), "provider id must be stable");

    match p.verify(unpaid_track).await {
        Err(PaymentError::NotPaid) => {}
        other => panic!("an unpaid payment must give NotPaid, got {other:?}"),
    }
    let first = p.verify(paid_track).await.expect("a paid payment verifies");
    assert!(first.amount_rial > 0, "verified amount must be positive");
    assert!(!first.ref_number.is_empty(), "ref number must be non-empty");
    let again = p
        .verify(paid_track)
        .await
        .expect("verifying twice must succeed (idempotent)");
    assert_eq!(first, again, "verifying twice must give the same result");
    match p.inquire(paid_track).await {
        Ok(Inquiry::Verified(v)) => assert_eq!(v.amount_rial, first.amount_rial),
        other => panic!("a verified payment must inquire as Verified, got {other:?}"),
    }
}

/// A provider that takes rial only (every Iran gateway) must refuse, loudly,
/// everything payments version 2 adds: other currencies, refunds, events. It
/// still takes rial through `request_money`. No network is needed to check it.
pub async fn payments_rial_only_suite(p: &dyn PaymentProvider) {
    assert_eq!(
        p.currencies(),
        &[Currency::IRR],
        "a rial gateway takes rial only"
    );
    let cb: url::Url = "https://site.example/pay/callback"
        .parse()
        .expect("static url");
    for c in [Currency::AED, Currency::USD, Currency::EUR] {
        match p.request_money(&Money::new(1_000, c), &cb, "order:1").await {
            Err(PaymentError::Unsupported(_)) => {}
            other => panic!("{c} must be Unsupported on a rial gateway, got {other:?}"),
        }
    }
    match p.refund("any-track", &Money::rial(1_000), "key-1").await {
        Err(PaymentError::Unsupported(_)) => {}
        other => panic!("refund must be Unsupported on a rial gateway, got {other:?}"),
    }
    match p.parse_event(&[], b"{}") {
        Err(PaymentError::Unsupported(_)) => {}
        other => panic!("events must be Unsupported on a rial gateway, got {other:?}"),
    }
}

/// `headers` and `raw` are a request the provider must accept with `secrets`. `signs_body` says
/// whether the credential covers the body (a signature) or only the request (a token).
pub fn inbound_suite(
    p: &dyn InboundProvider,
    headers: &Headers,
    raw: &[u8],
    secrets: &SecretSet,
    signs_body: bool,
) {
    assert!(!p.id().is_empty(), "provider id must be non-empty");
    assert_eq!(p.id(), p.id(), "provider id must be stable");
    assert_eq!(p.lane(), p.lane(), "lane must be stable");

    let first = p
        .verify(headers, raw, secrets)
        .expect("a good request verifies");
    assert!(!first.event_id.is_empty(), "event id must be non-empty");
    let again = p
        .verify(headers, raw, secrets)
        .expect("verify is repeatable");
    assert_eq!(first, again, "verify must not depend on earlier calls");

    let events = p.parse(raw).expect("a verified body parses");
    assert!(!events.is_empty(), "a verified body carries an event");

    let wrong = SecretSet::new(vec![b"not-the-secret".to_vec()]);
    assert!(
        p.verify(headers, raw, &wrong).is_err(),
        "a wrong secret must be refused"
    );
    assert!(
        p.verify(headers, raw, &SecretSet::default()).is_err(),
        "no secret configured must refuse everything"
    );
    assert!(
        matches!(
            p.verify(&Headers::default(), raw, secrets),
            Err(Refusal::MissingCredential | Refusal::BadCredential)
        ),
        "a request with no credential must be refused"
    );

    let rotating = SecretSet::new(vec![
        b"not-the-secret".to_vec(),
        secrets.iter().next().unwrap().to_vec(),
    ]);
    assert!(
        p.verify(headers, raw, &rotating).is_ok(),
        "either of two secrets is accepted during a rotation"
    );

    if signs_body {
        // Change one letter inside a string value: the body stays valid JSON, so only the
        // signature can notice.
        let mut tampered = raw.to_vec();
        let mut in_string = false;
        let mut escaped = false;
        let mut at = None;
        for (i, b) in raw.iter().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if *b == b'\\' {
                    escaped = true;
                } else if *b == b'"' {
                    in_string = false;
                } else if b.is_ascii_alphanumeric() {
                    at = Some(i);
                }
            } else if *b == b'"' {
                in_string = true;
            }
        }
        let at = at.expect("the suite needs a body with a string value to tamper with");
        tampered[at] = if tampered[at] == b'x' { b'y' } else { b'x' };
        assert!(
            matches!(
                p.verify(headers, &tampered, secrets),
                Err(Refusal::BadCredential)
            ),
            "a changed body must fail a body signature with BadCredential"
        );
    }
}
