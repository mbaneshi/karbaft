//! The generic entity commands cannot forge or rewind an outreach decision
//! (final S4 review, I5): drafts are created only undecided, a decided
//! draft cannot be reset, decided or deleted, and the settings row is
//! written only by `crm.outreach.settings_set`. The outreach commands are let
//! through by their names.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, CommandError, Value, json, sqlx};
use karb_module_crm::Crm;

const TAG: &str = "guard-msg-1";
const NOON: &str = "2026-12-17T09:00:00Z";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

async fn run(s: &Site, cmd: &str, input: Value) -> Result<Value, CommandError> {
    let now = NOON.parse().unwrap();
    s.run_at(s.owner(), cmd, input, now).await
}

struct Fx {
    opp: String,
    contact: String,
}

async fn fx(s: &Site) -> Fx {
    let biz = s
        .create("crm_business", json!({"name": "کلینیک"}))
        .await
        .unwrap();
    let opp = s
        .create("crm_opportunity", json!({"business": biz, "title": "سایت"}))
        .await
        .unwrap();
    let contact = s
        .create(
            "crm_contact",
            json!({"business": biz, "name": "الف", "bale_id": "551234777"}),
        )
        .await
        .unwrap();
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "پیام", "tag": TAG,
               "status": "approved", "body": "سلام {business}"}),
    )
    .await
    .unwrap();
    run(s, "crm.outreach.settings_set", json!({"recontact_days": 0}))
        .await
        .unwrap();
    Fx { opp, contact }
}

async fn draft(s: &Site, f: &Fx) -> String {
    let out = run(
        s,
        "crm.outreach.draft",
        json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "bale", "contact": f.contact}),
    )
    .await
    .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn approve(s: &Site, id: &str) -> Value {
    let v = s.get("crm_outreach_draft", id).await.unwrap()["version"].clone();
    run(s, "crm.outreach.approve", json!({"id": id, "version": v}))
        .await
        .unwrap()
}

