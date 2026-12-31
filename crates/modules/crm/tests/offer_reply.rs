//! The reply's key is the offer's number, as its data.
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, json, sqlx};
use karb_module_crm::{Crm, REPLY_SETUP};

/// A site with one offer that is ready; its number and its address.
async fn site() -> (Site, i64, String) {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let business = json!({"name": "کلینیک"});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "x"});
    let deal = s.create("crm_opportunity", deal).await.unwrap();
    let offer = json!({"opportunity": deal, "what_we_do": "a", "included": "b",
                       "price_rial": 1000, "valid_days": 14});
    let id = s.run("crm.offer.save", offer).await.unwrap()["id"].clone();
    let ready = s.run("crm.offer.ready", json!({"id": id})).await.unwrap();
    let path = ready["path"].as_str().unwrap().to_owned();
    (s, id.as_i64().unwrap(), path)
}

async fn press(s: &Site, page: &str) -> String {
    let visitor = Actor::visitor(vec!["crm_offer_reply:intake".to_owned()]);
    let input = json!({"data": {"page": page}});
    let out = s.run_as(&visitor, "crm_offer_reply.intake", input).await;
    out.unwrap()["id"].as_str().unwrap().to_owned()
}

/// Every reply: its key, its data, its version.
async fn replies(s: &Site) -> Vec<(String, String, i64)> {
    sqlx::query_as("SELECT search_key, data, version FROM crm_crm_offer_reply ORDER BY rowid")
        .fetch_all(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn a_press_leaves_the_offers_number_as_its_key() {
    let (s, offer, path) = site().await;
    let id = press(&s, &path).await;
    press(&s, &path).await;
    let all = replies(&s).await;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].0, format!("پیشنهاد {offer}"));
    // The key the kernel itself would give this data: saved again, it is the same.
    let row = s.get("crm_offer_reply", &id).await.unwrap();
    assert_eq!(
        row["data"],
        json!({"page": all[0].0, "offer": offer, "presses": 2})
    );
    let again = json!({"id": id, "version": row["version"], "data": row["data"]});
    s.run("crm_offer_reply.update", again).await.unwrap();
    assert_eq!(replies(&s).await[0].0, all[0].0);
}

#[tokio::test]
async fn an_earlier_versions_reply_gets_its_key_once_and_nothing_else_changes() {
    let (s, _, path) = site().await;
    let id = press(&s, &path).await;
    let right = replies(&s).await;
    let put = "INSERT INTO crm_crm_offer_reply
               (id, data, version, search_key, created_at, updated_at) VALUES (?, ?, 1, ?, '', '')";
    // Not a kept reply, or no record: left alone.
    for (id, data) in [
        ("a", r#"{"page":"/contact","offer":0,"presses":0}"#),
        ("b", r#"{"page":"پیشنهاد 7","offer":8,"presses":1}"#),
        ("c", "{}"),
        ("d", "null"),
        ("e", "{bad"),
    ] {
        let row = sqlx::query(put).bind(id).bind(data).bind("another key");
        row.execute(s.pool()).await.unwrap();
    }
    sqlx::query("UPDATE crm_crm_offer_reply SET search_key = 'another key' WHERE id = ?")
        .bind(&id)
        .execute(s.pool())
        .await
        .unwrap();
    let mut changed = Vec::new();
    for _ in 0..2 {
        let start = sqlx::raw_sql(REPLY_SETUP).execute(s.pool()).await;
        changed.push(start.unwrap().rows_affected());
    }
    assert_eq!(changed, [1, 0]);
    let after = replies(&s).await;
    assert_eq!(after[0], right[0]);
    assert!(after[1..].iter().all(|r| r.0 == "another key"), "{after:?}");
}

/// Found by its offer, counted on, and deleted, as before.
#[tokio::test]
async fn a_reply_is_still_found_and_undone() {
    let (s, offer, path) = site().await;
    let id = press(&s, &path).await;
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let event = json!({"entity_type": "crm_offer_reply", "entity_id": id,
                       "event": "crm_offer_reply.created", "at": "2026-12-20T09:00:00Z"});
    let out = s.run_as(&system, "crm.offer.follow_up", event).await;
    assert_eq!(out.unwrap()["tasked"], true);
    assert_eq!(s.list("crm_offer_reply").await[0]["data"]["offer"], offer);
    let row = json!({"id": id, "version": 1});
    s.run("crm_offer_reply.delete", row).await.unwrap();
    assert!(replies(&s).await.is_empty());
    // A press after that is a first one again.
    press(&s, &path).await;
    assert_eq!(s.list("crm_offer_reply").await[0]["data"]["presses"], 1);
}
