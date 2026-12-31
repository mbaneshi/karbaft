//! Reading: the thread list, one thread with the real stage of each message
//! (read from the kernel's outbox), and marking a thread read.
//!
//! The testkit cannot run a fake SMS provider's delivery reports end to
//! end, so the tests that need a stage set the outbox row's `status`,
//! `provider`, `provider_code` and `delivery` columns directly, exactly as
//! the delivery pass writes them.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{Actor, Value, json, sqlx};
use karb_module_channels::Channels;
use karb_module_crm::Crm;

const DAYTIME: &str = "2026-12-17T09:00:00Z";
const PHONE: &str = "09121234567";

async fn site() -> TestSite {
    let s = TestSite::new(vec![Box::new(Crm), Box::new(Channels)]).await;
    s.run(
        "crm.outreach.settings_set",
        json!({"optout_line": "لغو ارسال: عدد ۱۱ را بفرستید"}),
    )
    .await
    .unwrap();
    s
}

async fn contact(s: &TestSite, phone: &str) -> String {
    contact_with(s, json!({"phone": phone})).await
}

async fn contact_with(s: &TestSite, extra: Value) -> String {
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

async fn send(s: &TestSite, contact_id: &str, channel: &str, body: &str) -> Value {
    s.run_at(
        &s.owner().clone(),
        "channels.send",
        json!({"contact_id": contact_id, "channel": channel, "body": body, "purpose": "service"}),
        DAYTIME.parse().unwrap(),
    )
    .await
    .unwrap()
}

async fn set_outbox(
    s: &TestSite,
    id: &str,
    status: &str,
    delivery: Option<&str>,
    code: Option<&str>,
) {
    sqlx::query(
        "UPDATE outbox SET status = ?, provider = 'fake', provider_code = ?, delivery = ? WHERE id = ?",
    )
    .bind(status)
    .bind(code)
    .bind(delivery)
    .bind(id)
    .execute(s.pool())
    .await
    .unwrap();
}

async fn thread(s: &TestSite, id: &str) -> Value {
    s.run("channels.thread", json!({"thread_id": id}))
        .await
        .unwrap()
}

#[tokio::test]
async fn stage_follows_the_outbox() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let out = send(&s, &c, "sms", "سلام، نوبت شما فردا است.").await;
    let (t, ob) = (
        out["thread_id"].as_str().unwrap(),
        out["outbox_id"].as_str().unwrap(),
    );
    assert_eq!(thread(&s, t).await["messages"][0]["stage"], "queued");
    set_outbox(&s, ob, "sent", None, None).await;
    assert_eq!(thread(&s, t).await["messages"][0]["stage"], "sent");
    set_outbox(&s, ob, "sent", Some("delivered"), None).await;
    let v = thread(&s, t).await;
    assert_eq!(v["messages"][0]["stage"], "delivered");
    assert_eq!(v["messages"][0]["why"], Value::Null);
    assert_eq!(v["messages"][0]["direction"], "out");
    assert_eq!(v["contact"]["name"], "مخاطب نمونه");
    set_outbox(&s, ob, "failed", None, None).await;
    assert_eq!(thread(&s, t).await["messages"][0]["stage"], "failed");
}

#[tokio::test]
async fn undelivered_shows_why() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let out = send(&s, &c, "sms", "سلام، نوبت شما فردا است.").await;
    set_outbox(
        &s,
        out["outbox_id"].as_str().unwrap(),
        "sent",
        Some("undelivered"),
        Some("11"),
    )
    .await;
    let v = thread(&s, out["thread_id"].as_str().unwrap()).await;
    assert_eq!(v["messages"][0]["stage"], "undelivered");
    assert_eq!(v["messages"][0]["why"], "fake:11");
}

#[tokio::test]
async fn missing_outbox_row_reads_as_unknown() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let out = send(&s, &c, "sms", "سلام، نوبت شما فردا است.").await;
    sqlx::query("DELETE FROM outbox WHERE id = ?")
        .bind(out["outbox_id"].as_str().unwrap())
        .execute(s.pool())
        .await
        .unwrap();
    let v = thread(&s, out["thread_id"].as_str().unwrap()).await;
    assert_eq!(v["messages"][0]["stage"], "unknown");
    let list = s.run("channels.threads", json!({})).await.unwrap();
    assert_eq!(list["items"][0]["last_preview_masked"], "unknown");
}

#[tokio::test]
async fn refused_message_reads_as_refused() {
    let s = site().await;
    let c = contact_with(&s, json!({"bale_id": "551234777"})).await;
    let out = send(&s, &c, "bale", "سلام").await;
    assert_eq!(out["refused"], "needs_started_chat", "{out}");
    let v = thread(&s, out["thread_id"].as_str().unwrap()).await;
    assert_eq!(v["messages"][0]["stage"], "refused");
    assert_eq!(v["messages"][0]["refused"], "needs_started_chat");
    let list = s.run("channels.threads", json!({})).await.unwrap();
    assert_eq!(
        list["items"][0]["last_preview_masked"],
        "needs_started_chat"
    );
}

