//! The lead follow-up's three commands and its subscription, on the SDK
//! test kit. The run itself (the engine, a model, the owner's approval) is
//! tested end to end in `crates/server/tests/lead_follow_up.rs`.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_leads::{Leads, follow_up};

const NAME: &str = "نام آزمایشی";
const PHONE: &str = "09120000000";
const TEXT: &str = "سلام، برای هماهنگی وقت با شما تماس می‌گیریم.";

async fn site() -> Site {
    Site::new(vec![Box::new(Leads)]).await
}

async fn lead(s: &Site, consent: bool) -> String {
    let data = json!({"name": NAME, "phone": PHONE, "message": "پیام آزمایشی",
                      "page": "contact", "consent": consent});
    let out = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn answer(s: &Site, id: &str) {
    let row = s.get("lead", id).await.unwrap();
    let mut data = row["data"].clone();
    data["status"] = json!("contacted");
    s.run(
        "lead.update",
        json!({"id": id, "version": row["version"], "data": data}),
    )
    .await
    .unwrap();
}

fn event(id: &str) -> Value {
    json!({"entity_type": "lead", "entity_id": id, "event": "lead.created",
           "at": "2026-12-22T09:00:00Z"})
}

/// The run-once jobs waiting: `(command, input, perms)`.
async fn jobs(s: &Site) -> Vec<(String, Value, String)> {
    let rows: Vec<(String, String, String)> = karb_core::sdk::sqlx::query_as(
        "SELECT command, input, perms FROM job_once WHERE status = 'pending' ORDER BY rowid",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    rows.into_iter()
        .map(|(c, i, p)| (c, serde_json::from_str(&i).unwrap(), p))
        .collect()
}

/// Everything the event log holds, as one text.
async fn log(s: &Site) -> String {
    let rows: Vec<(String, Option<String>, Option<String>)> =
        karb_core::sdk::sqlx::query_as("SELECT event, before, after FROM event_log ORDER BY seq")
            .fetch_all(s.pool())
            .await
            .unwrap();
    format!("{rows:?}")
}

#[tokio::test]
async fn a_new_lead_is_looked_at_again_a_day_later() {
    let s = site().await;
    let subs = s.subscriptions();
    assert_eq!(subs.len(), 1);
    let (module, sub) = &subs[0];
    assert_eq!(module, "leads");
    assert_eq!(sub.name, "leads.follow_up");
    assert_eq!(sub.event, "lead.created");
    assert_eq!(sub.command, "lead.followup.due");
    assert_eq!(sub.delay, std::time::Duration::from_secs(24 * 3600));
    assert_eq!(sub.perms, ["lead:system"]);
}

#[tokio::test]
async fn an_unanswered_lead_asks_for_one_run() {
    let s = site().await;
    let id = lead(&s, true).await;
    let out = s.run("lead.followup.due", event(&id)).await.unwrap();
    assert_eq!(out, json!({"asked": true}));
    let waiting = jobs(&s).await;
    assert_eq!(waiting.len(), 1);
    let (command, input, perms) = &waiting[0];
    assert_eq!(command, "engine.run.start");
    assert_eq!(
        *input,
        json!({"workflow": follow_up::WORKFLOW, "input": {"id": id},
               "key": format!("lead:{id}")})
    );
    assert_eq!(perms, r#"["engine:run"]"#);
    // The same event again (a job is safe to run twice): still one job.
    s.run("lead.followup.due", event(&id)).await.unwrap();
    assert_eq!(jobs(&s).await.len(), 1);
    // The record of it names the lead and nothing about the person.
    let events = s.events(&id).await;
    assert!(
        events.iter().any(|(e, _)| e == "lead.followup_due"),
        "{events:?}"
    );
}

#[tokio::test]
async fn a_lead_that_needs_no_follow_up_starts_nothing() {
    let s = site().await;
    let answered = lead(&s, true).await;
    answer(&s, &answered).await;
    let not_asked = lead(&s, false).await;
    for (id, why) in [
        (answered.as_str(), "answered"),
        (not_asked.as_str(), "no_consent"),
        ("no-such-lead", "gone"),
    ] {
        let out = s.run("lead.followup.due", event(id)).await.unwrap();
        assert_eq!(out, json!({"asked": false, "skipped": why}));
    }
    let mut other = event(&answered);
    other["entity_type"] = json!("faq");
    let out = s.run("lead.followup.due", other).await.unwrap();
    assert_eq!(out["skipped"], "not_a_lead");
    assert!(jobs(&s).await.is_empty());
}

#[tokio::test]
async fn the_check_says_whether_the_lead_still_waits_and_logs_nothing() {
    let s = site().await;
    let id = lead(&s, true).await;
    let before = log(&s).await;
    let check = async |id: &str| {
        s.run("lead.followup.check", json!({ "id": id }))
            .await
            .unwrap()
    };
    assert_eq!(check(&id).await, json!({"waiting": true}));
    assert_eq!(check("no-such-lead").await, json!({"waiting": false}));
    assert_eq!(log(&s).await, before, "a check is a pure read");
    answer(&s, &id).await;
    assert_eq!(check(&id).await, json!({"waiting": false}));
    let no = lead(&s, false).await;
    assert_eq!(check(&no).await, json!({"waiting": false}));
    // An agent may ask too: the answer holds nothing about the person.
    let out = s
        .run_as(&s.agent(), "lead.followup.check", json!({ "id": no }))
        .await
        .unwrap();
    assert_eq!(out, json!({"waiting": false}));
}

#[tokio::test]
async fn an_approved_message_is_queued_once_and_the_lead_is_marked() {
    let s = site().await;
    let id = lead(&s, true).await;
    let out = s
        .run("lead.followup.send", json!({"id": id, "body": TEXT}))
        .await
        .unwrap();
    assert_eq!(out, json!({"queued": true}));
    let sent: Vec<_> = s
        .outbox()
        .await
        .into_iter()
        .filter(|(channel, _, _)| channel == "sms")
        .collect();
    assert_eq!(
        sent,
        [("sms".to_owned(), PHONE.to_owned(), TEXT.to_owned())]
    );
    assert_eq!(
        s.get("lead", &id).await.unwrap()["data"]["status"],
        "contacted"
    );
    // The log names what happened, never the text, the name or the number.
    let log = log(&s).await;
    assert!(log.contains("lead.followup_sent"), "{log}");
    for (i, value) in [TEXT, PHONE, NAME].into_iter().enumerate() {
        assert!(!log.contains(value), "the log holds private value {i}");
    }
    // A second message to an answered lead is refused, and nothing is queued.
    let err = s
        .run("lead.followup.send", json!({"id": id, "body": TEXT}))
        .await
        .unwrap_err();
    assert!(
        matches!(&err, CommandError::Invalid(e) if e.codes[""] == "answered"),
        "{err:?}"
    );
    assert_eq!(s.outbox().await.iter().filter(|m| m.0 == "sms").count(), 1);
}

#[tokio::test]
async fn a_message_is_refused_without_consent_or_with_a_bad_text() {
    let s = site().await;
    let no = lead(&s, false).await;
    let yes = lead(&s, true).await;
    let long = "ب".repeat(follow_up::MAX_BODY + 1);
    for (id, body, code) in [
        (no.as_str(), TEXT, "no_consent"),
        (yes.as_str(), "   ", "body"),
        (yes.as_str(), long.as_str(), "body"),
        ("no-such-lead", TEXT, "gone"),
    ] {
        let err = s
            .run("lead.followup.send", json!({"id": id, "body": body}))
            .await
            .unwrap_err();
        assert!(
            matches!(&err, CommandError::Invalid(e) if e.codes[""] == code),
            "{code}: {err:?}"
        );
    }
    assert!(s.outbox().await.iter().all(|m| m.0 != "sms"));
    assert_eq!(s.get("lead", &yes).await.unwrap()["data"]["status"], "new");
}

#[tokio::test]
async fn nobody_but_a_person_sends_and_a_visitor_reaches_none_of_it() {
    let s = site().await;
    let id = lead(&s, true).await;
    // An agent's call does not send: it needs a person's approval.
    let err = s
        .run_as(
            &s.agent(),
            "lead.followup.send",
            json!({"id": id, "body": TEXT}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::NeedsApproval), "{err:?}");
    assert!(s.outbox().await.iter().all(|m| m.0 != "sms"));
    for (command, input) in [
        ("lead.followup.send", json!({"id": id, "body": TEXT})),
        ("lead.followup.check", json!({ "id": id })),
        ("lead.followup.due", event(&id)),
    ] {
        let err = s.run_as(&s.visitor(), command, input).await.unwrap_err();
        assert_eq!(err.code(), "auth.forbidden", "{command}");
    }
}
