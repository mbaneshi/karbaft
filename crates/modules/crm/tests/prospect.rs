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

/// A time `days` before now, as the finder writes it.
fn ago(days: i64) -> String {
    // One "now" for the run: the same look must read as the same look.
    static NOW: std::sync::LazyLock<chrono::DateTime<chrono::Utc>> =
        std::sync::LazyLock::new(chrono::Utc::now);
    (*NOW - chrono::Duration::days(days))
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

fn audit(https: bool, mobile: bool, booking: bool, contact: bool) -> Value {
    json!({"status": "ok", "https": https, "mobile": mobile, "booking": booking,
           "contact": contact, "checked_at": ago(1)})
}

fn prospect(business: Value, audit: Value) -> Value {
    json!({"business": business, "audit": audit, "campaign": "scout:dental:shiraz",
           "asset_tag": TAG})
}

async fn file(s: &Site, input: Value) -> Value {
    s.run("crm.prospect.file", input).await.unwrap()
}

/// A person edits some fields of a business.
async fn edit(s: &Site, id: &str, fields: Value) {
    let row = s.get("crm_business", id).await.unwrap();
    let mut data = row["data"].clone();
    for (k, v) in fields.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.run(
        "crm_business.update",
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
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
            json!({"status": "error", "https": false, "mobile": false, "booking": false,
                   "contact": false, "checked_at": ago(1)}),
        ),
    )
    .await;
    let score = |v: &Value| v["score"].as_i64().unwrap();
    assert!(score(&no_site) > score(&weak) && score(&weak) > score(&strong));
    // A look that failed says nothing about the site.
    assert_eq!(down["score"], Value::Null);
    assert_eq!(down["draft"]["skipped"], "not_audited");
    // A business whose site already does it all gets a deal and no message.
    assert_eq!(strong["outcome"], "filed");
    assert_eq!(strong["draft"]["skipped"], "low_score");
    assert_eq!(
        no_site["draft"]["id"].as_str().map(str::is_empty),
        Some(false)
    );
    assert_eq!(drafts(&s).await.len(), 2);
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
    later["checked_at"] = json!(ago(0));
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

/// A run's answer with nothing to report but these counts.
fn counts(filed: u32, updated: u32, drafted: u32) -> Value {
    json!({"filed": filed, "updated": updated, "skipped": 0, "drafted": drafted,
           "mobiles_dropped": 0, "failed": [], "possible_duplicates": [], "refused": []})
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
    assert_eq!(out, counts(2, 1, 1));
    let again = s.run("crm.import", run).await.unwrap();
    assert_eq!(again, counts(0, 3, 0));
    assert_eq!(drafts(&s).await.len(), 1);
    assert!(
        s.run_as(&s.agent(), "crm.import", json!({"prospects": []}))
            .await
            .is_err()
    );
}

fn plan() -> Value {
    json!({"observed_problems": "سایت روی گوشی به‌هم می‌ریزد و نوبت آنلاین ندارد",
           "recommended_solution": "سایت تازه با نوبت‌دهی آنلاین",
           "effort_days": 5, "estimated_value_rial": 450_000_000_i64,
           "priority": "high", "next_action": "تماس با مدیر کلینیک",
           "next_follow_up": "2026-12-24T08:00:00.000Z", "owner": "mehdi"})
}

#[tokio::test]
async fn a_qualified_prospect_carries_its_plan_onto_the_deal() {
    let s = site().await;
    let mut b = found(40);
    b["verified_at"] = json!("2026-12-22T09:00:00.000Z");
    let mut input = prospect(b, audit(true, false, false, true));
    input["plan"] = plan();
    let out = file(&s, input).await;
    assert_eq!(out["outcome"], "filed");

    let biz = s
        .get("crm_business", out["business"].as_str().unwrap())
        .await
        .unwrap();
    // The file says when a person checked it at its source.
    assert_eq!(biz["data"]["verified_at"], "2026-12-22T09:00:00.000Z");
    assert_eq!(biz["data"]["verification"], "verified");
    assert_eq!(biz["data"]["category"], "dental clinic");
    assert_eq!(biz["data"]["city"], "شیراز");

    let opp = s
        .get("crm_opportunity", out["opportunity"].as_str().unwrap())
        .await
        .unwrap();
    let d = &opp["data"];
    // Checked by a person and with a solution written down: qualified.
    assert_eq!(d["stage"], "qualified");
    assert_eq!(d["observed_problems"], plan()["observed_problems"]);
    assert_eq!(d["recommended_solution"], plan()["recommended_solution"]);
    assert_eq!(d["effort_days"], 5);
    assert_eq!(d["estimated_value_rial"], 450_000_000_i64);
    assert_eq!(d["priority"], "high");
    assert_eq!(d["next_action"], plan()["next_action"]);
    assert_eq!(d["next_follow_up"], "2026-12-24T08:00:00.000Z");
    assert_eq!(d["owner"], "mehdi");
}

#[tokio::test]
async fn a_prospect_without_a_plan_files_as_before() {
    let s = site().await;
    let out = file(&s, prospect(found(41), audit(true, true, false, true))).await;
    let opp = s
        .get("crm_opportunity", out["opportunity"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(opp["data"]["priority"], "normal");
    assert_eq!(opp["data"]["owner"], "");
    assert_eq!(opp["data"]["effort_days"], Value::Null);
    let biz = s
        .get("crm_business", out["business"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(biz["data"]["verified_at"], Value::Null);
    assert_eq!(biz["data"]["verification"], "unverified");
}

#[tokio::test]
async fn a_second_file_fills_what_is_empty_and_keeps_a_persons_words() {
    let s = site().await;
    let first = file(&s, prospect(found(42), audit(true, false, false, true))).await;
    let id = first["opportunity"].as_str().unwrap();
    // A person writes the next action and takes the deal.
    let opp = s.get("crm_opportunity", id).await.unwrap();
    let mut data = opp["data"].clone();
    data["next_action"] = json!("خودم سر می‌زنم");
    data["owner"] = json!("sara");
    s.run(
        "crm_opportunity.update",
        json!({"id": id, "data": data, "version": opp["version"]}),
    )
    .await
    .unwrap();

    let mut again = prospect(found(42), audit(true, false, false, true));
    again["plan"] = plan();
    let out = file(&s, again).await;
    assert_eq!(out["opportunity"], first["opportunity"]);
    let d = s.get("crm_opportunity", id).await.unwrap()["data"].clone();
    assert_eq!(d["next_action"], "خودم سر می‌زنم");
    assert_eq!(d["owner"], "sara");
    // What nobody had written is filled from the file.
    assert_eq!(d["recommended_solution"], plan()["recommended_solution"]);
    assert_eq!(d["effort_days"], 5);
    assert_eq!(d["priority"], "high");
    assert_eq!(count(&s, "crm_crm_opportunity").await, 1);
}

#[tokio::test]
async fn a_plan_out_of_bounds_files_nothing() {
    let s = site().await;
    let mut input = prospect(found(43), audit(true, false, false, true));
    input["plan"] = json!({"effort_days": 9000});
    assert!(s.run("crm.prospect.file", input).await.is_err());
    assert_eq!(count(&s, "crm_crm_business").await, 0);
}

#[tokio::test]
async fn a_prospect_is_qualified_only_when_checked_and_given_a_solution() {
    let s = site().await;
    // A plan with no verification date.
    let mut a = prospect(found(44), audit(true, false, false, true));
    a["plan"] = plan();
    // A verification date with no recommended solution.
    let mut b = found(45);
    b["verified_at"] = json!("2026-12-22T09:00:00.000Z");
    let mut b = prospect(b, audit(true, false, false, true));
    b["plan"] = json!({"priority": "high"});
    for input in [a, b] {
        let out = file(&s, input).await;
        let opp = s
            .get("crm_opportunity", out["opportunity"].as_str().unwrap())
            .await
            .unwrap();
        assert_eq!(opp["data"]["stage"], "discovered");
        // Either way it is still open to the finder: the first message waits.
        assert_eq!(out["draft"]["id"].as_str().map(str::is_empty), Some(false));
    }
}

// ---------------------------------------------------------------- guarantees

#[tokio::test]
async fn one_first_message_per_business_even_after_the_draft_is_erased() {
    let s = site().await;
    let input = prospect(found(1), audit(true, false, false, true));
    let out = file(&s, input.clone()).await;
    assert!(out["draft"]["id"].is_string());
    sqlx::query("DELETE FROM crm_crm_outreach_draft")
        .execute(s.pool())
        .await
        .unwrap();
    let again = file(&s, input).await;
    assert_eq!(again["draft"]["skipped"], "already_drafted");
    assert!(drafts(&s).await.is_empty());
}

#[tokio::test]
async fn a_look_that_failed_gives_no_score_and_no_message() {
    let s = site().await;
    let mut failed = audit(false, false, false, false);
    failed["status"] = json!("error");
    let out = file(&s, prospect(found(1), failed)).await;
    assert_eq!(out["score"], Value::Null);
    assert_eq!(out["draft"]["skipped"], "not_audited");
    assert_eq!(count(&s, "crm_crm_site_audit").await, 0);
}

#[tokio::test]
async fn a_persons_score_and_reason_are_left_alone() {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let id = out["business"].as_str().unwrap().to_owned();
    edit(&s, &id, json!({"score": 5})).await;
    let again = file(&s, prospect(found(1), audit(false, false, false, false))).await;
    assert_eq!(again["score"], 5);
    assert_eq!(
        s.get("crm_business", &id).await.unwrap()["data"]["score"],
        5
    );
}

#[tokio::test]
async fn a_website_a_person_added_wins_over_a_listing_without_one() {
    let s = site().await;
    let mut listed = found(1);
    listed["website"] = json!("");
    let mut input = json!({"business": listed, "campaign": "c"});
    let out = file(&s, input.clone()).await;
    let id = out["business"].as_str().unwrap().to_owned();
    sqlx::query("DELETE FROM crm_crm_outreach_draft")
        .execute(s.pool())
        .await
        .unwrap();
    edit(&s, &id, json!({"website": "https://own.example.ir"})).await;
    input["asset_tag"] = json!(TAG);
    let again = file(&s, input).await;
    assert_eq!(again["draft"]["skipped"], "not_audited");
}

#[tokio::test]
async fn one_bad_record_leaves_the_rest_of_the_run() {
    let s = site().await;
    let good = |n| prospect(found(n), audit(true, false, false, true));
    let mut nameless = good(2);
    nameless["business"]["name"] = json!("");
    let mut unreadable = good(3);
    unreadable["plan"] = json!({"effort_days": "a week"});
    let mut twin = good(5);
    twin["business"]["phone"] = found(1)["phone"].clone();
    let out = s
        .run(
            "crm.import",
            json!({"prospects": [good(1), nameless, unreadable, good(4), twin]}),
        )
        .await
        .unwrap();
    assert_eq!(out["filed"], 2);
    assert_eq!(
        out["failed"],
        json!([{"source_ref": "osm:node/2", "code": "invalid"},
               {"source_ref": "osm:node/3", "code": "unreadable"}])
    );
    assert_eq!(
        out["possible_duplicates"],
        json!([{"source_ref": "osm:node/5", "like": "osm:node/1"}])
    );
}

#[tokio::test]
async fn a_mobile_number_is_not_kept_and_a_bad_check_time_verifies_nothing() {
    let s = site().await;
    let mut b = found(1);
    b["phone"] = json!("+98 71 3230 0001; 0917 000 0000");
    b["verified_at"] = json!("yes");
    let out = file(&s, prospect(b, audit(true, false, false, true))).await;
    assert_eq!(out["mobile_dropped"], true);
    let biz = s
        .get("crm_business", out["business"].as_str().unwrap())
        .await
        .unwrap();
    assert_eq!(biz["data"]["phone"], "+98 71 3230 0001");
    assert_eq!(biz["data"]["verification"], "unverified");
}

#[tokio::test]
async fn two_pages_on_a_shared_host_are_two_businesses_and_neither_is_looked_at() {
    let s = site().await;
    for n in [1, 2] {
        let mut b = found(n);
        b["website"] = json!(format!("https://instagram.com/clinic{n}"));
        let out = file(&s, prospect(b, audit(true, false, false, true))).await;
        assert_eq!(out["outcome"], "filed");
        assert_eq!(out["draft"]["skipped"], "not_audited");
    }
}

#[tokio::test]
async fn not_checked_means_no_score_and_no_message() {
    let s = site().await;
    let weak = || audit(false, false, false, false);
    let mut below = found(1);
    below["website"] = json!("https://clinic1.example.ir/fa/about");
    let mut query = found(2);
    query["website"] = json!("https://clinic2.example.ir/?page=1");
    let mut no_site = audit(false, false, false, false);
    no_site["status"] = json!("no_site");
    for (business, look) in [(below, weak()), (query, weak()), (found(3), no_site)] {
        let out = file(&s, prospect(business, look)).await;
        assert_eq!(out["score"], Value::Null);
        assert_eq!(out["draft"]["skipped"], "not_audited");
    }
    assert!(drafts(&s).await.is_empty());
}

#[tokio::test]
async fn an_audit_with_a_missing_or_unknown_field_files_nothing() {
    let s = site().await;
    let mut missing = audit(true, true, true, true);
    missing.as_object_mut().unwrap().remove("mobile");
    let mut misspelt = audit(true, true, true, true);
    misspelt["moblie"] = json!(true);
    let out = s
        .run(
            "crm.import",
            json!({"prospects": [prospect(found(1), missing), prospect(found(2), misspelt)]}),
        )
        .await
        .unwrap();
    assert_eq!(out["filed"], 0);
    assert_eq!(out["failed"].as_array().unwrap().len(), 2);
    assert_eq!(count(&s, "crm_crm_business").await, 0);
}

#[tokio::test]
async fn an_old_look_is_not_a_look() {
    let s = site().await;
    let mut old = audit(true, false, false, true);
    old["checked_at"] = json!(ago(31));
    let out = file(&s, prospect(found(1), old)).await;
    assert_eq!(out["score"], Value::Null);
    assert_eq!(out["draft"]["skipped"], "not_audited");
    assert!(drafts(&s).await.is_empty());
}

/// Files business 1, lets a person change `fields` on it, and checks the
/// waiting draft again.
async fn check_after(fields: Value) -> Value {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    edit(&s, out["business"].as_str().unwrap(), fields).await;
    // At midday in Tehran, so the quiet hours have no say.
    let midday = chrono::Utc::now()
        .date_naive()
        .and_hms_opt(8, 30, 0)
        .unwrap()
        .and_utc();
    let owner = s.owner();
    s.run_at(
        owner,
        "crm.outreach.check",
        json!({"id": out["draft"]["id"]}),
        midday,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn a_waiting_draft_is_checked_again_after_an_edit() {
    let same = check_after(json!({"notes": "x"})).await;
    assert_eq!(same["ok"], true, "{same}");
    assert_eq!(same["site"], "https://clinic1.example.ir");
    for (fields, code) in [
        (
            json!({"website": "https://other.example.ir"}),
            "site_changed",
        ),
        (json!({"website": ""}), "site_changed"),
        (json!({"verification": "rejected"}), "business_rejected"),
    ] {
        assert_eq!(check_after(fields).await["code"], code);
    }
}

#[tokio::test]
async fn a_finding_that_no_longer_holds_or_grew_old_is_not_approved() {
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let draft = json!({"id": out["draft"]["id"]});
    // A later look finds the site fit for phones.
    let mut later = audit(true, true, false, true);
    later["checked_at"] = json!(ago(0));
    file(&s, prospect(found(1), later)).await;
    let now = s.run("crm.outreach.check", draft.clone()).await.unwrap();
    assert_eq!(now["code"], "finding_changed");
    let approved = s
        .run(
            "crm.outreach.approve",
            json!({"id": out["draft"]["id"], "version": now["version"]}),
        )
        .await
        .unwrap();
    assert_eq!(approved["refused"], "finding_changed");

    // A month later the look itself says nothing.
    let s = site().await;
    let out = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    let later = chrono::Utc::now() + chrono::Duration::days(40);
    let owner = s.owner();
    let now = s
        .run_at(
            owner,
            "crm.outreach.check",
            json!({"id": out["draft"]["id"]}),
            later,
        )
        .await
        .unwrap();
    assert_eq!(now["code"], "look_stale");
}

#[tokio::test]
async fn a_website_a_person_cleared_does_not_come_back() {
    let s = site().await;
    let mut input = prospect(found(1), audit(true, false, false, true));
    input["asset_tag"] = json!("");
    let first = file(&s, input).await;
    let id = first["business"].as_str().unwrap();
    edit(&s, id, json!({"website": ""})).await;
    let again = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    assert_eq!(again["score"], Value::Null);
    assert_eq!(again["draft"]["skipped"], "not_audited");
    let row = s.get("crm_business", id).await.unwrap();
    assert_eq!(row["data"]["website"], "");
}

#[tokio::test]
async fn deleting_the_deal_does_not_let_the_business_be_drafted_again() {
    let s = site().await;
    let first = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    s.run("crm.outreach.erase", json!({"id": first["draft"]["id"]}))
        .await
        .unwrap();
    // A person clears the deal's history, then the deal.
    for note in s.list("crm_activity").await {
        s.run(
            "crm_activity.delete",
            json!({"id": note["id"], "version": note["version"]}),
        )
        .await
        .unwrap();
    }
    let id = first["opportunity"].as_str().unwrap();
    let row = s.get("crm_opportunity", id).await.unwrap();
    s.run(
        "crm_opportunity.delete",
        json!({"id": id, "version": row["version"]}),
    )
    .await
    .unwrap();
    let again = file(&s, prospect(found(1), audit(true, false, false, true))).await;
    assert_eq!(again["draft"]["skipped"], "already_drafted");
    assert!(drafts(&s).await.is_empty());
}

async fn step(s: &Site, id: &str, step: &str, reason: &str) -> Value {
    s.run(
        "crm.next_step.set",
        json!({"opportunity": id, "step": step, "reason": reason}),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn filing_never_chooses_the_next_step() {
    let s = site().await;
    file(&s, prospect(found(1), audit(false, false, false, false))).await;
    let deal = s.list("crm_opportunity").await.remove(0);
    assert_eq!(deal["data"]["next_step"], "none");
    assert_eq!(deal["data"]["next_step_reason"], "");
}

#[tokio::test]
async fn not_suitable_needs_a_reason_and_can_be_taken_back() {
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let id = s.list("crm_opportunity").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let verification =
        || async { s.list("crm_business").await.remove(0)["data"]["verification"].clone() };

    let out = step(&s, &id, "not_suitable", "  ").await;
    assert_eq!(out["refused"], "reason_missing");
    assert_eq!(verification().await, "unverified");

    step(&s, &id, "not_suitable", "تعطیل شده").await;
    assert_eq!(verification().await, "rejected");
    let again = file(&s, prospect(found(1), Value::Null)).await;
    assert_eq!(again["reason"], "rejected");

    step(&s, &id, "look_at_site", "").await;
    assert_eq!(verification().await, "unverified");
    let deal = s.list("crm_opportunity").await.remove(0);
    assert_eq!(deal["data"]["next_step_reason"], "");
}

#[tokio::test]
async fn a_step_does_not_undo_a_rejection_made_elsewhere() {
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let id = s.list("crm_opportunity").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let business = s.list("crm_business").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    edit(&s, &business, json!({"verification": "rejected"})).await;
    step(&s, &id, "complete_number", "").await;
    assert_eq!(
        s.list("crm_business").await.remove(0)["data"]["verification"],
        "rejected"
    );
}

#[tokio::test]
async fn only_a_person_chooses_the_next_step() {
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let id = s.list("crm_opportunity").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    for actor in [s.agent(), s.visitor()] {
        let input = json!({"opportunity": id, "step": "prepare_sample"});
        assert!(s.run_as(&actor, "crm.next_step.set", input).await.is_err());
    }
}

const FIRST: &str = "سلام {business}.\nدیدیم که {finding}.\nنمونهٔ کار: {sample}\nبا احترام";

/// A found business without the client loop's draft, marked suitable.
async fn suitable() -> (Site, String, String) {
    let s = Site::new(vec![Box::new(Crm)]).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام اول دندان‌پزشکی", "tag": "first-dental-clinic", "body": FIRST}),
    )
    .await
    .unwrap();
    let mut input = prospect(found(1), audit(true, false, true, true));
    input["asset_tag"] = json!("");
    input["audit"]["checked_at"] = json!(ago(1));
    file(&s, input).await;
    let deal = s.list("crm_opportunity").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let business = s.list("crm_business").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    step(&s, &deal, "look_at_site", "").await;
    (s, deal, business)
}

async fn prepare(s: &Site, deal: &str) -> Value {
    s.run("crm.first_contact.prepare", json!({"opportunity": deal}))
        .await
        .unwrap()
}

fn sent(deal: &str, way: &str) -> Value {
    json!({"opportunity": deal, "way": way, "text": "سلام، متن خودم",
           "follow_up": "2099-01-01T05:30:00Z"})
}

#[tokio::test]
async fn the_text_is_filled_from_the_record() {
    let (s, deal, _) = suitable().await;
    let text = prepare(&s, &deal).await["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(text.starts_with("سلام کلینیک 1."), "{text}");
    assert!(text.contains("روی گوشی"));
    // No sample is listed, so its line is left out.
    assert!(!text.contains("نمونهٔ کار"));
    s.create(
        "crm_growth_asset",
        json!({"kind": "landing", "title": "نمونه", "tag": "sample-dental-clinic", "body": "https://sample.example"}),
    )
    .await
    .unwrap();
    let text = prepare(&s, &deal).await["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(text.contains("نمونهٔ کار: https://sample.example"));
}

#[tokio::test]
async fn saying_it_was_sent_writes_it_down_and_sends_nothing() {
    let (s, deal, _) = suitable().await;
    let outbox = count(&s, "outbox").await;
    s.run("crm.first_contact.sent", sent(&deal, "bale"))
        .await
        .unwrap();

    let note = s.list("crm_activity").await.remove(0)["data"].clone();
    assert_eq!(note["kind"], "message");
    let summary = note["summary"].as_str().unwrap();
    assert!(summary.starts_with("با بله، توسط ") && summary.ends_with("\nسلام، متن خودم"));
    let data = s.list("crm_opportunity").await.remove(0)["data"].clone();
    assert_eq!(data["next_step"], "follow_up");
    assert_eq!(data["next_follow_up"], "2099-01-01T05:30:00.000Z");
    assert_eq!(data["stage"], "contacted");
    assert_eq!(count(&s, "outbox").await, outbox);
    assert!(drafts(&s).await.is_empty());
    // Once: the box is gone and a second record is refused.
    assert_eq!(prepare(&s, &deal).await["refused"], "already_contacted");
    let again = s
        .run("crm.first_contact.sent", sent(&deal, "sms"))
        .await
        .unwrap();
    assert_eq!(again["refused"], "already_contacted");
}

#[tokio::test]
async fn no_second_message_is_drafted_when_the_day_comes() {
    let (s, deal, _) = suitable().await;
    s.run("crm.first_contact.sent", sent(&deal, "phone"))
        .await
        .unwrap();
    s.run(
        "crm.outreach.settings_set",
        json!({"pulse_enabled": true, "followup_asset_tag": "first-dental-clinic"}),
    )
    .await
    .unwrap();
    let row = s.list("crm_opportunity").await.remove(0);
    let mut data = row["data"].clone();
    data["next_follow_up"] = json!(ago(2));
    s.run(
        "crm_opportunity.update",
        json!({"id": deal, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    let outbox = count(&s, "outbox").await;
    let system = karb_core::sdk::Actor {
        perms: vec!["crm:system".into()],
        ..karb_core::sdk::Actor::system()
    };
    let pulse = s.run_as(&system, "crm.pulse.run", json!({})).await.unwrap();
    assert_eq!(pulse["ran"], true, "{pulse}");
    assert_eq!(pulse["drafted"], 0, "{pulse}");
    assert!(drafts(&s).await.is_empty());
    assert_eq!(count(&s, "outbox").await, outbox);
}

#[tokio::test]
async fn a_business_that_said_no_has_no_box() {
    let (s, deal, business) = suitable().await;
    edit(&s, &business, json!({"do_not_contact": true})).await;
    assert_eq!(prepare(&s, &deal).await["refused"], "do_not_contact");
    let out = s
        .run("crm.first_contact.sent", sent(&deal, "phone"))
        .await
        .unwrap();
    assert_eq!(out["refused"], "do_not_contact");
    assert_eq!(count(&s, "crm_crm_activity").await, 0);

    let (s, deal, _) = suitable().await;
    step(&s, &deal, "not_suitable", "تعطیل شده").await;
    assert_eq!(prepare(&s, &deal).await["refused"], "business_rejected");
}

#[tokio::test]
async fn only_a_person_prepares_or_records_a_first_contact() {
    let (s, deal, _) = suitable().await;
    for actor in [s.agent(), s.visitor()] {
        for (name, input) in [
            ("crm.first_contact.prepare", json!({"opportunity": deal})),
            ("crm.first_contact.sent", sent(&deal, "phone")),
        ] {
            assert!(s.run_as(&actor, name, input).await.is_err(), "{name}");
        }
    }
}

#[tokio::test]
async fn an_update_never_files_a_business_the_site_does_not_have() {
    let s = site().await;
    let mut input = prospect(found(1), Value::Null);
    input["update_only"] = json!(true);
    let out = file(&s, input.clone()).await;
    assert_eq!(out["reason"], "gone");
    assert_eq!(count(&s, "crm_crm_business").await, 0);
    input["update_only"] = json!(false);
    file(&s, input.clone()).await;
    input["update_only"] = json!(true);
    assert_eq!(file(&s, input).await["outcome"], "updated");
}

async fn first_deal(s: &Site) -> (String, String) {
    let deal = s.list("crm_opportunity").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let business = s.list("crm_business").await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    (deal, business)
}

async fn verification(s: &Site) -> Value {
    s.list("crm_business").await.remove(0)["data"]["verification"].clone()
}

#[tokio::test]
async fn taking_back_undoes_only_its_own_rejection() {
    // Rejected by someone before the deal was judged.
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let (deal, business) = first_deal(&s).await;
    edit(&s, &business, json!({"verification": "rejected"})).await;
    step(&s, &deal, "not_suitable", "تعطیل").await;
    step(&s, &deal, "look_at_site", "").await;
    assert_eq!(verification(&s).await, "rejected");

    // Taken back by hand and rejected again by hand: no longer the deal's.
    edit(&s, &business, json!({"verification": "unverified"})).await;
    step(&s, &deal, "not_suitable", "تعطیل").await;
    edit(&s, &business, json!({"verification": "unverified"})).await;
    edit(&s, &business, json!({"verification": "rejected"})).await;
    step(&s, &deal, "look_at_site", "").await;
    assert_eq!(verification(&s).await, "rejected");
}

#[tokio::test]
async fn a_business_with_two_unsuitable_deals_stays_rejected_until_both_are_taken_back() {
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let (first, business) = first_deal(&s).await;
    let second = s
        .create(
            "crm_opportunity",
            json!({"business": business, "title": "دوم"}),
        )
        .await
        .unwrap();
    step(&s, &first, "not_suitable", "تعطیل").await;
    step(&s, &second, "not_suitable", "تعطیل").await;
    step(&s, &first, "look_at_site", "").await;
    assert_eq!(verification(&s).await, "rejected");
    step(&s, &second, "look_at_site", "").await;
    assert_eq!(verification(&s).await, "unverified");
}

#[tokio::test]
async fn not_suitable_stops_what_is_waiting() {
    let s = site().await;
    file(&s, prospect(found(1), audit(false, false, false, false))).await;
    let (deal, _) = first_deal(&s).await;
    let draft = drafts(&s).await.remove(0)["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let row = s.get("crm_opportunity", &deal).await.unwrap();
    let mut data = row["data"].clone();
    data["next_follow_up"] = json!("2099-01-01T05:30:00.000Z");
    s.run(
        "crm_opportunity.update",
        json!({"id": deal, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();

    step(&s, &deal, "not_suitable", "تعطیل").await;
    let data = s.get("crm_opportunity", &deal).await.unwrap()["data"].clone();
    assert_eq!(data["next_follow_up"], Value::Null);
    assert_eq!(drafts(&s).await.remove(0)["data"]["state"], "rejected");
    let out = s
        .run("crm.outreach.approve", json!({"id": draft, "version": 2}))
        .await
        .unwrap();
    assert!(out["refused"].is_string(), "{out}");
}

#[tokio::test]
async fn a_rejected_business_is_neither_approved_nor_marked_sent() {
    let s = site().await;
    file(&s, prospect(found(1), audit(false, false, false, false))).await;
    let (_, business) = first_deal(&s).await;
    let draft = drafts(&s).await.remove(0);
    edit(&s, &business, json!({"verification": "rejected"})).await;
    let out = s
        .run(
            "crm.outreach.approve",
            json!({"id": draft["id"], "version": draft["version"]}),
        )
        .await
        .unwrap();
    assert_eq!(out["refused"], "business_rejected", "{out}");
}

#[tokio::test]
async fn a_generic_save_cannot_choose_a_step() {
    let s = site().await;
    file(&s, prospect(found(1), Value::Null)).await;
    let (deal, business) = first_deal(&s).await;
    let row = s.get("crm_opportunity", &deal).await.unwrap();
    let mut data = row["data"].clone();
    data["next_step"] = json!("not_suitable");
    data["next_step_reason"] = json!("دستی");
    let update = json!({"id": deal, "data": data, "version": row["version"]});
    assert!(s.run("crm_opportunity.update", update).await.is_err());
    let new = json!({"business": business, "title": "دیگر", "next_step": "look_at_site"});
    assert!(s.create("crm_opportunity", new).await.is_err());
    assert_eq!(
        s.get("crm_opportunity", &deal).await.unwrap()["data"]["next_step"],
        "none"
    );

    // A save that leaves the choice as it is goes through.
    step(&s, &deal, "look_at_site", "").await;
    let row = s.get("crm_opportunity", &deal).await.unwrap();
    let mut data = row["data"].clone();
    data["title"] = json!("عنوان تازه");
    s.run(
        "crm_opportunity.update",
        json!({"id": deal, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    let logged: Vec<String> = sqlx::query_scalar(
        "SELECT coalesce(after, '') FROM event_log WHERE entity_type = 'crm_opportunity'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(logged.iter().any(|row| row.contains("look_at_site")));
}

#[tokio::test]
async fn a_deal_further_on_is_not_moved_back() {
    let (s, deal, _) = suitable().await;
    let row = s.get("crm_opportunity", &deal).await.unwrap();
    let mut data = row["data"].clone();
    data["stage"] = json!("meeting");
    s.run(
        "crm_opportunity.update",
        json!({"id": deal, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    s.run("crm.first_contact.sent", sent(&deal, "phone"))
        .await
        .unwrap();
    let data = s.get("crm_opportunity", &deal).await.unwrap()["data"].clone();
    assert_eq!(data["stage"], "meeting");
}

#[tokio::test]
async fn starter_texts_are_added_once_and_wait_for_the_senders_name() {
    let (s, deal, _) = suitable().await;
    // The trade already has the owner's own text; the others are added.
    let out = s
        .run("crm.first_contact.starters", json!({}))
        .await
        .unwrap();
    assert_eq!(out["added"], 8, "{out}");
    let again = s
        .run("crm.first_contact.starters", json!({}))
        .await
        .unwrap();
    assert_eq!(again["added"], 0);
    assert!(
        s.list("crm_growth_asset")
            .await
            .iter()
            .filter(|a| a["data"]["tag"] != "first-dental-clinic")
            .all(|a| a["data"]["status"] == "draft")
    );

    let own = s.list("crm_growth_asset").await;
    for a in own
        .iter()
        .filter(|a| a["data"]["tag"] == "first-dental-clinic")
    {
        s.run(
            "crm_growth_asset.delete",
            json!({"id": a["id"], "version": a["version"]}),
        )
        .await
        .unwrap();
    }
    s.run("crm.first_contact.starters", json!({}))
        .await
        .unwrap();
    let text = prepare(&s, &deal).await["text"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(text.contains("[نام شما] هستم"), "{text}");
    let mut input = sent(&deal, "phone");
    input["text"] = json!(text);
    let out = s.run("crm.first_contact.sent", input).await.unwrap();
    assert_eq!(out["refused"], "sender_missing");
}

#[test]
fn the_starter_texts_are_the_packs() {
    let pack: Value =
        serde_json::from_str(include_str!("../../../../sites/first-contact/pack.json")).unwrap();
    let ours: Value =
        serde_json::from_str(include_str!("../src/first_contact_texts.json")).unwrap();
    let seeded: Vec<&Value> = pack["seed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| &s["data"])
        .collect();
    assert_eq!(seeded, ours.as_array().unwrap().iter().collect::<Vec<_>>());
}

#[tokio::test]
async fn the_same_source_wins_over_one_alike_and_the_oldest_alike_is_named() {
    let s = site().await;
    for (n, name) in [(1, "الف"), (2, "ب")] {
        let mut b = found(n);
        b["name"] = json!(name);
        b.as_object_mut().unwrap().remove("collected_at");
        b.as_object_mut().unwrap().remove("usage_restrictions");
        // By hand: two records of one number.
        b["phone"] = json!("071-32300001");
        s.create("crm_business", b).await.unwrap();
    }
    let mut third = found(3);
    third["phone"] = json!("+98 71 3230 0001");
    let out = file(&s, prospect(third, audit(false, false, false, true))).await;
    assert_eq!(out["reason"], "possible_duplicate");
    assert_eq!(out["like"], "osm:node/1", "the oldest of the two");
    let mut second = found(2);
    second["phone"] = json!("+98 71 3230 0001");
    let out = file(&s, prospect(second, audit(false, false, false, true))).await;
    assert_eq!(out["outcome"], "updated", "{out}");
    assert_eq!(count(&s, "crm_crm_business").await, 2);
}

#[tokio::test]
async fn every_deal_of_the_business_is_asked_not_only_the_first() {
    let s = site().await;
    let mut b = found(1);
    b["source"] = json!("osm");
    let biz = s.create("crm_business", b).await.unwrap();
    let mut deals = Vec::new();
    for title in ["یک", "دو"] {
        let deal = json!({"business": biz, "title": title});
        deals.push(s.create("crm_opportunity", deal).await.unwrap());
    }
    let look = || prospect(found(1), audit(true, false, false, true));
    let log = async |kind: &str| {
        let data = json!({"opportunity": deals[1], "kind": kind,
                          "occurred_at": ago(1), "summary": "x"});
        s.create("crm_activity", data).await.unwrap()
    };
    // A note is no contact; a draft on the second deal is a first message.
    log("note").await;
    s.create(
        "crm_outreach_draft",
        json!({"opportunity": deals[1], "asset_tag": TAG, "body": "x"}),
    )
    .await
    .unwrap();
    let out = file(&s, look()).await;
    assert_eq!(out["draft"]["skipped"], "already_drafted");
    assert_eq!(out["opportunity"], deals[0], "the oldest open deal");
    log("call").await;
    assert_eq!(
        file(&s, look()).await["draft"]["skipped"],
        "already_contacted"
    );
    // The same look was stored once.
    assert_eq!(s.list("crm_site_audit").await.len(), 1);
}

#[tokio::test]
async fn a_business_that_cannot_be_read_stops_the_filing_and_nothing_is_kept() {
    let s = site().await;
    file(&s, prospect(found(1), audit(true, false, false, true))).await;
    sqlx::query("UPDATE crm_crm_business SET data = 'not json'")
        .execute(s.pool())
        .await
        .unwrap();
    for n in [1, 2] {
        let input = prospect(found(n), audit(true, false, false, true));
        assert!(s.run("crm.prospect.file", input).await.is_err(), "{n}");
    }
    assert_eq!(count(&s, "crm_crm_business").await, 1);
    assert_eq!(count(&s, "crm_crm_opportunity").await, 1);
}
