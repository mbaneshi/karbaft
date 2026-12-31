//! What the module's own reads answer: which of two equal rows comes first,
//! how many messages a thread shows, and what a stored row that does not fit
//! its type does. All data here is invented and nothing is sent anywhere.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_channels::testing::{
    ChannelsForTests, SEALED_WRITE, SEED_THREAD, sealed_create, seed_thread,
};
use karb_module_crm::Crm;

/// 2026-12-17 12:30 in Tehran: inside the default sending hours.
const AT: &str = "2026-12-17T09:00:00Z";
const PHONE: &str = "09121234567";

async fn site() -> TestSite {
    let s = TestSite::new(vec![Box::new(Crm), Box::new(ChannelsForTests)]).await;
    s.run(
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو ارسال: عدد ۱۱ را بفرستید"}),
    )
    .await
    .unwrap();
    s
}

/// Runs a command with the clock stopped, so rows share their `created_at`.
async fn at(s: &TestSite, command: &str, input: Value) -> Result<Value, CommandError> {
    s.run_at(&s.owner().clone(), command, input, AT.parse().unwrap())
        .await
}

async fn thread(s: &TestSite, channel: &str, address: &str, inbound: Option<&str>) -> String {
    let seed = seed_thread(channel, address, None, None, inbound);
    let out = at(s, SEED_THREAD, seed).await.unwrap();
    out["thread_id"].as_str().unwrap().to_owned()
}

