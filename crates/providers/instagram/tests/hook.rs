//! `InstagramHook`: the inbound contract, Meta's handshake, the body signature, and parsing.

use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::contract::inbound_suite;
use karb_core::capability::inbound::check_lane;
use karb_core::capability::{Headers, InboundProvider, Query, Refusal, SecretSet, SiteLane};
use karb_provider_instagram::{InstagramHook, signature_matches};
use serde_json::json;
use sha2::Sha256;

/// A secret made at run time, like the passwords in the other tests.
fn made(tag: &str) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static MADE: OnceLock<Mutex<std::collections::HashMap<String, &'static str>>> = OnceLock::new();
    let mut map = MADE.get_or_init(Default::default).lock().unwrap();
    map.entry(tag.to_owned()).or_insert_with(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        Box::leak(format!("{tag}-{}-{nanos}", std::process::id()).into_boxed_str())
    })
}

fn secrets() -> SecretSet {
    SecretSet::new(vec![
        made("app-secret").as_bytes().to_vec(),
        made("verify-token").as_bytes().to_vec(),
    ])
}

fn sign(secret: &str, raw: &[u8]) -> String {
    let mut m = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    m.update(raw);
    let hex: String = m
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("sha256={hex}")
}

fn dm(mid: &str, text: &str) -> Vec<u8> {
    json!({
        "object": "instagram",
        "entry": [{
            "id": "178", "time": 1700000000000_i64,
            "messaging": [{
                "sender": {"id": "555"}, "recipient": {"id": "178"},
                "timestamp": 1700000000000_i64,
                "message": {"mid": mid, "text": text}
            }]
        }]
    })
    .to_string()
    .into_bytes()
}

fn headers_for(raw: &[u8]) -> Headers {
    Headers::default().with("X-Hub-Signature-256", &sign(made("app-secret"), raw))
}

#[test]
fn instagram_passes_the_inbound_contract() {
    let raw = dm("m1", "hello");
    inbound_suite(&InstagramHook, &headers_for(&raw), &raw, &secrets(), true);
}

#[test]
fn a_changed_body_is_refused() {
    let raw = dm("m1", "hello");
    let h = headers_for(&raw);
    let other = dm("m1", "hello!");
    assert_eq!(
        InstagramHook.verify(&h, &other, &secrets()).unwrap_err(),
        Refusal::BadCredential
    );
}

#[test]
fn a_missing_or_malformed_signature_is_refused() {
    let raw = dm("m1", "hi");
    assert_eq!(
        InstagramHook
            .verify(&Headers::default(), &raw, &secrets())
            .unwrap_err(),
        Refusal::MissingCredential
    );
    for bad in ["", "sha256=", "sha256=zz", "md5=abcd", "sha256=abcd"] {
        let h = Headers::default().with("x-hub-signature-256", bad);
        assert_eq!(
            InstagramHook.verify(&h, &raw, &secrets()).unwrap_err(),
            Refusal::BadCredential,
            "{bad:?}"
        );
    }
}

#[test]
fn a_signature_under_either_secret_passes_and_a_stranger_does_not() {
    let raw = dm("m1", "hi");
    assert!(signature_matches(
        &sign(made("verify-token"), &raw),
        &raw,
        &secrets()
    ));
    assert!(signature_matches(
        &sign(made("app-secret"), &raw),
        &raw,
        &secrets()
    ));
    assert!(!signature_matches(
        &sign("intruder", &raw),
        &raw,
        &secrets()
    ));
    assert!(!signature_matches(
        &sign(made("app-secret"), &raw),
        &raw,
        &SecretSet::new(vec![])
    ));
}

#[test]
fn a_signed_body_for_another_object_is_malformed() {
    let raw = json!({"object": "page", "entry": []})
        .to_string()
        .into_bytes();
    assert_eq!(
        InstagramHook
            .verify(&headers_for(&raw), &raw, &secrets())
            .unwrap_err(),
        Refusal::Malformed
    );
}

#[test]
fn a_retry_has_the_same_event_id_and_a_new_message_a_new_one() {
    let a = dm("m1", "hi");
    let first = InstagramHook
        .verify(&headers_for(&a), &a, &secrets())
        .unwrap();
    let retry = InstagramHook
        .verify(&headers_for(&a), &a, &secrets())
        .unwrap();
    assert_eq!(first.event_id, retry.event_id);
    assert!(first.timestamp.is_none(), "retries may come hours later");
    let b = dm("m2", "hi");
    let next = InstagramHook
        .verify(&headers_for(&b), &b, &secrets())
        .unwrap();
    assert_ne!(first.event_id, next.event_id);
}

