//! S5 `crm.pulse.run` on the SDK test kit: due follow-ups become drafts
//! (never sends), the skip reasons, the nagging cap and the stale flag.
//! Helpers follow `tests/outreach.rs`.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json, sqlx};
use karb_module_crm::Crm;

const TAG: &str = "dental-msg-1";
const BODY: &str = "سلام {business}، نمونهٔ سایت شما: {demo_link}";
/// A first message without a demo link, for an opportunity with no demo.
const PLAIN_TAG: &str = "plain-msg-1";
const FU_TAG: &str = "followup-1";
const FU_BODY: &str = "{business}، یادآوری نمونهٔ سایت: {demo_link}";
const FOLLOWUP_REASON: &str = "پیگیری خودکار";
const MOBILE: &str = "09121234567";
const BALE: &str = "551234777";

/// The first send (12:30 in Tehran); with `recontact_days` 14 the first
/// follow-up is due at [`DUE`].
const SEND: &str = "2026-12-17T09:00:00Z";
const DUE: &str = "2026-12-31T09:00:00Z";
/// A day after [`DUE`].
const LATER: &str = "2027-01-01T09:00:00Z";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

fn utc(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

/// Runs a command as the owner with the clock frozen at `now`.
async fn run_on(s: &Site, cmd: &str, input: Value, now: &str) -> Result<Value, CommandError> {
    s.run_at(s.owner(), cmd, input, utc(now)).await
}

/// The system actor the server's timer runs the pulse as.
fn system() -> Actor {
    Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    }
}

async fn pulse(s: &Site, now: &str) -> Value {
    s.run_at(&system(), "crm.pulse.run", json!({}), utc(now))
        .await
        .unwrap()
}

struct Fx {
    biz: String,
    opp: String,
    /// A contact with a mobile and a Bale id.
    contact: String,
}

/// A business, an opportunity with a demo attached, a contact with a
/// mobile and a Bale id, the approved first and follow-up messages, and
/// settings with a link base, re-contact 14 days and the follow-up asset;
/// the pulse itself is left at its default (off).
async fn fx(s: &Site) -> Fx {
    let biz = s
        .create(
            "crm_business",
            json!({"name": "کلینیک آفتاب", "city": "شیراز"}),
        )
        .await
        .unwrap();
    let opp = s
        .create("crm_opportunity", json!({"business": biz, "title": "سایت"}))
        .await
        .unwrap();
    s.run(
        "crm.opportunity.attach_demo",
        json!({"opportunity": opp, "demo_url": "https://aftab.karbaft.ir"}),
    )
    .await
    .unwrap();
    let contact = s
        .create(
            "crm_contact",
            json!({"business": biz, "name": "دکتر الف", "phone": MOBILE, "bale_id": BALE}),
        )
        .await
        .unwrap();
    for (tag, body) in [
        (TAG, BODY),
        (FU_TAG, FU_BODY),
        (PLAIN_TAG, "سلام {business}"),
    ] {
        s.create(
            "crm_growth_asset",
            json!({"kind": "message", "title": tag, "tag": tag,
                   "status": "approved", "body": body}),
        )
        .await
        .unwrap();
    }
    settings(
        s,
        json!({"link_base": "https://karbaft.ir", "recontact_days": 14,
               "followup_asset_tag": FU_TAG}),
    )
    .await;
    Fx { biz, opp, contact }
}

/// [`fx`] with the pulse turned on.
async fn fx_on(s: &Site) -> Fx {
    let f = fx(s).await;
    settings(s, json!({"pulse_enabled": true})).await;
    f
}

/// `crm.outreach.settings_set` with only `fields` (a patch).
async fn settings(s: &Site, fields: Value) {
    s.run("crm.outreach.settings_set", fields).await.unwrap();
}

/// Sets fields on a row through the generic update, as the dashboard would.
async fn patch(s: &Site, type_: &str, id: &str, fields: Value) {
    let row = s.get(type_, id).await.unwrap();
    let mut data = row["data"].clone();
    for (k, v) in fields.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.run(
        &format!("{type_}.update"),
        json!({"id": id, "data": data, "version": row["version"]}),
    )
    .await
    .unwrap();
}

