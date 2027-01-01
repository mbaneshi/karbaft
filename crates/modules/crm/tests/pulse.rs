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

/// What the subscription hands `crm.referral.ask` for one opportunity.
async fn ask(s: &Site, opp: &str, now: &str) -> Value {
    s.run_at(
        &system(),
        "crm.referral.ask",
        json!({"entity_type": "crm_opportunity", "entity_id": opp,
               "event": "crm_opportunity.updated", "at": now}),
        utc(now),
    )
    .await
    .unwrap()
}

/// One tick as the site sees it: the pulse, then the referral ask for every
/// opportunity, as its subscription delivers it after any change. The asks
/// written are reported as `referrals_drafted` and their skip codes join the
/// pulse's. A deal that is not won, already stamped, not yet due or switched
/// off is not a skip.
async fn pulse(s: &Site, now: &str) -> Value {
    let mut out = s
        .run_at(&system(), "crm.pulse.run", json!({}), utc(now))
        .await
        .unwrap();
    let ids: Vec<(String,)> = sqlx::query_as("SELECT id FROM crm_crm_opportunity ORDER BY id")
        .fetch_all(s.pool())
        .await
        .unwrap();
    let mut asked = 0;
    for (id,) in ids {
        let r = ask(s, &id, now).await;
        if r["asked"] == true {
            asked += 1;
        } else if let Some(code) = r["skipped"].as_str()
            && !["not_won", "asked", "off"].contains(&code)
        {
            let n = out["skipped"][code].as_u64().unwrap_or(0);
            out["skipped"][code] = json!(n + 1);
        }
    }
    out["referrals_drafted"] = json!(asked);
    out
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
        json!({"ran": false, "drafted": 0, "referrals_drafted": 0, "skipped": {},
               "stale_marked": 0, "stale_cleared": 0})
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

// ------------------------------------------------ referral asks (S6 Task 3)

const REFERRAL_REASON: &str = "درخواست معرفی";
const REF_TAG: &str = "referral-1";
const REF_BODY: &str = "{business} عزیز، اگر از ما راضی هستید ما را به دوستانتان معرفی کنید.";
/// The deal is closed (after [`SEND`]); with `referral_after_days` 30 the
/// referral ask is due at 2027-01-17T09:00:00Z.
const WON: &str = "2026-12-18T09:00:00Z";
const WON_31: &str = "2027-01-18T09:00:00Z";
const WON_29: &str = "2027-01-16T09:00:00Z";

/// [`fx_on`] with the approved referral message switched on.
async fn fx_ref(s: &Site) -> Fx {
    let f = fx_on(s).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": REF_TAG, "tag": REF_TAG,
               "status": "approved", "body": REF_BODY}),
    )
    .await
    .unwrap();
    settings(s, json!({"referral_asset_tag": REF_TAG})).await;
    f
}

async fn mark_won(s: &Site, opp: &str) {
    let out = run_on(
        s,
        "crm.opportunity.mark_won",
        json!({"opportunity": opp, "value_rial": 1_000_000}),
        WON,
    )
    .await
    .unwrap();
    assert_eq!(out["stage"], "payment_received", "{out}");
}

async fn referrals(s: &Site) -> Vec<Value> {
    drafts(s)
        .await
        .into_iter()
        .filter(|d| {
            d["reason"]
                .as_str()
                .unwrap_or("")
                .starts_with(REFERRAL_REASON)
        })
        .collect()
}

async fn set_updated_at(s: &Site, opp: &str, at: &str) {
    sqlx::query("UPDATE crm_crm_opportunity SET updated_at = ? WHERE id = ?")
        .bind(at)
        .bind(opp)
        .execute(s.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn won_deal_gets_one_referral_ask_after_the_wait() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    // 29 days after closing: not yet.
    let out = pulse(&s, WON_29).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({}), "{out}");
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
    // 31 days: exactly one ask, on the inherited channel.
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 1, "{out}");
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({}), "{out}");
    let r = referrals(&s).await;
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["reason"], REFERRAL_REASON);
    assert_eq!(r[0]["state"], "draft");
    assert_eq!(r[0]["asset_tag"], REF_TAG);
    assert_eq!(r[0]["channel"], "manual");
    assert_eq!(r[0]["opportunity"], f.opp);
    assert!(
        r[0]["body"]
            .as_str()
            .unwrap()
            .starts_with("کلینیک آفتاب عزیز")
    );
    assert_eq!(
        opp_field(&s, &f.opp, "referral_asked_at").await,
        "2027-01-18T09:00:00.000Z"
    );
    // Never a follow-up on a closed deal.
    assert!(followups(&s).await.is_empty());
    // A second tick, and one after the draft is rejected: nothing more.
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    let id = s
        .list("crm_outreach_draft")
        .await
        .into_iter()
        .find(|d| d["data"]["reason"] == REFERRAL_REASON)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    s.run("crm.outreach.reject", json!({"id": id, "reason": "بعداً"}))
        .await
        .unwrap();
    let out = pulse(&s, "2027-03-01T09:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    let r = referrals(&s).await;
    assert_eq!(r.len(), 1);
    // A rejected referral keeps its marker first.
    assert_eq!(r[0]["reason"], format!("{REFERRAL_REASON}: بعداً"));
}

