//! The CRM's message drafts in the kernel inbox: the source only lists the
//! rows the CRM screen already shows and names the same two commands.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, Ctx, InboxItem, InboxSource, json, sqlx};
use karb_module_crm::Crm;
use std::sync::Arc;

const TAG: &str = "dental-msg-1";
const BODY: &str = "سلام {business}، نمونهٔ سایت شما: {demo_link}";
const DAYTIME: &str = "2026-12-17T09:00:00Z";

async fn site() -> Site {
    Site::new(vec![Box::new(Crm)]).await
}

fn source(s: &Site) -> Arc<dyn InboxSource> {
    s.inbox_sources()
        .into_iter()
        .find(|x| x.name() == "crm_outreach_draft")
        .expect("the crm module declares the draft source")
}

fn person(perms: &[&str]) -> Actor {
    Actor {
        sub: "u-test".into(),
        username: "test".into(),
        perms: perms.iter().map(|p| (*p).to_owned()).collect(),
        kind: ActorKind::Human,
    }
}

async fn waiting_as(s: &Site, actor: Actor, limit: u32) -> Vec<InboxItem> {
    source(s).waiting(&Ctx::system(actor), limit).await.unwrap()
}

/// Everything waiting, as a person who may read, reject and approve drafts.
async fn waiting(s: &Site) -> Vec<InboxItem> {
    waiting_as(s, person(&DECIDER), 100).await
}

const DECIDER: [&str; 3] = [
    "crm_outreach_draft:read",
    "crm_outreach_draft:write",
    "crm_outreach:approve",
];

/// An approved message asset and settings, so drafts can be made.
async fn base(s: &Site) {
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
}

/// A business with an opportunity that has a demo attached; returns the opportunity.
async fn opportunity(s: &Site, n: usize) -> String {
    let biz = s
        .create(
            "crm_business",
            json!({"name": format!("کلینیک {n}"), "city": "شیراز"}),
        )
        .await
        .unwrap();
    let opp = s
        .create("crm_opportunity", json!({"business": biz, "title": "سایت"}))
        .await
        .unwrap();
    s.run(
        "crm.opportunity.attach_demo",
        json!({"opportunity": opp, "demo_url": format!("https://d{n}.karbaft.ir")}),
    )
    .await
    .unwrap();
    opp
}

async fn draft(s: &Site, opp: &str, channel: &str) -> String {
    let out = s
        .run(
            "crm.outreach.draft",
            json!({"opportunity": opp, "asset_tag": TAG, "channel": channel}),
        )
        .await
        .unwrap();
    out["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no draft id: {out}"))
        .to_owned()
}

async fn a_draft(s: &Site) -> String {
    base(s).await;
    let opp = opportunity(s, 1).await;
    draft(s, &opp, "manual").await
}