async fn draft_on(s: &Site, opp: &str, tag: &str, channel: &str, contact: Option<&str>) -> String {
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": opp, "asset_tag": tag, "channel": channel,
                   "contact": contact}),
        )
        .await
        .unwrap();
    out["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no draft id: {out}"))
        .to_owned()
}

async fn approve_at(s: &Site, id: &str, at: &str) -> Value {
    let version = s.get("crm_outreach_draft", id).await.unwrap()["version"].clone();
    run_on(
        s,
        "crm.outreach.approve",
        json!({"id": id, "version": version}),
        at,
    )
    .await
    .unwrap()
}

/// A manual message on `opp`, approved and marked sent at `at`.
async fn send_manual_on(s: &Site, opp: &str, tag: &str, at: &str) {
    let id = draft_on(s, opp, tag, "manual", None).await;
    assert_eq!(approve_at(s, &id, at).await, json!({"state": "approved"}));
    run_on(s, "crm.outreach.mark_sent", json!({"id": id}), at)
        .await
        .unwrap();
}

async fn send_manual(s: &Site, f: &Fx) {
    send_manual_on(s, &f.opp, TAG, SEND).await;
}

/// A queued message on `channel` to the fixture's contact, delivered and
/// reconciled (state `sent`).
async fn send_to_contact(s: &Site, f: &Fx, channel: &str) -> String {
    let id = draft_on(s, &f.opp, TAG, channel, Some(&f.contact)).await;
    assert_eq!(approve_at(s, &id, SEND).await, json!({"state": "queued"}));
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    sqlx::query("UPDATE outbox SET status = 'sent' WHERE id = ?")
        .bind(row["data"]["outbox_id"].as_str().unwrap())
        .execute(s.pool())
        .await
        .unwrap();
    run_on(s, "crm.outreach.reconcile", json!({}), SEND)
        .await
        .unwrap();
    assert_eq!(
        s.get("crm_outreach_draft", &id).await.unwrap()["data"]["state"],
        "sent"
    );
    id
}

/// Every draft's data, oldest first.
async fn drafts(s: &Site) -> Vec<Value> {
    let mut all: Vec<Value> = s
        .list("crm_outreach_draft")
        .await
        .into_iter()
        .map(|d| d["data"].clone())
        .collect();
    all.reverse();
    all
}

async fn followups(s: &Site) -> Vec<Value> {
    drafts(s)
        .await
        .into_iter()
        .filter(|d| {
            d["reason"]
                .as_str()
                .unwrap_or("")
                .starts_with(FOLLOWUP_REASON)
        })
        .collect()
}

async fn opp_field(s: &Site, id: &str, field: &str) -> Value {
    s.get("crm_opportunity", id).await.unwrap()["data"][field].clone()
}

async fn count(s: &Site, sql: &'static str) -> i64 {
    let (n,): (i64,) = sqlx::query_as(sql).fetch_one(s.pool()).await.unwrap();
    n
}

#[tokio::test]
async fn pulse_off_by_default_changes_nothing() {
    let s = site().await;
    let f = fx(&s).await;
    send_manual(&s, &f).await;
    let events = count(&s, "SELECT COUNT(*) FROM event_log").await;
    let version = s.get("crm_opportunity", &f.opp).await.unwrap()["version"].clone();
    let before = drafts(&s).await.len();
    let out = pulse(&s, LATER).await;
    assert_eq!(
        out,
        json!({"ran": false, "drafted": 0, "skipped": {}, "stale_marked": 0, "stale_cleared": 0})
    );
    assert_eq!(drafts(&s).await.len(), before);
    assert_eq!(
        s.get("crm_opportunity", &f.opp).await.unwrap()["version"],
        version
    );
    assert_eq!(count(&s, "SELECT COUNT(*) FROM event_log").await, events);
}