#[tokio::test]
async fn referral_inherits_channel_and_contact() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_to_contact(&s, &f, "bale").await;
    mark_won(&s, &f.opp).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 1, "{out}");
    let r = referrals(&s).await;
    assert_eq!(r[0]["channel"], "bale");
    assert_eq!(r[0]["contact"], f.contact);
}

#[tokio::test]
async fn onboarding_is_eligible_and_updated_at_is_the_clock_without_won_at() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    // Closed through the form: no won_at, so the row's updated_at counts.
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "onboarding"}),
    )
    .await;
    assert!(opp_field(&s, &f.opp, "won_at").await.is_null());
    set_updated_at(&s, &f.opp, "2026-12-10T00:00:00.000Z").await;
    let out = pulse(&s, "2027-01-05T00:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    let out = pulse(&s, "2027-01-10T00:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 1, "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
}

#[tokio::test]
async fn unreadable_referral_clock_is_skipped() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "won", "won_at": "دیروز"}),
    )
    .await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_date": 1}));
}

#[tokio::test]
async fn referrals_off_when_the_asset_tag_is_empty() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({}), "{out}");
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
}

#[tokio::test]
async fn unapproved_or_missing_referral_asset_is_skipped() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیش‌نویس", "tag": "referral-draft",
               "status": "draft", "body": REF_BODY}),
    )
    .await
    .unwrap();
    for tag in ["referral-draft", "no-such-asset"] {
        settings(&s, json!({"referral_asset_tag": tag})).await;
        let out = pulse(&s, WON_31).await;
        assert_eq!(out["referrals_drafted"], 0, "{tag}: {out}");
        assert_eq!(out["skipped"], json!({"referral_asset_missing": 1}));
    }
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
}

#[tokio::test]
async fn referral_skips_dnc_no_prior_outreach_and_open_draft() {
    // The business said no.
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["skipped"], json!({"dnc": 1}), "{out}");
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());

    // Never written to.
    let s = site().await;
    let f = fx_ref(&s).await;
    mark_won(&s, &f.opp).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["skipped"], json!({"no_prior_outreach": 1}), "{out}");
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());

    // A message still waits on it.
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    draft_on(&s, &f.opp, TAG, "manual", None).await;
    mark_won(&s, &f.opp).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["skipped"], json!({"open_draft": 1}), "{out}");
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
}

#[tokio::test]
async fn an_open_referral_blocks_a_follow_up_and_is_not_counted_by_max_followups() {
    let s = site().await;
    let f = fx_ref(&s).await;
    settings(&s, json!({"max_followups": 1})).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    // The deal is reopened by hand with a follow-up due.
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "contacted", "next_follow_up": "2027-01-18T00:00:00.000Z"}),
    )
    .await;
    // The open referral counts as an open draft.
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["skipped"], json!({"open_draft": 1}), "{out}");
    // Rejected, it is not a follow-up: the cap of one still allows one.
    let id = s
        .list("crm_outreach_draft")
        .await
        .into_iter()
        .find(|d| d["data"]["reason"] == REFERRAL_REASON)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    s.run("crm.outreach.reject", json!({"id": id, "reason": ""}))
        .await
        .unwrap();
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(followups(&s).await.len(), 1);
}

#[tokio::test]
async fn generic_writes_cannot_carry_the_referral_marker() {
    let s = site().await;
    let f = fx_ref(&s).await;
    let base = json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual", "body": "سلام"});
    for reason in [REFERRAL_REASON, "درخواست معرفی: x"] {
        let mut data = base.clone();
        data["reason"] = json!(reason);
        let err = s.create("crm_outreach_draft", data).await.unwrap_err();
        assert!(err.to_string().contains("outreach"), "{err}");
    }
    // Nor can an ordinary draft be turned into a referral.
    let id = draft_on(&s, &f.opp, TAG, "manual", None).await;
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    let mut data = row["data"].clone();
    data["reason"] = json!(REFERRAL_REASON);
    let err = s
        .run(
            "crm_outreach_draft.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .unwrap_err();
    assert!(err.to_string().contains("outreach"), "{err}");
}

#[tokio::test]
async fn a_pulse_referral_keeps_its_reason_but_its_body_is_editable() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    let row = s
        .list("crm_outreach_draft")
        .await
        .into_iter()
        .find(|d| d["data"]["reason"] == REFERRAL_REASON)
        .unwrap();
    let id = row["id"].as_str().unwrap().to_owned();
    let mut data = row["data"].clone();
    data["reason"] = json!("یادداشت");
    assert!(
        s.run(
            "crm_outreach_draft.update",
            json!({"id": id, "data": data, "version": row["version"]}),
        )
        .await
        .is_err()
    );
    patch(&s, "crm_outreach_draft", &id, json!({"body": "متن تازه"})).await;
    let d = s.get("crm_outreach_draft", &id).await.unwrap()["data"].clone();
    assert_eq!(d["body"], "متن تازه");
    assert_eq!(d["reason"], REFERRAL_REASON);
}

