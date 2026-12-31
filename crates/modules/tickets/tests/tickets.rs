//! Tickets on the SDK test kit. Made-up data.

use karb_core::sdk::testkit::TestSite;
use karb_core::sdk::{CommandError, Value, json};
use karb_module_tickets::{REPLIES_MAX, Tickets};

async fn site() -> TestSite {
    TestSite::new(vec![Box::new(Tickets)]).await
}

async fn open(site: &TestSite) -> String {
    let ticket = json!({"subject": "عکس صفحهٔ اول", "body": "این عکس را آنجا بگذارید."});
    site.create("ticket", ticket).await.unwrap()
}

/// What a command takes: the ticket, the version seen, and words if any.
fn input(id: &str, version: i64, text: &str) -> Value {
    match text {
        "" => json!({"id": id, "version": version}),
        _ => json!({"id": id, "version": version, "text": text}),
    }
}

async fn data(site: &TestSite, id: &str) -> Value {
    site.get("ticket", id).await.unwrap()["data"].clone()
}

#[tokio::test]
async fn it_is_answered_asked_resolved_and_reopened() {
    let site = site().await;
    let id = open(&site).await;
    assert_eq!(data(&site, &id).await["status"], "open");
    let mut version = 1;
    for (command, text, state) in [
        ("tickets.answer", "انجام شد", "answered"),
        ("tickets.ask", "کدام عکس؟", "asked"),
        ("tickets.resolve", "", "resolved"),
        ("tickets.reopen", "", "open"),
    ] {
        let first = site.run(command, input(&id, version, text)).await.unwrap();
        assert_eq!(first["status"], state, "{command}");
        // The same input again: the ticket has moved on, so it is refused.
        let again = site.run(command, input(&id, version, text)).await;
        assert_eq!(again.unwrap_err().code(), "entity.conflict", "{command}");
        version = first["version"].as_i64().unwrap();
    }
    let ticket = data(&site, &id).await;
    assert_eq!(ticket["replies"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn an_old_screen_cannot_close_a_ticket_that_was_reopened() {
    let site = site().await;
    let id = open(&site).await;
    let resolve = input(&id, 1, "");
    let seen = site.run("tickets.resolve", resolve.clone()).await.unwrap();
    let back = input(&id, seen["version"].as_i64().unwrap(), "");
    site.run("tickets.reopen", back).await.unwrap();
    let before = site.get("ticket", &id).await.unwrap();
    let old = site.run("tickets.resolve", resolve).await.unwrap_err();
    assert_eq!(old.code(), "entity.conflict");
    assert_eq!(site.get("ticket", &id).await.unwrap(), before);
}

#[tokio::test]
async fn the_log_holds_no_text_of_a_ticket() {
    let site = site().await;
    let id = open(&site).await;
    for (version, command) in [(1, "tickets.answer"), (2, "tickets.ask")] {
        let input = input(&id, version, "متن خصوصی");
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
    let input = input(&id, 1, "x");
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
    let input = input(&id, 1, "x");
    site.set_enabled("tickets", false).await;
    let off = site.run("tickets.answer", input.clone()).await;
    assert_eq!(off.unwrap_err().code(), "module.disabled");
    site.set_enabled("tickets", true).await;
    site.run("tickets.answer", input).await.unwrap();
    assert_eq!(data(&site, &id).await["status"], "answered");
}

#[tokio::test]
async fn a_full_ticket_takes_no_more() {
    let site = site().await;
    let id = open(&site).await;
    let mut version = 1;
    for n in 0..REPLIES_MAX {
        let input = input(&id, version, &format!("{n}"));
        let out = site.run("tickets.answer", input).await.unwrap();
        version = out["version"].as_i64().unwrap();
    }
    let input = input(&id, version, "one more");
    let full = site.run("tickets.answer", input).await.unwrap_err();
    assert_eq!(full.code(), "validation.failed");
}
