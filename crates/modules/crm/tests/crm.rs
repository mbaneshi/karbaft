//! CRM v1 end to end on the SDK test kit: the audited pipeline, references
//! and the contact retention rule.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_crm::{CONTACT_RETENTION_WHERE, Crm};

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

async fn business(s: &Site, n: u32) -> String {
    s.create(
        "crm_business",
        json!({"name": format!("کلینیک {n}"), "city": "شیراز", "source": "osm",
               "source_ref": format!("osm:node/{n}")}),
    )
    .await
    .unwrap()
}

async fn opportunity(s: &Site, biz: &str) -> String {
    s.create("crm_opportunity", json!({"business": biz, "title": "سایت"}))
        .await
        .unwrap()
}

#[tokio::test]
async fn discovered_to_proposal_is_one_audited_update_per_move() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let mut row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["stage"], "discovered");
    for stage in ["qualified", "contacted", "responded", "meeting", "proposal"] {
        let mut data = row["data"].clone();
        data["stage"] = json!(stage);
        s.run(
            "crm_opportunity.update",
            json!({"id": opp, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap();
        row = s.get("crm_opportunity", &opp).await.unwrap();
    }
    let events = s.events(&opp).await;
    let stages: Vec<String> = events
        .iter()
        .map(|(_, after)| {
            let v: Value = serde_json::from_str(after.as_deref().unwrap()).unwrap();
            v["stage"].as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(
        stages,
        [
            "discovered",
            "qualified",
            "contacted",
            "responded",
            "meeting",
            "proposal"
        ]
    );
    assert_eq!(events[0].0, "crm_opportunity.created");
    assert!(
        events[1..]
            .iter()
            .all(|(e, _)| e == "crm_opportunity.updated")
    );
}

#[tokio::test]
async fn references_must_exist_and_hold_their_target() {
    let s = site().await;
    match s
        .create("crm_contact", json!({"business": "nope", "name": "الف"}))
        .await
    {
        Err(CommandError::Invalid(e)) => assert_eq!(e.codes["/data/business"], "ref"),
        other => panic!("expected a ref error, got {other:?}"),
    }
    let biz = business(&s, 1).await;
    opportunity(&s, &biz).await;
    let err = s
        .run("crm_business.delete", json!({"id": biz, "version": 1}))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.referenced");
}

#[tokio::test]
async fn contact_events_carry_no_personal_values() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let c = s
        .create(
            "crm_contact",
            json!({"business": biz, "name": "دکتر الف", "phone": "۰۹۱۲۱۲۳۴۵۶۷",
                   "email": "a@example.test", "role": "پزشک"}),
        )
        .await
        .unwrap();
    assert_eq!(
        s.get("crm_contact", &c).await.unwrap()["data"]["phone"],
        "09121234567"
    );
    let logged = format!("{:?}", s.events(&c).await);
    for secret in ["09121234567", "a@example.test", "دکتر الف"] {
        assert!(!logged.contains(secret), "{secret} leaked: {logged}");
    }
    assert!(logged.contains("پزشک"));
}

/// Backdates a row's timestamps (both to `at`).
async fn age(s: &Site, table: &str, id: &str, at: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET created_at = ?1, updated_at = ?1 WHERE id = ?2"
    )))
    .bind(at)
    .bind(id)
    .execute(s.pool())
    .await
    .unwrap();
}

#[tokio::test]
async fn contacts_of_lost_or_idle_opportunities_go_after_24_months() {
    let s = site().await;
    let def = s.def("crm_contact");
    assert_eq!(def.retention_days, Some(730));
    assert!(s.commands().to_string().contains("crm_contact.erase"));

    let old = "2024-06-01T00:00:00.000Z";
    let recent = "2026-11-20T00:00:00.000Z";
    let cutoff = "2024-12-10T00:00:00.000Z"; // 2026-12-10 minus 730 days

    let contact = |biz: String| {
        let s = &s;
        async move {
            s.create("crm_contact", json!({"business": biz, "name": "الف"}))
                .await
                .unwrap()
        }
    };
    // A: lost long ago → erased.
    let a = business(&s, 1).await;
    let oa = opportunity(&s, &a).await;
    let ca = contact(a.clone()).await;
    // B: an open deal changed last month → kept.
    let b = business(&s, 2).await;
    let ob = opportunity(&s, &b).await;
    let cb = contact(b.clone()).await;
    // C: an idle deal, but an activity last month → kept.
    let c = business(&s, 3).await;
    let oc = opportunity(&s, &c).await;
    let ac = s
        .create(
            "crm_activity",
            json!({"opportunity": oc, "occurred_at": recent, "summary": "تماس"}),
        )
        .await
        .unwrap();
    let cc = contact(c.clone()).await;
    // D: no opportunity, idle 24 months → erased.
    let d = business(&s, 4).await;
    let cd = contact(d.clone()).await;
    // E: no opportunity, but the contact itself is recent → kept.
    let e = business(&s, 5).await;
    let ce = contact(e.clone()).await;

    for (t, id) in [
        ("crm_crm_opportunity", &oa),
        ("crm_crm_opportunity", &oc),
        ("crm_crm_contact", &ca),
        ("crm_crm_contact", &cb),
        ("crm_crm_contact", &cc),
        ("crm_crm_contact", &cd),
    ] {
        age(&s, t, id, old).await;
    }
    age(&s, "crm_crm_opportunity", &ob, recent).await;
    age(&s, "crm_crm_activity", &ac, recent).await;
    age(&s, "crm_crm_contact", &ce, old).await;
    sqlx::query("UPDATE crm_crm_contact SET updated_at = ? WHERE id = ?")
        .bind(recent)
        .bind(&ce)
        .execute(s.pool())
        .await
        .unwrap();

    // The sweep's own selection (karb_core::retention): age AND the condition.
    let mut due: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT t.id FROM {} t WHERE t.created_at < ?1 AND ({CONTACT_RETENTION_WHERE})",
        def.table
    )))
    .bind(cutoff)
    .fetch_all(s.pool())
    .await
    .unwrap();
    due.sort();
    let mut want = vec![ca, cd];
    want.sort();
    assert_eq!(due, want);
}