#[tokio::test]
async fn referral_asks_are_not_held_to_the_follow_up_batch() {
    let s = site().await;
    let f = fx_ref(&s).await;
    // 15 due follow-ups and 6 won deals past the wait, each with a sent
    // manual message written directly.
    let mut won = Vec::new();
    for i in 0..21 {
        let data = if i < 15 {
            json!({"business": f.biz, "title": format!("فرصت {i}"), "stage": "contacted",
                   "demo_tag": format!("abcdef{i:06}"),
                   "next_follow_up": format!("2026-12-20T00:{i:02}:00.000Z")})
        } else {
            json!({"business": f.biz, "title": format!("فرصت {i}"), "stage": "won",
                   "won_at": format!("2026-11-01T00:{i:02}:00.000Z")})
        };
        let opp = s.create("crm_opportunity", data).await.unwrap();
        let sent = json!({"opportunity": opp, "asset_tag": TAG, "channel": "manual",
                          "body": "سلام", "state": "sent_manual",
                          "decided_at": "2026-10-01T00:00:00.000Z"});
        sqlx::query(
            "INSERT INTO crm_crm_outreach_draft (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', '2026-10-01T00:00:00.000Z', '2026-10-01T00:00:00.000Z')",
        )
        .bind(format!("sent-{i}"))
        .bind(sent.to_string())
        .execute(s.pool())
        .await
        .unwrap();
        if i >= 15 {
            won.push(opp);
        }
    }
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 15, "{out}");
    assert_eq!(out["referrals_drafted"], 6, "{out}");
    assert_eq!(referrals(&s).await.len(), 6);
    for opp in &won {
        assert!(opp_field(&s, opp, "referral_asked_at").await.is_string());
    }
    let out = pulse(&s, LATER).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
}

// ------------------------- the referral ask on its subscription (ADR 0049)

/// The live run-once jobs of the CRM as `(key, command, run_at)`.
async fn waiting_jobs(s: &Site) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT key, command, run_at FROM job_once
         WHERE module = 'crm' AND status = 'pending' ORDER BY run_at, key",
    )
    .fetch_all(s.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn the_module_declares_its_referral_subscriptions() {
    let s = site().await;
    // The offer's own subscription is beside them.
    let subs: Vec<_> = s
        .subscriptions()
        .into_iter()
        .filter(|(_, d)| d.name.starts_with("crm.referral."))
        .collect();
    let events: Vec<&str> = subs.iter().map(|(_, d)| d.event).collect();
    assert_eq!(
        events,
        ["crm_opportunity.updated", "crm_opportunity.created"]
    );
    for (module, d) in subs {
        assert_eq!(module, "crm");
        assert_eq!(d.command, "crm.referral.ask");
        assert_eq!(d.perms, ["crm:system"]);
        assert!(d.delay.is_zero());
    }
}

#[tokio::test]
async fn a_deal_won_today_waits_in_one_job_until_it_is_due() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    let out = ask(&s, &f.opp, WON).await;
    assert_eq!(out["asked"], false, "{out}");
    assert_eq!(out["scheduled"], "2027-01-17T09:00:00.000Z", "{out}");
    // A second event for the same deal schedules nothing new.
    ask(&s, &f.opp, WON_29).await;
    let jobs = waiting_jobs(&s).await;
    assert_eq!(jobs.len(), 1, "{jobs:?}");
    assert!(jobs[0].0.starts_with(&format!("referral:{}:d", f.opp)));
    assert_eq!(jobs[0].1, "crm.referral.ask");
    assert_eq!(jobs[0].2, "2027-01-17T09:00:00.000Z");
    assert!(referrals(&s).await.is_empty());
    // The job's run writes the ask, also when it starts a moment early.
    let out = ask(&s, &f.opp, "2027-01-17T08:59:59.999Z").await;
    assert_eq!(out["asked"], true, "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
}

#[tokio::test]
async fn a_due_deal_that_cannot_be_asked_is_tried_daily_for_thirty_days() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    settings(&s, json!({"pulse_enabled": false})).await;
    let out = ask(&s, &f.opp, WON_31).await;
    assert_eq!(
        out,
        json!({"asked": false, "skipped": "off", "retry": true})
    );
    // More events for the same deal that day join the one waiting job.
    ask(&s, &f.opp, "2027-01-18T11:00:00Z").await;
    ask(&s, &f.opp, "2027-01-18T15:00:00Z").await;
    let jobs = waiting_jobs(&s).await;
    assert_eq!(jobs.len(), 1, "{jobs:?}");
    assert_eq!(jobs[0].2, "2027-01-19T09:00:00.000Z");
    // Switched on meanwhile: the next try asks.
    settings(&s, json!({"pulse_enabled": true})).await;
    assert_eq!(ask(&s, &f.opp, "2027-01-19T09:00:00Z").await["asked"], true);

    // Another deal stays off: thirty days past its due time it is dropped.
    let (_, opp2) = second_due(&s, "کلینیک ماه").await;
    mark_won(&s, &opp2).await;
    settings(&s, json!({"referral_asset_tag": ""})).await;
    let before = waiting_jobs(&s).await.len();
    let out = ask(&s, &opp2, "2027-02-16T09:00:00Z").await;
    assert_eq!(out, json!({"asked": false, "skipped": "off"}));
    assert_eq!(waiting_jobs(&s).await.len(), before);
}

