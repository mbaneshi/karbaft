//! What the first contact and the draft inbox answer, stored rows with odd
//! values included. Rows are written straight into the tables, as no command
//! would write them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, ActorKind, Ctx, Value, json, sqlx};
use karb_module_crm::Crm;

async fn put(s: &Site, table: &str, id: &str, data: &str) {
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {table} (id, data, version, search_key, created_at, updated_at)
         VALUES (?, ?, 3, '', '2026-12-01T00:00:00.000Z', '2026-12-01T00:00:00.000Z')"
    )))
    .bind(id)
    .bind(data)
    .execute(s.pool())
    .await
    .unwrap();
}

/// A deal of business `a` that has a step chosen.
async fn deal() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    put(&s, "crm_crm_business", "a", r#"{"name":"A"}"#).await;
    put(&s, "crm_crm_business", "b", r#"{"name":"B"}"#).await;
    let opp = "crm_crm_opportunity";
    put(
        &s,
        opp,
        "mine",
        r#"{"business":"a","next_step":"follow_up"}"#,
    )
    .await;
    put(&s, opp, "older", r#"{"business":"a"}"#).await;
    put(&s, opp, "theirs", r#"{"business":"b"}"#).await;
    s
}

async fn prepare(s: &Site) -> Option<Value> {
    let input = json!({"opportunity": "mine"});
    s.run("crm.first_contact.prepare", input).await.ok()
}

const ASSET: &str = "crm_crm_growth_asset";

fn message(tag: &str, rest: &str) -> String {
    format!(r#"{{"tag":"{tag}","kind":"message",{rest}}}"#)
}

/// Every kind of contact, on any deal of the business, closes the box.
#[tokio::test]
async fn contact_on_another_deal_of_the_business_still_counts() {
    let kinds = ["outreach_sent", "message", "call", "meeting", "reply"];
    for kind in kinds.into_iter().chain(["note", ""]) {
        let s = deal().await;
        put(&s, ASSET, "1", &message("first-general", r#""body":"hi""#)).await;
        let log = |deal: &str| json!({"opportunity": deal, "kind": kind}).to_string();
        let act = "crm_crm_activity";
        put(&s, act, "1", &log("theirs")).await;
        put(&s, act, "2", &log("gone")).await;
        put(&s, act, "3", r#"{"opportunity":"older"}"#).await;
        let open = Some(json!({"text": "hi"}));
        assert_eq!(prepare(&s).await, open, "{kind}: not this business");
        put(&s, act, "4", &log("older")).await;
        let closed = Some(json!({"refused": "already_contacted"}));
        let want = if kinds.contains(&kind) { closed } else { open };
        assert_eq!(prepare(&s).await, want, "{kind}");
    }
}

/// A tag has one row (the table's index), so there is no tie to break.
#[tokio::test]
async fn a_text_is_taken_unless_retired_blank_or_of_another_kind() {
    let landing = r#"{"tag":"first-general","kind":"landing","body":"page"}"#.to_owned();
    let text = |t: &str| Some(json!({"text": t}));
    let none = Some(json!({"refused": "no_text"}));
    let of = |rest: &str| message("first-general", rest);
    for (row, want) in [
        (of(r#""body":"one""#), text("one")),
        (of(r#""body":"two","status":null"#), text("two")),
        (of(r#""body":"x","status":"retired""#), none.clone()),
        (of(r#""body":"  ""#), none.clone()),
        // No body at all is no text, not an error.
        (of(r#""status":"draft""#), none.clone()),
        (landing, none.clone()),
        (of(r#""body":{"a":1}"#), text(r#"{"a":1}"#)),
        // A body that is a number fails the call.
        (of(r#""body":7"#), None),
    ] {
        let s = deal().await;
        put(&s, ASSET, "1", &row).await;
        assert_eq!(prepare(&s).await, want, "{row}");
    }
}

/// Today: a draft with no state, or a null one, waits; a row that is JSON but
/// no record takes a place in the limit and is not listed.
#[tokio::test]
async fn a_draft_without_a_state_waits_and_the_limit_counts_only_the_waiting() {
    let s = Site::new(vec![Box::new(Crm)]).await;
    let sources = s.inbox_sources();
    let source = sources.iter().find(|x| x.name() == "crm_outreach_draft");
    let source = source.unwrap();
    let ctx = Ctx::system(Actor {
        sub: "u".into(),
        username: "u".into(),
        perms: ["crm_outreach_draft:read".to_owned()].into(),
        kind: ActorKind::Human,
    });
    let ids = async |limit: u32| {
        let items = source.waiting(&ctx, limit).await.unwrap();
        items.into_iter().map(|i| i.id).collect::<Vec<_>>()
    };
    let table = "crm_crm_outreach_draft";
    for (id, data) in [
        ("a", r#"{"state":"sent","body":"x"}"#),
        ("b", r#"{"state":"rejected"}"#),
        ("c", r#"{"body":"x"}"#),
        ("d", r#"{"state":null}"#),
        ("e", r#""only a text""#),
        ("f", r#"{"state":"draft"}"#),
        ("g", r#"{"state":7}"#),
    ] {
        put(&s, table, id, data).await;
    }
    assert_eq!(ids(10).await, ["c", "d", "f"]);
    assert_eq!(ids(2).await, ["c", "d"]);
    assert_eq!(ids(3).await, ["c", "d"]);
    // A row that lacks a field says "", not an error.
    let items = source.waiting(&ctx, 10).await.unwrap();
    assert_eq!(items[1].summary, "");
    assert_eq!(source.count().await.unwrap(), 4);
}