/// The generic update with `fields` over the stored data.
async fn generic_update(
    s: &Site,
    type_: &str,
    id: &str,
    fields: Value,
) -> Result<Value, CommandError> {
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

fn refused_by_the_guard(r: Result<impl std::fmt::Debug, CommandError>) {
    match r {
        Err(CommandError::Other(e)) => {
            assert!(e.to_string().contains("outreach"), "{e}");
        }
        other => panic!("expected the outreach guard to refuse, got {other:?}"),
    }
}

async fn seals(s: &Site) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM crm_outreach_seal")
        .fetch_one(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn generic_create_of_a_decided_draft_is_refused() {
    let s = site().await;
    let f = fx(&s).await;
    let base = json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual", "body": "سلام"});
    for extra in [
        json!({"state": "queued"}),
        json!({"state": "approved"}),
        json!({"state": "sent"}),
        json!({"state": "sent_manual"}),
        json!({"state": "failed"}),
        json!({"state": "rejected"}),
        json!({"outbox_id": "x"}),
        json!({"decided_at": "2026-12-01T00:00:00.000Z"}),
    ] {
        let mut data = base.clone();
        for (k, v) in extra.as_object().unwrap() {
            data[k] = v.clone();
        }
        refused_by_the_guard(s.create("crm_outreach_draft", data).await);
    }
    assert!(s.list("crm_outreach_draft").await.is_empty());
    // An undecided draft is still fine through the generic form.
    s.create("crm_outreach_draft", base).await.unwrap();
}

#[tokio::test]
async fn generic_update_cannot_decide_or_rewind_a_draft() {
    let s = site().await;
    let f = fx(&s).await;
    let open = draft(&s, &f).await;
    // Undecided: deciding it through the form is refused.
    for fields in [
        json!({"state": "queued"}),
        json!({"state": "approved"}),
        json!({"outbox_id": "x"}),
        json!({"decided_at": "2026-12-01T00:00:00.000Z"}),
    ] {
        refused_by_the_guard(generic_update(&s, "crm_outreach_draft", &open, fields).await);
    }
    // The body stays editable, and the edit bumps the version.
    let out = generic_update(&s, "crm_outreach_draft", &open, json!({"body": "متن تازه"}))
        .await
        .unwrap();
    assert_eq!(out["version"], 2, "{out}");
    // Decided: no field of it moves through the form, body included.
    let queued = draft(&s, &f).await;
    assert_eq!(approve(&s, &queued).await, json!({"state": "queued"}));
    for fields in [
        json!({"state": "draft"}),
        json!({"outbox_id": null}),
        json!({"decided_at": null}),
        json!({"state": "draft", "outbox_id": null, "decided_at": null}),
        json!({"decided_at": "2026-12-01T00:00:00.000Z"}),
        json!({"body": "x"}),
    ] {
        refused_by_the_guard(generic_update(&s, "crm_outreach_draft", &queued, fields).await);
    }
    assert_eq!(
        s.get("crm_outreach_draft", &queued).await.unwrap()["data"]["state"],
        "queued"
    );
}

#[tokio::test]
async fn generic_delete_of_a_decided_draft_is_refused() {
    let s = site().await;
    let f = fx(&s).await;
    let open = draft(&s, &f).await;
    let queued = draft(&s, &f).await;
    approve(&s, &queued).await;
    let v = s.get("crm_outreach_draft", &queued).await.unwrap()["version"].clone();
    refused_by_the_guard(
        s.run(
            "crm_outreach_draft.delete",
            json!({"id": queued, "version": v}),
        )
        .await,
    );
    assert!(s.get("crm_outreach_draft", &queued).await.is_some());
    s.run(
        "crm_outreach_draft.delete",
        json!({"id": open, "version": 1}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn generic_settings_writes_are_refused() {
    let s = site().await;
    refused_by_the_guard(
        s.create(
            "crm_outreach_settings",
            json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
        )
        .await,
    );
    assert!(s.list("crm_outreach_settings").await.is_empty());
    let out = run(&s, "crm.outreach.settings_set", json!({"daily_cap": 7}))
        .await
        .unwrap();
    assert_eq!(out["daily_cap"], 7);
    let row = &s.list("crm_outreach_settings").await[0];
    let id = row["id"].as_str().unwrap();
    refused_by_the_guard(
        generic_update(
            &s,
            "crm_outreach_settings",
            id,
            json!({"cold_sms_enabled": true, "optout_line": "لغو ۱۱"}),
        )
        .await,
    );
    refused_by_the_guard(
        s.run(
            "crm_outreach_settings.delete",
            json!({"id": id, "version": row["version"]}),
        )
        .await,
    );
    let row = &s.list("crm_outreach_settings").await[0];
    assert_eq!(row["data"]["cold_sms_enabled"], false);
    assert_eq!(row["data"]["daily_cap"], 7);
}

/// Review Q1, row 1: a draft forged as `queued` on an outbox row that was
/// already sent, then reconciled, would become a false "sent" record.
#[tokio::test]
async fn a_forged_queued_draft_cannot_be_reconciled() {
    let s = site().await;
    let f = fx(&s).await;
    let real = draft(&s, &f).await;
    approve(&s, &real).await;
    let outbox_id = s.get("crm_outreach_draft", &real).await.unwrap()["data"]["outbox_id"].clone();
    sqlx::query("UPDATE outbox SET status = 'sent'")
        .execute(s.pool())
        .await
        .unwrap();
    refused_by_the_guard(
        s.create(
            "crm_outreach_draft",
            json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "bale",
                   "body": "جعلی", "state": "queued", "outbox_id": outbox_id}),
        )
        .await,
    );
    let out = run(&s, "crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(out, json!({"sent": 1, "failed": 0}), "only the real draft");
    assert_eq!(s.list("crm_outreach_draft").await.len(), 1);
}

/// Review Q1, row 3: a sent draft reset to `draft` through the form could
/// be approved again, a second real send to the same person.
#[tokio::test]
async fn a_sent_draft_cannot_be_reset_and_approved_again() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f).await;
    approve(&s, &id).await;
    sqlx::query("UPDATE outbox SET status = 'sent'")
        .execute(s.pool())
        .await
        .unwrap();
    run(&s, "crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(
        s.get("crm_outreach_draft", &id).await.unwrap()["data"]["state"],
        "sent"
    );
    refused_by_the_guard(
        generic_update(
            &s,
            "crm_outreach_draft",
            &id,
            json!({"state": "draft", "outbox_id": null, "decided_at": null}),
        )
        .await,
    );
    assert_eq!(approve(&s, &id).await, json!({"refused": "wrong_state"}));
    assert_eq!(s.outbox().await.len(), 1);
}

#[tokio::test]
async fn no_seal_outlives_its_transaction() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f).await;
    approve(&s, &id).await;
    let manual = run(
        &s,
        "crm.outreach.draft",
        json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual"}),
    )
    .await
    .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    approve(&s, &manual).await;
    run(&s, "crm.outreach.mark_sent", json!({"id": manual}))
        .await
        .unwrap();
    let other = draft(&s, &f).await;
    run(
        &s,
        "crm.outreach.reject",
        json!({"id": other, "reason": "نه"}),
    )
    .await
    .unwrap();
    // A command that fails after sealing rolls its seal back too.
    let err = run(
        &s,
        "crm.outreach.settings_set",
        json!({"cold_sms_enabled": true, "optout_line": ""}),
    )
    .await
    .unwrap_err();
    assert_eq!(err.code(), "validation.failed");
    assert_eq!(seals(&s).await, 0);
    // So the generic path finds no seal to borrow.
    let row = &s.list("crm_outreach_settings").await[0];
    refused_by_the_guard(
        generic_update(
            &s,
            "crm_outreach_settings",
            row["id"].as_str().unwrap(),
            json!({"daily_cap": 3}),
        )
        .await,
    );
}