#[tokio::test]
async fn winning_a_deal_reaches_the_ask_through_the_subscription() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    let scanner = Actor {
        perms: vec!["subscription:system".into()],
        ..Actor::system()
    };
    let scan = async |now: &str| {
        s.run_at(&scanner, "subscription.scan", json!({}), utc(now))
            .await
            .unwrap()["scheduled"]
            .clone()
    };
    // The first pass only places the bookmarks: nothing older fires.
    assert_eq!(scan(SEND).await, 0);
    mark_won(&s, &f.opp).await;
    assert_eq!(scan(WON).await, 1);
    assert_eq!(scan(WON).await, 0);
    let jobs = waiting_jobs(&s).await;
    assert_eq!(jobs.len(), 1, "{jobs:?}");
    assert!(jobs[0].0.starts_with("sub:crm.referral.updated:"));
    assert_eq!(jobs[0].1, "crm.referral.ask");
    let (input,): (String,) = sqlx::query_as("SELECT input FROM job_once WHERE module = 'crm'")
        .fetch_one(s.pool())
        .await
        .unwrap();
    let input: Value = serde_json::from_str(&input).unwrap();
    assert_eq!(input["entity_type"], "crm_opportunity");
    assert_eq!(input["entity_id"], f.opp);
    // What the job runner does with it.
    let out = s
        .run_at(&system(), "crm.referral.ask", input, utc(WON))
        .await
        .unwrap();
    assert_eq!(out["scheduled"], "2027-01-17T09:00:00.000Z", "{out}");
}

/// The generic update with `fields` over the stored data, not unwrapped.
async fn try_patch(s: &Site, type_: &str, id: &str, fields: Value) -> Result<Value, CommandError> {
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
}

fn refused_by_the_guard(r: Result<Value, CommandError>) {
    match r {
        Err(CommandError::Other(e)) => {
            assert!(e.to_string().contains("outreach"), "{e}");
        }
        other => panic!("expected the outreach guard to refuse, got {other:?}"),
    }
}

/// The id of the one pulse referral draft.
async fn referral_id(s: &Site) -> String {
    s.list("crm_outreach_draft")
        .await
        .into_iter()
        .find(|d| {
            d["data"]["reason"]
                .as_str()
                .unwrap_or("")
                .starts_with(REFERRAL_REASON)
        })
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// Decides the open referral (reject) so no open draft hides the check
/// under test.
async fn reject_referral(s: &Site) {
    let id = referral_id(s).await;
    s.run("crm.outreach.reject", json!({"id": id, "reason": "بعداً"}))
        .await
        .unwrap();
}

#[tokio::test]
async fn clearing_referral_asked_at_by_a_generic_edit_does_not_ask_again() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    let before_ask = s.get("crm_opportunity", &f.opp).await.unwrap()["data"].clone();
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    // Still open: a cleared stamp meets the open draft first, nothing new.
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"referral_asked_at": ""}),
    )
    .await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
    // Decided, then the stamp cleared again by a generic edit.
    reject_referral(&s).await;
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"referral_asked_at": null}),
    )
    .await;
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
    let out = pulse(&s, "2027-03-01T09:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"already_asked": 1}), "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
    // A revision restore: the whole pre-ask data written back.
    let row = s.get("crm_opportunity", &f.opp).await.unwrap();
    s.run(
        "crm_opportunity.update",
        json!({"id": f.opp, "data": before_ask, "version": row["version"]}),
    )
    .await
    .unwrap();
    let out = pulse(&s, "2027-03-02T09:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"already_asked": 1}), "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
}

#[tokio::test]
async fn a_rejected_referral_still_counts_as_asked() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    reject_referral(&s).await;
    let r = referrals(&s).await;
    assert_eq!(r[0]["state"], "rejected");
    assert_eq!(r[0]["reason"], format!("{REFERRAL_REASON}: بعداً"));
    // Empty the stamp behind the kernel's back too: the draft is the record.
    sqlx::query(
        "UPDATE crm_crm_opportunity SET data = json_remove(data, '$.referral_asked_at') WHERE id = ?",
    )
    .bind(&f.opp)
    .execute(s.pool())
    .await
    .unwrap();
    let out = pulse(&s, "2027-03-01T09:00:00Z").await;
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"already_asked": 1}), "{out}");
    assert_eq!(referrals(&s).await.len(), 1);
}

#[tokio::test]
async fn generic_delete_of_a_pulse_referral_is_refused() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    let id = referral_id(&s).await;
    let v = s.get("crm_outreach_draft", &id).await.unwrap()["version"].clone();
    refused_by_the_guard(
        s.run("crm_outreach_draft.delete", json!({"id": id, "version": v}))
            .await,
    );
    assert!(s.get("crm_outreach_draft", &id).await.is_some());
}

