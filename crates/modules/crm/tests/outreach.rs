//! S4 outreach end to end on the SDK test kit: drafting from an approved
//! message asset, the founder's approval (refusals included), sending
//! through the outbox, the manual channel, replies and reconciliation.

use chrono::{DateTime, Utc};
use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, CommandError, Value, json, sqlx};
use karb_module_crm::Crm;

const TAG: &str = "dental-msg-1";
const BODY: &str = "سلام {business}، نمونهٔ سایت شما: {demo_link}";
const MOBILE: &str = "09121234567";
const BALE: &str = "551234777";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

/// 2026-12-17 12:30 in Tehran (UTC+3:30): inside the default sending hours.
const DAYTIME: &str = "2026-12-17T09:00:00Z";

fn utc(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

/// Runs a command as the owner with the clock frozen at `now`.
async fn run_on(s: &Site, cmd: &str, input: Value, now: &str) -> Result<Value, CommandError> {
    s.run_at(s.owner(), cmd, input, utc(now)).await
}

/// Runs a command at [`DAYTIME`], so no test depends on the wall clock.
async fn run_day(s: &Site, cmd: &str, input: Value) -> Result<Value, CommandError> {
    run_on(s, cmd, input, DAYTIME).await
}

struct Fx {
    biz: String,
    opp: String,
    /// A contact with a mobile and a Bale id.
    contact: String,
    demo_tag: String,
}

/// A business, an opportunity with a demo attached, a contact with a
/// mobile and a Bale id, an approved message asset and settings with a
/// link base (cold SMS off).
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
    let out = s
        .run(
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
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام اول", "tag": TAG,
               "status": "approved", "body": BODY}),
    )
    .await
    .unwrap();
    s.run(
        "crm.outreach.settings_set",
        json!({"link_base": "https://karbaft.ir", "recontact_days": 0}),
    )
    .await
    .unwrap();
    Fx {
        biz,
        opp,
        contact,
        demo_tag: out["tag"].as_str().unwrap().to_owned(),
    }
}

async fn draft(s: &Site, f: &Fx, channel: &str, contact: Option<&str>) -> String {
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": TAG, "channel": channel,
                   "contact": contact}),
        )
        .await
        .unwrap();
    out["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no draft id: {out}"))
        .to_owned()
}

/// Approves the draft at its current version, as the queue would after a check.
async fn approve(s: &Site, id: &str) -> Value {
    let version = s.get("crm_outreach_draft", id).await.unwrap()["version"].clone();
    run_day(
        s,
        "crm.outreach.approve",
        json!({"id": id, "version": version}),
    )
    .await
    .unwrap()
}

async fn notes(s: &Site) -> usize {
    activities(s, "note").await.len()
}

async fn state(s: &Site, id: &str) -> String {
    s.get("crm_outreach_draft", id).await.unwrap()["data"]["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

async fn activities(s: &Site, kind: &str) -> Vec<Value> {
    s.list("crm_activity")
        .await
        .into_iter()
        .filter(|a| a["data"]["kind"] == kind)
        .map(|a| a["data"].clone())
        .collect()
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

async fn settings(s: &Site, fields: Value) {
    let mut data = json!({"link_base": "https://karbaft.ir", "recontact_days": 0});
    for (k, v) in fields.as_object().unwrap() {
        data[k] = v.clone();
    }
    s.run("crm.outreach.settings_set", data).await.unwrap();
}

#[tokio::test]
async fn draft_fills_business_and_demo_link() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "manual", None).await;
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(
        row["data"]["body"],
        format!(
            "سلام کلینیک آفتاب، نمونهٔ سایت شما: https://karbaft.ir/d/{}",
            f.demo_tag
        )
    );
    assert_eq!(row["data"]["state"], "draft");
    assert_eq!(row["data"]["asset_tag"], TAG);
}

#[tokio::test]
async fn approve_refuses_do_not_contact_and_commits_the_note() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    // Written before anyone said no: the no still wins at approval.
    let drafts = [
        draft(&s, &f, "manual", None).await,
        draft(&s, &f, "sms", Some(&f.contact)).await,
    ];
    let later = draft(&s, &f, "bale", Some(&f.contact)).await;
    // The business says no: every channel, manual included, is refused.
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
    for id in drafts {
        assert_eq!(approve(&s, &id).await, json!({"refused": "do_not_contact"}));
        assert_eq!(state(&s, &id).await, "draft");
    }
    // The contact says no, the business does not.
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": false})).await;
    patch(
        &s,
        "crm_contact",
        &f.contact,
        json!({"do_not_contact": true}),
    )
    .await;
    assert_eq!(
        approve(&s, &later).await,
        json!({"refused": "do_not_contact"})
    );
    assert!(s.outbox().await.is_empty());
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), 3, "{notes:?}");
    for n in &notes {
        assert_eq!(n["summary"], "ارسال رد شد: درخواست عدم تماس");
        assert_eq!(n["asset_tag"], TAG);
        assert_eq!(n["opportunity"], f.opp);
    }
    assert!(activities(&s, "outreach_sent").await.is_empty());
}

#[tokio::test]
async fn agent_cannot_approve_or_mark_sent() {
    let s = site().await;
    let f = fx(&s).await;
    let agent = s.agent();
    // An agent may draft and check (Auto).
    let out = s
        .run_as(
            &agent,
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual"}),
        )
        .await
        .unwrap();
    let id = out["id"].as_str().unwrap().to_owned();
    s.run_as(&agent, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    for cmd in ["crm.outreach.approve", "crm.outreach.mark_sent"] {
        let err = s
            .run_as(&agent, cmd, json!({"id": id, "version": 1}))
            .await
            .unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{cmd}");
    }
    for (cmd, input) in [
        ("crm.outreach.reject", json!({"id": id, "reason": "x"})),
        (
            "crm.outreach.log_reply",
            json!({"opportunity": f.opp, "stop": false}),
        ),
    ] {
        let err = s.run_as(&agent, cmd, input).await.unwrap_err();
        assert_eq!(err.code(), "command.needs_approval", "{cmd}");
    }
    assert_eq!(state(&s, &id).await, "draft");
}

#[tokio::test]
async fn visitors_cannot_run_the_auto_outreach_commands() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "manual", None).await;
    let visitor = Actor::visitor(vec!["*:*".to_owned()]);
    for (cmd, input) in [
        (
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual"}),
        ),
        ("crm.outreach.check", json!({"id": id})),
        ("crm.outreach.reconcile", json!({})),
    ] {
        let err = s.run_as(&visitor, cmd, input).await.unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{cmd}");
    }
}

