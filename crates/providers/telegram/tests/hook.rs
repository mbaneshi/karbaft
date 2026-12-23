//! `TelegramHook`: the inbound provider contract, the secret-token header, update parsing, and the
//! lane guard.

use karb_core::capability::contract::inbound_suite;
use karb_core::capability::inbound::check_lane;
use karb_core::capability::{Headers, InboundProvider, Refusal, SecretSet, SiteLane};
use karb_provider_telegram::TelegramHook;
use serde_json::json;

const SECRET: &str = "hook-secret_token-1";

fn secrets() -> SecretSet {
    SecretSet::new(vec![SECRET.as_bytes().to_vec()])
}

fn headers(token: &str) -> Headers {
    Headers::default().with("X-Telegram-Bot-Api-Secret-Token", token)
}

fn text_update(id: i64) -> Vec<u8> {
    json!({
        "update_id": id,
        "message": {
            "message_id": 11, "date": 1700000000,
            "from": {"id": 42, "is_bot": false, "first_name": "Someone"},
            "chat": {"id": 42, "type": "private"},
            "text": "سلام"
        }
    })
    .to_string()
    .into_bytes()
}

#[test]
fn telegram_passes_the_inbound_contract() {
    // A token, not a body signature: a changed body does not change the credential.
    inbound_suite(
        &TelegramHook,
        &headers(SECRET),
        &text_update(7),
        &secrets(),
        false,
    );
}

#[test]
fn the_update_id_is_the_event_id_and_there_is_no_timestamp() {
    let v = TelegramHook
        .verify(&headers(SECRET), &text_update(900), &secrets())
        .unwrap();
    assert_eq!(v.event_id, "900");
    assert!(v.timestamp.is_none());
}

#[test]
fn a_replaced_bot_has_another_account_so_its_update_ids_never_collide() {
    let other = SecretSet::new(vec![b"another-secret-token".to_vec()]);
    let a = TelegramHook
        .verify(&headers(SECRET), &text_update(5), &secrets())
        .unwrap();
    let b = TelegramHook
        .verify(&headers("another-secret-token"), &text_update(5), &other)
        .unwrap();
    assert_eq!(a.event_id, b.event_id);
    assert_ne!(a.account, b.account);
    assert!(!a.account.is_empty() && !a.account.contains(SECRET));
}

#[test]
fn a_wrong_or_missing_token_is_refused_and_a_body_without_an_update_id_is_malformed() {
    let raw = text_update(1);
    assert_eq!(
        TelegramHook.verify(&headers("wrong"), &raw, &secrets()),
        Err(Refusal::BadCredential)
    );
    assert_eq!(
        TelegramHook.verify(&Headers::default(), &raw, &secrets()),
        Err(Refusal::MissingCredential)
    );
    assert_eq!(
        TelegramHook.verify(&headers(SECRET), b"{\"message\":{}}", &secrets()),
        Err(Refusal::Malformed)
    );
    assert_eq!(
        TelegramHook.verify(&headers(SECRET), b"not json", &secrets()),
        Err(Refusal::Malformed)
    );
}

#[test]
fn the_credential_is_checked_before_the_body_is_read() {
    // A forged request with junk gets the credential refusal, not a parse error that would
    // tell a stranger how the body is read.
    assert_eq!(
        TelegramHook.verify(&headers("wrong"), b"not json", &secrets()),
        Err(Refusal::BadCredential)
    );
}

#[test]
fn a_text_message_is_read_into_the_fields_a_handler_needs() {
    let events = TelegramHook.parse(&text_update(5)).unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, "message");
    let p = &events[0].payload;
    assert_eq!(p["chat_id"], "42");
    assert_eq!(p["chat_type"], "private");
    assert_eq!(p["from_id"], "42");
    assert_eq!(p["message_id"], "11");
    assert_eq!(p["text"], "سلام");
    assert_eq!(p["update_id"], 5);
    assert!(
        p.get("from").is_none(),
        "the sender's name and the rest are not passed on"
    );
}

#[test]
fn an_edit_a_group_message_and_other_updates_are_told_apart() {
    let edited = json!({"update_id": 6, "edited_message": {
        "message_id": 12, "from": {"id": 42}, "chat": {"id": 42, "type": "private"}, "text": "fixed"}});
    let e = TelegramHook.parse(edited.to_string().as_bytes()).unwrap();
    assert_eq!(e[0].kind, "message_edited");
    assert_eq!(e[0].payload["text"], "fixed");

    let group = json!({"update_id": 7, "message": {
        "message_id": 13, "from": {"id": 43}, "chat": {"id": -100123, "type": "supergroup"}, "text": "yo"}});
    let g = TelegramHook.parse(group.to_string().as_bytes()).unwrap();
    assert_eq!(g[0].payload["chat_id"], "-100123");
    assert_eq!(g[0].payload["chat_type"], "supergroup");

    // A photo has no text; a callback is not a message: both are `other`, with only the id.
    for body in [
        json!({"update_id": 8, "message": {"message_id": 1, "chat": {"id": 1}, "photo": []}}),
        json!({"update_id": 9, "callback_query": {"id": "x", "data": "secret-ish"}}),
    ] {
        let o = TelegramHook.parse(body.to_string().as_bytes()).unwrap();
        assert_eq!(o[0].kind, "other");
        assert_eq!(o[0].payload.as_object().unwrap().len(), 1);
    }
}

#[test]
fn it_belongs_to_the_foreign_lane_only() {
    assert_eq!(TelegramHook.lane(), SiteLane::Foreign);
    assert!(check_lane(&TelegramHook, SiteLane::Foreign).is_ok());
    let refused = check_lane(&TelegramHook, SiteLane::Iran).unwrap_err();
    assert!(refused.contains("telegram"), "{refused}");
}

#[test]
fn two_secrets_are_accepted_while_one_is_rotated() {
    let rotating = SecretSet::new(vec![b"old-secret".to_vec(), SECRET.as_bytes().to_vec()]);
    assert!(
        TelegramHook
            .verify(&headers("old-secret"), &text_update(1), &rotating)
            .is_ok()
    );
    assert!(
        TelegramHook
            .verify(&headers(SECRET), &text_update(1), &rotating)
            .is_ok()
    );
    assert!(
        TelegramHook
            .verify(&headers("neither"), &text_update(1), &rotating)
            .is_err()
    );
}