#[tokio::test]
async fn generic_update_cannot_move_a_referral_to_another_opportunity() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    assert_eq!(pulse(&s, WON_31).await["referrals_drafted"], 1);
    let id = referral_id(&s).await;
    let other = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "فروشگاه"}),
        )
        .await
        .unwrap();
    let before = s.get("crm_outreach_draft", &id).await.unwrap()["data"].clone();
    refused_by_the_guard(
        try_patch(&s, "crm_outreach_draft", &id, json!({"opportunity": other})).await,
    );
    refused_by_the_guard(
        try_patch(
            &s,
            "crm_outreach_draft",
            &id,
            json!({"opportunity": other, "body": "متن تازه"}),
        )
        .await,
    );
    assert_eq!(
        s.get("crm_outreach_draft", &id).await.unwrap()["data"],
        before
    );
}

#[tokio::test]
async fn pulse_off_with_a_referral_due_drafts_nothing() {
    let s = site().await;
    let f = fx_ref(&s).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    settings(&s, json!({"pulse_enabled": false})).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["ran"], false, "{out}");
    assert_eq!(out["referrals_drafted"], 0, "{out}");
    assert!(referrals(&s).await.is_empty());
    assert!(opp_field(&s, &f.opp, "referral_asked_at").await.is_null());
}

// ------------------------------------- one unreadable row (#566)

/// A second business and opportunity with a demo and a sent manual
/// message, so its follow-up is due at [`DUE`] like the fixture's.
async fn second_due(s: &Site, name: &str) -> (String, String) {
    let biz = s
        .create("crm_business", json!({"name": name, "city": "شیراز"}))
        .await
        .unwrap();
    let opp = s
        .create("crm_opportunity", json!({"business": biz, "title": "سایت"}))
        .await
        .unwrap();
    s.run(
        "crm.opportunity.attach_demo",
        json!({"opportunity": opp, "demo_url": "https://mah.karbaft.ir"}),
    )
    .await
    .unwrap();
    send_manual_on(s, &opp, TAG, SEND).await;
    (biz, opp)
}

/// Raw SQL on the site's database, as a bad import or an old row would
/// leave it.
async fn raw(s: &Site, sql: &'static str, id: &str) {
    sqlx::query(sql).bind(id).execute(s.pool()).await.unwrap();
}

/// What a skipped bad row must not leave: no pulse draft, no new version
/// and no event of its own, and no unused guard seal.
struct Untouched {
    opp: String,
    version: Value,
    events: i64,
}

async fn untouched(s: &Site, opp: &str) -> Untouched {
    Untouched {
        opp: opp.to_owned(),
        version: s.get("crm_opportunity", opp).await.unwrap()["version"].clone(),
        events: events_of(s, opp).await,
    }
}

async fn events_of(s: &Site, id: &str) -> i64 {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM event_log WHERE entity_id = ?")
        .bind(id)
        .fetch_one(s.pool())
        .await
        .unwrap();
    n
}

impl Untouched {
    async fn check(&self, s: &Site) {
        let marked: Vec<Value> = drafts(s)
            .await
            .into_iter()
            .filter(|d| {
                d["opportunity"] == self.opp.as_str()
                    && d["reason"].as_str().is_some_and(|r| {
                        r.starts_with(FOLLOWUP_REASON) || r.starts_with(REFERRAL_REASON)
                    })
            })
            .collect();
        assert!(marked.is_empty(), "a skipped row got a draft: {marked:?}");
        assert_eq!(
            s.get("crm_opportunity", &self.opp).await.unwrap()["version"],
            self.version,
            "a skipped row was written"
        );
        assert_eq!(events_of(s, &self.opp).await, self.events);
        assert_eq!(count(s, "SELECT COUNT(*) FROM crm_outreach_seal").await, 0);
    }
}

#[tokio::test]
async fn a_deleted_business_skips_its_row_and_the_rest_still_run() {
    let s = site().await;
    let f = fx_on(&s).await;
    // Far off, so the stale pass does not touch these rows.
    settings(&s, json!({"stale_days": 365})).await;
    send_manual(&s, &f).await;
    let (biz2, opp2) = second_due(&s, "کلینیک ماه").await;
    // Due first, so the healthy one comes after the bad one.
    raw(
        &s,
        "UPDATE crm_crm_opportunity
         SET data = json_set(data, '$.next_follow_up', '2026-12-30T09:00:00.000Z') WHERE id = ?",
        &opp2,
    )
    .await;
    raw(&s, "DELETE FROM crm_crm_business WHERE id = ?", &biz2).await;
    let bad = untouched(&s, &opp2).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_row": 1}), "{out}");
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 1);
    assert_eq!(fu[0]["opportunity"], f.opp);
    assert_eq!(
        opp_field(&s, &opp2, "next_follow_up").await,
        "2026-12-30T09:00:00.000Z"
    );
    bad.check(&s).await;
    // And again on the next tick: still skipped, never a failed tick.
    let again = pulse(&s, LATER).await;
    assert_eq!(again["skipped"], json!({"unreadable_row": 1}), "{again}");
    bad.check(&s).await;
}

