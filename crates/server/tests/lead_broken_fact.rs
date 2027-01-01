//! A visitor's request is never lost over a fact of the site nobody needed:
//! saving a lead reads the language after it, beside a broken zone row. (The
//! country is needed: the phone is read under it.)
#![cfg(feature = "leads")]

use karb_core::sdk::sqlx;
use karb_core::sdk::testkit::TestSite;
use serde_json::json;

#[tokio::test]
async fn a_lead_is_saved_beside_a_broken_zone_row() {
    let s = TestSite::new(karb_modules::all()).await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version) VALUES ('timezone', 'not json', 1)"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
    let data = json!({"name": "نام آزمایشی", "phone": "09120000000",
                      "message": "پیام آزمایشی", "page": "contact", "consent": true});
    let saved = s
        .run_as(&s.visitor(), "lead.intake", json!({ "data": data }))
        .await;
    assert!(saved.is_ok(), "{saved:?}");
}
