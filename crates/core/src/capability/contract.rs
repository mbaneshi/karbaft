//! Contract suites: every provider of a capability must pass its suite.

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