#[tokio::test]
async fn due_follow_up_gets_one_draft_and_moves_on() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["ran"], true);
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({}));
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 1);
    assert_eq!(fu[0]["state"], "draft");
    assert_eq!(fu[0]["asset_tag"], FU_TAG);
    assert_eq!(fu[0]["channel"], "manual");
    assert_eq!(fu[0]["opportunity"], f.opp);
    let body = fu[0]["body"].as_str().unwrap();
    assert!(
        body.starts_with("کلینیک آفتاب، یادآوری") && body.contains("https://karbaft.ir/d/"),
        "{body}"
    );
    // Moved 14 days (recontact_days) past the tick.
    assert_eq!(
        opp_field(&s, &f.opp, "next_follow_up").await,
        "2027-01-15T09:00:00.000Z"
    );
    // A second tick at the same time: no longer due.
    let again = pulse(&s, LATER).await;
    assert_eq!(again["drafted"], 0, "{again}");
    assert_eq!(followups(&s).await.len(), 1);
}

#[tokio::test]
async fn draft_inherits_channel_and_contact_of_the_last_send() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    send_to_contact(&s, &f, "sms").await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 1);
    assert_eq!(fu[0]["channel"], "sms");
    assert_eq!(fu[0]["contact"], f.contact);
}

#[tokio::test]
async fn no_prior_outreach_is_skipped() {
    let s = site().await;
    let f = fx_on(&s).await;
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"next_follow_up": "2026-12-20T00:00:00.000Z"}),
    )
    .await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0);
    assert_eq!(out["skipped"], json!({"no_prior_outreach": 1}));
    assert!(drafts(&s).await.is_empty());
    // A skipped one is not moved: it is retried and stays in today's list.
    assert_eq!(
        opp_field(&s, &f.opp, "next_follow_up").await,
        "2026-12-20T00:00:00.000Z"
    );
}

#[tokio::test]
async fn open_draft_blocks_a_new_one() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    draft_on(&s, &f.opp, TAG, "manual", None).await;
    let before = drafts(&s).await.len();
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0);
    assert_eq!(out["skipped"], json!({"open_draft": 1}));
    assert_eq!(drafts(&s).await.len(), before);
}

#[tokio::test]
async fn stopped_business_or_contact_is_skipped() {
    // The business said no.
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["skipped"], json!({"dnc": 1}), "{out}");
    assert!(followups(&s).await.is_empty());

    // The contact the last message went to said no.
    let s = site().await;
    let f = fx_on(&s).await;
    send_to_contact(&s, &f, "bale").await;
    patch(
        &s,
        "crm_contact",
        &f.contact,
        json!({"do_not_contact": true}),
    )
    .await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["skipped"], json!({"dnc": 1}), "{out}");
    assert!(followups(&s).await.is_empty());

    // The last SMS went to a contact who has since lost the mobile.
    let s = site().await;
    let f = fx_on(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    send_to_contact(&s, &f, "sms").await;
    patch(&s, "crm_contact", &f.contact, json!({"phone": null})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["skipped"], json!({"needs_mobile": 1}), "{out}");
    assert!(followups(&s).await.is_empty());
}

#[tokio::test]
async fn won_lost_and_onboarding_are_never_followed_up() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    for stage in ["won", "lost", "onboarding"] {
        patch(
            &s,
            "crm_opportunity",
            &f.opp,
            json!({"stage": stage, "lost_reason": "گران بود",
                   "next_follow_up": "2026-12-20T00:00:00.000Z"}),
        )
        .await;
        let out = pulse(&s, LATER).await;
        assert_eq!(out["drafted"], 0, "{stage}: {out}");
        assert_eq!(out["skipped"], json!({}), "{stage}: {out}");
    }
    assert!(followups(&s).await.is_empty());
}

