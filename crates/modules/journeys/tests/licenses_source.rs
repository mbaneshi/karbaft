//! Licences as a source for the roadmap builder.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Read, Value, json};
use karb_module_journeys::{Facts, Journeys, LICENSES, build, from_license};
use karb_module_licenses::Licenses;

async fn site() -> Site {
    Site::new(vec![Box::new(Licenses), Box::new(Journeys)]).await
}

fn item(kind: &str, seq: i64, label: &str) -> Value {
    json!({"kind": kind, "seq": seq, "label": label, "description": null, "amount": null})
}

#[tokio::test]
async fn a_licence_becomes_items_in_kind_and_seq_order() {
    let s = site().await;
    let batch = json!({"licenses": [{
        "id": "7", "code": null, "title": "پروانه نمونه", "official_title": null,
        "issuer": "اتحادیه", "sector": "صنفی", "introduction": null, "guide": null,
        "receive_method": null, "issue_duration": null, "validity": null,
        "source_url": "https://example.test/7", "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [item("document", 2, "ب"), item("cost", 1, "هزینه"), item("document", 1, "الف")],
    }]});
    s.run("licenses.import", batch).await.unwrap();
    let mut read = Read::begin(s.pool()).await.unwrap();
    let (head, items) = from_license(&mut read, "7").await.unwrap().unwrap();
    assert_eq!(head.title, "پروانه نمونه");
    let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
    assert_eq!(keys, ["7:cost:1", "7:document:1", "7:document:2"]);
    let r = build(&LICENSES, &items, &Facts::default());
    assert_eq!(r.counts["documents"], 2);
    assert_eq!(r.counts["costs"], 1);
}

#[tokio::test]
async fn a_missing_licence_is_none() {
    let s = site().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    assert!(from_license(&mut read, "nope").await.unwrap().is_none());
}
