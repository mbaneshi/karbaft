//! `crm.prospect.file` (the client loop, slice 1): a found business becomes
//! a deal with its site audit and a first message that waits for a person.
//! The same business twice is one deal; a business that was contacted, said
//! no or is in talks is never drafted again.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;

const TAG: &str = "first-contact";

async fn site() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام اول", "tag": TAG, "status": "approved",
               "body": "سلام {business}، {finding}. اگر بخواهید نمونه‌ای برایتان می‌سازیم."}),
    )
    .await
    .unwrap();
    s
}

fn found(n: u32) -> Value {
    json!({"name": format!("کلینیک {n}"), "category": "dental clinic", "city": "شیراز",
           "phone": format!("+98713230{n:04}"), "website": format!("https://clinic{n}.example.ir"),
           "source": "osm", "source_ref": format!("osm:node/{n}"),
           "collected_at": "2026-12-20T00:00:00.000Z",
           "usage_restrictions": "ODbL: attribution required"})
}

fn audit(https: bool, mobile: bool, booking: bool, contact: bool) -> Value {
    json!({"status": "ok", "https": https, "mobile": mobile, "booking": booking,
           "contact": contact, "checked_at": "2026-12-21T00:00:00.000Z"})
}

fn prospect(business: Value, audit: Value) -> Value {
    json!({"business": business, "audit": audit, "campaign": "scout:dental:shiraz",
           "asset_tag": TAG})
}

async fn file(s: &Site, input: Value) -> Value {
    s.run("crm.prospect.file", input).await.unwrap()
}

async fn count(s: &Site, table: &'static str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
        .fetch_one(s.pool())
        .await
        .unwrap()
}

async fn drafts(s: &Site) -> Vec<Value> {
    s.list("crm_outreach_draft").await
}