#[tokio::test]
async fn max_followups_stops_the_chain() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"max_followups": 2})).await;
    send_manual(&s, &f).await;
    // Two follow-ups, each rejected; each tick moves the date 14 days.
    for at in [DUE, "2027-01-14T09:00:00Z"] {
        let out = pulse(&s, at).await;
        assert_eq!(out["drafted"], 1, "{at}: {out}");
        let id = s
            .list("crm_outreach_draft")
            .await
            .into_iter()
            .find(|d| d["data"]["state"] == "draft")
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned();
        s.run(
            "crm.outreach.reject",
            json!({"id": id, "reason": "هنوز زود است"}),
        )
        .await
        .unwrap();
    }
    let out = pulse(&s, "2027-01-28T09:00:00Z").await;
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"max_followups": 1}));
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 2);
    // A rejected follow-up keeps its marker and the founder's reason.
    for d in &fu {
        assert_eq!(d["state"], "rejected");
        assert_eq!(d["reason"], format!("{FOLLOWUP_REASON}: هنوز زود است"));
    }
}

#[tokio::test]
async fn missing_followup_asset_skips_and_the_rest_still_run() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    // A second business whose opportunity has no demo attached.
    let biz2 = s
        .create(
            "crm_business",
            json!({"name": "کلینیک ماه", "city": "شیراز"}),
        )
        .await
        .unwrap();
    let opp2 = s
        .create(
            "crm_opportunity",
            json!({"business": biz2, "title": "سایت"}),
        )
        .await
        .unwrap();
    send_manual_on(&s, &opp2, PLAIN_TAG, SEND).await;

    // The follow-up asset is not there: both skip, neither is moved.
    settings(&s, json!({"followup_asset_tag": "no-such-asset"})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(
        out["skipped"],
        json!({"followup_asset_missing": 2}),
        "{out}"
    );
    settings(&s, json!({"followup_asset_tag": ""})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(
        out["skipped"],
        json!({"followup_asset_missing": 2}),
        "{out}"
    );
    assert!(followups(&s).await.is_empty());

    // With the asset back, the one without a demo skips with the refusal
    // code and the other is drafted.
    settings(&s, json!({"followup_asset_tag": FU_TAG})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"demo_missing": 1}));
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 1);
    assert_eq!(fu[0]["opportunity"], f.opp);
    assert_eq!(
        opp_field(&s, &opp2, "next_follow_up").await,
        "2026-12-31T09:00:00.000Z"
    );
}

#[tokio::test]
async fn due_exactly_now_counts() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    assert_eq!(
        opp_field(&s, &f.opp, "next_follow_up").await,
        "2026-12-31T09:00:00.000Z"
    );
    // A millisecond early: not due.
    let early = pulse(&s, "2026-12-31T08:59:59.999Z").await;
    assert_eq!(early["drafted"], 0, "{early}");
    let out = pulse(&s, DUE).await;
    assert_eq!(out["drafted"], 1, "{out}");
}

#[tokio::test]
async fn unreadable_follow_up_date_is_not_due() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"next_follow_up": "2026-12-01"}),
    )
    .await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0);
    assert_eq!(out["skipped"], json!({"unreadable_date": 1}));
    assert_eq!(opp_field(&s, &f.opp, "next_follow_up").await, "2026-12-01");
}