/// The rule finds an activity by its opportunity's id whatever the id looks
/// like, one that reads as a number too; and what points at a record is text,
/// never a number, which would not be found.
#[tokio::test]
async fn a_contact_is_kept_by_an_activity_whatever_the_ids_look_like() {
    let s = site().await;
    let def = s.def("crm_contact");
    let (old, recent) = ("2024-06-01T00:00:00.000Z", "2026-11-20T00:00:00.000Z");
    let ids = [
        "5",
        "05",
        "5.0",
        "1e3",
        "-0",
        " x",
        "x",
        "X",
        "شناسه",
        "a'b",
        "",
    ];
    for (n, id) in ids.iter().enumerate() {
        for (side, at) in [("kept", recent), ("due", old)] {
            let biz = format!("{side} {n}");
            let mark = if side == "kept" { "" } else { "~" };
            let deal = format!("{id}{mark}");
            for (table, row, data, at) in [
                (
                    "crm_crm_opportunity",
                    deal.clone(),
                    json!({"business": biz}),
                    old,
                ),
                (
                    "crm_crm_activity",
                    biz.clone(),
                    json!({"opportunity": deal}),
                    at,
                ),
                (
                    "crm_crm_contact",
                    biz.clone(),
                    json!({"business": biz}),
                    old,
                ),
            ] {
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
                     VALUES (?1, ?2, 1, '', ?3, ?4)"
                )))
                .bind(row)
                .bind(data.to_string())
                .bind(old)
                .bind(at)
                .execute(s.pool())
                .await
                .unwrap();
            }
        }
    }
    let mut due: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT t.id FROM {} t WHERE t.created_at < ?1 AND ({CONTACT_RETENTION_WHERE})",
        def.table
    )))
    .bind("2024-12-10T00:00:00.000Z")
    .fetch_all(s.pool())
    .await
    .unwrap();
    due.sort();
    let mut want: Vec<String> = (0..ids.len()).map(|n| format!("due {n}")).collect();
    want.sort();
    assert_eq!(due, want);

    let number = json!({"opportunity": 5, "occurred_at": recent, "summary": "x"});
    assert!(s.create("crm_activity", number).await.is_err());
}