#[tokio::test]
async fn approve_twice_enqueues_once() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    // A double click: refused, nothing enqueued and no «ارسال رد شد» note.
    assert_eq!(approve(&s, &id).await, json!({"refused": "wrong_state"}));
    assert_eq!(notes(&s).await, 0);
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    assert_eq!(outbox[0].0, "bale");
    assert_eq!(outbox[0].1, BALE);
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "queued");
    assert!(row["data"]["outbox_id"].is_string());
    assert!(row["data"]["decided_at"].is_string());
    // One outreach_sent; no number or body in it.
    let sent = activities(&s, "outreach_sent").await;
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0]["asset_tag"], TAG);
    let summary = sent[0]["summary"].as_str().unwrap();
    assert!(!summary.contains(BALE) && !summary.contains("karbaft.ir/d/"));
    // A rejected draft is not approvable either.
    let other = draft(&s, &f, "bale", Some(&f.contact)).await;
    s.run(
        "crm.outreach.reject",
        json!({"id": other, "reason": "متن مناسب نیست"}),
    )
    .await
    .unwrap();
    assert_eq!(state(&s, &other).await, "rejected");
    assert_eq!(approve(&s, &other).await, json!({"refused": "wrong_state"}));
    assert_eq!(s.outbox().await.len(), 1);
    assert_eq!(notes(&s).await, 0);
}

#[tokio::test]
async fn a_reset_draft_is_not_sent_again() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    // The generic update cannot write `state` (outreach_guard.rs); a row
    // rewritten behind the kernel's back still keeps its outbox_id.
    sqlx::query(
        "UPDATE crm_crm_outreach_draft SET data = json_set(data, '$.state', 'draft') WHERE id = ?",
    )
    .bind(&id)
    .execute(s.pool())
    .await
    .unwrap();
    let check = run_day(&s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(check["code"], "wrong_state", "{check}");
    assert_eq!(approve(&s, &id).await, json!({"refused": "wrong_state"}));
    assert_eq!(s.outbox().await.len(), 1);
}

#[tokio::test]
async fn approve_refuses_a_stale_draft() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    let check = run_day(&s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(check["ok"], true, "{check}");
    let seen = check["version"].clone();
    assert_eq!(seen, 1);
    // The body changes after the founder read it.
    patch(
        &s,
        "crm_outreach_draft",
        &id,
        json!({"body": "متن دیگری که دیده نشده"}),
    )
    .await;
    let out = run_day(
        &s,
        "crm.outreach.approve",
        json!({"id": id, "version": seen}),
    )
    .await
    .unwrap();
    assert_eq!(out, json!({"refused": "stale_draft"}));
    // Nothing was attempted, so nothing is logged.
    assert_eq!(notes(&s).await, 0);
    assert!(s.outbox().await.is_empty());
    assert_eq!(state(&s, &id).await, "draft");
    // At the version just checked, it goes.
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
}

#[tokio::test]
async fn sms_refused_while_cold_sms_disabled_or_optout_empty() {
    let s = site().await;
    let f = fx(&s).await;
    // Default settings: cold SMS is off.
    let id = draft(&s, &f, "sms", Some(&f.contact)).await;
    assert_eq!(
        approve(&s, &id).await,
        json!({"refused": "cold_sms_disabled"})
    );
    // On, but with a blank opt-out line (a row the entity check would
    // refuse, written behind its back): still refused.
    sqlx::query(
        "UPDATE crm_crm_outreach_settings
         SET data = json_set(json_set(data, '$.cold_sms_enabled', json('true')),
                             '$.optout_line', '  ')",
    )
    .execute(s.pool())
    .await
    .unwrap();
    assert_eq!(
        approve(&s, &id).await,
        json!({"refused": "cold_sms_disabled"})
    );
    assert!(s.outbox().await.is_empty());
    assert_eq!(state(&s, &id).await, "draft");
}

#[tokio::test]
async fn sms_to_a_landline_is_needs_mobile() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    // No contact, then a contact whose phone is a landline (an old or
    // imported row; the entity write itself only keeps mobiles).
    let none = draft(&s, &f, "sms", None).await;
    assert_eq!(approve(&s, &none).await, json!({"refused": "needs_mobile"}));
    sqlx::query(
        "UPDATE crm_crm_contact SET data = json_set(data, '$.phone', '07132345678') WHERE id = ?",
    )
    .bind(&f.contact)
    .execute(s.pool())
    .await
    .unwrap();
    let land = draft(&s, &f, "sms", Some(&f.contact)).await;
    assert_eq!(approve(&s, &land).await, json!({"refused": "needs_mobile"}));
    // Bale without a Bale id (written directly: the stored landline would
    // fail a generic update).
    sqlx::query("UPDATE crm_crm_contact SET data = json_remove(data, '$.bale_id') WHERE id = ?")
        .bind(&f.contact)
        .execute(s.pool())
        .await
        .unwrap();
    let bale = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(
        approve(&s, &bale).await,
        json!({"refused": "needs_bale_id"})
    );
    assert!(s.outbox().await.is_empty());
    let logged = format!("{:?}", s.list("crm_activity").await);
    assert!(!logged.contains("07132345678"), "{logged}");
}

#[tokio::test]
async fn manual_is_never_gated() {
    let s = site().await;
    let f = fx(&s).await;
    // Cold SMS off, no contact, no recipient at all.
    let id = draft(&s, &f, "manual", None).await;
    let check = run_day(&s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    let body = s.get("crm_outreach_draft", &id).await.unwrap()["data"]["body"].clone();
    assert_eq!(
        check,
        json!({"ok": true, "recipient_masked": null, "channel": "manual", "version": 1,
               "body": body})
    );
    assert_eq!(approve(&s, &id).await, json!({"state": "approved"}));
    assert!(s.outbox().await.is_empty());
    assert!(activities(&s, "outreach_sent").await.is_empty());
}

#[tokio::test]
async fn sms_body_carries_the_optout_line() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    let id = draft(&s, &f, "sms", Some(&f.contact)).await;
    let check = run_day(&s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    let text = format!(
        "سلام کلینیک آفتاب، نمونهٔ سایت شما: https://karbaft.ir/d/{}",
        f.demo_tag
    );
    assert_eq!(
        check,
        json!({"ok": true, "recipient_masked": "***4567", "channel": "sms", "version": 1,
               "body": format!("{text}\nلغو ۱۱")})
    );
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    assert_eq!(
        s.outbox().await,
        [(
            "sms".to_owned(),
            MOBILE.to_owned(),
            format!("{text}\nلغو ۱۱")
        )]
    );
    // The stored draft keeps the text without the opt-out line.
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["body"], text);

    // A body that already ends with the line does not get it twice.
    let again = draft(&s, &f, "sms", Some(&f.contact)).await;
    patch(
        &s,
        "crm_outreach_draft",
        &again,
        json!({"body": "سلام\nلغو ۱۱"}),
    )
    .await;
    assert_eq!(approve(&s, &again).await, json!({"state": "queued"}));
    assert_eq!(s.outbox().await[1].2, "سلام\nلغو ۱۱");
}

