//! `channels.send`: a person starts a conversation with a CRM contact by SMS
//! or Bale. Every rule that can stop the send leaves a code on the stored
//! message; nothing is dropped silently.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_channels::Channels;
use karb_module_crm::Crm;

/// 2026-12-17 12:30 in Tehran: inside the default sending hours.
const DAYTIME: &str = "2026-12-17T09:00:00Z";
const OPTOUT: &str = "لغو ارسال: عدد ۱۱ را بفرستید";

async fn site() -> TestSite {
    let s = TestSite::new(vec![Box::new(Crm), Box::new(Channels)]).await;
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

async fn send_as(
    s: &TestSite,
    actor: &Actor,
    contact_id: &str,
    channel: &str,
    body: &str,
    purpose: &str,
) -> Result<Value, CommandError> {
    s.run_at(
        actor,
        "channels.send",
        json!({"contact_id": contact_id, "channel": channel, "body": body, "purpose": purpose}),
        DAYTIME.parse().unwrap(),
    )
    .await
}

async fn send(s: &TestSite, contact_id: &str, channel: &str, body: &str, purpose: &str) -> Value {
    send_as(s, &s.owner().clone(), contact_id, channel, body, purpose)
        .await
        .unwrap()
}

async fn message(s: &TestSite, id: &str) -> Value {
    s.get("channels_message", id).await.unwrap()["data"].clone()
}

#[tokio::test]
async fn sms_to_a_contact_queues_one_message() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let out = send(&s, &c, "sms", "سلام، نوبت شما فردا ساعت ۱۰ است.", "service").await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].0, "sms");
    assert!(outbox[0].2.ends_with(OPTOUT), "{:?}", outbox[0].2);
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["outbox_id"], out["outbox_id"]);
    assert!(m["outbox_id"].is_string());
    assert_eq!(m["direction"], "out");
    assert_eq!(m["origin"], "human");
    assert_eq!(m["purpose"], "service");
    let t = s
        .get("channels_thread", out["thread_id"].as_str().unwrap())
        .await
        .unwrap()["data"]
        .clone();
    assert_eq!(t["address"], "+989121234567");
    assert_eq!(t["channel"], "sms");
    assert_eq!(t["contact_id"], c.as_str());
    assert!(t["last_out_at"].is_string(), "{t}");
}

#[tokio::test]
async fn same_number_three_ways_is_one_thread() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let mut threads = Vec::new();
    for phone in ["09121234567", "+98 912 123 4567", "۰۹۱۲۱۲۳۴۵۶۷"] {
        let row = s.get("crm_contact", &c).await.unwrap();
        let mut data = row["data"].clone();
        data["phone"] = json!(phone);
        s.run(
            "crm_contact.update",
            json!({"id": c, "version": row["version"], "data": data}),
        )
        .await
        .unwrap();
        let out = send(&s, &c, "sms", "سلام", "service").await;
        assert_eq!(out["refused"], Value::Null, "{phone}: {out}");
        threads.push(out["thread_id"].as_str().unwrap().to_owned());
    }
    assert!(threads.iter().all(|t| *t == threads[0]), "{threads:?}");
    assert_eq!(s.list("channels_thread").await.len(), 1);
    assert_eq!(s.list("channels_message").await.len(), 3);
}

#[tokio::test]
async fn marketing_without_consent_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let out = send(&s, &c, "sms", "تخفیف ویژهٔ این هفته", "marketing").await;
    assert_eq!(out["refused"], "no_offers_consent");
    assert_eq!(out["outbox_id"], Value::Null);
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["refused"], "no_offers_consent");
    assert_eq!(m["outbox_id"], Value::Null);
    assert!(s.outbox().await.is_empty());

    // With consent it goes.
    let c2 = contact(&s, json!({"phone": "09127654321", "offers_ok": true})).await;
    let out = send(&s, &c2, "sms", "تخفیف ویژهٔ این هفته", "marketing").await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    assert_eq!(s.outbox().await.len(), 1);
}

