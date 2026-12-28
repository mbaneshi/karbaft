//! The retention sweep over the channels records. These run here, in the one
//! crate that knows every module, because the sweep is a kernel call, and a
//! module's own tests may reach the kernel only through `karb_core::sdk`.
#![cfg(feature = "channels")]

use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite;
use karb_module_channels::testing::{ChannelsForTests, SEALED_WRITE, sealed_create};
use karb_module_crm::Crm;
use serde_json::{Value, json};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Crm), Box::new(ChannelsForTests)]).await
}

fn thread() -> Value {
    json!({"channel": "sms", "address": "+989121234567", "state": "open"})
}

fn message(thread_id: &str) -> Value {
    json!({"thread_id": thread_id, "direction": "out", "body": "سلام",
           "kind": "text", "origin": "human"})
}

async fn seeded(s: &TestSite) -> (String, String) {
    let t = s
        .run(SEALED_WRITE, sealed_create("channels_thread", thread()))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let m = s
        .run(SEALED_WRITE, sealed_create("channels_message", message(&t)))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    (t, m)
}

#[tokio::test]
async fn the_retention_sweep_purges_old_channels_rows() {
    let s = site().await;
    let (t, m) = seeded(&s).await;
    // Age both rows past the 180 days (the sweep runs on the real clock).
    for table in [
        s.def("channels_thread").table.clone(),
        s.def("channels_message").table.clone(),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "UPDATE {table} SET created_at = '2000-01-01T00:00:00.000Z'"
        )))
        .execute(s.pool())
        .await
        .unwrap();
    }
    // Messages first: a thread goes only once it is empty (in the module's
    // own order, threads first, an emptied thread goes at the next sweep).
    let defs = vec![s.def("channels_message"), s.def("channels_thread")];
    let report = karb_core::retention::sweep(
        s.pool(),
        &defs,
        std::sync::Arc::new(karb_core::clock::SystemClock),
    )
    .await
    .expect("the sweep is not aborted by the guard");
    assert_eq!(report.purged, 2);
    assert!(s.get("channels_thread", &t).await.is_none());
    assert!(s.get("channels_message", &m).await.is_none());
}

/// Sets `created_at` of one row of `type_`.
async fn age(s: &TestSite, type_: &str, id: &str, at: &str) {
    let table = s.def(type_).table.clone();
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET created_at = ? WHERE id = ?"
    )))
    .bind(at)
    .bind(id)
    .execute(s.pool())
    .await
    .unwrap();
}

#[tokio::test]
async fn the_sweep_keeps_a_live_thread_and_purges_an_empty_old_one() {
    let s = site().await;
    const OLD: &str = "2000-01-01T00:00:00.000Z";
    // An old thread whose message is recent: it stays, and so does the message.
    let (live, recent) = seeded(&s).await;
    age(&s, "channels_thread", &live, OLD).await;
    // An old thread with no message left: it goes.
    let empty = s
        .run(SEALED_WRITE, sealed_create("channels_thread", thread()))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    age(&s, "channels_thread", &empty, OLD).await;
    // An old empty thread whose last send is recent: it stays.
    let mut data = thread();
    data["last_out_at"] = json!(karb_core::clock::to_db(chrono::Utc::now()));
    let active = s
        .run(SEALED_WRITE, sealed_create("channels_thread", data))
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    age(&s, "channels_thread", &active, OLD).await;

    let defs = vec![s.def("channels_thread"), s.def("channels_message")];
    let report = karb_core::retention::sweep(
        s.pool(),
        &defs,
        std::sync::Arc::new(karb_core::clock::SystemClock),
    )
    .await
    .expect("the sweep runs");
    assert_eq!(report.purged, 1);
    assert!(s.get("channels_thread", &live).await.is_some());
    assert!(s.get("channels_message", &recent).await.is_some());
    assert!(s.get("channels_thread", &active).await.is_some());
    assert!(s.get("channels_thread", &empty).await.is_none());
}