#[tokio::test]
async fn logging_an_activity_moves_the_follow_up_in_one_audited_command() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let out = s
        .run(
            "crm.log_activity",
            json!({"data": {"opportunity": opp, "kind": "call", "summary": "تماس اول",
                            "occurred_at": "2026-12-10T08:00:00.000Z",
                            "next_follow_up": "2026-12-12T05:30:00.000Z"}}),
        )
        .await
        .unwrap();
    assert_eq!(out["opportunity_version"], 2);
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["next_follow_up"], "2026-12-12T05:30:00.000Z");
    let events: Vec<String> = s.events(&opp).await.into_iter().map(|e| e.0).collect();
    assert_eq!(
        events,
        ["crm_opportunity.created", "crm_opportunity.updated"]
    );
    let act = out["id"].as_str().unwrap();
    assert_eq!(s.events(act).await[0].0, "crm_activity.created");

    // Without a follow-up only the activity is written.
    let out = s
        .run(
            "crm.log_activity",
            json!({"data": {"opportunity": opp, "summary": "یادداشت",
                            "occurred_at": "2026-12-10T09:00:00.000Z"}}),
        )
        .await
        .unwrap();
    assert!(out["opportunity_version"].is_null());
    assert_eq!(s.events(&opp).await.len(), 2);

    // A bad reference writes nothing.
    let before = s.list("crm_activity").await.len();
    let err = s
        .run(
            "crm.log_activity",
            json!({"data": {"opportunity": "nope", "summary": "x",
                            "occurred_at": "2026-12-10T09:00:00.000Z",
                            "next_follow_up": "2026-12-12T05:30:00.000Z"}}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    assert_eq!(s.list("crm_activity").await.len(), before);

    // An agent has to ask.
    let err = s
        .run_as(
            &s.agent(),
            "crm.log_activity",
            json!({"data": {"opportunity": opp, "summary": "x",
                            "occurred_at": "2026-12-10T09:00:00.000Z"}}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "command.needs_approval");
}

fn codes(e: CommandError) -> Vec<(String, String)> {
    match e {
        CommandError::Invalid(f) => f.codes.into_iter().collect(),
        other => panic!("{other:?}"),
    }
}

fn asset(tag: &str) -> Value {
    json!({"kind": "message", "title": "پیامک دندان‌پزشکان", "tag": tag})
}

#[tokio::test]
async fn asset_tags_are_unique() {
    let s = site().await;
    s.create("crm_growth_asset", asset("dental-sms-1"))
        .await
        .unwrap();
    let err = s
        .create("crm_growth_asset", asset("dental-sms-1"))
        .await
        .unwrap_err();
    assert_eq!(
        codes(err),
        [("/data/tag".to_owned(), "tag.taken".to_owned())]
    );
}

#[tokio::test]
async fn asset_tag_must_be_lowercase_slug() {
    let s = site().await;
    for bad in ["Dental SMS", "ab", "-abc", "a".repeat(41).as_str()] {
        let err = s.create("crm_growth_asset", asset(bad)).await.unwrap_err();
        assert!(
            codes(err).iter().any(|(p, _)| p.ends_with("/tag")),
            "{bad} rejected on /tag"
        );
    }
    s.create("crm_growth_asset", asset("ok-tag-1"))
        .await
        .unwrap();
}

#[tokio::test]
async fn business_score_is_bounded() {
    let s = site().await;
    for (score, want) in [
        (json!(101), "maximum"),
        (json!(-1), "minimum"),
        (json!(50.5), "type"),
    ] {
        let err = s
            .create(
                "crm_business",
                json!({"name": "کلینیک", "source": "osm", "source_ref": format!("osm:node/s{score}"),
                       "score": score}),
            )
            .await
            .expect_err("score must be rejected");
        assert_eq!(
            codes(err),
            vec![("/data/score".to_string(), want.to_string())],
            "score {score}"
        );
    }
}

fn is_tag(t: &str) -> bool {
    t.len() == 12 && t.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

#[tokio::test]
async fn attach_demo_sets_url_and_tag() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let out = s
        .run(
            "crm.opportunity.attach_demo",
            json!({"opportunity": opp, "demo_url": "https://amir.karbaft.ir"}),
        )
        .await
        .unwrap();
    let tag = out["tag"].as_str().unwrap();
    assert!(is_tag(tag), "{tag}");
    assert_eq!(out["link_path"], format!("/d/{tag}"));
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["demo_url"], "https://amir.karbaft.ir");
    assert_eq!(row["data"]["demo_tag"], tag);
    let acts = s.list("crm_activity").await;
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0]["data"]["kind"], "demo");
    assert_eq!(acts[0]["data"]["opportunity"], opp);
}

#[tokio::test]
async fn attach_demo_twice_keeps_tag() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let a = s
        .run(
            "crm.opportunity.attach_demo",
            json!({"opportunity": opp, "demo_url": "https://a.karbaft.ir"}),
        )
        .await
        .unwrap();
    let b = s
        .run(
            "crm.opportunity.attach_demo",
            json!({"opportunity": opp, "demo_url": "https://b.karbaft.ir"}),
        )
        .await
        .unwrap();
    assert_eq!(a["tag"], b["tag"]);
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["demo_url"], "https://b.karbaft.ir");
    assert_eq!(row["data"]["demo_tag"], a["tag"]);
}

#[tokio::test]
async fn attach_demo_tags_are_unique_per_opportunity() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let o1 = opportunity(&s, &biz).await;
    let o2 = opportunity(&s, &biz).await;
    let mut tags = vec![];
    for o in [&o1, &o2] {
        let out = s
            .run(
                "crm.opportunity.attach_demo",
                json!({"opportunity": o, "demo_url": "https://x.karbaft.ir"}),
            )
            .await
            .unwrap();
        tags.push(out["tag"].as_str().unwrap().to_owned());
    }
    assert_ne!(tags[0], tags[1]);
}