#[tokio::test]
async fn sms_with_the_optout_line_past_the_limit_is_body_too_long() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    let id = draft(&s, &f, "sms", Some(&f.contact)).await;
    // 1000 characters: a valid draft, too long once the line is added.
    patch(
        &s,
        "crm_outreach_draft",
        &id,
        json!({"body": "ا".repeat(1000)}),
    )
    .await;
    let check = run_day(&s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(check["code"], "body_too_long", "{check}");
    assert_eq!(approve(&s, &id).await, json!({"refused": "body_too_long"}));
    assert!(s.outbox().await.is_empty());
    // Manual and bale add nothing, so the same body is fine there.
    let bale = draft(&s, &f, "bale", Some(&f.contact)).await;
    patch(
        &s,
        "crm_outreach_draft",
        &bale,
        json!({"body": "ا".repeat(1000)}),
    )
    .await;
    assert_eq!(approve(&s, &bale).await, json!({"state": "queued"}));
}

#[tokio::test]
async fn draft_without_demo_tag_or_link_base_is_refused() {
    let s = site().await;
    let f = fx(&s).await;
    let try_draft = |opp: String| {
        let s = &s;
        async move {
            s.run(
                "crm.outreach.draft",
                json!({"opportunity": opp, "asset_tag": TAG, "channel": "manual"}),
            )
            .await
            .unwrap()
        }
    };
    // An opportunity without a demo.
    let bare = s
        .create(
            "crm_opportunity",
            json!({"business": f.biz, "title": "دوم"}),
        )
        .await
        .unwrap();
    assert_eq!(try_draft(bare).await, json!({"refused": "demo_missing"}));
    // A demo, but no link base.
    settings(&s, json!({"link_base": ""})).await;
    assert_eq!(
        try_draft(f.opp.clone()).await,
        json!({"refused": "link_base_missing"})
    );
    // An unknown placeholder.
    settings(&s, json!({})).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "x", "tag": "odd-msg",
               "status": "approved", "body": "سلام {name}"}),
    )
    .await
    .unwrap();
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": "odd-msg", "channel": "manual"}),
        )
        .await
        .unwrap();
    assert_eq!(out, json!({"refused": "placeholder_unfilled"}));
    assert!(s.list("crm_outreach_draft").await.is_empty());
}

#[tokio::test]
async fn draft_needs_an_approved_message_asset() {
    let s = site().await;
    let f = fx(&s).await;
    for (tag, kind, status) in [
        ("draft-msg", "message", "draft"),
        ("retired-msg", "message", "retired"),
        ("post-msg", "post", "approved"),
    ] {
        s.create(
            "crm_growth_asset",
            json!({"kind": kind, "title": "x", "tag": tag, "status": status, "body": "سلام"}),
        )
        .await
        .unwrap();
    }
    for tag in ["draft-msg", "retired-msg", "post-msg", "no-such-tag"] {
        let out = s
            .run(
                "crm.outreach.draft",
                json!({"opportunity": f.opp, "asset_tag": tag, "channel": "manual"}),
            )
            .await
            .unwrap();
        assert_eq!(out, json!({"refused": "asset_missing"}), "{tag}");
    }
    assert!(s.list("crm_outreach_draft").await.is_empty());
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "x", "tag": "pub-msg",
               "status": "published", "body": "سلام {business}"}),
    )
    .await
    .unwrap();
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": "pub-msg", "channel": "manual"}),
        )
        .await
        .unwrap();
    assert!(out["id"].is_string(), "{out}");
}

#[tokio::test]
async fn mark_sent_rechecks_do_not_contact() {
    let s = site().await;
    let f = fx(&s).await;
    let by_biz = draft(&s, &f, "manual", None).await;
    let by_contact = draft(&s, &f, "manual", Some(&f.contact)).await;
    approve(&s, &by_biz).await;
    approve(&s, &by_contact).await;
    // The contact says no after the approval.
    patch(
        &s,
        "crm_contact",
        &f.contact,
        json!({"do_not_contact": true}),
    )
    .await;
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": by_contact}))
            .await
            .unwrap(),
        json!({"refused": "do_not_contact"})
    );
    assert_eq!(state(&s, &by_contact).await, "approved");
    // Then the business.
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": by_biz}))
            .await
            .unwrap(),
        json!({"refused": "do_not_contact"})
    );
    assert_eq!(state(&s, &by_biz).await, "approved");
    assert!(activities(&s, "outreach_sent").await.is_empty());
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), 2);
    assert!(
        notes
            .iter()
            .all(|n| n["summary"] == "ارسال رد شد: درخواست عدم تماس" && n["asset_tag"] == TAG)
    );
}

#[tokio::test]
async fn mark_sent_moves_stage_once() {
    let s = site().await;
    let f = fx(&s).await;
    patch(&s, "crm_opportunity", &f.opp, json!({"stage": "qualified"})).await;
    let id = draft(&s, &f, "manual", None).await;
    // Not approved yet: nothing to mark.
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": id}))
            .await
            .unwrap(),
        json!({"refused": "wrong_state"})
    );
    approve(&s, &id).await;
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": id}))
            .await
            .unwrap(),
        json!({"state": "sent_manual"})
    );
    assert_eq!(state(&s, &id).await, "sent_manual");
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["stage"], "contacted");
    // A second mark changes nothing.
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": id}))
            .await
            .unwrap(),
        json!({"refused": "wrong_state"})
    );
    assert_eq!(activities(&s, "outreach_sent").await.len(), 1);
    // A later send never moves a later stage back.
    patch(&s, "crm_opportunity", &f.opp, json!({"stage": "meeting"})).await;
    let again = draft(&s, &f, "manual", None).await;
    approve(&s, &again).await;
    s.run("crm.outreach.mark_sent", json!({"id": again}))
        .await
        .unwrap();
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["stage"], "meeting");
    assert_eq!(activities(&s, "outreach_sent").await.len(), 2);
}

