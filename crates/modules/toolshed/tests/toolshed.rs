//! The trial module end to end, on the SDK test kit. Made-up data.

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite;
use karb_module_toolshed::Toolshed;

/// A site with one tool lent until the fifth; returns the loan's id.
async fn lent() -> (TestSite, String) {
    let site = TestSite::new(vec![Box::new(Toolshed)]).await;
    let tool = site
        .create("tool", json!({"title": "نردبان"}))
        .await
        .unwrap();
    let loan = site
        .create(
            "loan",
            json!({"tool": tool, "who": "همسایهٔ نمونه", "from": "2027-01-02", "until": "2027-01-05"}),
        )
        .await
        .unwrap();
    (site, loan)
}

/// After the day the tool is due back.
fn after_due() -> chrono::DateTime<chrono::Utc> {
    "2027-01-06T00:00:00Z".parse().unwrap()
}

async fn reminded(site: &TestSite, loan: &str) -> bool {
    let events = site.events(loan).await;
    events
        .iter()
        .any(|e| format!("{e:?}").contains("loan.reminder_due"))
}

#[tokio::test]
async fn a_tool_still_out_is_noted_when_it_is_due() {
    let (site, loan) = lent().await;
    assert!(!reminded(&site, &loan).await);
    assert_eq!(site.run_once_due_by(after_due()).await.unwrap(), 1);
    assert!(reminded(&site, &loan).await);
}

#[tokio::test]
async fn a_tool_given_back_is_not_noted() {
    let (site, loan) = lent().await;
    site.run("loan.give_back", json!({"id": loan}))
        .await
        .unwrap();
    assert_ne!(site.list("loan").await[0]["data"]["returned_on"], "");
    assert_eq!(site.run_once_due_by(after_due()).await.unwrap(), 0);
    assert!(!reminded(&site, &loan).await);
}

#[tokio::test]
async fn a_visitor_asks_for_a_tool() {
    let site = TestSite::new(vec![Box::new(Toolshed)]).await;
    site.run_as(
        &site.visitor(),
        "tool_request.intake",
        json!({"data": {"name": "بازدیدکنندهٔ نمونه", "phone": "09120000000", "what": "دریل"}}),
    )
    .await
    .unwrap();
    assert_eq!(site.list("tool_request").await.len(), 1);
}
