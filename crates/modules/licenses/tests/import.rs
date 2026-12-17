//! The batch import: one transaction per batch, upsert by id.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_licenses::Licenses;

fn license(id: &str, title: &str, items: Value) -> Value {
    json!({
        "id": id, "code": null, "title": title, "official_title": null, "issuer": "اتحادیه",
        "sector": "صنفی", "introduction": null, "guide": null, "receive_method": null,
        "issue_duration": "7 روز کاری", "validity": null,
        "source_url": format!("https://example.test/{id}"), "retrieved_at": "2026-11-25T19:06:48Z",
        "items": items,
    })
}

fn item(kind: &str, seq: i64, label: &str) -> Value {
    json!({"kind": kind, "seq": seq, "label": label, "description": null, "amount": null})
}

async fn count(s: &Site, table: &str) -> i64 {
    let sql = match table {
        "licenses_license" => "SELECT count(*) FROM licenses_license",
        _ => "SELECT count(*) FROM licenses_item",
    };
    sqlx::query_scalar(sql).fetch_one(s.pool()).await.unwrap()
}

async fn site() -> Site {
    Site::new(vec![Box::new(Licenses)]).await
}

#[tokio::test]
async fn imports_a_license_with_items() {
    let s = site().await;
    let batch = json!({"licenses": [license("1", "الف", json!([
        item("condition", 1, "شرط"), item("document", 1, "مدرک")]))]});
    let out = s.run("licenses.import", batch).await.unwrap();
    assert_eq!(out, json!({"imported": 1}));
    assert_eq!(count(&s, "licenses_license").await, 1);
    assert_eq!(count(&s, "licenses_item").await, 2);
}

#[tokio::test]
async fn reimport_replaces_and_does_not_duplicate() {
    let s = site().await;
    let first = json!({"licenses": [license("1", "قدیمی", json!([
        item("condition", 1, "الف"), item("condition", 2, "ب")]))]});
    s.run("licenses.import", first).await.unwrap();
    let again = json!({"licenses": [license("1", "جدید", json!([item("cost", 1, "هزینه")]))]});
    s.run("licenses.import", again).await.unwrap();
    assert_eq!(count(&s, "licenses_license").await, 1);
    assert_eq!(count(&s, "licenses_item").await, 1);
    let title: String = sqlx::query_scalar("SELECT title FROM licenses_license WHERE id = '1'")
        .fetch_one(s.pool())
        .await
        .unwrap();
    assert_eq!(title, "جدید");
}

#[tokio::test]
async fn bad_kind_rolls_back_the_batch() {
    let s = site().await;
    let batch = json!({"licenses": [
        license("1", "الف", json!([item("condition", 1, "شرط")])),
        license("2", "ب", json!([item("x", 1, "بد")])),
    ]});
    let err = s.run("licenses.import", batch).await.unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
    assert_eq!(count(&s, "licenses_license").await, 0);
    assert_eq!(count(&s, "licenses_item").await, 0);
}

#[tokio::test]
async fn agent_and_visitor_cannot_import() {
    let s = site().await;
    let batch = json!({"licenses": [license("1", "الف", json!([]))]});
    for who in [s.agent(), s.visitor()] {
        let r = s.run_as(&who, "licenses.import", batch.clone()).await;
        assert!(r.is_err(), "{:?} imported", who.kind);
    }
    assert_eq!(count(&s, "licenses_license").await, 0);
}

#[tokio::test]
async fn the_compare_address_is_not_a_licence_id() {
    let s = site().await;
    let batch = json!({"licenses": [license("compare", "الف", json!([]))]});
    assert!(s.run("licenses.import", batch).await.is_err());
}

#[tokio::test]
async fn ids_that_break_links_are_rejected() {
    let s = site().await;
    for bad in ["a b", "a?b", "a#b", "..", "a%2Fb", "ب"] {
        let batch = json!({"licenses": [license(bad, "الف", json!([]))]});
        let err = s.run("licenses.import", batch).await.unwrap_err();
        assert!(matches!(err, CommandError::Invalid(_)), "{bad}: {err:?}");
    }
    assert_eq!(count(&s, "licenses_license").await, 0);
}