#[test]
fn the_handshake_echoes_the_challenge_only_for_a_known_token() {
    let q = |mode: &str, token: &str, ch: &str| {
        Query::default()
            .with("hub.mode", mode)
            .with("hub.verify_token", token)
            .with("hub.challenge", ch)
    };
    let ok = InstagramHook.handshake(
        &q("subscribe", made("verify-token"), "1158201444"),
        &secrets(),
    );
    let ok = ok.expect("a handshake");
    assert_eq!((ok.status, ok.body.as_str()), (200, "1158201444"));

    let bad = InstagramHook
        .handshake(&q("subscribe", "wrong", "1"), &secrets())
        .unwrap();
    assert_eq!(bad.status, 403);
    assert!(!bad.body.contains('1'));

    let wrong_mode = InstagramHook
        .handshake(&q("unsubscribe", made("verify-token"), "1"), &secrets())
        .unwrap();
    assert_eq!(wrong_mode.status, 400);

    // A challenge that is not a plain token is not reflected.
    let markup = InstagramHook
        .handshake(
            &q("subscribe", made("verify-token"), "<script>x</script>"),
            &secrets(),
        )
        .unwrap();
    assert_eq!(markup.status, 400);

    let missing = InstagramHook
        .handshake(&Query::default().with("hub.mode", "subscribe"), &secrets())
        .unwrap();
    assert_eq!(missing.status, 400);

    // No hub.mode: not a handshake at all.
    assert!(
        InstagramHook
            .handshake(&Query::default(), &secrets())
            .is_none()
    );
    // No secrets configured: nothing can be confirmed.
    assert_eq!(
        InstagramHook
            .handshake(&q("subscribe", "", "1"), &SecretSet::new(vec![]))
            .unwrap()
            .status,
        403
    );
}

#[test]
fn a_direct_message_is_parsed_and_an_echo_is_skipped() {
    let events = InstagramHook.parse(&dm("m9", "salam")).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, "message");
    assert_eq!(events[0].payload["igsid"], "555");
    assert_eq!(events[0].payload["account_id"], "178");
    assert_eq!(events[0].payload["message_id"], "m9");
    assert_eq!(events[0].payload["text"], "salam");

    let echo = json!({"object": "instagram", "entry": [{"id": "178", "messaging": [{
        "sender": {"id": "178"}, "recipient": {"id": "555"},
        "message": {"mid": "e1", "text": "ours", "is_echo": true}
    }]}]})
    .to_string()
    .into_bytes();
    let only = InstagramHook.parse(&echo).unwrap();
    assert_eq!(only.len(), 1);
    assert_eq!(only[0].kind, "other", "an echo is never a message");
}

#[test]
fn several_messages_in_one_call_and_attachment_types() {
    let raw = json!({"object": "instagram", "entry": [{"id": "178", "messaging": [
        {"sender": {"id": "1"}, "recipient": {"id": "178"}, "message": {"mid": "a", "text": "x"}},
        {"sender": {"id": "2"}, "recipient": {"id": "178"},
         "message": {"mid": "b", "attachments": [{"type": "image"}, {"type": "audio"}]}},
        {"sender": {"id": "3"}, "read": {"mid": "a"}}
    ]}]})
    .to_string()
    .into_bytes();
    let ev = InstagramHook.parse(&raw).unwrap();
    assert_eq!(ev.len(), 2, "a read receipt is not a message");
    assert_eq!(ev[1].payload["attachments"], json!(["image", "audio"]));
    assert_eq!(ev[1].payload["text"], "");
}

#[test]
fn garbage_is_malformed() {
    assert_eq!(
        InstagramHook.parse(b"not json").unwrap_err(),
        Refusal::Malformed
    );
}

#[test]
fn it_is_a_foreign_lane_provider() {
    assert_eq!(InstagramHook.lane(), SiteLane::Foreign);
    assert!(check_lane(&InstagramHook, SiteLane::Foreign).is_ok());
    assert!(check_lane(&InstagramHook, SiteLane::Iran).is_err());
}

#[test]
fn the_instagram_account_of_the_first_entry_is_the_account() {
    let raw = dm("m1", "hello");
    let v = InstagramHook
        .verify(&headers_for(&raw), &raw, &secrets())
        .unwrap();
    let body: serde_json::Value = serde_json::from_slice(&raw).unwrap();
    assert_eq!(v.account, body["entry"][0]["id"].as_str().unwrap());
    assert!(!v.account.is_empty());
}
