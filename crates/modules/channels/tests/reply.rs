//! `channels.reply`: an answer on an existing conversation. A person
//! answering within 24 hours of the customer's last message is answering,
//! not reaching out: no opt-out line and no quiet hours (D6). Everything
//! else keeps every rule, and a contact who said stop gets nothing (D7).

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, ActorKind, CommandError, Value, json, sqlx};
use karb_module_channels::testing::{
    ChannelsForTests, SEALED_WRITE, SEED_THREAD, answer_window, sealed_update, seed_thread,
};
use karb_module_crm::Crm;

/// 2026-12-17 12:30 in Tehran: inside the default sending hours.
const DAYTIME: &str = "2026-12-17T09:00:00Z";
/// Two hours before [`DAYTIME`].
const TWO_HOURS_AGO: &str = "2026-12-17T07:00:00.000Z";
/// Exactly 24 hours before [`DAYTIME`]: already outside the window.
const A_DAY_AGO: &str = "2026-12-16T09:00:00.000Z";
/// 2026-12-17 01:30 in Tehran: quiet hours.
const NIGHT: &str = "2026-12-16T22:00:00Z";
/// Two hours before [`NIGHT`].
const TWO_HOURS_BEFORE_NIGHT: &str = "2026-12-16T20:00:00.000Z";
/// Two days after [`DAYTIME`]: no answer any more, inside the sending hours.
const TWO_DAYS_LATER: &str = "2026-12-19T09:00:00Z";
const OPTOUT: &str = "لغو ارسال: عدد ۱۱ را بفرستید";
const PHONE: &str = "09121234567";

async fn site() -> TestSite {
    // As the build wires the two.
    let _ = karb_module_crm::take_back::OTHERS.set(karb_module_channels::queued);
    let s = TestSite::new(vec![Box::new(Crm), Box::new(ChannelsForTests)]).await;
    s.run("crm.outreach.settings_set", json!({"optout_line": OPTOUT}))
        .await
        .unwrap();
    s
}

async fn contact(s: &TestSite, extra: Value) -> String {
    let b = s
        .create(
            "crm_business",
            json!({"name": "کسب‌وکار نمونه", "city": "شیراز"}),
        )
        .await
        .unwrap();
    let mut data = json!({"business": b, "name": "مخاطب نمونه", "how_obtained": "نمونه"});
    for (k, v) in extra.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.create("crm_contact", data).await.unwrap()
}

/// A thread with the customer's last message at `last_in_at`; an inbound
/// message is stored when `inbound`.
async fn thread(
    s: &TestSite,
    channel: &str,
    address: &str,
    contact_id: &str,
    last_in_at: Option<&str>,
    inbound: bool,
) -> String {
    let body = inbound.then_some("سلام، وقت دارید؟");
    s.run(
        SEED_THREAD,
        seed_thread(channel, address, Some(contact_id), last_in_at, body),
    )
    .await
    .unwrap()["thread_id"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn reply_as(
    s: &TestSite,
    actor: &Actor,
    thread_id: &str,
    body: &str,
    at: &str,
) -> Result<Value, CommandError> {
    s.run_at(
        actor,
        "channels.reply",
        json!({"thread_id": thread_id, "body": body}),
        at.parse().unwrap(),
    )
    .await
}

async fn reply(s: &TestSite, thread_id: &str, body: &str, at: &str) -> Value {
    reply_as(s, &s.owner().clone(), thread_id, body, at)
        .await
        .unwrap()
}

async fn message(s: &TestSite, id: &str) -> Value {
    s.get("channels_message", id).await.unwrap()["data"].clone()
}

async fn thread_data(s: &TestSite, id: &str) -> Value {
    s.get("channels_thread", id).await.unwrap()["data"].clone()
}

async fn counted(s: &TestSite, source: &str) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM crm_outreach_direct WHERE source = ?")
        .bind(source)
        .fetch_one(s.pool())
        .await
        .unwrap();
    n
}

#[tokio::test]
async fn reply_outside_the_window_carries_the_optout_line() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    // Never wrote, and wrote exactly 24 hours ago: both outside.
    for last_in in [None, Some(A_DAY_AGO)] {
        let t = thread(&s, "sms", PHONE, &c, last_in, false).await;
        let out = reply(&s, &t, "نوبت شما فردا ساعت ۱۰ است.", DAYTIME).await;
        assert_eq!(out["refused"], Value::Null, "{last_in:?}: {out}");
        assert_eq!(out["thread_id"], t.as_str());
        let m = message(&s, out["message_id"].as_str().unwrap()).await;
        assert_eq!(m["outbox_id"], out["outbox_id"]);
        assert_eq!(m["direction"], "out");
        assert_eq!(m["origin"], "human");
    }
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 2);
    for (channel, recipient, text) in &outbox {
        assert_eq!(channel, "sms");
        assert!(recipient.contains("9121234567"), "{recipient}");
        assert!(text.ends_with(OPTOUT), "{text}");
    }
    assert_eq!(counted(&s, "channels.reply").await, 2);

    // Outside the window the quiet hours hold too (a day before NIGHT).
    let t = thread(
        &s,
        "sms",
        PHONE,
        &c,
        Some("2026-12-15T22:00:00.000Z"),
        false,
    )
    .await;
    let out = reply(&s, &t, "سلام", NIGHT).await;
    assert_eq!(out["refused"], "quiet_hours", "{out}");
    assert_eq!(s.outbox().await.len(), 2);
}