#[tokio::test]
async fn attach_demo_unknown_opportunity_is_not_found() {
    let s = site().await;
    let err = s
        .run(
            "crm.opportunity.attach_demo",
            json!({"opportunity": "nope", "demo_url": "https://x.karbaft.ir"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.not_found");
}

#[tokio::test]
async fn attach_demo_refuses_bad_urls_and_writes_nothing() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let long = format!("https://example.ir/{}", "a".repeat(290));
    for url in [
        "http://a.karbaft.ir",
        "javascript:alert(1)",
        "//a.karbaft.ir",
        "https://u:pw@a.karbaft.ir",
        "https://a.karbaft.ir/فارسی",
        long.as_str(),
    ] {
        let err = s
            .run(
                "crm.opportunity.attach_demo",
                json!({"opportunity": opp, "demo_url": url}),
            )
            .await
            .unwrap_err();
        assert_eq!(err.code(), "validation.failed", "{url}");
    }
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["demo_url"], "");
    assert!(s.list("crm_activity").await.is_empty());
}

fn demo_visitor() -> karb_core::sdk::Actor {
    karb_core::sdk::Actor::visitor(vec!["crm:demo_open".to_owned()])
}

async fn with_demo(s: &Site, url: &str) -> (String, String) {
    let biz = business(s, 1).await;
    let opp = opportunity(s, &biz).await;
    let out = s
        .run(
            "crm.opportunity.attach_demo",
            json!({"opportunity": opp, "demo_url": url}),
        )
        .await
        .unwrap();
    (opp, out["tag"].as_str().unwrap().to_owned())
}

async fn link_opened_count(s: &Site) -> usize {
    s.list("crm_activity")
        .await
        .iter()
        .filter(|a| a["data"]["kind"] == "link_opened")
        .count()
}

#[tokio::test]
async fn open_records_link_opened() {
    let s = site().await;
    let (opp, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    let out = s
        .run_as(
            &demo_visitor(),
            "crm.demo_link.open",
            json!({"tag": tag, "record": true}),
        )
        .await
        .unwrap();
    assert_eq!(out, json!({"demo_url": "https://amir.karbaft.ir"}));
    let opened: Vec<_> = s
        .list("crm_activity")
        .await
        .into_iter()
        .filter(|a| a["data"]["kind"] == "link_opened")
        .collect();
    assert_eq!(opened.len(), 1);
    assert_eq!(opened[0]["data"]["opportunity"], opp);
    assert_eq!(opened[0]["data"]["summary"], "پیوند دمو باز شد");
}

#[tokio::test]
async fn open_with_record_false_writes_nothing() {
    let s = site().await;
    let (_, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    let out = s
        .run_as(
            &demo_visitor(),
            "crm.demo_link.open",
            json!({"tag": tag, "record": false}),
        )
        .await
        .unwrap();
    assert_eq!(out["demo_url"], "https://amir.karbaft.ir");
    assert_eq!(link_opened_count(&s).await, 0);
}

#[tokio::test]
async fn second_open_within_ten_minutes_adds_nothing() {
    use chrono::{Duration, Utc};
    let s = site().await;
    let (_, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    let v = demo_visitor();
    let input = json!({"tag": tag, "record": true});
    let t0 = Utc::now();
    s.run_at(&v, "crm.demo_link.open", input.clone(), t0)
        .await
        .unwrap();
    s.run_at(
        &v,
        "crm.demo_link.open",
        input.clone(),
        t0 + Duration::minutes(9),
    )
    .await
    .unwrap();
    assert_eq!(link_opened_count(&s).await, 1);
    s.run_at(&v, "crm.demo_link.open", input, t0 + Duration::minutes(11))
        .await
        .unwrap();
    assert_eq!(link_opened_count(&s).await, 2);
}

#[tokio::test]
async fn open_unknown_or_malformed_tag_is_not_found() {
    let s = site().await;
    with_demo(&s, "https://amir.karbaft.ir").await;
    let long = "a".repeat(200);
    for tag in [
        "000000000000",
        "../",
        "ABCDEF012345",
        "abc",
        "",
        "abcdef01234g",
        long.as_str(),
    ] {
        let err = s
            .run_as(
                &demo_visitor(),
                "crm.demo_link.open",
                json!({"tag": tag, "record": true}),
            )
            .await
            .unwrap_err();
        assert_eq!(err.code(), "entity.not_found", "{tag}");
    }
    assert_eq!(link_opened_count(&s).await, 0);
}

#[tokio::test]
async fn open_without_demo_url_is_not_found() {
    let s = site().await;
    let (opp, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    // The generic update can clear the address; the tag stays.
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    let mut data = row["data"].clone();
    data["demo_url"] = json!("");
    s.run(
        "crm_opportunity.update",
        json!({"id": opp, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    let err = s
        .run_as(
            &demo_visitor(),
            "crm.demo_link.open",
            json!({"tag": tag, "record": true}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.not_found");
    assert_eq!(link_opened_count(&s).await, 0);
}

#[tokio::test]
async fn open_with_invalid_stored_url_is_not_found() {
    let s = site().await;
    let (opp, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    // The generic entity update does not run `valid_demo_url`.
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    let mut data = row["data"].clone();
    data["demo_url"] = json!("http://evil.example");
    s.run(
        "crm_opportunity.update",
        json!({"id": opp, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    let err = s
        .run_as(
            &demo_visitor(),
            "crm.demo_link.open",
            json!({"tag": tag, "record": true}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.not_found");
    assert_eq!(link_opened_count(&s).await, 0);
}

#[tokio::test]
async fn open_is_refused_for_agents_and_allowed_for_visitors() {
    let s = site().await;
    let (_, tag) = with_demo(&s, "https://amir.karbaft.ir").await;
    let input = json!({"tag": tag, "record": false});
    let err = s
        .run_as(&s.agent(), "crm.demo_link.open", input.clone())
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
    s.run_as(&demo_visitor(), "crm.demo_link.open", input)
        .await
        .unwrap();
}

#[tokio::test]
async fn outreach_draft_rejects_unknown_channel_and_oversized_body() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let ok = json!({"opportunity": opp, "asset_tag": "dental-sms-1", "channel": "manual",
                    "body": "سلام"});
    let id = s.create("crm_outreach_draft", ok.clone()).await.unwrap();
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "draft");
    let mut bad = ok.clone();
    bad["channel"] = json!("fax");
    assert!(matches!(
        s.create("crm_outreach_draft", bad).await,
        Err(CommandError::Invalid(_))
    ));
    let mut long = ok.clone();
    long["body"] = json!("a".repeat(1001));
    assert!(matches!(
        s.create("crm_outreach_draft", long).await,
        Err(CommandError::Invalid(_))
    ));
    let mut exact = ok.clone();
    exact["body"] = json!("a".repeat(1000));
    s.create("crm_outreach_draft", exact).await.unwrap();
    let mut with_contact = ok;
    with_contact["contact"] = json!("nope");
    assert!(matches!(
        s.create("crm_outreach_draft", with_contact).await,
        Err(CommandError::Invalid(_))
    ));
}

#[tokio::test]
async fn draft_body_never_reaches_the_audit_log() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let id = s
        .create(
            "crm_outreach_draft",
            json!({"opportunity": opp, "asset_tag": "dental-sms-1", "body": "راز-بدنه-پیام"}),
        )
        .await
        .unwrap();
    for (_, after) in s.events(&id).await {
        let after = after.unwrap();
        assert!(!after.contains("راز-بدنه-پیام"), "{after}");
        assert!(after.contains("dental-sms-1"), "{after}");
    }
}

async fn load(s: &Site) -> karb_module_crm::OutreachSettings {
    let mut conn = s.pool().acquire().await.unwrap();
    karb_module_crm::load_settings(&mut conn).await.unwrap()
}

#[tokio::test]
async fn settings_default_when_no_row() {
    let s = site().await;
    let default = karb_module_crm::OutreachSettings::default;
    let in_force = karb_module_crm::OutreachSettings {
        timezone: "Asia/Tehran".to_owned(),
        ..default()
    };
    assert_eq!(load(&s).await, in_force);
    // Saving something else leaves the zone to the site.
    s.run("crm.outreach.settings_set", json!({"daily_cap": 5}))
        .await
        .unwrap();
    s.set_zone(chrono_tz::Europe::Lisbon).await;
    assert_eq!(load(&s).await.timezone, "Europe/Lisbon");
}

#[tokio::test]
async fn settings_are_one_row_and_read_back() {
    let s = site().await;
    // Only `crm.outreach.settings_set` writes the row (the guard).
    s.run(
        "crm.outreach.settings_set",
        json!({"daily_cap": 5, "link_base": "https://karbaft.ir"}),
    )
    .await
    .unwrap();
    let got = load(&s).await;
    assert_eq!((got.daily_cap, got.quiet_from_hour), (5, 21));
    assert_eq!(got.link_base, "https://karbaft.ir");
    let err = s
        .create("crm_outreach_settings", json!({"daily_cap": 6}))
        .await
        .unwrap_err();
    assert_eq!(
        codes(err),
        [("/data/key".to_owned(), "key.taken".to_owned())]
    );
}

#[tokio::test]
async fn equal_quiet_hours_and_cold_sms_without_optout_are_refused() {
    let s = site().await;
    let err = s
        .create(
            "crm_outreach_settings",
            json!({"quiet_from_hour": 9, "quiet_to_hour": 9}),
        )
        .await
        .unwrap_err();
    assert_eq!(
        codes(err),
        [("/data/quiet_to_hour".to_owned(), "quiet_hours".to_owned())]
    );
    for optout in [json!(""), json!("   ")] {
        let err = s
            .create(
                "crm_outreach_settings",
                json!({"cold_sms_enabled": true, "optout_line": optout}),
            )
            .await
            .unwrap_err();
        assert_eq!(
            codes(err),
            [("/data/optout_line".to_owned(), "optout_required".to_owned())]
        );
    }
    s.run(
        "crm.outreach.settings_set",
        json!({"cold_sms_enabled": true, "optout_line": "لغو: ۱"}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn bale_id_never_reaches_the_audit_log() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let c = s
        .create(
            "crm_contact",
            json!({"business": biz, "name": "الف", "bale_id": "bale-secret-77"}),
        )
        .await
        .unwrap();
    assert_eq!(
        s.get("crm_contact", &c).await.unwrap()["data"]["bale_id"],
        "bale-secret-77"
    );
    let logged = format!("{:?}", s.events(&c).await);
    assert!(!logged.contains("bale-secret-77"), "{logged}");
}

#[tokio::test]
async fn settings_reject_bad_hours_and_unknown_timezone() {
    let s = site().await;
    for bad in [
        json!({"quiet_from_hour": 24}),
        json!({"quiet_to_hour": 99}),
        json!({"daily_cap": 0}),
        json!({"daily_cap": 1001}),
        json!({"recontact_days": 366}),
        json!({"timezone": "Mars/Base"}),
    ] {
        assert!(
            matches!(
                s.create("crm_outreach_settings", bad.clone()).await,
                Err(CommandError::Invalid(_))
            ),
            "{bad}"
        );
    }
    s.run(
        "crm.outreach.settings_set",
        json!({"quiet_from_hour": 23, "quiet_to_hour": 0, "daily_cap": 1000,
               "recontact_days": 0, "timezone": "Europe/Berlin"}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn link_base_must_be_https() {
    let s = site().await;
    for bad in ["http://karbaft.ir", "karbaft.ir", "javascript:alert(1)"] {
        assert!(
            matches!(
                s.create("crm_outreach_settings", json!({ "link_base": bad }))
                    .await,
                Err(CommandError::Invalid(_))
            ),
            "{bad}"
        );
    }
    s.run("crm.outreach.settings_set", json!({"link_base": ""}))
        .await
        .unwrap();
}

// ---- S6: crm.opportunity.mark_won ----

async fn set_stage(s: &Site, opp: &str, stage: &str) {
    let row = s.get("crm_opportunity", opp).await.unwrap();
    let mut data = row["data"].clone();
    data["stage"] = json!(stage);
    if stage == "lost" {
        data["lost_reason"] = json!("قیمت");
    }
    s.run(
        "crm_opportunity.update",
        json!({"id": opp, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn mark_won_closes_an_open_opportunity() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    let mut data = row["data"].clone();
    data["stage"] = json!("proposal");
    data["next_follow_up"] = json!("2026-12-30T05:30:00.000Z");
    data["stale"] = json!(true);
    s.run(
        "crm_opportunity.update",
        json!({"id": opp, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
    let before = s.get("crm_opportunity", &opp).await.unwrap();
    let now = chrono::DateTime::parse_from_rfc3339("2026-12-20T08:00:00Z")
        .unwrap()
        .with_timezone(&chrono::Utc);
    let out = s
        .run_at(
            s.owner(),
            "crm.opportunity.mark_won",
            json!({"opportunity": opp, "value_rial": 120_000_000}),
            now,
        )
        .await
        .unwrap();
    assert_eq!(out["stage"], "payment_received");
    let won_at = out["won_at"].as_str().unwrap();
    assert!(won_at.starts_with("2026-12-20T08:00:00"), "{won_at}");
    assert!(won_at.ends_with('Z'), "{won_at}");
    let after = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(after["version"], before["version"].as_i64().unwrap() + 1);
    assert_eq!(after["data"]["stage"], "payment_received");
    assert_eq!(after["data"]["won_at"], won_at);
    assert_eq!(after["data"]["won_value_rial"], 120_000_000);
    assert!(after["data"]["next_follow_up"].is_null());
    assert_eq!(after["data"]["stale"], false);
    let acts = s.list("crm_activity").await;
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0]["data"]["kind"], "note");
    assert_eq!(acts[0]["data"]["summary"], "قرارداد بسته شد");
    assert_eq!(acts[0]["data"]["opportunity"], opp);
}

#[tokio::test]
async fn mark_won_without_an_amount_is_accepted() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let out = s
        .run("crm.opportunity.mark_won", json!({"opportunity": opp}))
        .await
        .unwrap();
    assert_eq!(out["stage"], "payment_received");
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert!(row["data"]["won_value_rial"].is_null());
    assert!(row["data"]["won_at"].is_string());
}

#[tokio::test]
async fn mark_won_refuses_closed_stages_and_writes_nothing() {
    for stage in ["payment_received", "lost", "onboarding"] {
        let s = site().await;
        let biz = business(&s, 1).await;
        let opp = opportunity(&s, &biz).await;
        set_stage(&s, &opp, stage).await;
        let before = s.get("crm_opportunity", &opp).await.unwrap();
        let out = s
            .run("crm.opportunity.mark_won", json!({"opportunity": opp}))
            .await
            .unwrap();
        assert_eq!(out, json!({"refused": "already_closed"}), "{stage}");
        let after = s.get("crm_opportunity", &opp).await.unwrap();
        assert_eq!(after, before, "{stage}");
        assert!(s.list("crm_activity").await.is_empty(), "{stage}");
    }
}

#[tokio::test]
async fn mark_won_refuses_a_negative_amount() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let before = s.get("crm_opportunity", &opp).await.unwrap();
    let out = s
        .run(
            "crm.opportunity.mark_won",
            json!({"opportunity": opp, "value_rial": -1}),
        )
        .await
        .unwrap();
    assert_eq!(out, json!({"refused": "value_negative"}));
    assert_eq!(s.get("crm_opportunity", &opp).await.unwrap(), before);
    assert!(s.list("crm_activity").await.is_empty());
}

#[tokio::test]
async fn mark_won_unknown_opportunity_is_not_found() {
    let s = site().await;
    assert!(matches!(
        s.run("crm.opportunity.mark_won", json!({"opportunity": "nope"}))
            .await,
        Err(CommandError::EntityNotFound)
    ));
}

#[tokio::test]
async fn mark_won_needs_approval_for_an_agent_and_refuses_a_visitor() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let input = json!({"opportunity": opp});
    assert!(matches!(
        s.run_as(&s.agent(), "crm.opportunity.mark_won", input.clone())
            .await,
        Err(CommandError::NeedsApproval)
    ));
    assert!(matches!(
        s.run_as(&s.visitor(), "crm.opportunity.mark_won", input)
            .await,
        Err(CommandError::Forbidden { .. })
    ));
}

async fn history(s: &Site, opp: &str) -> Vec<Value> {
    let out = s.run("crm.stage_history", json!({})).await.unwrap();
    out["changes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["opportunity"] == opp)
        .cloned()
        .collect()
}

async fn move_to(s: &Site, opp: &str, stage: &str, reason: &str) {
    let row = s.get("crm_opportunity", opp).await.unwrap();
    let mut data = row["data"].clone();
    data["stage"] = json!(stage);
    data["lost_reason"] = json!(reason);
    s.run(
        "crm_opportunity.update",
        json!({"id": opp, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn every_stage_change_is_recorded_with_time_and_actor_and_nothing_else_is() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    // A skip forward, a step back, and lost from the middle: all allowed, all recorded.
    move_to(&s, &opp, "proposal", "").await;
    move_to(&s, &opp, "contacted", "").await;
    move_to(&s, &opp, "contacted", "").await;
    move_to(&s, &opp, "lost", "گران بود").await;

    let h = history(&s, &opp).await;
    let steps: Vec<(Option<&str>, &str)> = h
        .iter()
        .map(|c| (c["from"].as_str(), c["to"].as_str().unwrap()))
        .collect();
    assert_eq!(
        steps,
        [
            (None, "discovered"),
            (Some("discovered"), "proposal"),
            (Some("proposal"), "contacted"),
            (Some("contacted"), "lost"),
        ]
    );
    for c in &h {
        assert_eq!(c["actor"], json!(s.owner().sub));
        assert_eq!(c["actor_kind"], "human");
        assert!(c["at"].as_str().unwrap().ends_with('Z'));
    }
    let since = s.run("crm.stage_history", json!({})).await.unwrap();
    assert!(since["since"].as_str().unwrap().ends_with('Z'));
}

#[tokio::test]
async fn a_deal_from_before_recording_gets_no_invented_history_and_a_deleted_one_keeps_none() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    // As a site that had the deal before this code: only the present stage is known.
    sqlx::query("DELETE FROM crm_stage_change")
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(history(&s, &opp).await, Vec::<Value>::new());
    move_to(&s, &opp, "qualified", "").await;
    let h = history(&s, &opp).await;
    assert_eq!(h.len(), 1);
    assert_eq!(h[0]["from"], "discovered");

    let row = s.get("crm_opportunity", &opp).await.unwrap();
    s.run(
        "crm_opportunity.delete",
        json!({"id": opp, "version": row["version"]}),
    )
    .await
    .unwrap();
    assert_eq!(history(&s, &opp).await, Vec::<Value>::new());
}

fn payment(opp: &str, amount: i64, reference: &str) -> Value {
    json!({"opportunity": opp, "amount_rial": amount, "paid_on": "2026-01-10",
           "reference": reference})
}

async fn payments(s: &Site) -> Vec<Value> {
    s.run("crm.payments", json!({})).await.unwrap()["payments"]
        .as_array()
        .unwrap()
        .clone()
}

#[tokio::test]
async fn a_payment_needs_evidence_names_its_verifier_and_moves_an_open_deal() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    for (input, code) in [
        (payment(&opp, 0, "r1"), "amount_not_positive"),
        (payment(&opp, 10, "  "), "reference_missing"),
        (
            json!({"opportunity": opp, "amount_rial": 10, "paid_on": "1405/01/01", "reference": "r1"}),
            "date_invalid",
        ),
        (
            json!({"opportunity": opp, "amount_rial": 10, "paid_on": "2999-01-01", "reference": "r1"}),
            "date_in_future",
        ),
    ] {
        let out = s.run("crm.payment.record", input).await.unwrap();
        assert_eq!(out["refused"], code);
    }
    assert!(payments(&s).await.is_empty());

    let out = s
        .run("crm.payment.record", payment(&opp, 5_000_000, "trk-1"))
        .await
        .unwrap();
    assert_eq!(out["stage"], "payment_received");
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    assert_eq!(row["data"]["stage"], "payment_received");
    assert_eq!(
        history(&s, &opp).await.last().unwrap()["to"],
        "payment_received"
    );
    let list = payments(&s).await;
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["business"], json!(biz));
    assert_eq!(list[0]["amount_rial"], 5_000_000);
    assert_eq!(list[0]["verified_by"], json!(s.owner().username));

    // The same proof is not counted twice; a second payment has its own.
    let out = s
        .run("crm.payment.record", payment(&opp, 1, "trk-1"))
        .await
        .unwrap();
    assert_eq!(out["refused"], "reference_used");
    s.run("crm.payment.record", payment(&opp, 1_000, "trk-2"))
        .await
        .unwrap();
    assert_eq!(payments(&s).await.len(), 2);
}

#[tokio::test]
async fn an_agent_cannot_vouch_for_money_and_a_lost_deal_takes_none() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    let agent = s.agent();
    let out = s
        .run_as(&agent, "crm.payment.record", payment(&opp, 10, "trk-1"))
        .await;
    assert!(
        matches!(out, Err(CommandError::Forbidden { .. })),
        "{out:?}"
    );
    move_to(&s, &opp, "lost", "نخواستند").await;
    let out = s
        .run("crm.payment.record", payment(&opp, 10, "trk-1"))
        .await
        .unwrap();
    assert_eq!(out["refused"], "deal_lost");
    assert!(payments(&s).await.is_empty());
}

#[tokio::test]
async fn a_voided_payment_stays_uncounted_and_keeps_its_deal() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    s.run("crm.payment.record", payment(&opp, 10, "trk-1"))
        .await
        .unwrap();
    let id = payments(&s).await[0]["id"].clone();
    let out = s
        .run("crm.payment.void", json!({"id": id, "reason": " "}))
        .await
        .unwrap();
    assert_eq!(out["refused"], "reason_missing");
    s.run(
        "crm.payment.void",
        json!({"id": id, "reason": "اشتباه ثبت شد"}),
    )
    .await
    .unwrap();
    assert!(payments(&s).await.is_empty());
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM crm_payment")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(n, 1);
    // The voided proof may be entered again, correctly.
    s.run("crm.payment.record", payment(&opp, 20, "trk-1"))
        .await
        .unwrap();
    let row = s.get("crm_opportunity", &opp).await.unwrap();
    // The deal holds that record, so it stays.
    let refused = s
        .run(
            "crm_opportunity.delete",
            json!({"id": opp, "version": row["version"]}),
        )
        .await
        .unwrap_err();
    assert_eq!(refused.code(), "entity.referenced");
    assert_eq!(payments(&s).await.len(), 1);
}

/// Payments and offers are whole-rial SQL columns: on a site whose currency is
/// not rial the commands refuse and write nothing (ADR 0609, M2).
#[tokio::test]
async fn payments_are_closed_on_a_site_that_is_not_rial() {
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('currency', '{"code":"EUR"}', 1)"#)
        .execute(s.pool())
        .await
        .unwrap();
    let out = s
        .run("crm.payment.record", payment(&opp, 5_000, "trk-eur"))
        .await
        .unwrap();
    assert_eq!(out["refused"], "currency_closed");
    assert!(payments(&s).await.is_empty());
}

/// A stored deal that is not JSON is a fault, never a deal that isn't there:
/// the commands that read one say which of the two it is.
#[tokio::test]
async fn a_broken_deal_is_an_error_and_an_unknown_one_is_not_found() {
    use karb_core::sdk::sqlx;
    let s = site().await;
    let biz = business(&s, 1).await;
    let opp = opportunity(&s, &biz).await;
    // The table's own indexes refuse such a row: they go first, to stand for
    // a database where it got in without them.
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'index'
         AND tbl_name = 'crm_crm_opportunity' AND sql LIKE '%json_extract%'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(!indexes.is_empty());
    for name in indexes {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
            .execute(s.pool())
            .await
            .unwrap();
    }
    sqlx::query("UPDATE crm_crm_opportunity SET data = 'not json' WHERE id = ?")
        .bind(&opp)
        .execute(s.pool())
        .await
        .unwrap();
    for (command, more) in [
        ("crm.opportunity.mark_won", json!({})),
        (
            "crm.opportunity.attach_demo",
            json!({"demo_url": "https://a.karbaft.ir"}),
        ),
    ] {
        let run = async |id: &str| {
            let mut input = more.clone();
            input["opportunity"] = json!(id);
            s.run(command, input).await.unwrap_err()
        };
        let broken = run(&opp).await;
        assert!(
            matches!(broken, CommandError::Other(_)),
            "{command}: {broken:?}"
        );
        let unknown = run("nope").await;
        assert!(
            matches!(unknown, CommandError::EntityNotFound),
            "{command}: {unknown:?}"
        );
    }
}