/// One stored inbound message.
async fn message(s: &TestSite, thread_id: &str, body: &str) -> String {
    let data = json!({"thread_id": thread_id, "direction": "in", "body": body,
                      "kind": "text", "origin": "customer"});
    let out = at(s, SEALED_WRITE, sealed_create("channels_message", data))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

/// Changes one field of a stored row behind the module's back.
async fn spoil(s: &TestSite, table: &'static str, id: &str, patch: &str) {
    let sql = match table {
        "thread" => "UPDATE channels_channels_thread SET data = json_patch(data, ?) WHERE id = ?",
        _ => "UPDATE channels_channels_message SET data = json_patch(data, ?) WHERE id = ?",
    };
    let done = sqlx::query(sql)
        .bind(patch)
        .bind(id)
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

async fn view(s: &TestSite, thread_id: &str) -> Result<Value, CommandError> {
    at(s, "channels.thread", json!({"thread_id": thread_id})).await
}

fn bodies(view: &Value) -> Vec<String> {
    let messages = view["messages"].as_array().unwrap();
    messages
        .iter()
        .map(|m| m["body"].as_str().unwrap().to_owned())
        .collect()
}

async fn preview(s: &TestSite) -> Result<Value, CommandError> {
    let list = at(s, "channels.threads", json!({})).await?;
    Ok(list["items"][0]["last_preview_masked"].clone())
}

#[tokio::test]
async fn messages_of_one_moment_keep_the_order_they_were_written_in() {
    let s = site().await;
    let t = thread(&s, "sms", PHONE, None).await;
    let written: Vec<String> = (0..12).map(|n| format!("پیام {n}")).collect();
    let mut last = String::new();
    for body in &written {
        last = message(&s, &t, body).await;
    }
    assert_eq!(bodies(&view(&s, &t).await.unwrap()), written);
    // The preview is of the one written last.
    spoil(&s, "message", &last, r#"{"refused":"last_one"}"#).await;
    assert_eq!(preview(&s).await.unwrap(), "last_one");
}

#[tokio::test]
async fn a_thread_shows_its_newest_two_hundred_messages() {
    let s = site().await;
    let t = thread(&s, "sms", PHONE, None).await;
    for n in 0..201 {
        message(&s, &t, &n.to_string()).await;
    }
    let shown = bodies(&view(&s, &t).await.unwrap());
    let newest: Vec<String> = (1..201).map(|n| n.to_string()).collect();
    assert_eq!(shown, newest);
}

#[tokio::test]
async fn a_send_takes_the_first_of_two_threads_of_one_address() {
    let s = site().await;
    let first = thread(&s, "sms", PHONE, None).await;
    let second = thread(&s, "sms", PHONE, None).await;
    assert_ne!(first, second);
    let business = json!({"name": "کسب‌وکار نمونه", "city": "شیراز"});
    let business = s.create("crm_business", business).await.unwrap();
    let contact = json!({"business": business, "name": "مخاطب نمونه",
                         "how_obtained": "نمونه", "phone": PHONE});
    let contact = s.create("crm_contact", contact).await.unwrap();
    let send = json!({"contact_id": contact, "channel": "sms", "body": "سلام",
                      "purpose": "service"});
    let out = at(&s, "channels.send", send).await.unwrap();
    assert_eq!(out["thread_id"], first.as_str(), "{out}");
}

#[tokio::test]
async fn a_message_that_does_not_fit_is_left_out_but_still_previewed() {
    let s = site().await;
    let t = thread(&s, "sms", PHONE, Some("اول")).await;
    let bad = message(&s, &t, "دوم").await;
    spoil(&s, "message", &bad, r#"{"body":null}"#).await;
    assert_eq!(bodies(&view(&s, &t).await.unwrap()), ["اول"]);
    assert_eq!(preview(&s).await.unwrap(), "received");
}

#[tokio::test]
async fn a_preview_without_a_direction_is_unknown() {
    let s = site().await;
    let t = thread(&s, "sms", PHONE, None).await;
    let m = message(&s, &t, "متن").await;
    spoil(&s, "message", &m, r#"{"direction":null}"#).await;
    assert_eq!(preview(&s).await.unwrap(), "unknown");
}

#[tokio::test]
async fn a_preview_field_that_is_a_number_fails_the_list() {
    for patch in [
        r#"{"direction":5}"#,
        r#"{"refused":5}"#,
        r#"{"outbox_id":true}"#,
    ] {
        let s = site().await;
        let t = thread(&s, "sms", PHONE, None).await;
        let m = message(&s, &t, "متن").await;
        spoil(&s, "message", &m, patch).await;
        let e = preview(&s).await.unwrap_err();
        assert!(matches!(e, CommandError::Other(_)), "{patch}: {e:?}");
    }
}

#[tokio::test]
async fn a_thread_that_does_not_fit_fails_whoever_reads_it() {
    let s = site().await;
    let t = thread(&s, "sms", PHONE, Some("سلام")).await;
    spoil(&s, "thread", &t, r#"{"state":null}"#).await;
    for (command, input) in [
        ("channels.thread", json!({"thread_id": t})),
        ("channels.mark_read", json!({"thread_id": t})),
        ("channels.reply", json!({"thread_id": t, "body": "سلام"})),
    ] {
        let e = at(&s, command, input).await.unwrap_err();
        assert!(matches!(e, CommandError::Other(_)), "{command}: {e:?}");
    }
}

#[tokio::test]
async fn a_bale_chat_counts_as_started_by_the_direction_alone() {
    let s = site().await;
    let business = json!({"name": "کسب‌وکار نمونه", "city": "شیراز"});
    let business = s.create("crm_business", business).await.unwrap();
    let contact = json!({"business": business, "name": "مخاطب نمونه",
                         "how_obtained": "نمونه", "bale_id": "551234777"});
    let contact = s.create("crm_contact", contact).await.unwrap();
    let t = thread(&s, "bale", "551234777", None).await;
    let m = message(&s, &t, "سلام").await;
    spoil(&s, "message", &m, r#"{"body":null}"#).await;
    let send = json!({"contact_id": contact, "channel": "bale", "body": "سلام",
                      "purpose": "service"});
    let out = at(&s, "channels.send", send).await.unwrap();
    assert_eq!(out["thread_id"], t.as_str(), "{out}");
    assert_ne!(out["refused"], "needs_started_chat", "{out}");
}