#[tokio::test]
async fn threads_list_masks_the_address() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let body = "متن خصوصی پیام";
    let out = send(&s, &c, "sms", body).await;
    assert_eq!(out["refused"], Value::Null, "{out}");
    let list = s
        .run("channels.threads", json!({"limit": 5}))
        .await
        .unwrap();
    let raw = list.to_string();
    assert!(!raw.contains("9121234567"), "{raw}");
    assert!(!raw.contains(body), "{raw}");
    let item = &list["items"][0];
    assert_eq!(item["address_masked"], "+989…67");
    assert_eq!(item["contact_name"], "مخاطب نمونه");
    assert_eq!(item["channel"], "sms");
    assert_eq!(item["last_preview_masked"], "queued");
    assert!(item["last_at"].is_string());
    let none = s
        .run("channels.threads", json!({"channel": "bale"}))
        .await
        .unwrap();
    assert!(none["items"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn thread_view_masks_the_address() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let out = send(&s, &c, "sms", "سلام").await;
    let t = thread(&s, out["thread_id"].as_str().unwrap()).await;
    let raw = t.to_string();
    assert!(!raw.contains("9121234567"), "{raw}");
    assert_eq!(t["thread"]["address_masked"], "+989…67", "{t}");
    assert!(t["thread"].get("address").is_none(), "{t}");
    assert_eq!(t["contact"]["id"], c.as_str());
    assert_eq!(t["contact"]["name"], "مخاطب نمونه");
}

#[tokio::test]
async fn a_role_without_channels_read_is_refused() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let out = send(&s, &c, "sms", "سلام").await;
    let nobody = Actor::visitor(vec![]);
    for (cmd, input) in [
        ("channels.threads", json!({})),
        ("channels.thread", json!({"thread_id": out["thread_id"]})),
        ("channels.mark_read", json!({"thread_id": out["thread_id"]})),
    ] {
        let e = s.run_as(&nobody, cmd, input).await.unwrap_err();
        assert_eq!(e.code(), "auth.forbidden", "{cmd}: {e:?}");
    }
}

#[tokio::test]
async fn mark_read_clears_the_count_through_the_seal() {
    let s = TestSite::new(vec![
        Box::new(Crm),
        Box::new(karb_module_channels::testing::ChannelsForTests),
    ])
    .await;
    let seeded = s
        .run(
            karb_module_channels::testing::SEED_THREAD,
            karb_module_channels::testing::seed_thread("sms", PHONE, None, None, Some("سلام")),
        )
        .await
        .unwrap();
    let t = seeded["thread_id"].as_str().unwrap();
    let v = s.get("channels_thread", t).await.unwrap();
    let mut data = v["data"].clone();
    data["unread"] = json!(3);
    s.run(
        karb_module_channels::testing::SEALED_WRITE,
        karb_module_channels::testing::sealed_update(
            "channels_thread",
            t,
            v["version"].as_i64().unwrap(),
            data,
        ),
    )
    .await
    .unwrap();
    assert_eq!(
        s.get("channels_thread", t).await.unwrap()["data"]["unread"],
        3
    );
    let out = s
        .run("channels.mark_read", json!({"thread_id": t}))
        .await
        .unwrap();
    assert_eq!(out["unread"], 0);
    assert_eq!(
        s.get("channels_thread", t).await.unwrap()["data"]["unread"],
        0
    );
    // A thread with no contact reads with a null contact.
    assert_eq!(thread(&s, t).await["contact"], Value::Null);
}

/// Whom a conversation is with, as the list and the conversation say it: a
/// name, one stored as a number, a contact without one, and one that is gone.
#[tokio::test]
async fn a_name_no_name_and_a_gone_contact_are_told_apart() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let id = send(&s, &c, "sms", "سلام").await["thread_id"].clone();
    let id = id.as_str().unwrap();
    let said = async || {
        let list = s.run("channels.threads", json!({})).await.unwrap();
        let one = thread(&s, id).await["contact"].clone();
        (list["items"][0]["contact_name"].clone(), one)
    };
    let of = |name: Value| (name.clone(), json!({"id": c, "name": name}));
    assert_eq!(said().await, of(json!("مخاطب نمونه")));
    for (sql, name) in [
        ("json_set(data, '$.name', 12)", json!("12")),
        ("json_remove(data, '$.name')", Value::Null),
    ] {
        let sql = format!("UPDATE crm_crm_contact SET data = {sql}");
        let sql = sqlx::query(sqlx::AssertSqlSafe(sql));
        sql.execute(s.pool()).await.unwrap();
        assert_eq!(said().await, of(name));
    }
    let gone = sqlx::query("DELETE FROM crm_crm_contact");
    gone.execute(s.pool()).await.unwrap();
    assert_eq!(said().await, (Value::Null, Value::Null));
}

/// The CRM off by hand: the conversations stay, with the number and without a
/// name, and none says that its contact was removed. On again, the name is back.
#[tokio::test]
async fn while_the_crm_is_off_a_conversation_shows_the_number_and_on_again_the_name() {
    let s = site().await;
    let c = contact(&s, PHONE).await;
    let id = send(&s, &c, "sms", "سلام").await["thread_id"].clone();
    let id = id.as_str().unwrap();
    for (on, name) in [
        (true, json!("مخاطب نمونه")),
        (false, Value::Null),
        (true, json!("مخاطب نمونه")),
    ] {
        s.set_enabled("crm", on).await;
        let list = s.run("channels.threads", json!({})).await.unwrap();
        assert_eq!(list["items"][0]["contact_name"], name, "{on}");
        assert_eq!(list["items"][0]["address_masked"], "+989…67");
        let one = thread(&s, id).await;
        assert_eq!(one["contact"]["name"], name, "{on}");
        assert_eq!(one["contacts_on"], on);
        assert_eq!(one["thread"]["address_masked"], "+989…67");
        assert_eq!(one["messages"][0]["body"], "سلام");
    }
    let gone = sqlx::query("DELETE FROM crm_crm_contact");
    gone.execute(s.pool()).await.unwrap();
    let one = thread(&s, id).await;
    assert_eq!(
        (&one["contact"], &one["contacts_on"]),
        (&Value::Null, &json!(true))
    );
}