#[tokio::test]
async fn reply_inside_24h_by_a_person_has_no_optout_line() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let t = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let body = "بله، فردا ساعت ۱۰ تشریف بیاورید.";
    let out = reply(&s, &t, body, DAYTIME).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].2, body);
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["outbox_id"], out["outbox_id"]);
    assert!(thread_data(&s, &t).await["last_out_at"].is_string());
    assert_eq!(counted(&s, "channels.reply").await, 1);

    // An answer is not held back by the quiet hours either.
    let t = thread(
        &s,
        "sms",
        "09127654321",
        &c,
        Some(TWO_HOURS_BEFORE_NIGHT),
        true,
    )
    .await;
    let out = reply(&s, &t, body, NIGHT).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    assert_eq!(s.outbox().await.len(), 2);
    assert_eq!(counted(&s, "channels.reply").await, 2);

    // Still within the body's length.
    let out = reply(&s, &t, &"س".repeat(401), NIGHT).await;
    assert_eq!(out["refused"], "body_too_long", "{out}");
    assert_eq!(s.outbox().await.len(), 2);
}

#[tokio::test]
async fn reply_inside_24h_by_an_agent_keeps_every_rule() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let t = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let messages_before = s.list("channels_message").await.len();
    let e = reply_as(&s, &s.agent(), &t, "سلام", DAYTIME)
        .await
        .unwrap_err();
    // The kernel holds an agent's `Ask` command for a person's approval.
    assert_eq!(e.code(), "command.needs_approval", "{e:?}");
    assert!(s.outbox().await.is_empty());
    assert_eq!(s.list("channels_message").await.len(), messages_before);
    let cmds = s.commands();
    let me = cmds
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "channels.reply")
        .unwrap();
    assert_eq!(me["permission"], "channels:send");

    // Approved, the reply runs as the approver with the proposal as its
    // cause: still the agent's message, so it keeps every rule. Only a
    // person's own reply is an answer.
    let now = DAYTIME.parse().unwrap();
    let last = Some(TWO_HOURS_AGO);
    assert!(answer_window(ActorKind::Human, None, last, now));
    assert!(!answer_window(
        ActorKind::Human,
        Some("proposal:p1"),
        last,
        now
    ));
    assert!(!answer_window(ActorKind::Agent, None, last, now));
    assert!(!answer_window(ActorKind::System, None, last, now));
    assert!(!answer_window(ActorKind::Visitor, None, last, now));
    assert!(!answer_window(ActorKind::Human, None, None, now));
    assert!(!answer_window(ActorKind::Human, None, Some(A_DAY_AGO), now));
    assert!(!answer_window(
        ActorKind::Human,
        None,
        Some("not a time"),
        now
    ));
}