/// A manual draft taken all the way to `sent_manual`.
async fn sent_manual(s: &Site, f: &Fx) -> String {
    let id = run(
        s,
        "crm.outreach.draft",
        json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual"}),
    )
    .await
    .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    approve(s, &id).await;
    run(s, "crm.outreach.mark_sent", json!({"id": id}))
        .await
        .unwrap();
    id
}

/// Deletes every activity of the opportunity through the generic command.
async fn clear_activities(s: &Site) {
    for a in s.list("crm_activity").await {
        s.run(
            "crm_activity.delete",
            json!({"id": a["id"], "version": a["version"]}),
        )
        .await
        .unwrap();
    }
}

#[tokio::test]
async fn erase_removes_a_decided_draft_and_frees_its_opportunity() {
    let s = site().await;
    let f = fx(&s).await;
    let id = sent_manual(&s, &f).await;
    // The draft alone keeps the opportunity, and the generic delete stays shut.
    clear_activities(&s).await;
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    let err = s
        .run(
            "crm_opportunity.delete",
            json!({"id": f.opp, "version": opp["version"]}),
        )
        .await
        .unwrap_err();
    assert_eq!(err.code(), "entity.referenced");
    let v = s.get("crm_outreach_draft", &id).await.unwrap()["version"].clone();
    refused_by_the_guard(
        s.run("crm_outreach_draft.delete", json!({"id": id, "version": v}))
            .await,
    );
    // The erase command removes it and notes that it did, without the text.
    let body = s.get("crm_outreach_draft", &id).await.unwrap()["data"]["body"].clone();
    assert_eq!(
        run(&s, "crm.outreach.erase", json!({"id": id}))
            .await
            .unwrap(),
        json!({"erased": id})
    );
    assert!(s.get("crm_outreach_draft", &id).await.is_none());
    assert_eq!(seals(&s).await, 0);
    let notes = s.list("crm_activity").await;
    assert_eq!(notes.len(), 1);
    let note = &notes[0]["data"];
    assert_eq!(note["kind"], "note");
    assert_eq!(note["summary"], "پیش‌نویس پیام پاک شد");
    assert_eq!(note["asset_tag"], TAG);
    let logged = format!("{notes:?}");
    assert!(!logged.contains(body.as_str().unwrap()), "{logged}");
    // Now only the note refers to the opportunity.
    clear_activities(&s).await;
    let opp = s.get("crm_opportunity", &f.opp).await.unwrap();
    s.run(
        "crm_opportunity.delete",
        json!({"id": f.opp, "version": opp["version"]}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn erase_needs_the_approve_permission_and_no_agent_runs_it() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f).await;
    let now = NOON.parse().unwrap();
    let err = s
        .run_at(&s.agent(), "crm.outreach.erase", json!({"id": id}), now)
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
    let staff = Actor {
        sub: "staff".into(),
        username: "staff".into(),
        perms: vec!["crm_outreach_draft:write".into()],
        kind: ActorKind::Human,
    };
    let err = s
        .run_at(&staff, "crm.outreach.erase", json!({"id": id}), now)
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
    assert!(s.get("crm_outreach_draft", &id).await.is_some());
    // An undecided draft is erased the same way.
    run(&s, "crm.outreach.erase", json!({"id": id}))
        .await
        .unwrap();
    assert!(s.get("crm_outreach_draft", &id).await.is_none());
}

#[tokio::test]
async fn erase_refuses_a_queued_draft_until_it_is_reconciled() {
    let s = site().await;
    let f = fx(&s).await;
    let id = draft(&s, &f).await;
    approve(&s, &id).await;
    assert_eq!(
        s.get("crm_outreach_draft", &id).await.unwrap()["data"]["state"],
        "queued"
    );
    clear_activities(&s).await;
    let outbox_before = s.outbox().await.len();
    assert_eq!(
        run(&s, "crm.outreach.erase", json!({"id": id}))
            .await
            .unwrap(),
        json!({"refused": "queued_cannot_erase"})
    );
    assert!(s.get("crm_outreach_draft", &id).await.is_some());
    assert_eq!(s.outbox().await.len(), outbox_before);
    assert!(s.list("crm_activity").await.is_empty(), "no note");
    assert_eq!(seals(&s).await, 0);
    // Once the delivery queue settles it, erase works.
    sqlx::query("UPDATE outbox SET status = 'sent'")
        .execute(s.pool())
        .await
        .unwrap();
    run(&s, "crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(
        run(&s, "crm.outreach.erase", json!({"id": id}))
            .await
            .unwrap(),
        json!({"erased": id})
    );
    assert!(s.get("crm_outreach_draft", &id).await.is_none());
}

async fn guard_row(s: &Site, id: &str) -> Option<bool> {
    sqlx::query_scalar("SELECT undecided FROM crm_outreach_draft_guard WHERE id = ?")
        .bind(id)
        .fetch_optional(s.pool())
        .await
        .unwrap()
}

/// What boot runs: the guard backfill, run again on the live database.
async fn reboot_backfill(s: &Site) {
    sqlx::raw_sql(karb_module_crm::GUARD_SETUP)
        .execute(s.pool())
        .await
        .unwrap();
}

#[tokio::test]
async fn the_guard_backfill_is_fail_closed_and_monotone() {
    let s = site().await;
    let f = fx(&s).await;
    // An older open draft with no guard row counts as decided until boot.
    let old = draft(&s, &f).await;
    sqlx::query("DELETE FROM crm_outreach_draft_guard WHERE id = ?")
        .bind(&old)
        .execute(s.pool())
        .await
        .unwrap();
    refused_by_the_guard(
        generic_update(&s, "crm_outreach_draft", &old, json!({"body": "x"})).await,
    );
    reboot_backfill(&s).await;
    assert_eq!(guard_row(&s, &old).await, Some(true));
    generic_update(&s, "crm_outreach_draft", &old, json!({"body": "x"}))
        .await
        .unwrap();
    // A draft decided by a command stays decided across a reboot, even if
    // its data was rewritten to look open behind the kernel's back.
    let sent = draft(&s, &f).await;
    approve(&s, &sent).await;
    sqlx::query(
        "UPDATE crm_crm_outreach_draft
         SET data = json_remove(json_set(data, '$.state', 'draft'), '$.outbox_id', '$.decided_at')
         WHERE id = ?",
    )
    .bind(&sent)
    .execute(s.pool())
    .await
    .unwrap();
    reboot_backfill(&s).await;
    assert_eq!(guard_row(&s, &sent).await, Some(false));
    refused_by_the_guard(
        generic_update(&s, "crm_outreach_draft", &sent, json!({"body": "y"})).await,
    );
    // And an open draft whose data turned decided is corrected toward decided.
    let open = draft(&s, &f).await;
    sqlx::query(
        "UPDATE crm_crm_outreach_draft SET data = json_set(data, '$.state', 'sent') WHERE id = ?",
    )
    .bind(&open)
    .execute(s.pool())
    .await
    .unwrap();
    reboot_backfill(&s).await;
    assert_eq!(guard_row(&s, &open).await, Some(false));
}

// ------------------------------------------- follow-up drafts (S5 pulse)

const FOLLOWUP_REASON: &str = "پیگیری خودکار";

/// A follow-up draft written by the pulse: a manual message sent at noon,
/// then the pulse two days later (re-contact 0 → due after one day).
async fn followup_draft(s: &Site, f: &Fx) -> String {
    sent_manual(s, f).await;
    run(
        s,
        "crm.outreach.settings_set",
        json!({"pulse_enabled": true, "followup_asset_tag": TAG}),
    )
    .await
    .unwrap();
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    let out = s
        .run_at(
            &system,
            "crm.pulse.run",
            json!({}),
            "2026-12-19T09:00:00Z".parse().unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(out["drafted"], 1, "{out}");
    s.list("crm_outreach_draft")
        .await
        .into_iter()
        .find(|d| d["data"]["reason"] == FOLLOWUP_REASON)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test]
async fn generic_update_cannot_change_a_followup_reason() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    for reason in ["", "دلیل دیگر", "پیگیری خودکار: x"] {
        refused_by_the_guard(
            generic_update(&s, "crm_outreach_draft", &id, json!({"reason": reason})).await,
        );
    }
    // The body stays editable, and the marker stays.
    generic_update(&s, "crm_outreach_draft", &id, json!({"body": "متن تازه"}))
        .await
        .unwrap();
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["body"], "متن تازه");
    assert_eq!(row["data"]["reason"], FOLLOWUP_REASON);
    assert_eq!(seals(&s).await, 0);
}