#[tokio::test]
async fn log_reply_with_stop_sets_do_not_contact_and_follow_up() {
    use chrono::{Duration, TimeZone, Utc};
    let s = site().await;
    let f = fx(&s).await;
    // Two messages with different tags. The later one (by time) is marked
    // first, so insertion order and time order disagree.
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام دوم", "tag": "dental-msg-2",
               "status": "approved", "body": "سلام دوباره {business}"}),
    )
    .await
    .unwrap();
    let t0 = Utc.with_ymd_and_hms(2026, 12, 16, 8, 0, 0).unwrap();
    let second = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": "dental-msg-2", "channel": "manual"}),
        )
        .await
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let first = draft(&s, &f, "manual", None).await;
    for (id, at) in [(&second, t0 + Duration::hours(2)), (&first, t0)] {
        approve(&s, id).await;
        s.run_at(s.owner(), "crm.outreach.mark_sent", json!({"id": id}), at)
            .await
            .unwrap();
    }
    let now = Utc.with_ymd_and_hms(2026, 12, 17, 8, 0, 0).unwrap();
    s.run_at(
        s.owner(),
        "crm.outreach.log_reply",
        json!({"opportunity": f.opp, "stop": true}),
        now,
    )
    .await
    .unwrap();
    let replies = activities(&s, "reply").await;
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0]["asset_tag"], "dental-msg-2");
    let next = (now + Duration::days(1))
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["next_follow_up"], next);
    assert_eq!(opp["data"]["stage"], "contacted", "a reply keeps the stage");
    let biz = s.get("crm_business", &f.biz).await.unwrap();
    assert_eq!(biz["data"]["do_not_contact"], true);
    // From now on nothing is even drafted for this business.
    let after = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": f.opp, "asset_tag": "dental-msg-2", "channel": "manual"}),
        )
        .await
        .unwrap();
    assert_eq!(after, json!({"refused": "do_not_contact"}));
    // Without stop, the business stays reachable.
    let s2 = site().await;
    let f2 = fx(&s2).await;
    s2.run(
        "crm.outreach.log_reply",
        json!({"opportunity": f2.opp, "stop": false}),
    )
    .await
    .unwrap();
    let biz = s2.get("crm_business", &f2.biz).await.unwrap();
    assert_eq!(biz["data"]["do_not_contact"], false);
}

async fn set_outbox(s: &Site, draft_id: &str, status: &str) {
    let row = s.get("crm_outreach_draft", draft_id).await.unwrap();
    sqlx::query("UPDATE outbox SET status = ? WHERE id = ?")
        .bind(status)
        .bind(row["data"]["outbox_id"].as_str().unwrap())
        .execute(s.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn reconcile_logs_sent_once() {
    let s = site().await;
    let f = fx(&s).await;
    let ok = draft(&s, &f, "bale", Some(&f.contact)).await;
    let bad = draft(&s, &f, "bale", Some(&f.contact)).await;
    let waiting = draft(&s, &f, "bale", Some(&f.contact)).await;
    for id in [&ok, &bad, &waiting] {
        approve(&s, id).await;
    }
    set_outbox(&s, &ok, "sent").await;
    set_outbox(&s, &bad, "failed").await;
    let notes_before = activities(&s, "note").await.len();
    let out = s.run("crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(out, json!({"sent": 1, "failed": 1}));
    assert_eq!(state(&s, &ok).await, "sent");
    assert_eq!(state(&s, &bad).await, "failed");
    assert_eq!(state(&s, &waiting).await, "queued");
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), notes_before + 2);
    // Idempotent: nothing more the second time.
    let out = s.run("crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(out, json!({"sent": 0, "failed": 0}));
    assert_eq!(activities(&s, "note").await.len(), notes_before + 2);
    let logged = format!("{:?}", s.list("crm_activity").await);
    assert!(!logged.contains(BALE), "{logged}");
}

#[tokio::test]
async fn agent_cannot_change_settings() {
    let s = site().await;
    let agent = s.agent();
    let err = s
        .run_as(
            &agent,
            "crm.outreach.settings_set",
            json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
    // `crm.outreach.settings_set` is `Never`: the kernel refuses it to any
    // agent. The generic entity commands are `Ask`, so an agent is held for
    // approval there, and even an approved proposal (run as a person) is
    // refused by the settings guard: only `settings_set` writes the row
    // (outreach_guard.rs `generic_settings_writes_are_refused`).
    let err = s
        .run_as(
            &agent,
            "crm_outreach_settings.create",
            json!({"data": {"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "command.needs_approval", "{err:?}");
    let err = s
        .create(
            "crm_outreach_settings",
            json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "internal", "{err:?}");
    let mut conn = s.pool().acquire().await.unwrap();
    let got = karb_module_crm::load_settings(&mut conn).await.unwrap();
    assert!(!got.cold_sms_enabled);
}

#[tokio::test]
async fn settings_set_upserts_and_validates() {
    let s = site().await;
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"daily_cap": 7, "link_base": "https://karbaft.ir"}),
        )
        .await
        .unwrap();
    assert_eq!(out["daily_cap"], 7);
    assert_eq!(out["quiet_from_hour"], 21);
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"daily_cap": 9, "link_base": "https://karbaft.ir"}),
        )
        .await
        .unwrap();
    assert_eq!(out["daily_cap"], 9);
    assert_eq!(s.list("crm_outreach_settings").await.len(), 1);
    // A partial input keeps every field it does not name.
    let out = s
        .run("crm.outreach.settings_set", json!({"recontact_days": 30}))
        .await
        .unwrap();
    assert_eq!(out["daily_cap"], 9);
    assert_eq!(out["recontact_days"], 30);
    assert_eq!(out["link_base"], "https://karbaft.ir");
    let err = s
        .run(
            "crm.outreach.settings_set",
            json!({"cold_sms_enabled": true, "optout_line": ""}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    let err = s
        .run(
            "crm.outreach.settings_set",
            json!({"link_base": "http://karbaft.ir"}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
}

#[tokio::test]
async fn settings_default_pulse_off() {
    let s = site().await;
    let out = s
        .run("crm.outreach.settings_set", json!({"daily_cap": 5}))
        .await
        .unwrap();
    assert_eq!(out["pulse_enabled"], false);
    assert_eq!(out["followup_asset_tag"], "");
    assert_eq!(out["max_followups"], 2);
    assert_eq!(out["stale_days"], 30);
}

#[tokio::test]
async fn settings_set_takes_the_pulse_fields() {
    let s = site().await;
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"pulse_enabled": true, "followup_asset_tag": "follow-up-1", "max_followups": 4, "stale_days": 45}),
        )
        .await
        .unwrap();
    assert_eq!(out["pulse_enabled"], true);
    assert_eq!(out["followup_asset_tag"], "follow-up-1");
    assert_eq!(out["max_followups"], 4);
    assert_eq!(out["stale_days"], 45);
    // A partial patch keeps them; the bounds are inclusive.
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"max_followups": 0, "stale_days": 365, "followup_asset_tag": ""}),
        )
        .await
        .unwrap();
    assert_eq!(out["pulse_enabled"], true);
    assert_eq!(out["max_followups"], 0);
    assert_eq!(out["stale_days"], 365);
    assert_eq!(out["followup_asset_tag"], "");
}