#[tokio::test]
async fn stale_flag_set_and_cleared() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 30})).await;
    // A second open opportunity, equally old, with an open draft: not stale.
    let opp2 = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "دوم"}),
        )
        .await
        .unwrap();
    draft_on(&s, &opp2, PLAIN_TAG, "manual", None).await;
    // Everything so far (attach_demo logs an activity) happened long ago.
    for sql in [
        "UPDATE crm_crm_opportunity SET created_at = '2026-11-01T00:00:00.000Z'",
        "UPDATE crm_crm_activity SET created_at = '2026-11-01T00:00:00.000Z',
             data = json_set(data, '$.occurred_at', '2026-11-01T00:00:00.000Z')",
    ] {
        sqlx::query(sql).execute(s.pool()).await.unwrap();
    }
    let now = "2026-12-17T09:00:00Z";
    let out = pulse(&s, now).await;
    assert_eq!(out["stale_marked"], 1, "{out}");
    assert_eq!(opp_field(&s, &f.opp, "stale").await, true);
    assert_eq!(opp_field(&s, &opp2, "stale").await, false);
    // Unchanged: nothing written again.
    let version = s.get("crm_opportunity", &f.opp).await.unwrap()["version"].clone();
    let out = pulse(&s, now).await;
    assert_eq!(out["stale_marked"], 0, "{out}");
    assert_eq!(
        s.get("crm_opportunity", &f.opp).await.unwrap()["version"],
        version
    );
    // A recent activity clears it.
    s.run(
        "crm.log_activity",
        json!({"data": {"opportunity": f.opp, "kind": "call",
                        "occurred_at": "2026-12-16T10:00:00.000Z", "summary": "تماس"}}),
    )
    .await
    .unwrap();
    let out = pulse(&s, now).await;
    assert_eq!(out["stale_cleared"], 1, "{out}");
    assert_eq!(opp_field(&s, &f.opp, "stale").await, false);
    // The activity ages past stale_days: stale again.
    let out = pulse(&s, "2027-01-20T09:00:00Z").await;
    assert_eq!(out["stale_marked"], 1, "{out}");
    // A closed stage is never stale.
    patch(&s, "crm_opportunity", &f.opp, json!({"stage": "won"})).await;
    let out = pulse(&s, "2027-01-20T09:00:00Z").await;
    assert_eq!(out["stale_cleared"], 1, "{out}");
    assert_eq!(opp_field(&s, &f.opp, "stale").await, false);
}

#[tokio::test]
async fn pulse_creates_no_outbox_rows() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_to_contact(&s, &f, "bale").await;
    let outbox = count(&s, "SELECT COUNT(*) FROM outbox").await;
    assert_eq!(outbox, 1);
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(count(&s, "SELECT COUNT(*) FROM outbox").await, outbox);
    let fu = followups(&s).await;
    assert_eq!(fu[0]["state"], "draft");
    assert!(fu[0]["outbox_id"].is_null() && fu[0]["decided_at"].is_null());
}

#[tokio::test]
async fn agent_and_visitor_cannot_run_the_pulse() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    let visitor = Actor::visitor(vec!["*:*".to_owned()]);
    for actor in [s.agent(), visitor] {
        let err = s
            .run_at(&actor, "crm.pulse.run", json!({}), utc(LATER))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "auth.forbidden");
    }
    assert!(followups(&s).await.is_empty());
}

#[tokio::test]
async fn unapproved_followup_asset_skips_with_a_reason() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیش‌نویس", "tag": "followup-draft",
               "status": "draft", "body": FU_BODY}),
    )
    .await
    .unwrap();
    settings(&s, json!({"followup_asset_tag": "followup-draft"})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"followup_asset_missing": 1}));
    assert!(followups(&s).await.is_empty());
    assert_eq!(
        opp_field(&s, &f.opp, "next_follow_up").await,
        "2026-12-31T09:00:00.000Z"
    );
}

#[tokio::test]
async fn empty_link_base_skips_with_a_reason_and_others_still_run() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    // A second business: an opportunity with no demo, also due.
    let biz2 = s
        .create("crm_business", json!({"name": "کلینیک ماه"}))
        .await
        .unwrap();
    let opp2 = s
        .create(
            "crm_opportunity",
            json!({"business": biz2, "title": "سایت"}),
        )
        .await
        .unwrap();
    send_manual_on(&s, &opp2, PLAIN_TAG, SEND).await;
    // A third, untouched for long: the same tick still flags it.
    let biz3 = s
        .create("crm_business", json!({"name": "کلینیک ستاره"}))
        .await
        .unwrap();
    let opp3 = s
        .create(
            "crm_opportunity",
            json!({"business": biz3, "title": "سایت"}),
        )
        .await
        .unwrap();
    sqlx::query(
        "UPDATE crm_crm_opportunity SET created_at = '2026-01-01T00:00:00.000Z' WHERE id = ?",
    )
    .bind(&opp3)
    .execute(s.pool())
    .await
    .unwrap();
    settings(&s, json!({"link_base": ""})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(
        out["skipped"],
        json!({"link_base_missing": 1, "demo_missing": 1})
    );
    assert_eq!(out["stale_marked"], 1, "{out}");
    assert_eq!(opp_field(&s, &opp3, "stale").await, true);
    // With the base back, the one with a demo is drafted.
    settings(&s, json!({"link_base": "https://karbaft.ir"})).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"demo_missing": 1}));
    assert_eq!(followups(&s).await[0]["opportunity"], f.opp);
}

