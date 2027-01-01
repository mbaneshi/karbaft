//! The trial module end to end, on the SDK test kit. Made-up data.

use karb_core::sdk::json;
use karb_core::sdk::testkit::TestSite;
use karb_module_toolshed::Toolshed;

#[tokio::test]
async fn a_tool_is_lent_and_given_back() {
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
    // The test kit gives a module no way to move the clock and run what is due, so the
    // command the job names is run by hand.
    let due = site.run("loan.remind", json!({"id": loan})).await.unwrap();
    assert_eq!(due["due"], true);
    site.run("loan.give_back", json!({"id": loan}))
        .await
        .unwrap();
    assert_ne!(site.list("loan").await[0]["data"]["returned_on"], "");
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
