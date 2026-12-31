//! The lead follow-up's three commands and its subscription, on the SDK
//! test kit. The run itself (the engine, a model, the owner's approval) is
//! tested end to end in `crates/server/tests/lead_follow_up.rs`.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_crm::Crm;
use karb_module_leads::{Leads, follow_up};

const NAME: &str = "نام آزمایشی";
const PHONE: &str = "09120000000";
const TEXT: &str = "سلام، برای هماهنگی وقت با شما تماس می‌گیریم.";

/// The line every SMS to a person outside ends with.
const OPTOUT: &str = "لغو۱۱";
/// 12:30 in Tehran: inside the default sending hours.
const DAYTIME: &str = "2026-12-17T09:00:00Z";
/// 02:30 in Tehran: inside the default quiet hours.
const NIGHT: &str = "2026-12-17T23:00:00Z";

/// A site with the outreach rules set up: an opt-out line is written.
async fn site() -> Site {
    let s = bare_site().await;
    s.run(
        "crm.outreach.settings_set",
        json!({ "optout_line": OPTOUT }),
    )
    .await
    .unwrap();
    s
}

async fn bare_site() -> Site {
    Site::new(vec![Box::new(Leads), Box::new(Crm)]).await
}

/// The owner sends at `now`.
async fn send_at(s: &Site, id: &str, body: &str, now: &str) -> Result<Value, CommandError> {
    let input = json!({"id": id, "body": body});
    s.run_at(s.owner(), "lead.followup.send", input, now.parse().unwrap())
        .await
}

fn refused_with(r: &Result<Value, CommandError>, want: &str) -> bool {
    matches!(r, Err(CommandError::Invalid(e)) if e.codes[""] == want)
}

async fn sms_count(s: &Site) -> usize {
    s.outbox().await.iter().filter(|m| m.0 == "sms").count()
}

async fn lead(s: &Site, consent: bool) -> String {
    lead_from(s, PHONE, consent).await
}

async fn lead_from(s: &Site, phone: &str, consent: bool) -> String {
    let data = json!({"name": NAME, "phone": phone, "message": "پیام آزمایشی",
                      "page": "contact", "consent": consent});
    let out = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

/// A lead with the consent tick whose follow-up the module has asked for.
async fn due_lead(s: &Site) -> String {
    due_lead_from(s, PHONE).await
}

async fn due_lead_from(s: &Site, phone: &str) -> String {
    let id = lead_from(s, phone, true).await;
    let out = s.run("lead.followup.due", event(&id)).await.unwrap();
    assert_eq!(out, json!({"asked": true}));
    id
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
    // The CRM is loaded beside it; this is the leads module's one subscription.
    let mut subs = s.subscriptions();
    subs.retain(|(module, _)| module == "leads");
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
               "key": format!("lead:{id}"), "missing_ok": true})
    );
    // Three tries: the run's key makes a repeat safe.
    let tries: i64 = karb_core::sdk::sqlx::query_scalar("SELECT max_attempts FROM job_once")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(tries, 3);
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
    let id = due_lead(&s).await;
    let out = send_at(&s, &id, TEXT, DAYTIME).await.unwrap();
    assert_eq!(out, json!({"queued": true}));
    let sent: Vec<_> = s
        .outbox()
        .await
        .into_iter()
        .filter(|(channel, _, _)| channel == "sms")
        .collect();
    assert_eq!(
        sent,
        [(
            "sms".to_owned(),
            PHONE.to_owned(),
            format!("{TEXT}\n{OPTOUT}")
        )],
        "the opt-out line is added"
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
    let again = send_at(&s, &id, TEXT, DAYTIME).await;
    assert!(refused_with(&again, "answered"), "{again:?}");
    assert_eq!(sms_count(&s).await, 1);
}

/// There is one outreach path: the CRM's rules hold a follow-up back too,
/// and a held message changes nothing, so it can be approved later.
#[tokio::test]
async fn the_outreach_rules_hold_a_follow_up_back() {
    // No opt-out line is written: nothing goes to a person outside.
    let s = bare_site().await;
    let id = due_lead(&s).await;
    let r = send_at(&s, &id, TEXT, DAYTIME).await;
    assert!(refused_with(&r, "optout_missing"), "{r:?}");

    let s = site().await;
    let id = due_lead(&s).await;
    // An approval at 02:30 does not send at 02:30.
    let r = send_at(&s, &id, TEXT, NIGHT).await;
    assert!(refused_with(&r, "quiet_hours"), "{r:?}");
    assert_eq!(sms_count(&s).await, 0);
    assert_eq!(s.get("lead", &id).await.unwrap()["data"]["status"], "new");
    // The same approval in the day goes out.
    send_at(&s, &id, TEXT, DAYTIME).await.unwrap();
    assert_eq!(sms_count(&s).await, 1);

    // The daily cap is the CRM's, and a follow-up counts toward it.
    s.run("crm.outreach.settings_set", json!({ "daily_cap": 1 }))
        .await
        .unwrap();
    let second = due_lead_from(&s, "09120000001").await;
    let r = send_at(&s, &second, TEXT, DAYTIME).await;
    assert!(refused_with(&r, "cap_daily"), "{r:?}");
    assert_eq!(sms_count(&s).await, 1);
    // The next day's count starts again.
    send_at(&s, &second, TEXT, "2026-12-18T09:00:00Z")
        .await
        .unwrap();
}

