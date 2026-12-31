//! The leads module end to end, on the SDK test kit.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Actor, CommandError, Value, json};
use karb_module_leads::Leads;

async fn site() -> Site {
    Site::new(vec![Box::new(Leads)]).await
}

fn form() -> Value {
    json!({"name": "مریم", "phone": "۰۹۱۲۳۴۵۶۷۸۹", "message": "سلام", "page": "home"})
}

async fn intake(s: &Site, data: Value) -> Result<String, CommandError> {
    let out = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await?;
    Ok(out["id"].as_str().unwrap().to_owned())
}

#[tokio::test]
async fn a_visitor_sends_a_lead_and_only_the_intake_fields_are_kept() {
    let s = site().await;
    let mut data = form();
    data["status"] = json!("won");
    let id = intake(&s, data).await.unwrap();
    let row = s.get("lead", &id).await.unwrap();
    assert_eq!(
        row["data"]["status"], "new",
        "status is not a visitor's to set"
    );
    assert_eq!(row["data"]["phone"], "09123456789", "phone normalized");
    assert_eq!(row["data"]["name"], "مریم");
}

#[tokio::test]
async fn a_bad_phone_is_refused() {
    let s = site().await;
    let mut data = form();
    data["phone"] = json!("12");
    match intake(&s, data).await {
        Err(CommandError::Invalid(e)) => assert_eq!(e.codes["/data/phone"], "phone"),
        other => panic!("expected a phone error, got {other:?}"),
    }
}

#[tokio::test]
async fn a_visitor_may_only_submit() {
    let s = site().await;
    let id = intake(&s, form()).await.unwrap();
    let err = s
        .run_as(&s.visitor(), "lead.erase", json!({ "id": id }))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
}

#[tokio::test]
async fn the_owner_is_told_when_a_chat_is_linked() {
    let s = site().await;
    intake(&s, form()).await.unwrap();
    assert!(
        s.outbox().await.is_empty(),
        "no chat linked, nothing queued"
    );

    s.link_owner_chat("4242").await;
    intake(&s, form()).await.unwrap();
    let out = s.outbox().await;
    assert_eq!(out.len(), 1);
    assert_eq!((out[0].0.as_str(), out[0].1.as_str()), ("bale", "4242"));
    assert!(out[0].2.contains("مریم") && out[0].2.contains("09123456789"));
}

/// `karb pack apply --demo` creates its sample rows as this actor: the row
/// is made, the owner is not told. The same create by a plain system actor
/// does tell the owner.
#[tokio::test]
async fn a_sample_lead_from_a_demo_file_raises_no_owner_notice() {
    let s = site().await;
    s.link_owner_chat("4242").await;
    let system = Actor::job(&["lead:write"]);
    let demo = Actor {
        sub: "system:pack-demo".to_owned(),
        ..system.clone()
    };
    let out = s
        .run_as(&demo, "lead.create", json!({ "data": form() }))
        .await
        .unwrap();
    assert!(s.get("lead", out["id"].as_str().unwrap()).await.is_some());
    assert!(s.outbox().await.is_empty(), "a sample row told the owner");

    s.run_as(&system, "lead.create", json!({ "data": form() }))
        .await
        .unwrap();
    assert_eq!(s.outbox().await.len(), 1);
}

#[tokio::test]
async fn no_lead_value_reaches_the_event_log() {
    let s = site().await;
    let id = intake(&s, form()).await.unwrap();
    let events = s.events(&id).await;
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].0, "lead.created");
    let after = events[0].1.clone().unwrap_or_default();
    assert!(
        !after.contains("مریم") && !after.contains("0912"),
        "{after}"
    );
}

#[tokio::test]
async fn an_agent_needs_approval_and_may_never_erase() {
    let s = site().await;
    let id = intake(&s, form()).await.unwrap();
    let agent = s.agent();
    let err = s
        .run_as(&agent, "lead.create", json!({ "data": form() }))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "command.needs_approval");
    let err = s
        .run_as(&agent, "lead.erase", json!({ "id": id }))
        .await
        .unwrap_err();
    assert_eq!(err.code(), "auth.forbidden");
}

#[tokio::test]
async fn the_owner_erases_a_lead() {
    let s = site().await;
    let id = intake(&s, form()).await.unwrap();
    s.run_as(s.owner(), "lead.erase", json!({ "id": id }))
        .await
        .unwrap();
    assert!(s.get("lead", &id).await.is_none());
    let events = s.events(&id).await;
    assert_eq!(events.last().unwrap().0, "lead.erased");
}

#[tokio::test]
async fn an_agent_reads_a_lead_without_its_name_or_phone() {
    let s = site().await;
    let id = intake(&s, form()).await.unwrap();
    let agent = s.agent();
    // One lead: the page it came from and its status; never who sent it,
    // and not the free text they typed.
    let one = s
        .run_as(&agent, "lead.read", json!({ "id": id }))
        .await
        .unwrap();
    assert_eq!(one["data"], json!({"page": "home", "status": "new"}));
    // The leads still waiting for an answer.
    let found = s
        .run_as(&agent, "lead.find", json!({"where": {"status": "new"}}))
        .await
        .unwrap();
    assert_eq!(found["items"].as_array().unwrap().len(), 1);
    for answer in [one.to_string(), found.to_string()] {
        // The random id may hold four digits by chance.
        let answer = answer.replace(id.as_str(), "");
        assert!(!answer.contains("مریم"), "{answer}");
        assert!(!answer.contains("0912"), "{answer}");
        assert!(!answer.contains("سلام"), "{answer}");
    }
    // The phone cannot be searched either.
    let err = s
        .run_as(
            &agent,
            "lead.find",
            json!({"where": {"phone": "09123456789"}}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)));
    // A visitor gets nothing from either command.
    let err = s
        .run_as(&s.visitor(), "lead.find", json!({}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Forbidden { .. }));
}