async fn state(s: &Site, id: &str) -> String {
    s.get("crm_outreach_draft", id).await.unwrap()["data"]["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// A follow-up draft made by the pulse: a manual message sent on 12-17,
/// follow-up due 14 days later, the pulse ticking a day after that.
async fn pulse_draft(s: &Site) -> String {
    base(s).await;
    s.create(
        "crm_growth_asset",
        json!({"kind": "message", "title": "fu", "tag": "followup-1",
               "status": "approved", "body": "{business}، یادآوری: {demo_link}"}),
    )
    .await
    .unwrap();
    s.run(
        "crm.outreach.settings_set",
        json!({"pulse_enabled": true, "recontact_days": 14, "followup_asset_tag": "followup-1"}),
    )
    .await
    .unwrap();
    let opp = opportunity(s, 1).await;
    let first = draft(s, &opp, "manual").await;
    let version = s.get("crm_outreach_draft", &first).await.unwrap()["version"].clone();
    s.run_at(
        s.owner(),
        "crm.outreach.approve",
        json!({"id": first, "version": version}),
        DAYTIME.parse().unwrap(),
    )
    .await
    .unwrap();
    s.run_at(
        s.owner(),
        "crm.outreach.mark_sent",
        json!({"id": first}),
        DAYTIME.parse().unwrap(),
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
            "2027-01-01T09:00:00Z".parse().unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(out["drafted"], 1, "{out}");
    waiting(s).await.remove(0).id
}

#[tokio::test]
async fn a_pulse_draft_is_listed_with_its_approve_call() {
    let s = site().await;
    let id = pulse_draft(&s).await;
    let row = s.get("crm_outreach_draft", &id).await.unwrap();
    let items = waiting(&s).await;
    assert_eq!(items.len(), 1);
    let item = &items[0];
    assert_eq!(item.source, "crm_outreach_draft");
    assert_eq!(item.id, id);
    assert_eq!(item.summary, row["data"]["body"].as_str().unwrap());
    assert_eq!(item.expires_at, None);
    assert_eq!(item.href, "/crm/queue");
    let approve = item.approve.as_ref().unwrap();
    assert_eq!(approve.command, "crm.outreach.approve");
    assert_eq!(approve.input, json!({"id": id, "version": row["version"]}));
    let reject = item.reject.as_ref().unwrap();
    assert_eq!(reject.command, "crm.outreach.reject");
    assert_eq!(reject.input, json!({"id": id, "reason": ""}));
    assert_eq!(item.detail["channel"], "manual");
    assert_eq!(item.detail["asset_tag"], "followup-1");
    assert_eq!(item.detail["reason"], row["data"]["reason"]);
    assert!(
        item.detail["reason"]
            .as_str()
            .unwrap()
            .starts_with("پیگیری خودکار")
    );
    assert_eq!(source(&s).count().await.unwrap(), 1);
}

#[tokio::test]
async fn approving_on_the_crm_screen_removes_the_inbox_item() {
    let s = site().await;
    let id = a_draft(&s).await;
    let version = s.get("crm_outreach_draft", &id).await.unwrap()["version"].clone();
    s.run_at(
        s.owner(),
        "crm.outreach.approve",
        json!({"id": id, "version": version}),
        DAYTIME.parse().unwrap(),
    )
    .await
    .unwrap();
    assert!(waiting(&s).await.is_empty());
    assert_eq!(source(&s).count().await.unwrap(), 0);
}

#[tokio::test]
async fn the_approve_call_from_the_inbox_runs_as_the_person() {
    let s = site().await;
    let id = a_draft(&s).await;
    let item = waiting(&s).await.remove(0);
    let call = item.approve.unwrap();
    let approver = person(&["crm_outreach:approve"]);
    s.run_at(
        &approver,
        &call.command,
        call.input,
        DAYTIME.parse().unwrap(),
    )
    .await
    .unwrap();
    let st = state(&s, &id).await;
    assert!(st == "queued" || st == "approved", "state was {st}");
    assert!(waiting(&s).await.is_empty());
}

#[tokio::test]
async fn a_reader_without_the_draft_permission_sees_nothing() {
    let s = site().await;
    a_draft(&s).await;
    assert!(waiting_as(&s, person(&[]), 100).await.is_empty());
    assert!(
        waiting_as(&s, person(&["crm_outreach:approve"]), 100)
            .await
            .is_empty()
    );
}

#[tokio::test]
async fn an_approved_manual_draft_is_not_listed() {
    let s = site().await;
    let id = a_draft(&s).await;
    let version = s.get("crm_outreach_draft", &id).await.unwrap()["version"].clone();
    let out = s
        .run_at(
            s.owner(),
            "crm.outreach.approve",
            json!({"id": id, "version": version}),
            DAYTIME.parse().unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(out, json!({"state": "approved"}));
    assert_eq!(state(&s, &id).await, "approved");
    assert!(waiting(&s).await.is_empty());
    assert_eq!(source(&s).count().await.unwrap(), 0);
}

#[tokio::test]
async fn the_oldest_drafts_are_returned_when_more_than_the_limit_wait() {
    let s = site().await;
    base(&s).await;
    let mut ids = Vec::new();
    for n in 1..=4 {
        let opp = opportunity(&s, n).await;
        ids.push(draft(&s, &opp, "manual").await);
    }
    let got = waiting_as(&s, person(&["crm_outreach_draft:read"]), 2).await;
    let got_ids: Vec<&str> = got.iter().map(|i| i.id.as_str()).collect();
    assert_eq!(got_ids, vec![ids[0].as_str(), ids[1].as_str()]);
    assert!(got[0].created_at <= got[1].created_at);
    assert_eq!(source(&s).count().await.unwrap(), 4);
}

#[tokio::test]
async fn a_draft_stored_without_a_state_is_listed() {
    let s = site().await;
    let id = a_draft(&s).await;
    sqlx::query(
        "UPDATE crm_crm_outreach_draft SET data = json_remove(data, '$.state') WHERE id = ?",
    )
    .bind(&id)
    .execute(s.pool())
    .await
    .unwrap();
    let items = waiting(&s).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, id);
    assert_eq!(source(&s).count().await.unwrap(), 1);
}

#[tokio::test]
async fn a_draft_whose_data_cannot_be_read_is_skipped_and_the_rest_are_listed() {
    let s = site().await;
    base(&s).await;
    let first = draft(&s, &opportunity(&s, 1).await, "manual").await;
    let second = draft(&s, &opportunity(&s, 2).await, "manual").await;
    sqlx::query("UPDATE crm_crm_outreach_draft SET data = json_quote('broken') WHERE id = ?")
        .bind(&first)
        .execute(s.pool())
        .await
        .unwrap();
    let items = waiting(&s).await;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].id, second);
}

#[tokio::test]
async fn each_call_is_offered_only_with_its_own_permission() {
    let s = site().await;
    a_draft(&s).await;
    let calls = |items: Vec<InboxItem>| {
        let item = items.into_iter().next().expect("one draft is listed");
        (item.approve.is_some(), item.reject.is_some())
    };
    let reader = person(&["crm_outreach_draft:read"]);
    assert_eq!(calls(waiting_as(&s, reader, 100).await), (false, false));
    let writer = person(&["crm_outreach_draft:read", "crm_outreach_draft:write"]);
    assert_eq!(calls(waiting_as(&s, writer, 100).await), (false, true));
    let approver = person(&["crm_outreach_draft:read", "crm_outreach:approve"]);
    assert_eq!(calls(waiting_as(&s, approver, 100).await), (true, false));
    assert_eq!(calls(waiting(&s).await), (true, true));
}

#[tokio::test]
async fn a_broken_draft_is_refused_and_where_one_got_in_the_inbox_is_an_error() {
    let s = site().await;
    let id = a_draft(&s).await;
    let break_it = || {
        sqlx::query("UPDATE crm_crm_outreach_draft SET data = '{broken' WHERE id = ?")
            .bind(&id)
            .execute(s.pool())
    };
    assert!(break_it().await.is_err(), "the indexes read into the row");
    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'index'
         AND tbl_name = 'crm_crm_outreach_draft' AND sql LIKE '%json_extract%'",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    for name in indexes {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP INDEX {name}")))
            .execute(s.pool())
            .await
            .unwrap();
    }
    break_it().await.unwrap();
    let reader = Ctx::system(person(&DECIDER));
    assert!(source(&s).waiting(&reader, 100).await.is_err());
    assert!(source(&s).count().await.is_err());
}
