//! A site with `country = "PT"`: the outreach paths read its numbers, and a
//! "do not contact" holds however the number is written.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Value, json, sqlx};
use karb_module_crm::Crm;

/// An invented mobile.
const LOCAL: &str = "912 345 678";

async fn portugal() -> Site {
    let s = Site::new(vec![Box::new(Crm)]).await;
    sqlx::query(
        r#"INSERT INTO settings ("group", value, version, updated_by, updated_at)
           VALUES ('country', '{"code":"PT","sms":true}', 1, 'system', '2026-01-01T00:00:00.000Z')"#,
    )
    .execute(s.pool())
    .await
    .unwrap();
    s
}

async fn client(s: &Site, name: &str, phone: &str, no: bool) -> String {
    let id = s
        .create("crm_business", json!({"name": name, "city": "Lisboa"}))
        .await
        .unwrap();
    s.create(
        "crm_contact",
        json!({"business": id, "name": "Contacto", "phone": phone,
            "do_not_contact": no, "how_obtained": "exemplo"}),
    )
    .await
    .unwrap();
    s.create(
        "crm_opportunity",
        json!({"business": id, "title": "Exemplo", "stage": "won"}),
    )
    .await
    .unwrap();
    id
}

async fn listed(s: &Site, id: &str) -> Value {
    let out = s.run("crm.notice.clients", json!({})).await.unwrap();
    let found = out["clients"].as_array().unwrap().iter();
    found
        .into_iter()
        .find(|c| c["business"] == id)
        .cloned()
        .unwrap_or(Value::Null)
}

#[tokio::test]
async fn a_portuguese_mobile_can_be_told() {
    let s = portugal().await;
    let id = client(&s, "Um", LOCAL, false).await;
    let row = listed(&s, &id).await;
    let stored = s.list("crm_contact").await[0]["data"]["phone"].clone();
    assert_eq!(row["channel"], "sms", "{row} {stored}");
}

/// Written once without the country code and once with it: one number.
#[tokio::test]
async fn a_no_holds_however_the_number_is_written() {
    for (said, other) in [(LOCAL, "+351912345678"), ("00351 912345678", LOCAL)] {
        let s = portugal().await;
        client(&s, "Um", said, true).await;
        let id = client(&s, "Dois", other, false).await;
        assert_eq!(listed(&s, &id).await["why"], "do_not_contact", "{said}");
    }
}
