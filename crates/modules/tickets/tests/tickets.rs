//! Tickets on the SDK test kit. Made-up data.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_tickets::{LINES_MAX, Tickets};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Tickets)]).await
}

async fn open(site: &TestSite) -> String {
    let ticket = json!({"subject": "عکس صفحهٔ اول", "body": "این عکس را آنجا بگذارید."});
    site.create("ticket", ticket).await.unwrap()
}

async fn data(site: &TestSite, id: &str) -> Value {
    site.get("ticket", id).await.unwrap()["data"].clone()
}

#[tokio::test]
async fn it_is_asked_answered_noted_resolved_and_reopened() {
    let site = site().await;
    let id = open(&site).await;
    assert_eq!(data(&site, &id).await["state"], "open");
    let answer = json!({"id": id, "text": "انجام شد"});
    let ask = json!({"id": id, "text": "کدام عکس؟", "waiting": true});
    let note = json!({"id": id, "text": "پشت تلفن هم گفت"});
    for (command, input, state) in [
        ("tickets.answer", answer, "answered"),
        ("tickets.answer", ask, "waiting"),
        ("tickets.note", note, "waiting"),
        ("tickets.resolve", json!({"id": id}), "resolved"),
        ("tickets.reopen", json!({"id": id}), "open"),
    ] {
        let first = site.run(command, input.clone()).await.unwrap();
        assert_eq!(first["state"], state, "{command}");
        let again = site.run(command, input).await.unwrap();
        assert_eq!(again, first, "{command} twice");
    }
    let ticket = data(&site, &id).await;
    assert_eq!(ticket["replies"].as_array().unwrap().len(), 2);
    assert_eq!(ticket["notes"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn the_log_holds_no_text_of_a_ticket() {
    let site = site().await;
    let id = open(&site).await;
    for command in ["tickets.answer", "tickets.note"] {
        let input = json!({"id": id, "text": "متن خصوصی"});
        site.run(command, input).await.unwrap();
    }
    let log = format!("{:?}", site.events(&id).await);
    for text in ["متن خصوصی", "عکس صفحهٔ اول", "آنجا بگذارید"] {
        assert!(!log.contains(text), "a ticket's text is in the log");
    }
}

#[tokio::test]
async fn a_stranger_runs_nothing_and_an_agent_only_proposes() {
    let site = site().await;
    let id = open(&site).await;
    let input = json!({"id": id, "text": "x"});
    let (visitor, agent) = (site.visitor(), site.agent());
    let answered = site.run_as(&visitor, "tickets.answer", input.clone()).await;
    assert!(matches!(answered, Err(CommandError::Forbidden { .. })));
    let proposed = site.run_as(&agent, "tickets.answer", input).await;
    assert_eq!(proposed.unwrap_err().code(), "command.needs_approval");
}

#[tokio::test]
async fn off_it_refuses_and_on_again_nothing_is_lost() {
    let site = site().await;
    let id = open(&site).await;
    let input = json!({"id": id, "text": "x"});
    site.set_enabled("tickets", false).await;
    let off = site.run("tickets.answer", input.clone()).await;
    assert_eq!(off.unwrap_err().code(), "module.disabled");
    site.set_enabled("tickets", true).await;
    site.run("tickets.answer", input).await.unwrap();
    assert_eq!(data(&site, &id).await["state"], "answered");
}

#[tokio::test]
async fn a_full_ticket_takes_no_more() {
    let site = site().await;
    let id = open(&site).await;
    for n in 0..LINES_MAX {
        let input = json!({"id": id, "text": format!("{n}")});
        site.run("tickets.note", input).await.unwrap();
    }
    let input = json!({"id": id, "text": "one more"});
    let full = site.run("tickets.note", input).await.unwrap_err();
    assert_eq!(full.code(), "validation.failed");
}