/// The consent tick on the form is what lets a follow-up go without the
/// cold-SMS switch: with the tick it is sent while the switch is off, and
/// without the tick it is never sent, switch or no switch.
#[tokio::test]
async fn the_consent_tick_decides_not_the_cold_sms_switch() {
    let s = site().await;
    // The switch is off (its default): a lead who ticked consent still gets one.
    let ticked = due_lead(&s).await;
    send_at(&s, &ticked, TEXT, DAYTIME).await.unwrap();
    assert_eq!(sms_count(&s).await, 1);
    // The switch on changes nothing for a lead without the tick: no run is
    // asked for, and a message for it is refused.
    s.run(
        "crm.outreach.settings_set",
        json!({ "cold_sms_enabled": true }),
    )
    .await
    .unwrap();
    let unticked = lead_from(&s, "09120000002", false).await;
    let out = s.run("lead.followup.due", event(&unticked)).await.unwrap();
    assert_eq!(out, json!({"asked": false, "skipped": "no_consent"}));
    let r = send_at(&s, &unticked, TEXT, DAYTIME).await;
    assert!(refused_with(&r, "no_consent"), "{r:?}");
    assert_eq!(sms_count(&s).await, 1);
}

/// A person the CRM holds as do-not-contact gets no follow-up, whatever
/// form their number was written in.
#[tokio::test]
async fn a_number_that_said_no_gets_no_follow_up() {
    let s = site().await;
    let id = due_lead(&s).await;
    let biz = s
        .create(
            "crm_business",
            json!({"name": "کسب‌وکار نمونه", "city": "شیراز"}),
        )
        .await
        .unwrap();
    s.create(
        "crm_contact",
        json!({"business": biz, "name": "مخاطب نمونه", "phone": "+98 912 000 0000",
               "how_obtained": "نمونه", "do_not_contact": true}),
    )
    .await
    .unwrap();
    let r = send_at(&s, &id, TEXT, DAYTIME).await;
    assert!(refused_with(&r, "do_not_contact"), "{r:?}");
    assert_eq!(sms_count(&s).await, 0);
    assert_eq!(s.get("lead", &id).await.unwrap()["data"]["status"], "new");
}