#[tokio::test]
async fn a_reply_over_400_characters_is_refused_without_a_row() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let t = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let before = s.list("channels_message").await.len();
    let body: String = "س".repeat(401);
    let out = reply(&s, &t, &body, DAYTIME).await;
    assert_eq!(out["refused"], "body_too_long", "{out}");
    assert_eq!(out["message_id"], Value::Null);
    assert!(s.outbox().await.is_empty());
    assert_eq!(s.list("channels_message").await.len(), before);
}

#[tokio::test]
async fn reply_to_a_stopped_contact_is_refused_even_inside_the_window() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE, "bale_id": "551234777"})).await;
    let sms = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let bale = thread(&s, "bale", "551234777", &c, Some(TWO_HOURS_AGO), true).await;
    let row = s.get("crm_contact", &c).await.unwrap();
    let mut data = row["data"].clone();
    data["do_not_contact"] = json!(true);
    s.run(
        "crm_contact.update",
        json!({"id": c, "version": row["version"], "data": data}),
    )
    .await
    .unwrap();
    // A Bale thread the customer never wrote in: the stop comes first.
    let silent = thread(&s, "bale", "551234777", &c, None, false).await;
    let out = reply(&s, &silent, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], "do_not_contact", "{out}");
    for t in [&sms, &bale] {
        for at in [DAYTIME, "2026-12-18T09:00:00Z"] {
            let out = reply(&s, t, "سلام", at).await;
            assert_eq!(out["refused"], "do_not_contact", "{at}: {out}");
            let m = message(&s, out["message_id"].as_str().unwrap()).await;
            assert_eq!(m["refused"], "do_not_contact");
            assert_eq!(m["outbox_id"], Value::Null);
        }
    }
    assert!(s.outbox().await.is_empty());
    assert_eq!(counted(&s, "channels.reply").await, 0);
}

#[tokio::test]
async fn reply_after_contact_deleted_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let t = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    // A contact with a conversation is erasable through the CRM's own delete.
    let row = s.get("crm_contact", &c).await.unwrap();
    s.run(
        "crm_contact.delete",
        json!({"id": c, "version": row["version"]}),
    )
    .await
    .unwrap();
    assert!(s.get("crm_contact", &c).await.is_none());
    // The thread stays, pointing at nobody.
    assert_eq!(thread_data(&s, &t).await["contact_id"], c.as_str());
    let out = reply(&s, &t, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], "no_contact", "{out}");
    assert_eq!(out["thread_id"], t.as_str());
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["refused"], "no_contact");
    assert!(s.outbox().await.is_empty());
    // The thread still reads.
    assert_eq!(thread_data(&s, &t).await["address"], "+989121234567");
}

#[tokio::test]
async fn reply_to_a_closed_thread_reopens_it() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let t = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let row = s.get("channels_thread", &t).await.unwrap();
    let mut data = row["data"].clone();
    data["state"] = json!("closed");
    s.run(
        SEALED_WRITE,
        sealed_update(
            "channels_thread",
            &t,
            row["version"].as_i64().unwrap(),
            data,
        ),
    )
    .await
    .unwrap();
    assert_eq!(thread_data(&s, &t).await["state"], "closed");
    let out = reply(&s, &t, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let after = thread_data(&s, &t).await;
    assert_eq!(after["state"], "open");
    assert!(after["last_out_at"].is_string());
}

#[tokio::test]
async fn bale_reply_needs_the_customer_to_have_written() {
    let s = site().await;
    let c = contact(&s, json!({"bale_id": "551234777"})).await;
    // No message from them in the thread: the bot may not write first.
    let t = thread(&s, "bale", "551234777", &c, None, false).await;
    let out = reply(&s, &t, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], "needs_started_chat", "{out}");
    assert!(s.outbox().await.is_empty());

    // They wrote two hours ago: the answer goes to their chat.
    let c2 = contact(&s, json!({"bale_id": "551234888"})).await;
    let t = thread(&s, "bale", "551234888", &c2, Some(TWO_HOURS_AGO), true).await;
    let out = reply(&s, &t, "بله، در خدمتیم.", NIGHT).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].0, "bale");
    assert_eq!(outbox[0].1, "551234888");
    assert_eq!(outbox[0].2, "بله، در خدمتیم.");
}

