//! `items()`: a licence's items with the v2 fields, as the journeys roadmap
//! and the licence pages read them.

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Read, Value, json};
use karb_module_licenses::{Licenses, items};

fn q(seq: i64, label: &str, by: &str, mode: &str) -> Value {
    json!({"kind": "inquiry", "seq": seq, "label": label, "gateway": "درگاه ملی", "mode": mode, "answered_by": by})
}

fn cond(seq: i64, label: &str) -> Value {
    json!({"kind": "condition", "seq": seq, "label": label})
}

fn licence(id: &str, receivers: Option<&str>, items: Value) -> Value {
    json!({
        "id": id, "title": format!("مجوز {id}"), "sector": "صنفی", "guide": "راهنما",
        "receiver_types": receivers,
        "source_url": format!("https://example.test/{id}"),
        "retrieved_at": "2026-11-25T19:06:48Z", "items": items,
    })
}

/// Licences 1 and 2 share a recipe; 3 and 5 differ; 4 has nothing to compare.
/// Five guided licences: the basic check is asked by 3 (60 %), the special one by 2 (40 %).
fn batch(derive: bool) -> Value {
    json!({"derive": derive, "licenses": [
        licence("1", Some("اشخاص حقیقی، اشخاص حقوقی"),
            json!([q(1, "استعلام پایه", "وزارت کشور", "برخط"), q(2, "استعلام ویژه", "قوه قضائیه", "غیر برخط"), cond(1, "شرط")])),
        licence("2", Some("اتباع خارجی"),
            json!([q(1, "استعلام پایه", "وزارت کشور", "برخط"), q(2, "استعلام ویژه", "قوه قضائیه", "غیر برخط"), cond(1, "شرط")])),
        licence("3", None, json!([q(1, "استعلام پایه", "وزارت کشور", "برخط")])),
        licence("4", None, json!([])),
        licence("5", None, json!([cond(1, "شرط دیگر")])),
    ]})
}

async fn site(derive: bool) -> Site {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    s.run("licenses.import", batch(derive)).await.unwrap();
    s
}

async fn get(s: &Site, id: &str) -> Option<karb_module_licenses::LicenseItems> {
    let mut read = Read::begin(s.pool()).await.unwrap();
    items(&mut read, id).await.unwrap()
}

#[tokio::test]
async fn items_carry_gateway_mode_and_authority() {
    let l = get(&site(true).await, "1").await.unwrap();
    let special = l.items.iter().find(|i| i.label == "استعلام ویژه").unwrap();
    assert_eq!(special.gateway.as_deref(), Some("درگاه ملی"));
    assert_eq!(special.mode.as_deref(), Some("غیر برخط"));
    assert_eq!(special.answered_by.as_deref(), Some("قوه قضائیه"));
    let c = l.items.iter().find(|i| i.kind == "condition").unwrap();
    assert_eq!(
        (
            c.gateway.as_deref(),
            c.mode.as_deref(),
            c.answered_by.as_deref()
        ),
        (None, None, None)
    );
}

#[tokio::test]
async fn base_kit_items_are_flagged_after_derive() {
    let l = get(&site(true).await, "1").await.unwrap();
    let flag = |label: &str| {
        l.items
            .iter()
            .find(|i| i.label == label)
            .unwrap()
            .is_base_kit
    };
    assert!(flag("استعلام پایه"), "asked by 3 of 5 guided licences");
    assert!(!flag("استعلام ویژه"), "asked by 2 of 5 guided licences");
    assert!(!flag("شرط"), "only inquiries can be in the base kit");
}

#[tokio::test]
async fn family_size_counts_the_licence_itself() {
    let s = site(true).await;
    assert_eq!(get(&s, "1").await.unwrap().family_size, 2);
    assert_eq!(get(&s, "2").await.unwrap().family_size, 2);
    assert_eq!(get(&s, "3").await.unwrap().family_size, 1);
    assert_eq!(
        get(&s, "4").await.unwrap().family_size,
        0,
        "nothing to compare, no family"
    );
}

#[tokio::test]
async fn the_header_carries_who_may_apply() {
    let s = site(true).await;
    let one = get(&s, "1").await.unwrap();
    assert_eq!(
        one.receiver_types.as_deref(),
        Some("اشخاص حقیقی، اشخاص حقوقی")
    );
    assert_eq!(
        (one.for_person, one.for_company, one.for_foreign),
        (true, true, false)
    );
    let two = get(&s, "2").await.unwrap();
    assert_eq!(
        (two.for_person, two.for_company, two.for_foreign),
        (false, false, true)
    );
    let three = get(&s, "3").await.unwrap();
    assert_eq!(three.receiver_types, None);
    assert_eq!(
        (three.for_person, three.for_company, three.for_foreign),
        (false, false, false)
    );
}

#[tokio::test]
async fn a_site_that_never_derived_returns_raw_fields_and_no_family() {
    let l = get(&site(false).await, "1").await.unwrap();
    let special = l.items.iter().find(|i| i.label == "استعلام ویژه").unwrap();
    assert_eq!(
        special.answered_by.as_deref(),
        Some("قوه قضائیه"),
        "raw fields are there"
    );
    assert!(
        l.items.iter().all(|i| !i.is_base_kit),
        "no base kit before derive"
    );
    assert_eq!(l.family_size, 0);
}

#[tokio::test]
async fn a_stage_1_site_with_no_v2_data_still_reads() {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    let old = json!({"licenses": [{
        "id": "9", "title": "قدیمی", "sector": "صنفی", "source_url": "https://example.test/9",
        "retrieved_at": "2026-11-25T19:06:48Z",
        "items": [{"kind": "inquiry", "seq": 1, "label": "استعلام"}],
    }]});
    s.run("licenses.import", old).await.unwrap();
    let l = get(&s, "9").await.unwrap();
    assert_eq!(l.items.len(), 1);
    assert_eq!(l.items[0].gateway, None);
    assert_eq!(
        (l.receiver_types, l.family_size, l.items[0].is_base_kit),
        (None, 0, false)
    );
}

#[tokio::test]
async fn a_missing_licence_is_still_none() {
    assert!(get(&site(true).await, "nope").await.is_none());
}