#[tokio::test]
async fn settings_set_refuses_bad_pulse_values() {
    let s = site().await;
    for (patch, code) in [
        (json!({"max_followups": 11}), "max_followups_range"),
        (json!({"stale_days": 0}), "stale_days_range"),
        (json!({"stale_days": 366}), "stale_days_range"),
        (json!({"followup_asset_tag": "ab"}), "followup_tag_shape"),
        (
            json!({"followup_asset_tag": "Bad Tag"}),
            "followup_tag_shape",
        ),
        (json!({"followup_asset_tag": "-abc"}), "followup_tag_shape"),
        (
            json!({"followup_asset_tag": "a".repeat(41)}),
            "followup_tag_shape",
        ),
    ] {
        let out = s.run("crm.outreach.settings_set", patch).await.unwrap();
        assert_eq!(out["refused"], code);
    }
    // Nothing was stored by a refusal.
    assert!(s.list("crm_outreach_settings").await.is_empty());
}

#[tokio::test]
async fn settings_set_refuses_referral_days_out_of_range() {
    let s = site().await;
    for days in [0, 366] {
        let out = s
            .run(
                "crm.outreach.settings_set",
                json!({"referral_after_days": days}),
            )
            .await
            .unwrap();
        assert_eq!(out["refused"], "referral_days_range");
    }
    for days in [1, 365] {
        let out = s
            .run(
                "crm.outreach.settings_set",
                json!({"referral_after_days": days}),
            )
            .await
            .unwrap();
        assert_eq!(out["referral_after_days"], days);
    }
}

#[tokio::test]
async fn settings_set_refuses_a_bad_referral_tag() {
    let s = site().await;
    for tag in ["ab", "Bad Tag", "-abc"] {
        let out = s
            .run(
                "crm.outreach.settings_set",
                json!({"referral_asset_tag": tag}),
            )
            .await
            .unwrap();
        assert_eq!(out["refused"], "referral_tag_shape");
    }
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"referral_asset_tag": "referral-1"}),
        )
        .await
        .unwrap();
    assert_eq!(out["referral_asset_tag"], "referral-1");
    let out = s
        .run(
            "crm.outreach.settings_set",
            json!({"referral_asset_tag": ""}),
        )
        .await
        .unwrap();
    assert_eq!(out["referral_asset_tag"], "");
}

/// Runs `check`, then `approve`, on the same draft and returns both codes.
async fn check_then_approve(s: &Site, id: &str) -> (Value, Value) {
    let check = run_day(s, "crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    let approved = approve(s, id).await;
    (check, approved)
}

#[tokio::test]
async fn check_matches_approve() {
    // Each case: a fresh site, a setup that makes one code, the draft.
    let mut seen = vec![];
    for code in [
        "do_not_contact",
        "cold_sms_disabled",
        "needs_mobile",
        "needs_bale_id",
        "demo_missing",
        "link_base_missing",
        "placeholder_unfilled",
        "asset_missing",
        "wrong_state",
        "contact_mismatch",
        "body_too_long",
        "ok",
    ] {
        let s = site().await;
        let f = fx(&s).await;
        let id = match code {
            "do_not_contact" => {
                let id = draft(&s, &f, "manual", None).await;
                patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
                id
            }
            "cold_sms_disabled" => draft(&s, &f, "sms", Some(&f.contact)).await,
            "needs_mobile" => {
                settings(
                    &s,
                    json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
                )
                .await;
                draft(&s, &f, "sms", None).await
            }
            "needs_bale_id" => draft(&s, &f, "bale", None).await,
            "demo_missing" => {
                let id = draft(&s, &f, "manual", None).await;
                patch(&s, "crm_opportunity", &f.opp, json!({"demo_tag": ""})).await;
                id
            }
            "link_base_missing" => {
                let id = draft(&s, &f, "manual", None).await;
                settings(&s, json!({"link_base": ""})).await;
                id
            }
            "placeholder_unfilled" => {
                let id = draft(&s, &f, "manual", None).await;
                patch(
                    &s,
                    "crm_outreach_draft",
                    &id,
                    json!({"body": "سلام {demo_link}"}),
                )
                .await;
                id
            }
            "asset_missing" => {
                let id = draft(&s, &f, "manual", None).await;
                let asset = s
                    .list("crm_growth_asset")
                    .await
                    .into_iter()
                    .find(|a| a["data"]["tag"] == TAG)
                    .unwrap();
                patch(
                    &s,
                    "crm_growth_asset",
                    asset["id"].as_str().unwrap(),
                    json!({"status": "retired"}),
                )
                .await;
                id
            }
            "wrong_state" => {
                let id = draft(&s, &f, "manual", None).await;
                s.run("crm.outreach.reject", json!({"id": id, "reason": "نه"}))
                    .await
                    .unwrap();
                id
            }
            "contact_mismatch" => {
                let id = draft(&s, &f, "bale", Some(&f.contact)).await;
                let other = s
                    .create("crm_business", json!({"name": "کلینیک دیگر"}))
                    .await
                    .unwrap();
                patch(&s, "crm_contact", &f.contact, json!({"business": other})).await;
                id
            }
            "body_too_long" => {
                settings(
                    &s,
                    json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
                )
                .await;
                let id = draft(&s, &f, "sms", Some(&f.contact)).await;
                patch(
                    &s,
                    "crm_outreach_draft",
                    &id,
                    json!({"body": "ا".repeat(1000)}),
                )
                .await;
                id
            }
            _ => draft(&s, &f, "bale", Some(&f.contact)).await,
        };
        let (check, approved) = check_then_approve(&s, &id).await;
        if code == "ok" {
            assert_eq!(check["ok"], true, "{check}");
            assert_eq!(check["recipient_masked"], "***777");
            assert_eq!(approved, json!({"state": "queued"}));
        } else {
            assert_eq!(check["ok"], false, "{code}: {check}");
            assert_eq!(check["code"], code, "{check}");
            assert_eq!(approved, json!({"refused": code}), "{code}");
            assert!(s.outbox().await.is_empty(), "{code}");
        }
        seen.push(code);
    }
    assert_eq!(seen.len(), 12);
}

// ------------------------------------------------------------- limits (S4 task 4)

/// Moves a draft to a decided state at `decided_at`, as an earlier send
/// would have. Written directly: the generic update refuses it (the guard).
async fn decided(s: &Site, id: &str, state: &str, decided_at: &str) {
    sqlx::query(
        "UPDATE crm_crm_outreach_draft
         SET data = json_set(data, '$.state', ?, '$.decided_at', ?) WHERE id = ?",
    )
    .bind(state)
    .bind(decided_at)
    .bind(id)
    .execute(s.pool())
    .await
    .unwrap();
}

async fn check_on(s: &Site, id: &str, now: &str) -> Value {
    run_on(s, "crm.outreach.check", json!({"id": id}), now)
        .await
        .unwrap()
}

async fn approve_on(s: &Site, id: &str, now: &str) -> Value {
    let version = s.get("crm_outreach_draft", id).await.unwrap()["version"].clone();
    run_on(
        s,
        "crm.outreach.approve",
        json!({"id": id, "version": version}),
        now,
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn daily_cap_refuses_the_21st_in_site_time() {
    // Cap 2 stands for 20: the same logic. Hours 3..4 keep quiet hours out of it.
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"daily_cap": 2, "quiet_from_hour": 3, "quiet_to_hour": 4}),
    )
    .await;
    // 2026-12-16T21:30Z is 01:00 on 17 December in Tehran, 16 December in UTC.
    let now = "2026-12-16T21:30:00Z";
    // Decided at 23:30 Tehran time the day before: not today in the site's
    // time zone, though the same instant is on today's UTC date.
    let old = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &old, "sent", "2026-12-16T20:00:00.000Z").await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(check_on(&s, &id, now).await["ok"], true);
    // Two today (00:15 and 00:30 local); failures count, rejections do not.
    let a = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &a, "failed", "2026-12-16T20:45:00.000Z").await;
    let rejected = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &rejected, "rejected", "2026-12-16T21:00:00.000Z").await;
    assert_eq!(check_on(&s, &id, now).await["ok"], true);
    let b = draft(&s, &f, "manual", None).await;
    decided(&s, &b, "approved", "2026-12-16T21:10:00.000Z").await;
    let check = check_on(&s, &id, now).await;
    assert_eq!(check["code"], "cap_daily", "{check}");
    assert_eq!(
        approve_on(&s, &id, now).await,
        json!({"refused": "cap_daily"})
    );
    assert_eq!(state(&s, &id).await, "draft");
    assert!(s.outbox().await.is_empty());
    // The next local day starts again at zero.
    assert_eq!(
        approve_on(&s, &id, "2026-12-18T09:00:00Z").await,
        json!({"state": "queued"})
    );
}