#[tokio::test]
async fn reply_to_an_unknown_thread_is_not_found() {
    let s = site().await;
    let e = reply_as(&s, &s.owner().clone(), "no-such-thread", "سلام", DAYTIME)
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::EntityNotFound), "{e:?}");
}

/// An answer on a conversation is refused too while the crm is off, before
/// anything is stored; on again, it goes.
#[tokio::test]
async fn while_the_crm_is_off_an_answer_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"phone": PHONE})).await;
    let id = thread(&s, "sms", PHONE, &c, Some(TWO_HOURS_AGO), true).await;
    let messages = s.list("channels_message").await.len();
    let owner = s.owner().clone();
    let said = async || {
        let input = json!({"thread_id": id, "body": "بله"});
        let at = DAYTIME.parse().unwrap();
        let out = s.run_at(&owner, "channels.reply", input, at).await;
        out.unwrap()["refused"].clone()
    };
    s.set_enabled("crm", false).await;
    assert_eq!(said().await, "crm_unavailable");
    assert_eq!(s.list("channels_message").await.len(), messages);
    s.set_enabled("crm", true).await;
    assert_eq!(said().await, Value::Null);
    assert_eq!(s.outbox().await.len(), 1);
}

/// A "no" closes the person's chat, also in a conversation that stands under
/// another business and whose contact has no chat of its own on record.
#[tokio::test]
async fn a_reply_to_a_chat_somebody_closed_elsewhere_is_refused() {
    let s = site().await;
    let other = contact(&s, json!({})).await;
    let t = thread(&s, "bale", "700", &other, Some(TWO_HOURS_AGO), true).await;
    let open = thread(&s, "bale", "800", &other, Some(TWO_HOURS_AGO), true).await;
    let out = reply(&s, &t, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    contact(&s, json!({"bale_id": "۷۰۰", "do_not_contact": true})).await;
    for (at, what) in [(DAYTIME, "an answer"), (TWO_DAYS_LATER, "a message")] {
        let out = reply(&s, &t, "سلام", at).await;
        assert_eq!(out["refused"], "do_not_contact", "{what}: {out}");
    }
    let out = reply(&s, &open, "سلام", DAYTIME).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let to: Vec<String> = s.outbox().await.into_iter().map(|o| o.1).collect();
    // The one that waited for the closed chat was taken back by the "no".
    assert_eq!(to, ["800"]);
}

/// What a conversation has queued and hasn't left is taken back by a "no".
#[tokio::test]
async fn a_no_takes_back_a_reply_that_waits() {
    let s = site().await;
    let one = contact(&s, json!({"phone": PHONE})).await;
    let two = contact(&s, json!({})).await;
    for (address, who) in [("700", &one), ("800", &two)] {
        let t = thread(&s, "bale", address, who, Some(TWO_HOURS_AGO), true).await;
        let out = reply(&s, &t, "سلام", DAYTIME).await;
        assert_eq!(out["refused"], Value::Null, "{out}");
    }
    assert_eq!(s.outbox().await.len(), 2);
    // Half a letter in the other conversation stops nothing.
    sqlx::query(
        "UPDATE channels_channels_thread
         SET data = '{\"channel\":\"bale\",\"address\":\"800\",\"contact_id\":\"\\ud800\"}'
         WHERE json_extract(data, '$.address') = '800'",
    )
    .execute(s.pool())
    .await
    .unwrap();
    // The chat stands on no record: the conversation knows whose it is.
    let row = s.get("crm_contact", &one).await.unwrap();
    let mut data = row["data"].clone();
    data["do_not_contact"] = json!(true);
    let input = json!({"id": one, "version": row["version"], "data": data});
    s.run("crm_contact.update", input).await.unwrap();
    let left: Vec<String> = s.outbox().await.into_iter().map(|o| o.1).collect();
    assert_eq!(left, ["800"]);
}