#[tokio::test]
async fn bale_before_the_customer_wrote_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"bale_id": "551234777"})).await;
    let out = send(&s, &c, "bale", "سلام", "service").await;
    assert_eq!(out["refused"], "needs_started_chat");
    assert!(out["thread_id"].is_string(), "{out}");
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["refused"], "needs_started_chat");
    assert!(s.outbox().await.is_empty());

    // No Bale id at all: nothing to attach a thread to.
    let c2 = contact(&s, json!({"phone": "09121234567"})).await;
    let out = send(&s, &c2, "bale", "سلام", "service").await;
    assert_eq!(out["refused"], "needs_bale_id");
    assert_eq!(out["thread_id"], Value::Null);
    assert_eq!(out["message_id"], Value::Null);
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn persian_body_over_limit_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let body: String = "س".repeat(390);
    let out = send(&s, &c, "sms", &body, "service").await;
    assert_eq!(out["refused"], "body_too_long");
    let m = message(&s, out["message_id"].as_str().unwrap()).await;
    assert_eq!(m["refused"], "body_too_long");
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn a_body_over_400_characters_is_refused_without_a_row() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let body: String = "س".repeat(401);
    let out = send(&s, &c, "sms", &body, "service").await;
    assert_eq!(out["refused"], "body_too_long", "{out}");
    assert_eq!(out["thread_id"], Value::Null);
    assert_eq!(out["message_id"], Value::Null);
    assert!(s.outbox().await.is_empty());
    assert!(s.list("channels_message").await.is_empty());
    assert!(s.list("channels_thread").await.is_empty());
}

#[tokio::test]
async fn an_agent_send_becomes_a_proposal() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    let e = send_as(&s, &s.agent(), &c, "sms", "سلام", "service")
        .await
        .unwrap_err();
    // The kernel holds an agent's `Ask` command for a person's approval:
    // the engine turns this answer into a proposal.
    assert_eq!(e.code(), "command.needs_approval", "{e:?}");
    assert!(s.outbox().await.is_empty());
    assert!(s.list("channels_message").await.is_empty());
    assert!(s.list("channels_thread").await.is_empty());
    let cmds = s.commands();
    let me = cmds
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "channels.send")
        .unwrap();
    assert_eq!(me["permission"], "channels:send");
}

#[tokio::test]
async fn no_body_in_any_event() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "0912 123 4567"})).await;
    let (before,): (i64,) = sqlx::query_as("SELECT COALESCE(MAX(seq), 0) FROM event_log")
        .fetch_one(s.pool())
        .await
        .unwrap();
    let body = "متن محرمانهٔ پیام";
    let out = send(&s, &c, "sms", body, "service").await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let out = send(&s, &c, "sms", body, "marketing").await;
    assert_eq!(out["refused"], "no_offers_consent");
    let rows: Vec<(String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT event, before, after FROM event_log WHERE seq > ?")
            .bind(before)
            .fetch_all(s.pool())
            .await
            .unwrap();
    assert!(rows.iter().any(|r| r.0 == "channels_message.created"));
    assert!(rows.iter().any(|r| r.0 == "channels_thread.created"));
    for (event, b, a) in rows {
        let text = format!("{b:?} {a:?}");
        for secret in [body, "9121234567", "912 123 4567", OPTOUT] {
            assert!(!text.contains(secret), "{event}: {text}");
        }
    }
}

#[tokio::test]
async fn crm_switched_off_is_refused() {
    let s = site().await;
    let c = contact(&s, json!({"phone": "09121234567"})).await;
    s.set_enabled("crm", false).await;
    let out = send(&s, &c, "sms", "سلام", "service").await;
    assert_eq!(out["refused"], "crm_unavailable");
    assert_eq!(out["thread_id"], Value::Null);
    assert_eq!(out["message_id"], Value::Null);
    assert!(s.outbox().await.is_empty());
    assert!(s.list("channels_message").await.is_empty());
}

#[tokio::test]
async fn a_gone_contact_is_refused() {
    let s = site().await;
    let out = send(&s, "no-such-contact", "sms", "سلام", "service").await;
    assert_eq!(out["refused"], "no_contact");
    assert_eq!(out["thread_id"], Value::Null);
    assert_eq!(out["message_id"], Value::Null);
    assert!(s.list("channels_message").await.is_empty());
}

#[tokio::test]
async fn sms_to_a_portuguese_mobile_is_queued() {
    let s = site().await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('country', '{"code":"PT","sms":true}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
    let c = contact(&s, json!({"phone": "912 345 678"})).await;
    let out = send(&s, &c, "sms", "Invented line.", "service").await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    assert_eq!(s.outbox().await.len(), 1);
    let thread = s.list("channels_thread").await;
    assert_eq!(thread[0]["data"]["address"], "+351912345678");
}