#[tokio::test]
async fn quiet_hours_refuse_at_22_and_at_02_and_allow_at_10() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    // Default window 21..9 in Asia/Tehran (UTC+3:30); from inclusive, to exclusive.
    for (utc, local, quiet) in [
        ("2026-12-17T18:30:00Z", "22:00", true),
        ("2026-12-16T22:30:00Z", "02:00", true),
        ("2026-12-17T17:30:00Z", "21:00", true),
        ("2026-12-17T20:29:00Z", "23:59", true),
        ("2026-12-17T20:30:00Z", "00:00", true),
        ("2026-12-17T05:29:00Z", "08:59", true),
        ("2026-12-17T05:30:00Z", "09:00", false),
        ("2026-12-17T06:30:00Z", "10:00", false),
        ("2026-12-17T17:29:00Z", "20:59", false),
    ] {
        let check = check_on(&s, &id, utc).await;
        if quiet {
            assert_eq!(check["code"], "quiet_hours", "{local}: {check}");
        } else {
            assert_eq!(check["ok"], true, "{local}: {check}");
        }
    }
    // A window that does not wrap: 01:00 to 05:00.
    settings(&s, json!({"quiet_from_hour": 1, "quiet_to_hour": 5})).await;
    assert_eq!(
        check_on(&s, &id, "2026-12-16T22:30:00Z").await["code"],
        "quiet_hours"
    );
    assert_eq!(check_on(&s, &id, "2026-12-17T01:30:00Z").await["ok"], true);
    assert_eq!(check_on(&s, &id, "2026-12-17T06:30:00Z").await["ok"], true);
}

/// Without a zone of its own, the quiet hours are the site's: ten at night in
/// Tehran is half past six in the evening in Lisbon.
#[tokio::test]
async fn quiet_hours_follow_the_sites_time_zone() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    let (evening, night) = ("2026-12-17T18:30:00Z", "2026-12-17T22:30:00Z");
    assert_eq!(check_on(&s, &id, evening).await["code"], "quiet_hours");
    // `fx` saved other settings before; that did not fix the zone in the row.
    s.set_zone(chrono_tz::Europe::Lisbon).await;
    assert_eq!(check_on(&s, &id, evening).await["ok"], true);
    assert_eq!(check_on(&s, &id, night).await["code"], "quiet_hours");
}