/// A second opportunity of the fixture's business.
async fn other_opportunity(s: &Site, f: &Fx) -> String {
    let biz = s.get("crm_opportunity", &f.opp).await.unwrap()["data"]["business"].clone();
    s.create(
        "crm_opportunity",
        json!({"business": biz, "title": "فروشگاه"}),
    )
    .await
    .unwrap()
}

async fn followup_pin(s: &Site, id: &str) -> Option<String> {
    sqlx::query_scalar("SELECT opportunity FROM crm_outreach_followup_opportunity WHERE id = ?")
        .bind(id)
        .fetch_optional(s.pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn generic_update_cannot_move_a_followup_to_another_opportunity() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    let other = other_opportunity(&s, &f).await;
    let before = s.get("crm_outreach_draft", &id).await.unwrap()["data"].clone();
    // Moving it would lower the first opportunity's follow-up count.
    refused_by_the_guard(
        generic_update(&s, "crm_outreach_draft", &id, json!({"opportunity": other})).await,
    );
    refused_by_the_guard(
        generic_update(
            &s,
            "crm_outreach_draft",
            &id,
            json!({"opportunity": other, "body": "متن تازه"}),
        )
        .await,
    );
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"], before);
    assert_eq!(row["data"]["opportunity"], json!(f.opp));
    // The body stays editable.
    generic_update(&s, "crm_outreach_draft", &id, json!({"body": "متن تازه"}))
        .await
        .unwrap();
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["body"], "متن تازه");
    assert_eq!(row["data"]["opportunity"], json!(f.opp));
    assert_eq!(seals(&s).await, 0);
    // An ordinary draft can still be moved.
    let plain = draft(&s, &f).await;
    generic_update(
        &s,
        "crm_outreach_draft",
        &plain,
        json!({"opportunity": other}),
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn the_backfill_pins_the_opportunity_of_a_followup() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    assert_eq!(followup_pin(&s, &id).await.as_deref(), Some(f.opp.as_str()));
    // A follow-up written before the pin existed: no pin row means no
    // generic edit at all (fail closed) until boot fills it.
    sqlx::query("DELETE FROM crm_outreach_followup_opportunity WHERE id = ?")
        .bind(&id)
        .execute(s.pool())
        .await
        .unwrap();
    refused_by_the_guard(generic_update(&s, "crm_outreach_draft", &id, json!({"body": "x"})).await);
    reboot_backfill(&s).await;
    assert_eq!(followup_pin(&s, &id).await.as_deref(), Some(f.opp.as_str()));
    generic_update(&s, "crm_outreach_draft", &id, json!({"body": "x"}))
        .await
        .unwrap();
    // The pin is monotone: data rewritten behind the kernel's back does not
    // move it on the next boot.
    let other = other_opportunity(&s, &f).await;
    sqlx::query(
        "UPDATE crm_crm_outreach_draft SET data = json_set(data, '$.opportunity', ?) WHERE id = ?",
    )
    .bind(&other)
    .bind(&id)
    .execute(s.pool())
    .await
    .unwrap();
    reboot_backfill(&s).await;
    assert_eq!(followup_pin(&s, &id).await.as_deref(), Some(f.opp.as_str()));
}

#[tokio::test]
async fn generic_delete_of_a_followup_draft_is_refused() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    let v = s.get("crm_outreach_draft", &id).await.unwrap()["version"].clone();
    refused_by_the_guard(
        s.run("crm_outreach_draft.delete", json!({"id": id, "version": v}))
            .await,
    );
    assert!(s.get("crm_outreach_draft", &id).await.is_some());
}

