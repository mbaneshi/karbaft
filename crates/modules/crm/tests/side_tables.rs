//! The CRM's declared side tables: a new site gets them exactly as the
//! module's own DDL makes them, and a row goes with its record.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{json, sqlx};
use karb_module_crm::Crm;

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

async fn count(s: &Site, sql: &'static str, id: &str) -> i64 {
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_one(s.pool())
        .await
        .unwrap()
}

/// The declaration alone would make the table without its check.
#[tokio::test]
async fn a_new_site_keeps_the_check_of_the_notices_receivers() {
    let s = site().await;
    let put = |state: &'static str| {
        sqlx::query(
            "INSERT INTO crm_notice_to (notice_id, business_id, channel, state)
             VALUES ('n', ?1, 'sms', ?1)",
        )
        .bind(state)
        .execute(s.pool())
    };
    for state in ["waiting", "queued", "stopped", "left"] {
        put(state).await.unwrap();
    }
    assert!(put("sent").await.is_err());
}

#[tokio::test]
async fn a_draft_nobody_decided_is_deleted_by_hand_and_a_deal_takes_its_stages_along() {
    let s = site().await;
    let business = json!({"name": "کلینیک"});
    let business = s.create("crm_business", business).await.unwrap();
    let mut deals = Vec::new();
    for title in ["یک", "دو"] {
        let deal = json!({"business": business, "title": title});
        deals.push(s.create("crm_opportunity", deal).await.unwrap());
    }
    let draft = json!({"opportunity": deals[0], "asset_tag": "a-message", "body": "x"});
    let draft = s.create("crm_outreach_draft", draft).await.unwrap();
    let guard = "SELECT COUNT(*) FROM crm_outreach_draft_guard WHERE id = ?";
    assert_eq!(count(&s, guard, &draft).await, 1);
    let input = json!({"id": draft, "version": 1});
    s.run("crm_outreach_draft.delete", input).await.unwrap();
    assert_eq!(count(&s, guard, &draft).await, 0);

    let seen = "SELECT COUNT(*) FROM crm_stage_seen WHERE opportunity_id = ?";
    let change = "SELECT COUNT(*) FROM crm_stage_change WHERE opportunity_id = ?";
    let input = json!({"id": deals[0], "version": 1});
    s.run("crm_opportunity.delete", input).await.unwrap();
    for (deal, left) in [(&deals[0], 0), (&deals[1], 1)] {
        assert_eq!(count(&s, seen, deal).await, left);
        assert_eq!(count(&s, change, deal).await, left);
    }
}

/// The key comes from the screen: whatever it was allowed to be, it still is.
#[tokio::test]
async fn a_notice_takes_any_key_of_64_bytes_and_a_client_once() {
    let s = site().await;
    let settings = json!({"optout_line": "لغو ۱۱"});
    s.run("crm.outreach.settings_set", settings).await.unwrap();
    let business = json!({"name": "کلینیک", "phone": "09120000001"});
    let business = s.create("crm_business", business).await.unwrap();
    // Two paid deals of one client.
    for title in ["یک", "دو"] {
        let deal = json!({"business": business, "title": title, "stage": "active"});
        s.create("crm_opportunity", deal).await.unwrap();
    }
    let of = |key: &str| json!({"key": key, "body": "سلام", "businesses": [business, business], "confirmed": 5});
    let longest = "k".repeat(64);
    let keys = ["a key", "کلید", longest.as_str()];
    for key in keys {
        for _ in 0..2 {
            let out = s.run("crm.notice.send", of(key)).await.unwrap();
            assert_eq!(out["accepted"], 1, "{key}: {out}");
        }
        let rows = "SELECT COUNT(*) FROM crm_notice_to WHERE notice_id = ?
                    AND channel = 'sms' AND state = 'waiting' AND why IS NULL";
        assert_eq!(count(&s, rows, key).await, 1, "{key}");
    }
    for key in ["", &"k".repeat(65)] {
        assert!(s.run("crm.notice.send", of(key)).await.is_err());
    }
}