#[tokio::test]
async fn recontact_refuses_within_14_days_per_contact_and_per_business_without_contact_and_allows_after()
 {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    let now = DAYTIME; // 17 December
    // Per contact: sent 13 days ago blocks, a draft or a rejection does not.
    let prior = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &prior, "sent", "2026-12-04T09:00:00.000Z").await;
    let next = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(check_on(&s, &next, now).await["code"], "recontact");
    assert_eq!(
        approve_on(&s, &next, now).await,
        json!({"refused": "recontact"})
    );
    assert_eq!(state(&s, &next).await, "draft");
    // Another contact of the same business is a different key.
    let other = s
        .create(
            "crm_contact",
            json!({"business": f.biz, "name": "دکتر ب", "phone": "09129998877", "bale_id": "551299"}),
        )
        .await
        .unwrap();
    let to_other = draft(&s, &f, "bale", Some(&other)).await;
    assert_eq!(check_on(&s, &to_other, now).await["ok"], true);
    // 15 days after the send: free again.
    decided(&s, &prior, "sent", "2026-12-02T09:00:00.000Z").await;
    assert_eq!(check_on(&s, &next, now).await["ok"], true);
    // Rejected and plain drafts never count.
    decided(&s, &prior, "rejected", "2026-12-16T09:00:00.000Z").await;
    assert_eq!(check_on(&s, &next, now).await["ok"], true);
    // An approved manual draft not yet marked sent counts (conservative):
    // the founder may be about to send it by hand.
    decided(&s, &prior, "approved", "2026-12-16T09:00:00.000Z").await;
    assert_eq!(check_on(&s, &next, now).await["code"], "recontact");
    decided(&s, &prior, "rejected", "2026-12-16T09:00:00.000Z").await;

    // Per business when the draft has no contact: any state that was sent.
    for state in ["queued", "sent", "failed", "sent_manual"] {
        let s = site().await;
        let f = fx(&s).await;
        settings(&s, json!({"recontact_days": 14})).await;
        let prior = draft(&s, &f, "manual", None).await;
        decided(&s, &prior, state, "2026-12-12T09:00:00.000Z").await;
        let next = draft(&s, &f, "manual", None).await;
        let check = check_on(&s, &next, now).await;
        assert_eq!(check["code"], "recontact", "{state}: {check}");
        decided(&s, &prior, state, "2026-12-02T09:00:00.000Z").await;
        assert_eq!(check_on(&s, &next, now).await["ok"], true, "{state}");
    }
    // Another business is never affected.
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    let prior = draft(&s, &f, "manual", None).await;
    decided(&s, &prior, "sent_manual", "2026-12-16T09:00:00.000Z").await;
    let biz2 = s
        .create("crm_business", json!({"name": "کلینیک دیگر"}))
        .await
        .unwrap();
    let opp2 = s
        .create(
            "crm_opportunity",
            json!({"business": biz2, "title": "سایت"}),
        )
        .await
        .unwrap();
    run_day(
        &s,
        "crm.opportunity.attach_demo",
        json!({"opportunity": opp2, "demo_url": "https://other.karbaft.ir"}),
    )
    .await
    .unwrap();
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": opp2, "asset_tag": TAG, "channel": "manual"}),
        )
        .await
        .unwrap();
    let id2 = out["id"].as_str().unwrap();
    assert_eq!(check_on(&s, id2, now).await["ok"], true);
}

#[tokio::test]
async fn recontact_zero_days_disables_the_rule() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 0})).await;
    let prior = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &prior, "sent", "2026-12-17T08:59:00.000Z").await;
    let next = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(check_on(&s, &next, DAYTIME).await["ok"], true);
    assert_eq!(
        approve_on(&s, &next, DAYTIME).await,
        json!({"state": "queued"})
    );
}

#[tokio::test]
async fn refused_draft_stays_in_draft_and_logs_a_note() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    // 22:00 in Tehran.
    assert_eq!(
        approve_on(&s, &id, "2026-12-17T18:30:00Z").await,
        json!({"refused": "quiet_hours"})
    );
    assert_eq!(state(&s, &id).await, "draft");
    assert!(s.outbox().await.is_empty());
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert_eq!(notes[0]["summary"], "ارسال رد شد: ساعت سکوت");
    assert_eq!(notes[0]["asset_tag"], TAG);
    assert_eq!(notes[0]["opportunity"], f.opp);
    // Re-contact is logged the same way.
    let prior = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &prior, "sent", "2026-12-16T09:00:00.000Z").await;
    assert_eq!(
        approve_on(&s, &id, DAYTIME).await,
        json!({"refused": "recontact"})
    );
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(
        notes
            .iter()
            .any(|n| n["summary"] == "ارسال رد شد: فاصلهٔ تماس مجدد"),
        "{notes:?}"
    );
    assert_eq!(state(&s, &id).await, "draft");
    assert!(activities(&s, "outreach_sent").await.is_empty());
}

#[tokio::test]
async fn two_approvals_cannot_both_pass_at_cap_minus_one() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"daily_cap": 2})).await;
    let prior = draft(&s, &f, "bale", Some(&f.contact)).await;
    decided(&s, &prior, "sent", "2026-12-17T07:00:00.000Z").await;
    let a = draft(&s, &f, "bale", Some(&f.contact)).await;
    let b = draft(&s, &f, "bale", Some(&f.contact)).await;
    let (ra, rb) = tokio::join!(approve_on(&s, &a, DAYTIME), approve_on(&s, &b, DAYTIME));
    let mut outs = vec![ra.to_string(), rb.to_string()];
    outs.sort();
    assert_eq!(
        outs,
        [
            json!({"refused": "cap_daily"}).to_string(),
            json!({"state": "queued"}).to_string()
        ]
    );
    assert_eq!(s.outbox().await.len(), 1);
}

#[tokio::test]
async fn check_matches_approve_for_the_limit_codes() {
    for code in ["quiet_hours", "cap_daily", "recontact", "ok"] {
        let s = site().await;
        let f = fx(&s).await;
        let mut now = DAYTIME;
        match code {
            "quiet_hours" => now = "2026-12-17T18:30:00Z",
            "cap_daily" => {
                settings(&s, json!({"daily_cap": 1})).await;
                let p = draft(&s, &f, "manual", None).await;
                decided(&s, &p, "approved", "2026-12-17T08:00:00.000Z").await;
            }
            "recontact" => {
                settings(&s, json!({"recontact_days": 14})).await;
                let p = draft(&s, &f, "bale", Some(&f.contact)).await;
                decided(&s, &p, "failed", "2026-12-10T08:00:00.000Z").await;
            }
            _ => {}
        }
        let id = draft(&s, &f, "bale", Some(&f.contact)).await;
        let check = check_on(&s, &id, now).await;
        let approved = approve_on(&s, &id, now).await;
        if code == "ok" {
            assert_eq!(check["ok"], true, "{check}");
            assert_eq!(approved, json!({"state": "queued"}));
        } else {
            assert_eq!(check["ok"], false, "{code}: {check}");
            assert_eq!(check["code"], code, "{check}");
            assert_eq!(approved, json!({"refused": code}), "{code}");
            assert!(s.outbox().await.is_empty(), "{code}");
        }
    }
}

#[tokio::test]
async fn optout_line_is_added_when_the_body_only_ends_like_it() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    // The body's last characters match the line, but not on a line of their own.
    let id = draft(&s, &f, "sms", Some(&f.contact)).await;
    patch(
        &s,
        "crm_outreach_draft",
        &id,
        json!({"body": "سلام، برای لغو ۱۱"}),
    )
    .await;
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    assert_eq!(s.outbox().await[0].2, "سلام، برای لغو ۱۱\nلغو ۱۱");
}