#[tokio::test]
async fn generic_writes_cannot_carry_the_followup_marker() {
    let s = site().await;
    let f = fx(&s).await;
    let base = json!({"opportunity": f.opp, "asset_tag": TAG, "channel": "manual", "body": "سلام"});
    for reason in [FOLLOWUP_REASON, "پیگیری خودکار: x"] {
        let mut data = base.clone();
        data["reason"] = json!(reason);
        refused_by_the_guard(s.create("crm_outreach_draft", data).await);
    }
    assert!(s.list("crm_outreach_draft").await.is_empty());
    // Nor can an ordinary draft be turned into a follow-up.
    let id = draft(&s, &f).await;
    refused_by_the_guard(
        generic_update(
            &s,
            "crm_outreach_draft",
            &id,
            json!({"reason": FOLLOWUP_REASON}),
        )
        .await,
    );
    // Any other reason is still fine.
    generic_update(&s, "crm_outreach_draft", &id, json!({"reason": "یادداشت"}))
        .await
        .unwrap();
}

#[tokio::test]
async fn reject_and_erase_still_work_on_a_followup_draft() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    run(&s, "crm.outreach.reject", json!({"id": id, "reason": "نه"}))
        .await
        .unwrap();
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    assert_eq!(row["data"]["state"], "rejected");
    assert_eq!(row["data"]["reason"], format!("{FOLLOWUP_REASON}: نه"));
    run(&s, "crm.outreach.erase", json!({"id": id}))
        .await
        .unwrap();
    assert!(s.get("crm_outreach_draft", &id).await.is_none());
    assert_eq!(seals(&s).await, 0);
}