#[tokio::test]
async fn an_unreadable_business_skips_its_row() {
    // A "no" with an odd value is a no; a name that is no text can't be read.
    for (sql, why) in [
        (
            "UPDATE crm_crm_business SET data = json_set(data, '$.name', 5) WHERE id = ?",
            "unreadable_row",
        ),
        (
            "UPDATE crm_crm_business SET data = json_set(data, '$.do_not_contact', 'شاید') WHERE id = ?",
            "dnc",
        ),
    ] {
        let s = site().await;
        let f = fx_on(&s).await;
        settings(&s, json!({"stale_days": 365})).await;
        send_manual(&s, &f).await;
        let (biz2, opp2) = second_due(&s, "کلینیک ماه").await;
        raw(&s, sql, &biz2).await;
        let bad = untouched(&s, &opp2).await;
        let out = pulse(&s, LATER).await;
        assert_eq!(out["drafted"], 1, "{out}");
        assert_eq!(out["skipped"], json!({ why: 1 }), "{out}");
        bad.check(&s).await;
    }
}

#[tokio::test]
async fn an_invalid_opportunity_skips_its_follow_up_and_leaves_no_draft() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 365})).await;
    send_manual(&s, &f).await;
    let (_, opp2) = second_due(&s, "کلینیک ماه").await;
    // An empty title fails the schema only when the stamp is written back,
    // after its draft was made: the skip must take that draft back too.
    raw(
        &s,
        "UPDATE crm_crm_opportunity
         SET data = json_set(data, '$.title', '', '$.next_follow_up', '2026-12-30T09:00:00.000Z')
         WHERE id = ?",
        &opp2,
    )
    .await;
    let bad = untouched(&s, &opp2).await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_row": 1}), "{out}");
    let fu = followups(&s).await;
    assert_eq!(fu.len(), 1);
    assert_eq!(fu[0]["opportunity"], f.opp);
    assert_eq!(
        opp_field(&s, &f.opp, "next_follow_up").await,
        "2027-01-15T09:00:00.000Z"
    );
    assert_eq!(
        opp_field(&s, &opp2, "next_follow_up").await,
        "2026-12-30T09:00:00.000Z"
    );
    bad.check(&s).await;
}

#[tokio::test]
async fn an_invalid_won_deal_skips_its_referral_and_leaves_no_draft() {
    let s = site().await;
    let f = fx_ref(&s).await;
    settings(&s, json!({"stale_days": 365})).await;
    send_manual(&s, &f).await;
    mark_won(&s, &f.opp).await;
    let (_, opp2) = second_due(&s, "کلینیک ماه").await;
    mark_won(&s, &opp2).await;
    // Closed first, so it comes before the healthy one.
    raw(
        &s,
        "UPDATE crm_crm_opportunity
         SET data = json_set(data, '$.title', '', '$.won_at', '2026-12-17T09:00:00.000Z')
         WHERE id = ?",
        &opp2,
    )
    .await;
    let bad = untouched(&s, &opp2).await;
    let out = pulse(&s, WON_31).await;
    assert_eq!(out["referrals_drafted"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_row": 1}), "{out}");
    let r = referrals(&s).await;
    assert_eq!(r.len(), 1);
    assert_eq!(r[0]["opportunity"], f.opp);
    assert!(opp_field(&s, &opp2, "referral_asked_at").await.is_null());
    // No draft and no write to the row; its one new event says the ask
    // waits for another try.
    let marked = referrals(&s).await;
    assert!(marked.iter().all(|d| d["opportunity"] != opp2.as_str()));
    assert_eq!(
        s.get("crm_opportunity", &opp2).await.unwrap()["version"],
        bad.version
    );
    assert_eq!(events_of(&s, &opp2).await, bad.events + 1);
    assert_eq!(count(&s, "SELECT COUNT(*) FROM crm_outreach_seal").await, 0);
}

#[tokio::test]
async fn an_invalid_opportunity_skips_the_stale_flag_and_the_rest_are_flagged() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 30})).await;
    let bad_opp = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "قدیمی"}),
        )
        .await
        .unwrap();
    for sql in [
        "UPDATE crm_crm_opportunity SET created_at = '2026-11-01T00:00:00.000Z'",
        "UPDATE crm_crm_activity SET created_at = '2026-11-01T00:00:00.000Z',
             data = json_set(data, '$.occurred_at', '2026-11-01T00:00:00.000Z')",
    ] {
        sqlx::query(sql).execute(s.pool()).await.unwrap();
    }
    raw(
        &s,
        "UPDATE crm_crm_opportunity SET data = json_set(data, '$.title', '') WHERE id = ?",
        &bad_opp,
    )
    .await;
    let bad = untouched(&s, &bad_opp).await;
    let out = pulse(&s, "2026-12-17T09:00:00Z").await;
    assert_eq!(out["stale_marked"], 1, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_row": 1}), "{out}");
    assert_eq!(opp_field(&s, &f.opp, "stale").await, true);
    assert_eq!(opp_field(&s, &bad_opp, "stale").await, false);
    bad.check(&s).await;
}

