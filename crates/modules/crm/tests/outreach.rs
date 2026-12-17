//! S4 outreach end to end on the SDK test kit: drafting from an approved
//! message asset, the founder's approval (refusals included), sending
//! through the outbox, the manual channel, replies and reconciliation.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, Value, json, sqlx};
use karb_module_crm::Crm;

const TAG: &str = "dental-msg-1";
const BODY: &str = "سلام {business}، نمونهٔ سایت شما: {demo_link}";
const MOBILE: &str = "09121234567";
const BALE: &str = "551234777";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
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
    s.create(
        "crm_outreach_settings",
        json!({"link_base": "https://karbaft.ir"}),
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

async fn approve(s: &Site, id: &str) -> Value {
    s.run("crm.outreach.approve", json!({"id": id}))
        .await
        .unwrap()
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
    let mut data = json!({"link_base": "https://karbaft.ir"});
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
    // The business says no: every channel, manual included, is refused.
    patch(&s, "crm_business", &f.biz, json!({"do_not_contact": true})).await;
    for (channel, contact) in [("manual", None), ("sms", Some(f.contact.as_str()))] {
        let id = draft(&s, &f, channel, contact).await;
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
    let id = draft(&s, &f, "bale", Some(&f.contact)).await;
    assert_eq!(approve(&s, &id).await, json!({"refused": "do_not_contact"}));
    assert!(s.outbox().await.is_empty());
    let notes = activities(&s, "note").await;
    assert_eq!(notes.len(), 3, "{notes:?}");
    for n in &notes {
        assert_eq!(n["summary"], "ارسال رد شد: do_not_contact");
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
        let err = s.run_as(&agent, cmd, json!({"id": id})).await.unwrap_err();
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
    assert_eq!(approve(&s, &id).await, json!({"refused": "wrong_state"}));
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
    let check = s
        .run("crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(
        check,
        json!({"ok": true, "recipient_masked": null, "channel": "manual"})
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
    let check = s
        .run("crm.outreach.check", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(
        check,
        json!({"ok": true, "recipient_masked": "0912***4567", "channel": "sms"})
    );
    assert_eq!(approve(&s, &id).await, json!({"state": "queued"}));
    let outbox = s.outbox().await;
    assert_eq!(outbox.len(), 1);
    let (channel, to, body) = &outbox[0];
    assert_eq!((channel.as_str(), to.as_str()), ("sms", MOBILE));
    assert!(body.ends_with("\nلغو ۱۱"), "{body}");
    assert!(body.starts_with("سلام کلینیک آفتاب"), "{body}");
    // The stored draft keeps the text without the opt-out line.
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert!(!row["data"]["body"].as_str().unwrap().contains("لغو ۱۱"));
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
    let id = draft(&s, &f, "manual", None).await;
    approve(&s, &id).await;
    s.run("crm.outreach.mark_sent", json!({"id": id}))
        .await
        .unwrap();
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
    assert_eq!(replies[0]["asset_tag"], TAG);
    let next = (now + Duration::days(1))
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string();
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    assert_eq!(opp["data"]["next_follow_up"], next);
    assert_eq!(opp["data"]["stage"], "contacted", "a reply keeps the stage");
    let biz = s.get("crm_business", &f.biz).await.unwrap();
    assert_eq!(biz["data"]["do_not_contact"], true);
    // From now on nothing to this business is approved.
    let after = draft(&s, &f, "manual", None).await;
    assert_eq!(
        approve(&s, &after).await,
        json!({"refused": "do_not_contact"})
    );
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
    // The generic entity commands stop an agent too.
    let err = s
        .run_as(
            &agent,
            "crm_outreach_settings.create",
            json!({"data": {"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}}),
        )
        .await
        .unwrap_err();
    assert!(
        matches!(err.code(), "command.needs_approval" | "auth.forbidden"),
        "{err:?}"
    );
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

/// Runs `check`, then `approve`, on the same draft and returns both codes.
async fn check_then_approve(s: &Site, id: &str) -> (Value, Value) {
    let check = s
        .run("crm.outreach.check", json!({"id": id}))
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
    assert_eq!(seen.len(), 10);
}
