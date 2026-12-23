//! `GowaHook`: the inbound contract, the body signature, and parsing.

use hmac::{Hmac, KeyInit, Mac};
use karb_core::capability::contract::inbound_suite;
use karb_core::capability::inbound::check_lane;
use karb_core::capability::{Headers, InboundProvider, Refusal, SecretSet, SiteLane};
use karb_provider_gowa::GowaHook;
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
    SecretSet::new(vec![made("bridge-secret").as_bytes().to_vec()])
}

fn headers_for(raw: &[u8]) -> Headers {
    let mut m = Hmac::<Sha256>::new_from_slice(made("bridge-secret").as_bytes()).unwrap();
    m.update(raw);
    let hex: String = m
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Headers::default().with("X-Hub-Signature-256", &format!("sha256={hex}"))
}

fn text(id: &str, chat: &str, mine: bool) -> Vec<u8> {
    json!({
        "event": "message", "device_id": "971500000000@s.whatsapp.net",
        "payload": {
            "id": id, "chat_id": chat, "from": "971511111111@s.whatsapp.net",
            "from_name": "Someone", "timestamp": "2026-12-22T10:30:00Z",
            "is_from_me": mine, "body": "سلام"
        }
    })
    .to_string()
    .into_bytes()
}

#[test]
fn gowa_passes_the_inbound_contract() {
    let raw = text("A1", "971511111111@s.whatsapp.net", false);
    inbound_suite(&GowaHook, &headers_for(&raw), &raw, &secrets(), true);
}

#[test]
fn missing_bad_and_stale_signatures_are_refused() {
    let raw = text("A1", "971511111111@s.whatsapp.net", false);
    assert_eq!(
        GowaHook
            .verify(&Headers::default(), &raw, &secrets())
            .unwrap_err(),
        Refusal::MissingCredential
    );
    let other = text("A2", "971511111111@s.whatsapp.net", false);
    assert_eq!(
        GowaHook
            .verify(&headers_for(&raw), &other, &secrets())
            .unwrap_err(),
        Refusal::BadCredential
    );
    // The bridge's out-of-the-box secret is the word "secret": it must not pass here.
    assert_eq!(
        GowaHook
            .verify(
                &headers_for(&raw),
                &raw,
                &SecretSet::new(vec![b"secret".to_vec()])
            )
            .unwrap_err(),
        Refusal::BadCredential
    );
}

#[test]
fn the_event_id_is_the_event_and_message_id_and_a_retry_repeats_it() {
    let raw = text("A1", "971511111111@s.whatsapp.net", false);
    let a = GowaHook
        .verify(&headers_for(&raw), &raw, &secrets())
        .unwrap();
    let b = GowaHook
        .verify(&headers_for(&raw), &raw, &secrets())
        .unwrap();
    assert_eq!(a.event_id, "message:A1");
    assert_eq!(a, b);
    assert!(a.timestamp.is_none());
}

#[test]
fn an_event_without_a_message_id_falls_back_to_the_body_digest() {
    let raw = json!({"event": "group.joined", "payload": {"chat_id": "1@g.us"}})
        .to_string()
        .into_bytes();
    let v = GowaHook
        .verify(&headers_for(&raw), &raw, &secrets())
        .unwrap();
    assert!(v.event_id.starts_with("group.joined:"));
    assert_eq!(v.event_id.len(), "group.joined:".len() + 64);
}

#[test]
fn a_signed_body_with_no_event_is_malformed() {
    let raw = json!({"payload": {}}).to_string().into_bytes();
    assert_eq!(
        GowaHook
            .verify(&headers_for(&raw), &raw, &secrets())
            .unwrap_err(),
        Refusal::Malformed
    );
}

#[test]
fn a_text_from_someone_else_is_a_message() {
    let ev = GowaHook
        .parse(&text("A1", "971511111111@s.whatsapp.net", false))
        .unwrap();
    assert_eq!(ev.len(), 1);
    assert_eq!(ev[0].kind, "message");
    assert_eq!(ev[0].payload["chat_id"], "971511111111@s.whatsapp.net");
    assert_eq!(ev[0].payload["message_id"], "A1");
    assert_eq!(ev[0].payload["text"], "سلام");
    assert_eq!(ev[0].payload["is_group"], false);
}

#[test]
fn a_group_chat_is_flagged() {
    let ev = GowaHook.parse(&text("A1", "1203630@g.us", false)).unwrap();
    assert_eq!(ev[0].payload["is_group"], true);
}

#[test]
fn the_owners_own_message_and_other_events_are_other() {
    let mine = GowaHook
        .parse(&text("A1", "971511111111@s.whatsapp.net", true))
        .unwrap();
    assert_eq!(
        mine[0].kind, "other",
        "reacting to our own sends would loop"
    );
    let ack = json!({"event": "message.ack", "payload": {"id": "A1", "body": "leak?"}})
        .to_string()
        .into_bytes();
    let ev = GowaHook.parse(&ack).unwrap();
    assert_eq!(ev[0].kind, "other");
    assert_eq!(
        ev[0].payload,
        json!({"event": "message.ack"}),
        "nothing else is passed on"
    );
}

#[test]
fn garbage_is_malformed() {
    assert_eq!(GowaHook.parse(b"nope").unwrap_err(), Refusal::Malformed);
}

#[test]
fn it_is_a_foreign_lane_provider() {
    assert_eq!(GowaHook.lane(), SiteLane::Foreign);
    assert!(check_lane(&GowaHook, SiteLane::Iran).is_err());
}

#[test]
fn the_linked_device_is_the_account() {
    let raw = text("A1", "971511111111@s.whatsapp.net", false);
    let v = GowaHook
        .verify(&headers_for(&raw), &raw, &secrets())
        .unwrap();
    assert_eq!(v.account, "971500000000@s.whatsapp.net");
}