/// #582: stored data that is not JSON at all makes `json_extract` raise an
/// error. The tick leaves the row out of its candidate queries and counts it
/// once, and the other rows are still drafted, asked and flagged. The
/// referral ask runs per opportunity from its events; asked for this row
/// directly (as the `pulse` helper here does for every row), it answers
/// `unreadable_row` and writes nothing.
#[tokio::test]
async fn an_opportunity_that_is_not_json_is_counted_once_and_the_rest_still_run() {
    let s = site().await;
    let f = fx_ref(&s).await;
    settings(&s, json!({"pulse_enabled": true, "stale_days": 30})).await;
    send_manual(&s, &f).await;
    // A won deal whose referral ask is due, and an old open one to flag.
    let (_, won) = second_due(&s, "کلینیک ماه").await;
    mark_won(&s, &won).await;
    let old = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "قدیمی"}),
        )
        .await
        .unwrap();
    raw(
        &s,
        "UPDATE crm_crm_opportunity SET created_at = '2026-01-01T00:00:00.000Z' WHERE id = ?",
        &old,
    )
    .await;
    let bad_opp = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "خراب"}),
        )
        .await
        .unwrap();
    // The table's expression indexes (the reference index on `business`,
    // the unique one on `demo_tag`) read the data with `json_extract`, so
    // today SQLite refuses this write. Drop them to stand for a database
    // where the row got in while they were absent.
    let indexes: Vec<(String,)> = sqlx::query_as(
        "SELECT name FROM sqlite_master WHERE type = 'index'
         AND tbl_name = 'crm_crm_opportunity' AND sql LIKE '%json_extract%'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    assert!(!indexes.is_empty());
    for (name,) in indexes {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
            .execute(s.pool())
            .await
            .unwrap();
    }
    raw(
        &s,
        "UPDATE crm_crm_opportunity SET data = 'not json' WHERE id = ?",
        &bad_opp,
    )
    .await;
    let events = events_of(&s, &bad_opp).await;

    let out = pulse(&s, WON_31).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(out["referrals_drafted"], 1, "{out}");
    assert_eq!(out["stale_marked"], 1, "{out}");
    // Once by the tick, once by the helper's direct referral ask of the row.
    assert_eq!(out["skipped"], json!({"unreadable_row": 2}), "{out}");
    assert_eq!(opp_field(&s, &old, "stale").await, true);
    // The bad row is as it was: same text, no event of its own.
    let (data,): (String,) = sqlx::query_as("SELECT data FROM crm_crm_opportunity WHERE id = ?")
        .bind(&bad_opp)
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(data, "not json");
    assert_eq!(events_of(&s, &bad_opp).await, events);

    // Still counted on the next tick, so it stays visible until fixed.
    let again = pulse(&s, WON_31).await;
    assert_eq!(again["skipped"]["unreadable_row"], 2, "{again}");
    let tick = s
        .run_at(&system(), "crm.pulse.run", json!({}), utc(WON_31))
        .await
        .unwrap();
    assert_eq!(tick["skipped"], json!({"unreadable_row": 1}), "{tick}");
}

#[tokio::test]
async fn a_database_failure_still_fails_the_tick_and_writes_nothing() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    // An open opportunity with no draft, so the stale pass reads activities.
    s.create(
        "crm_opportunity",
        json!({"business": f.biz, "title": "دوم"}),
    )
    .await
    .unwrap();
    // The stale pass reads this table after the follow-up was drafted: a
    // real SQL error there must fail the tick and roll the draft back.
    sqlx::query("DROP TABLE crm_crm_activity")
        .execute(s.pool())
        .await
        .unwrap();
    let version = s.get("crm_opportunity", &f.opp).await.unwrap()["version"].clone();
    let err = s
        .run_at(&system(), "crm.pulse.run", json!({}), utc(LATER))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "internal", "{err}");
    assert!(followups(&s).await.is_empty());
    assert_eq!(
        s.get("crm_opportunity", &f.opp).await.unwrap()["version"],
        version
    );
}

#[tokio::test]
async fn a_database_failure_inside_a_row_savepoint_fails_the_tick() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 365})).await;
    send_manual(&s, &f).await;
    let (_, opp2) = second_due(&s, "کلینیک ماه").await;
    // Due after the fixture's, so the fixture's row is drafted first.
    raw(
        &s,
        "UPDATE crm_crm_opportunity
         SET data = json_set(data, '$.next_follow_up', '2026-12-31T10:00:00.000Z') WHERE id = ?",
        &opp2,
    )
    .await;
    // A database error on the second row's draft insert, after its seal was
    // written: inside the open savepoint, not a row the schema refuses.
    let trigger = format!(
        "CREATE TRIGGER test_boom BEFORE INSERT ON crm_crm_outreach_draft
         WHEN json_extract(NEW.data, '$.opportunity') = '{opp2}'
         BEGIN SELECT RAISE(ABORT, 'boom'); END"
    );
    sqlx::query(sqlx::AssertSqlSafe(trigger))
        .execute(s.pool())
        .await
        .unwrap();
    let version = s.get("crm_opportunity", &f.opp).await.unwrap()["version"].clone();
    let err = s
        .run_at(&system(), "crm.pulse.run", json!({}), utc(LATER))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "internal", "{err}");
    // The row drafted earlier in the same tick is gone with it.
    assert!(followups(&s).await.is_empty());
    assert_eq!(
        s.get("crm_opportunity", &f.opp).await.unwrap()["version"],
        version
    );
    assert_eq!(count(&s, "SELECT COUNT(*) FROM crm_outreach_seal").await, 0);
}