#[tokio::test]
async fn stale_uses_created_at_when_there_is_no_activity() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 30})).await;
    // No attach_demo, so no activity at all on these two.
    let old = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "قدیمی"}),
        )
        .await
        .unwrap();
    let new = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "تازه"}),
        )
        .await
        .unwrap();
    for (id, at) in [
        (&old, "2026-11-01T00:00:00.000Z"),
        (&new, "2026-12-10T00:00:00.000Z"),
    ] {
        sqlx::query("UPDATE crm_crm_opportunity SET created_at = ? WHERE id = ?")
            .bind(at)
            .bind(id)
            .execute(s.pool())
            .await
            .unwrap();
    }
    let out = pulse(&s, "2026-12-17T09:00:00Z").await;
    assert_eq!(opp_field(&s, &old, "stale").await, true, "{out}");
    assert_eq!(opp_field(&s, &new, "stale").await, false, "{out}");
}

#[tokio::test]
async fn an_open_draft_clears_an_existing_stale_flag() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 30})).await;
    sqlx::query("UPDATE crm_crm_opportunity SET created_at = '2026-01-01T00:00:00.000Z'")
        .execute(s.pool())
        .await
        .unwrap();
    sqlx::query(
        "UPDATE crm_crm_activity SET created_at = '2026-01-01T00:00:00.000Z',
             data = json_set(data, '$.occurred_at', '2026-01-01T00:00:00.000Z')",
    )
    .execute(s.pool())
    .await
    .unwrap();
    let now = "2026-12-17T09:00:00Z";
    assert_eq!(pulse(&s, now).await["stale_marked"], 1);
    assert_eq!(opp_field(&s, &f.opp, "stale").await, true);
    // A draft now waits on it (no activity is logged by drafting).
    draft_on(&s, &f.opp, TAG, "manual", None).await;
    let out = pulse(&s, now).await;
    assert_eq!(out["stale_cleared"], 1, "{out}");
    assert_eq!(opp_field(&s, &f.opp, "stale").await, false);
}

#[tokio::test]
async fn batch_limit_is_twenty_drafts_per_tick() {
    let s = site().await;
    let f = fx_on(&s).await;
    // 21 due opportunities, each due a minute later than the one before,
    // each with a sent manual message (written directly: the daily cap and
    // re-contact rule are not what this test is about).
    let mut opps = Vec::new();
    for i in 0..21 {
        let due = format!("2026-12-20T00:{i:02}:00.000Z");
        let opp = s
            .create(
                "crm_opportunity",
                json!({"business": f.biz, "title": format!("فرصت {i}"), "stage": "contacted",
                       "demo_tag": format!("abcdef{i:06}"), "next_follow_up": due}),
            )
            .await
            .unwrap();
        let data = json!({"opportunity": opp, "asset_tag": TAG, "channel": "manual",
                          "body": "سلام", "state": "sent_manual",
                          "decided_at": "2026-12-01T00:00:00.000Z"});
        sqlx::query(
            "INSERT INTO crm_crm_outreach_draft (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')",
        )
        .bind(format!("sent-{i}"))
        .bind(data.to_string())
        .execute(s.pool())
        .await
        .unwrap();
        opps.push(opp);
    }
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 20, "{out}");
    let drafted: Vec<String> = followups(&s)
        .await
        .iter()
        .map(|d| d["opportunity"].as_str().unwrap().to_owned())
        .collect();
    // Oldest due first: the last one waits.
    assert!(!drafted.contains(&opps[20]));
    assert_eq!(
        opp_field(&s, &opps[20], "next_follow_up").await,
        "2026-12-20T00:20:00.000Z"
    );
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(followups(&s).await.len(), 21);
}