#[tokio::test]
async fn check_returns_the_body_approve_queues() {
    let s = site().await;
    let f = fx(&s).await;
    settings(
        &s,
        json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
    )
    .await;
    let id = draft(&s, &f, "sms", Some(&f.contact)).await;
    let first = check_on(&s, &id, DAYTIME).await;
    // An edit changes both the version and the body `check` shows.
    patch(
        &s,
        "crm_outreach_draft",
        &id,
        json!({"body": "متن ویرایش‌شده"}),
    )
    .await;
    let second = check_on(&s, &id, DAYTIME).await;
    assert_ne!(first["body"], second["body"]);
    assert_eq!(second["body"], "متن ویرایش‌شده\nلغو ۱۱");
    assert_eq!(second["version"], 2);
    assert_eq!(
        run_day(
            &s,
            "crm.outreach.approve",
            json!({"id": id, "version": second["version"]})
        )
        .await
        .unwrap(),
        json!({"state": "queued"})
    );
    assert_eq!(s.outbox().await[0].2, second["body"].as_str().unwrap());
}

#[tokio::test]
async fn approve_and_mark_sent_need_their_own_permission() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f, "manual", None).await;
    let staff = Actor {
        sub: "staff".into(),
        username: "staff".into(),
        perms: vec!["crm_outreach_draft:write".into()],
        kind: ActorKind::Human,
    };
    let now = utc(DAYTIME);
    // Drafting staff may check and reject, not approve or record a send.
    s.run_at(&staff, "crm.outreach.check", json!({"id": id}), now)
        .await
        .unwrap();
    for cmd in ["crm.outreach.approve", "crm.outreach.mark_sent"] {
        let err = s
            .run_at(&staff, cmd, json!({"id": id, "version": 1}), now)
            .await
            .unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{cmd}");
    }
    assert_eq!(state(&s, &id).await, "draft");
    let approver = Actor {
        perms: vec!["crm_outreach:approve".into()],
        ..staff
    };
    assert_eq!(
        s.run_at(
            &approver,
            "crm.outreach.approve",
            json!({"id": id, "version": 1}),
            now
        )
        .await
        .unwrap(),
        json!({"state": "approved"})
    );
    s.run_at(&approver, "crm.outreach.mark_sent", json!({"id": id}), now)
        .await
        .unwrap();
}

/// Approves and marks a manual draft sent at `at`.
async fn send_manual(s: &Site, f: &Fx, at: &str) {
    let id = draft(s, f, "manual", None).await;
    approve(s, &id).await;
    s.run_at(
        s.owner(),
        "crm.outreach.mark_sent",
        json!({"id": id}),
        utc(at),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn first_send_schedules_the_follow_up() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    patch(&s, "crm_opportunity", &f.opp, json!({"stage": "qualified"})).await;
    send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["stage"], "contacted");
    assert_eq!(opp["data"]["next_follow_up"], "2026-12-31T10:00:00.000Z");
}

#[tokio::test]
async fn send_keeps_a_future_follow_up_the_founder_set() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    let far = "2027-03-01T00:00:00.000Z";
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "qualified", "next_follow_up": far}),
    )
    .await;
    send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["stage"], "contacted");
    assert_eq!(opp["data"]["next_follow_up"], far);
}

#[tokio::test]
async fn send_does_not_schedule_on_a_won_opportunity() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    // Open with an empty date this would be scheduled; only the stage guard stops it.
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "payment_received", "next_follow_up": ""}),
    )
    .await;
    send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["stage"], "payment_received");
    assert!(opp["data"]["next_follow_up"].is_null() || opp["data"]["next_follow_up"] == "");
}

async fn follow_up_after(s: &Site, f: &Fx) -> Value {
    s.get("crm_opportunity", &f.opp).await.unwrap()["data"]["next_follow_up"].clone()
}

#[tokio::test]
async fn send_schedules_when_the_follow_up_is_empty_or_past() {
    for before in [json!(""), json!("2026-12-01T00:00:00.000Z")] {
        let s = site().await;
        let f = fx(&s).await;
        settings(&s, json!({"recontact_days": 14})).await;
        patch(
            &s,
            "crm_opportunity",
            &f.opp,
            json!({"stage": "meeting", "next_follow_up": before}),
        )
        .await;
        send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
        assert_eq!(follow_up_after(&s, &f).await, "2026-12-31T10:00:00.000Z");
        let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
        assert_eq!(opp["data"]["stage"], "meeting");
    }
}

#[tokio::test]
async fn send_clamps_recontact_zero_to_one_day() {
    let s = site().await;
    let f = fx(&s).await; // fx sets recontact_days 0
    send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
    assert_eq!(follow_up_after(&s, &f).await, "2026-12-18T10:00:00.000Z");
}

#[tokio::test]
async fn send_leaves_an_unparseable_follow_up_alone() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    patch(
        &s,
        "crm_opportunity",
        &f.opp,
        json!({"stage": "qualified", "next_follow_up": "2027-03-01"}),
    )
    .await;
    send_manual(&s, &f, "2026-12-17T10:00:00Z").await;
    assert_eq!(follow_up_after(&s, &f).await, "2027-03-01");
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(
        opp["data"]["stage"], "contacted",
        "the stage move still happens"
    );
}

#[tokio::test]
async fn queued_send_schedules_the_follow_up_at_approve() {
    let s = site().await;
    let f = fx(&s).await;
    settings(&s, json!({"recontact_days": 14})).await;
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    // approve runs at DAYTIME (2026-12-17T09:00:00Z)
    assert_eq!(follow_up_after(&s, &f).await, "2026-12-31T09:00:00.000Z");
}

/// Another contact of the business said no: neither the approval nor the
/// mark-sent of a draft to anyone there goes through.
#[tokio::test]
async fn a_colleagues_no_closes_approve_and_mark_sent() {
    let s = site().await;
    let f = fx(&s).await;
    let approved = draft(&s, &f, "manual", Some(&f.contact)).await;
    approve(&s, &approved).await;
    let waiting = draft(&s, &f, "manual", None).await;
    s.create(
        "crm_contact",
        json!({"business": f.biz, "name": "همکار نمونه", "how_obtained": "نمونه",
               "do_not_contact": true}),
    )
    .await
    .unwrap();
    assert_eq!(
        s.run("crm.outreach.mark_sent", json!({"id": approved}))
            .await
            .unwrap(),
        json!({"refused": "do_not_contact"})
    );
    assert_eq!(
        approve(&s, &waiting).await,
        json!({"refused": "do_not_contact"})
    );
}