/// The pin of a draft's deal goes with the draft, and no other one's does.
#[tokio::test]
async fn a_deleted_draft_takes_the_pin_of_its_deal_along() {
    let s = site().await;
    let business = json!({"name": "کلینیک"});
    let business = s.create("crm_business", business).await.unwrap();
    let deal = json!({"business": business, "title": "یک"});
    let deal = s.create("crm_opportunity", deal).await.unwrap();
    let mut drafts = Vec::new();
    for _ in 0..2 {
        let draft = json!({"opportunity": deal, "asset_tag": "a-message", "body": "x"});
        let draft = s.create("crm_outreach_draft", draft).await.unwrap();
        sqlx::query(
            "INSERT INTO crm_outreach_followup_opportunity (id, opportunity) VALUES (?, ?)",
        )
        .bind(&draft)
        .bind(&deal)
        .execute(s.pool())
        .await
        .unwrap();
        drafts.push(draft);
    }
    let pin = "SELECT COUNT(*) FROM crm_outreach_followup_opportunity WHERE id = ?";
    // Refused, for its version: nothing goes.
    let input = json!({"id": drafts[0], "version": 7});
    assert!(s.run("crm_outreach_draft.delete", input).await.is_err());
    assert_eq!(count(&s, pin, &drafts[0]).await, 1);
    // A pinned draft is a marked one: the generic way keeps it, the module's own removes it.
    let input = json!({"id": drafts[0], "version": 1});
    assert!(s.run("crm_outreach_draft.delete", input).await.is_err());
    assert_eq!(count(&s, pin, &drafts[0]).await, 1);
    let input = json!({"id": drafts[0]});
    s.run("crm.outreach.erase", input).await.unwrap();
    assert_eq!(count(&s, pin, &drafts[0]).await, 0);
    assert_eq!(count(&s, pin, &drafts[1]).await, 1);
}

/// One reminder for the offer it names: the time is written on its row alone,
/// and a second one is refused.
#[tokio::test]
async fn a_reminder_is_noted_on_its_own_offer_and_goes_out_once() {
    let s = site().await;
    let settings = json!({"optout_line": "لغو ۱۱"});
    s.run("crm.outreach.settings_set", settings).await.unwrap();
    for (offer, phone) in [(1, "09120000001"), (2, "09120000002")] {
        let business = json!({"name": "کلینیک", "phone": phone});
        let business = s.create("crm_business", business).await.unwrap();
        let deal = json!({"business": business, "title": "x", "stage": "proposal"});
        let deal = s.create("crm_opportunity", deal).await.unwrap();
        sqlx::query(
            "INSERT INTO crm_offer (id, opportunity_id, business_id, state, token, what_we_do,
                 included, not_included, price_rial, payment_terms, valid_days, valid_until, sent_at)
             VALUES (?1, ?2, ?3, 'ready', ?1, '', '', '', 1, '', 30, '2026-12-30',
                 '2026-12-10T00:00:00.000Z')",
        )
        .bind(offer)
        .bind(&deal)
        .bind(&business)
        .execute(s.pool())
        .await
        .unwrap();
        sqlx::query("INSERT INTO crm_offer_seen (offer, opened_at) VALUES (?, ?)")
            .bind(offer)
            .bind("2026-12-11T00:00:00.000Z")
            .execute(s.pool())
            .await
            .unwrap();
    }
    // Half past twelve in Tehran.
    let now = "2026-12-20T09:00:00Z".parse().unwrap();
    let nudge = || {
        let input = json!({"id": 1, "body": karb_module_crm::NUDGE_TEXT});
        s.run_at(s.owner(), "crm.offer.nudge", input, now)
    };
    assert_eq!(nudge().await.unwrap()["queued"], true);
    assert!(nudge().await.is_err(), "a second reminder");
    let rows: Vec<(i64, String, Option<String>)> =
        sqlx::query_as("SELECT offer, opened_at, nudged_at FROM crm_offer_seen ORDER BY offer")
            .fetch_all(s.pool())
            .await
            .unwrap();
    let opened = "2026-12-11T00:00:00.000Z".to_owned();
    let at = Some("2026-12-20T09:00:00.000Z".to_owned());
    assert_eq!(rows, [(1, opened.clone(), at), (2, opened, None)]);
    assert_eq!(s.outbox().await.len(), 1);
}