#[tokio::test]
async fn a_message_is_refused_without_consent_or_with_a_bad_text() {
    let s = site().await;
    let no = lead(&s, false).await;
    let yes = due_lead(&s).await;
    // A lead nobody asked a follow-up for: a call cannot pick it.
    let not_due = lead(&s, true).await;
    let long = "ب".repeat(follow_up::MAX_BODY + 1);
    for (id, body, want) in [
        (no.as_str(), TEXT, "no_consent"),
        (not_due.as_str(), TEXT, "not_due"),
        (yes.as_str(), "   ", "body"),
        (yes.as_str(), long.as_str(), "body"),
        ("no-such-lead", TEXT, "gone"),
        // More than its length is looked at before a text goes out.
        (
            yes.as_str(),
            "سلام، اینجا را ببینید: https://example.com",
            "body_link",
        ),
        (yes.as_str(), "سلام، به example.ir سر بزنید", "body_link"),
        (yes.as_str(), "سلام، در t.me/example پیام بدهید", "body_link"),
        (yes.as_str(), "سلام\u{7}، تماس می‌گیریم", "body_control"),
        (
            yes.as_str(),
            "Hello, we will call you back soon.",
            "body_language",
        ),
        (
            yes.as_str(),
            "سلام، با ۰۹۱۲۰۰۰۰۰۰۰ تماس بگیرید",
            "body_number",
        ),
        (
            yes.as_str(),
            "سلام، مبلغ 250000 تومان واریز کنید",
            "body_number",
        ),
    ] {
        let r = send_at(&s, id, body, DAYTIME).await;
        assert!(refused_with(&r, want), "{want}: {r:?}");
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

/// One number, two requests: what happened to either settles both.
#[tokio::test]
async fn one_follow_up_for_a_number_not_for_a_request() {
    for settle in ["sent", "answered", "lost"] {
        let s = site().await;
        let first = due_lead(&s).await;
        // The same mobile written another way.
        let second = due_lead_from(&s, "+989120000000").await;
        match settle {
            "sent" => {
                send_at(&s, &first, TEXT, DAYTIME).await.unwrap();
            }
            status => {
                let row = s.get("lead", &first).await.unwrap();
                let mut data = row["data"].clone();
                data["status"] = json!(if status == "answered" {
                    "contacted"
                } else {
                    "lost"
                });
                s.run(
                    "lead.update",
                    json!({"id": first, "version": row["version"], "data": data}),
                )
                .await
                .unwrap();
            }
        }
        let before = sms_count(&s).await;
        let r = send_at(&s, &second, TEXT, DAYTIME).await;
        assert!(refused_with(&r, "answered"), "{settle}: {r:?}");
        assert_eq!(sms_count(&s).await, before, "{settle}");
        let check = s
            .run("lead.followup.check", json!({ "id": second }))
            .await
            .unwrap();
        assert_eq!(check, json!({"waiting": false}), "{settle}");
        let third = lead(&s, true).await;
        let out = s.run("lead.followup.due", event(&third)).await.unwrap();
        assert_eq!(
            out,
            json!({"asked": false, "skipped": "answered"}),
            "{settle}"
        );
    }
}

/// 20:55 in Tehran is still a sending hour; the message would arrive after it.
#[tokio::test]
async fn nothing_is_queued_right_before_the_quiet_hours() {
    let s = site().await;
    let id = due_lead(&s).await;
    let r = send_at(&s, &id, TEXT, "2026-12-17T17:25:00Z").await;
    assert!(refused_with(&r, "quiet_hours"), "{r:?}");
    assert_eq!(sms_count(&s).await, 0);
    send_at(&s, &id, TEXT, "2026-12-17T17:00:00Z")
        .await
        .unwrap();
}

/// The no of anyone at a business, or of the business itself, closes every
/// number known for it: its own and each contact's.
#[tokio::test]
async fn one_no_closes_every_number_of_the_business() {
    for who in ["business", "colleague"] {
        for known_as in ["business", "contact"] {
            let s = site().await;
            let id = due_lead(&s).await;
            let mut biz = json!({"name": "کسب‌وکار نمونه", "city": "شیراز",
                                 "do_not_contact": who == "business"});
            if known_as == "business" {
                biz["phone"] = json!(PHONE);
            }
            let biz = s.create("crm_business", biz).await.unwrap();
            if known_as == "contact" {
                s.create(
                    "crm_contact",
                    json!({"business": biz, "name": "مخاطب نمونه", "phone": PHONE,
                           "how_obtained": "نمونه"}),
                )
                .await
                .unwrap();
            }
            if who == "colleague" {
                s.create(
                    "crm_contact",
                    json!({"business": biz, "name": "همکار نمونه", "how_obtained": "نمونه",
                           "do_not_contact": true}),
                )
                .await
                .unwrap();
            }
            let r = send_at(&s, &id, TEXT, DAYTIME).await;
            assert!(
                refused_with(&r, "do_not_contact"),
                "{who} {known_as}: {r:?}"
            );
            assert_eq!(sms_count(&s).await, 0, "{who} {known_as}");
        }
    }
}

async fn follow_up_rows(s: &Site, id: &str) -> i64 {
    karb_core::sdk::sqlx::query_scalar("SELECT COUNT(*) FROM leads_follow_up WHERE lead = ?")
        .bind(id)
        .fetch_one(s.pool())
        .await
        .unwrap()
}

/// A lead's follow-up row goes with the lead, whether it is erased or
/// deleted; another lead's row stays.
#[tokio::test]
async fn the_follow_up_row_goes_with_its_lead() {
    let s = site().await;
    let erased = due_lead_from(&s, "09120000001").await;
    send_at(&s, &erased, TEXT, DAYTIME).await.unwrap();
    let deleted = due_lead_from(&s, "09120000002").await;
    let kept = due_lead_from(&s, "09120000003").await;
    for id in [&erased, &deleted, &kept] {
        assert_eq!(follow_up_rows(&s, id).await, 1);
    }
    s.run("lead.erase", json!({ "id": erased })).await.unwrap();
    let version = s.get("lead", &deleted).await.unwrap()["version"].clone();
    s.run("lead.delete", json!({ "id": deleted, "version": version }))
        .await
        .unwrap();
    assert_eq!(follow_up_rows(&s, &erased).await, 0);
    assert_eq!(follow_up_rows(&s, &deleted).await, 0);
    assert_eq!(follow_up_rows(&s, &kept).await, 1);
}

/// Whether another request of this number was answered cannot be told from a
/// lead that is not readable: the follow-up stops there, it does not guess.
#[tokio::test]
async fn an_unreadable_lead_of_the_same_number_stops_the_follow_up() {
    let s = site().await;
    let unreadable = lead(&s, true).await;
    let id = lead(&s, true).await;
    karb_core::sdk::sqlx::query(
        "UPDATE leads_lead SET data = json_set(data, '$.status', 'no-such-state') WHERE id = ?",
    )
    .bind(&unreadable)
    .execute(s.pool())
    .await
    .unwrap();
    let out = s.run("lead.followup.due", event(&id)).await;
    assert!(out.is_err(), "{out:?}");
    assert!(jobs(&s).await.is_empty());
}

/// Switched off, the CRM still does its part of another module's write.
#[tokio::test]
async fn a_follow_up_goes_with_the_crm_switched_off() {
    let s = site().await;
    let id = due_lead(&s).await;
    s.set_enabled("crm", false).await;
    let out = send_at(&s, &id, TEXT, DAYTIME).await.unwrap();
    assert_eq!(out, json!({"queued": true}));
    assert_eq!(sms_count(&s).await, 1);
}