/// A found business with its look, as the finder hands it in.
fn found(n: u32) -> Value {
    json!({"business": {"name": format!("تازه {n}"), "city": "شیراز", "source": "osm",
                        "website": format!("https://t{n}.example.ir"),
                        "source_ref": format!("osm:node/{n}")},
           "audit": {"status": "ok", "https": true, "mobile": false, "booking": false,
                     "contact": false, "checked_at": "2026-12-16T09:00:00.000Z"},
           "campaign": "scout", "asset_tag": TAG})
}

/// The guard lets these write a draft, by name, and here each one does. One
/// that is missing in its list fails here; one more that writes drafts shows
/// up in the log and is added to both on purpose.
#[tokio::test]
async fn every_command_that_writes_a_draft_is_let_through_by_name() {
    let s = site().await;
    let f = fx(&s).await;
    let system = Actor {
        perms: vec!["crm:system".into()],
        ..Actor::system()
    };
    // Queued, sent and settled; by hand; rejected; erased.
    let queued = draft(&s, &f).await;
    assert_eq!(approve(&s, &queued).await["state"], "queued");
    sqlx::query("UPDATE outbox SET status = 'sent'")
        .execute(s.pool())
        .await
        .unwrap();
    let out = run(&s, "crm.outreach.reconcile", json!({})).await.unwrap();
    assert_eq!(out["sent"], 1);
    for (cmd, input) in [
        ("crm.outreach.reject", json!({"reason": "نه"})),
        ("crm.outreach.erase", json!({})),
    ] {
        let mut input = input;
        input["id"] = json!(draft(&s, &f).await);
        run(&s, cmd, input).await.unwrap();
    }
    // Marked sent by hand, then followed up by the pulse.
    followup_draft(&s, &f).await;
    // A closed deal is asked for a referral.
    run(
        &s,
        "crm.outreach.settings_set",
        json!({"referral_asset_tag": TAG, "referral_after_days": 1}),
    )
    .await
    .unwrap();
    let won = other_opportunity(&s, &f).await;
    sent_manual(
        &s,
        &Fx {
            opp: won.clone(),
            contact: f.contact.clone(),
        },
    )
    .await;
    let fields = json!({"stage": "active", "won_at": NOON});
    generic_update(&s, "crm_opportunity", &won, fields)
        .await
        .unwrap();
    let event = json!({"entity_type": "crm_opportunity", "entity_id": won,
                       "event": "crm_opportunity.updated", "at": NOON});
    let later = "2026-12-20T09:00:00Z".parse().unwrap();
    let out = s.run_at(&system, "crm.referral.ask", event, later).await;
    assert_eq!(out.unwrap()["asked"], true);
    // Found businesses, one by one and as a list; then one that does not suit.
    let one = run(&s, "crm.prospect.file", found(1)).await.unwrap();
    assert!(one["draft"]["id"].is_string(), "{one}");
    let list = json!({"prospects": [found(2)]});
    run(&s, "crm.import", list).await.unwrap();
    let no = json!({"opportunity": one["opportunity"], "step": "not_suitable", "reason": "تعطیل"});
    run(&s, "crm.next_step.set", no).await.unwrap();

    let wrote: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT command FROM event_log WHERE entity_type = 'crm_outreach_draft'
         ORDER BY command",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    let let_through = [
        "crm.import",
        "crm.next_step.set",
        "crm.outreach.approve",
        "crm.outreach.draft",
        "crm.outreach.erase",
        "crm.outreach.mark_sent",
        "crm.outreach.reconcile",
        "crm.outreach.reject",
        "crm.prospect.file",
        "crm.pulse.run",
        "crm.referral.ask",
    ];
    assert_eq!(wrote, let_through);
    assert_eq!(seals(&s).await, 0);
}

/// The copy an earlier version kept of a marked draft's reason is not written
/// any more, and goes with its draft: a person's words are not left behind.
#[tokio::test]
async fn an_old_copy_of_a_reason_goes_with_its_draft_and_no_new_one_is_made() {
    let s = site().await;
    let f = fx(&s).await;
    let id = followup_draft(&s, &f).await;
    let copies = "SELECT COUNT(*) FROM crm_outreach_followup";
    let count = || async {
        let n: i64 = sqlx::query_scalar(copies)
            .fetch_one(s.pool())
            .await
            .unwrap();
        n
    };
    assert_eq!(count().await, 0);
    for old in [id.as_str(), "another"] {
        sqlx::query("INSERT INTO crm_outreach_followup (id, reason) VALUES (?, 'حرف کسی')")
            .bind(old)
            .execute(s.pool())
            .await
            .unwrap();
    }
    reboot_backfill(&s).await;
    assert_eq!(count().await, 2);
    run(&s, "crm.outreach.erase", json!({"id": id}))
        .await
        .unwrap();
    assert_eq!(count().await, 1);
}