#[tokio::test]
async fn a_found_business_becomes_a_deal_with_its_audit_and_a_waiting_draft() {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    assert_eq!(out["outcome"], "filed");
    let biz = s
        .get("crm_business", out["business"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(biz["data"]["source_ref"], "osm:node/1");
    assert_eq!(biz["data"]["verification"], "unverified");
    assert_eq!(biz["data"]["score_reason"], "no_mobile,no_booking");
    assert_eq!(biz["data"]["score"], out["score"]);
    let opp = s
        .get("crm_opportunity", out["opportunity"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(opp["data"]["stage"], "discovered");
    assert_eq!(opp["data"]["source_campaign"], "scout:dental:shiraz");
    let audits = s.list("crm_site_audit").await;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0]["data"]["mobile"], false);

    // The first message waits, undecided, with the finding in plain words.
    let d = drafts(&s).await;
    assert_eq!(d.len(), 1);
    assert_eq!(d[0]["id"], out["draft"]["id"]);
    assert_eq!(d[0]["data"]["state"], "draft");
    assert_eq!(d[0]["data"]["channel"], "manual");
    let body = d[0]["data"]["body"].as_str().unwrap();
    assert!(body.contains("کلینیک 1") && body.contains("گوشی"), "{body}");
    assert!(!body.contains('{'));
    // Nothing is queued to be sent.
    assert!(s.outbox().await.is_empty());
}

#[tokio::test]
async fn the_score_follows_the_audit() {
    let s = site().await;
    let no_site = {
        let mut b = found(1);
        b["website"] = json!("");
        file(&s, prospect(b, Value::Null)).await
    };
    let weak = file(&s, prospect(found(2), audit(false, false, false, false))).await;
    let strong = file(&s, prospect(found(3), audit(true, true, true, true))).await;
    let down = file(
        &s,
        prospect(
            found(4),
            json!({"status": "error", "checked_at": "2026-12-21T00:00:00.000Z"}),
        ),
    )
    .await;
    let score = |v: &Value| v["score"].as_i64().unwrap();
    assert!(score(&no_site) > score(&weak) && score(&weak) > score(&strong));
    assert!(score(&down) > score(&strong));
    // A business whose site already does it all gets a deal and no message.
    assert_eq!(strong["outcome"], "filed");
    assert_eq!(strong["draft"]["skipped"], "low_score");
    assert_eq!(
        no_site["draft"]["id"].as_str().map(str::is_empty),
        Some(false)
    );
    assert_eq!(drafts(&s).await.len(), 3);
}

#[tokio::test]
async fn the_same_business_twice_is_one_deal_and_one_draft() {
    let s = site().await;
    let first = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let again = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    assert_eq!(again["outcome"], "updated");
    assert_eq!(again["business"], first["business"]);
    assert_eq!(again["opportunity"], first["opportunity"]);
    assert_eq!(again["draft"]["skipped"], "already_drafted");
    assert_eq!(count(&s, "crm_crm_business").await, 1);
    assert_eq!(count(&s, "crm_crm_opportunity").await, 1);
    assert_eq!(
        count(&s, "crm_crm_site_audit").await,
        1,
        "the same check is not stored twice"
    );
    assert_eq!(drafts(&s).await.len(), 1);

    // A later check is a new audit and a new score, still no second draft.
    let mut later = audit(true, true, false, true);
    later["checked_at"] = json!("2026-12-28T00:00:00.000Z");
    let third = file(&s, prospect(found(1), later)).await;
    assert_eq!(count(&s, "crm_crm_site_audit").await, 2);
    assert!(third["score"].as_i64() < first["score"].as_i64());
    assert_eq!(drafts(&s).await.len(), 1);
}

#[tokio::test]
async fn a_business_a_person_edited_keeps_the_persons_words() {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let id = out["business"].as_str().unwrap();
    let row = s.get("crm_business", id).await.unwrap();
    let mut data = row["data"].clone();
    data["name"] = json!("کلینیک دکتر نمونه");
    data["notes"] = json!("دوشنبه‌ها باز است");
    s.run(
        "crm_business.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let row = s.get("crm_business", id).await.unwrap();
    assert_eq!(row["data"]["name"], "کلینیک دکتر نمونه");
    assert_eq!(row["data"]["notes"], "دوشنبه‌ها باز است");
}

/// Files business `n`, lets `change` alter the site, removes the draft the
/// first filing made, and files it again: the second draft decision.
async fn second_decision<F, Fut>(n: u32, change: F) -> Value
where
    F: FnOnce(Site, Value) -> Fut,
    Fut: std::future::Future<Output = Site>,
{
    let s = site().await;
    let mut input = prospect(found(n), audit(true, false, false, true));
    input["asset_tag"] = json!("");
    let first = file(&s, input).await;
    assert_eq!(first["draft"]["skipped"], "no_message");
    let s = change(s, first).await;
    file(&s, prospect(found(n), audit(true, false, false, true))).await
}

#[tokio::test]
async fn a_business_that_said_no_or_was_contacted_is_never_drafted() {
    // Do not contact, on the business.
    let out = second_decision(1, |s, first| async move {
        let id = first["business"].as_str().unwrap().to_owned();
        let row = s.get("crm_business", &id).await.unwrap();
        let mut data = row["data"].clone();
        data["do_not_contact"] = json!(true);
        s.run(
            "crm_business.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap();
        s
    })
    .await;
    assert_eq!(out["draft"]["skipped"], "do_not_contact");

    // Do not contact, on one of its people.
    let out = second_decision(2, |s, first| async move {
        s.create(
            "crm_contact",
            json!({"business": first["business"], "name": "الف", "do_not_contact": true}),
        )
        .await
        .unwrap();
        s
    })
    .await;
    assert_eq!(out["draft"]["skipped"], "do_not_contact");

    // A message was already sent on the deal.
    let out = second_decision(3, |s, first| async move {
        s.create(
            "crm_activity",
            json!({"opportunity": first["opportunity"], "kind": "outreach_sent",
                   "occurred_at": "2026-12-21T00:00:00.000Z", "summary": "پیام فرستاده شد"}),
        )
        .await
        .unwrap();
        s
    })
    .await;
    assert_eq!(out["draft"]["skipped"], "already_contacted");

    // The deal moved on, or was lost.
    for (n, stage) in [(4, "meeting"), (5, "lost")] {
        let out = second_decision(n, |s, first| async move {
            let id = first["opportunity"].as_str().unwrap().to_owned();
            let row = s.get("crm_opportunity", &id).await.unwrap();
            let mut data = row["data"].clone();
            data["stage"] = json!(stage);
            data["lost_reason"] = json!("نخواست");
            s.run(
                "crm_opportunity.update",
                json!({"id": id, "data": data, "version": row["version"]}),
            )
            .await
            .unwrap();
            s
        })
        .await;
        assert_eq!(out["draft"]["skipped"], "already_in_talks", "{stage}");
    }

    // A person marked the business as not a fit.
    let out = second_decision(6, |s, first| async move {
        let id = first["business"].as_str().unwrap().to_owned();
        let row = s.get("crm_business", &id).await.unwrap();
        let mut data = row["data"].clone();
        data["verification"] = json!("rejected");
        s.run(
            "crm_business.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap();
        s
    })
    .await;
    assert_eq!(out["outcome"], "skipped");
    assert_eq!(out["reason"], "rejected");
}

#[tokio::test]
async fn a_rejected_draft_is_not_written_again() {
    let s = site().await;
    let first = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    s.run(
        "crm.outreach.reject",
        json!({"id": first["draft"]["id"], "reason": "نه"}),
    )
    .await
    .unwrap();
    let again = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    assert_eq!(again["draft"]["skipped"], "already_drafted");
    assert_eq!(drafts(&s).await.len(), 1);
}

#[tokio::test]
async fn a_possible_duplicate_is_left_for_a_person() {
    let s = site().await;
    file(&s, prospect(found(1), audit(true, false, false, true))).await;
    // Another source id, the same phone.
    let mut same_phone = found(2);
    same_phone["phone"] = found(1)["phone"].clone();
    // Another source id, the same site (with www).
    let mut same_site = found(3);
    same_site["website"] = json!("http://www.clinic1.example.ir/contact");
    // Another source id, the same name in the same city.
    let mut same_name = found(4);
    same_name["name"] = json!(" کلینیک 1 ");
    for b in [same_phone, same_site, same_name] {
        let out = file(&s, prospect(b, Value::Null)).await;
        assert_eq!(out["outcome"], "skipped");
        assert_eq!(out["reason"], "possible_duplicate");
        assert_eq!(out["like"], "osm:node/1");
    }
    assert_eq!(count(&s, "crm_crm_business").await, 1);
}

#[tokio::test]
async fn a_message_that_cannot_be_written_leaves_the_deal_and_says_why() {
    let s = site().await;
    let mut input = prospect(found(1), audit(true, false, false, true));
    input["asset_tag"] = json!("nope");
    let out = file(&s, input).await;
    assert_eq!(out["outcome"], "filed");
    assert_eq!(out["draft"]["refused"], "asset_missing");
    assert_eq!(count(&s, "crm_crm_opportunity").await, 1);
    assert!(drafts(&s).await.is_empty());

    let no_ref = {
        let mut b = found(2);
        b["source_ref"] = json!("");
        s.run("crm.prospect.file", prospect(b, Value::Null)).await
    };
    assert!(no_ref.is_err());
}

#[tokio::test]
async fn only_the_owner_or_the_system_files_a_prospect() {
    let s = site().await;
    let input = prospect(found(1), Value::Null);
    for actor in [s.agent(), s.visitor()] {
        let refused = s.run_as(&actor, "crm.prospect.file", input.clone()).await;
        assert!(refused.is_err());
    }
    assert_eq!(count(&s, "crm_crm_business").await, 0);
}

#[tokio::test]
async fn the_events_hold_no_phone_and_no_message_text() {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(before, '') || coalesce(after, '') FROM event_log
         WHERE entity_type IN ('crm_outreach_draft', 'crm_site_audit', 'crm_opportunity')",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(rows.len() >= 3);
    for row in rows {
        assert!(
            !row.contains("+98713230") && !row.contains("نمونه‌ای"),
            "{row}"
        );
    }
    assert!(out["draft"]["id"].is_string());
}

#[tokio::test]
async fn a_run_is_filed_as_a_batch_and_a_second_run_changes_nothing() {
    let s = site().await;
    let run = json!({"prospects": [
        prospect(found(1), audit(true, false, false, true)),
        prospect(found(2), audit(true, true, true, true)),
        prospect(found(1), audit(true, false, false, true)),
    ]});
    let out = s.run("crm.import", run.clone()).await.unwrap();
    assert_eq!(
        out,
        json!({"filed": 2, "updated": 1, "skipped": 0, "drafted": 1})
    );
    let again = s.run("crm.import", run).await.unwrap();
    assert_eq!(
        again,
        json!({"filed": 0, "updated": 3, "skipped": 0, "drafted": 0})
    );
    assert_eq!(drafts(&s).await.len(), 1);
    assert!(
        s.run_as(&s.agent(), "crm.import", json!({"prospects": []}))
            .await
            .is_err()
    );
}