#[tokio::test]
async fn a_refused_draft_create_on_an_otherwise_empty_tick_commits_nothing() {
    let s = site().await;
    let f = fx_on(&s).await;
    settings(&s, json!({"stale_days": 365})).await;
    send_manual(&s, &f).await;
    // A tag too short for a draft (min 3), stored past the settings form:
    // the draft create is refused by the schema after its seal is written.
    for sql in [
        "UPDATE crm_crm_outreach_settings SET data = json_set(data, '$.followup_asset_tag', 'x')",
        "UPDATE crm_crm_growth_asset SET data = json_set(data, '$.tag', 'x')
         WHERE json_extract(data, '$.tag') = 'followup-1'",
    ] {
        sqlx::query(sql).execute(s.pool()).await.unwrap();
    }
    let bad = untouched(&s, &f.opp).await;
    let events = count(&s, "SELECT COUNT(*) FROM event_log").await;
    let out = pulse(&s, LATER).await;
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"unreadable_row": 1}), "{out}");
    assert_eq!(out["stale_marked"], 0, "{out}");
    bad.check(&s).await;
    assert_eq!(count(&s, "SELECT COUNT(*) FROM event_log").await, events);
}

#[tokio::test]
async fn the_module_declares_its_pulse_job() {
    let s = site().await;
    let jobs = s.jobs();
    let (module, job) = jobs
        .iter()
        .find(|(_, j)| j.name == "crm.pulse")
        .expect("the pulse job is declared");
    assert_eq!(module, "crm");
    assert_eq!(job.command, "crm.pulse.run");
    assert_eq!(job.every, std::time::Duration::from_secs(10 * 60));
    assert_eq!(job.perms, &["crm:system"]);
}

/// Removes a field from a stored row: a row of before the field existed.
async fn without(s: &Site, table: &str, id: &str, field: &str) {
    let sql = format!("UPDATE {table} SET data = json_remove(data, '$.{field}') WHERE id = ?");
    let done = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .execute(s.pool())
        .await
        .unwrap();
    assert_eq!(done.rows_affected(), 1);
}

#[tokio::test]
async fn a_deal_without_a_stage_is_open_and_a_draft_without_a_state_waits() {
    let s = site().await;
    let f = fx_on(&s).await;
    send_manual(&s, &f).await;
    without(&s, "crm_crm_opportunity", &f.opp, "stage").await;
    let waiting = draft_on(&s, &f.opp, TAG, "manual", None).await;
    without(&s, "crm_crm_outreach_draft", &waiting, "state").await;
    let out = pulse(&s, DUE).await;
    assert_eq!(out["drafted"], 0, "{out}");
    assert_eq!(out["skipped"], json!({"open_draft": 1}), "{out}");
    // A year on it still waits, so the deal isn't stale.
    let year = "2027-12-31T09:00:00Z";
    assert_eq!(pulse(&s, year).await["stale_marked"], 0);
    let input = json!({"id": waiting, "reason": "x"});
    let out = run_on(&s, "crm.outreach.reject", input, DUE).await.unwrap();
    assert!(out["refused"].is_null(), "{out}");
    let out = pulse(&s, DUE).await;
    assert_eq!(out["drafted"], 1, "the deal without a stage is due: {out}");
}

#[tokio::test]
async fn of_two_messages_decided_at_once_the_later_written_gives_the_channel() {
    let s = site().await;
    let f = fx_on(&s).await;
    let decided = "2026-12-17T09:00:00.000Z";
    for (n, channel) in [(1, "sms"), (2, "manual")] {
        let data = json!({"opportunity": f.opp, "asset_tag": TAG, "channel": channel,
                          "contact": f.contact, "body": "x", "state": "sent",
                          "decided_at": decided});
        sqlx::query(
            "INSERT INTO crm_crm_outreach_draft (id, data, version, search_key, created_at, updated_at)
             VALUES (?, ?, 1, '', ?3, ?3)",
        )
        .bind(format!("sent-{n}"))
        .bind(data.to_string())
        .bind(decided)
        .execute(s.pool())
        .await
        .unwrap();
    }
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"next_follow_up": decided}),
    )
    .await;
    let out = pulse(&s, DUE).await;
    assert_eq!(out["drafted"], 1, "{out}");
    assert_eq!(followups(&s).await[0]["channel"], "manual");
}

#[tokio::test]
async fn an_activity_whose_day_cannot_be_read_counts_from_when_it_was_written() {
    let s = site().await;
    let f = fx_on(&s).await;
    let day = async |at: &str| {
        // Written on the day of the tick, whatever day it names.
        sqlx::query(
            "UPDATE crm_crm_activity SET created_at = ?, data = json_set(data, '$.occurred_at', ?)",
        )
        .bind("2026-12-31T08:00:00.000Z")
        .bind(at)
        .execute(s.pool())
        .await
        .unwrap();
        pulse(&s, DUE).await;
        opp_field(&s, &f.opp, "stale").await
    };
    assert_eq!(day("2026-01-01T00:00:00.000Z").await, true);
    assert_eq!(day("some day").await, false);
}
