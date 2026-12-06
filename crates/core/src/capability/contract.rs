//! Contract suites: every provider of a capability must pass its suite.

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
