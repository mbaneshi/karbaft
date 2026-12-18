//! The journeys module on the SDK test kit.

use karb_core::sdk::testkit::TestSite as Site;
use karb_module_journeys::Journeys;

#[tokio::test]
async fn boots_with_no_data() {
    let _site = Site::new(vec![Box::new(Journeys)]).await;
}

use karb_module_journeys::{Facts, Item, LICENSES, build};

fn item(key: &str, kind: &str, label: &str) -> Item {
    Item {
        key: key.to_owned(),
        kind: kind.to_owned(),
        label: label.to_owned(),
        description: None,
        amount: None,
    }
}

fn ids_of(stage: &karb_module_journeys::Stage) -> Vec<&str> {
    stage.items.iter().map(|m| m.item.key.as_str()).collect()
}

#[test]
fn every_item_lands_once_in_its_kind_stage() {
    let items = vec![
        item("a", "inquiry", "استعلام"),
        item("b", "document", "مدرک"),
        item("c", "condition", "شرط"),
        item("d", "cost", "هزینه"),
        item("e", "document", "مدرک دوم"),
    ];
    let r = build(&LICENSES, &items, &Facts::default());
    let all: Vec<&str> = r.stages.iter().flat_map(ids_of).collect();
    assert_eq!(all.len(), 5, "no item lost or doubled");
    let docs = r.stages.iter().find(|s| s.id == "documents").unwrap();
    assert_eq!(ids_of(docs), ["b", "e"], "input order kept inside a stage");
}

#[test]
fn stage_order_is_fixed() {
    let r = build(&LICENSES, &[], &Facts::default());
    let order: Vec<&str> = r.stages.iter().map(|s| s.id).collect();
    assert_eq!(order, ["checks", "documents", "conditions", "costs"]);
}

#[test]
fn empty_item_list_gives_empty_stages_not_an_error() {
    let r = build(&LICENSES, &[], &Facts::default());
    assert!(r.stages.iter().all(|s| s.items.is_empty()));
    assert!(r.counts.values().all(|n| *n == 0));
}

#[test]
fn unknown_kind_is_kept_in_an_other_stage_not_dropped() {
    let items = vec![item("x", "mystery", "چیز دیگر"), item("y", "cost", "هزینه")];
    let r = build(&LICENSES, &items, &Facts::default());
    let last = r.stages.last().unwrap();
    assert_eq!(last.id, "other");
    assert_eq!(ids_of(last), ["x"]);
    assert_eq!(r.counts["other"], 1);
    assert_eq!(r.counts["costs"], 1);
}

#[test]
fn text_is_unchanged() {
    let label = "ثبت‌نام ۱۲۳ و كتاب يک";
    let mut it = item("t", "document", label);
    it.description = Some("می‌خواهم ۴۵۶ ي ك".to_owned());
    it.amount = Some("۱۰٬۰۰۰ ریال".to_owned());
    let r = build(&LICENSES, &[it.clone()], &Facts::default());
    let got = &r.stages.iter().find(|s| s.id == "documents").unwrap().items[0].item;
    assert_eq!(got, &it, "label, description and amount are byte for byte");
    assert_eq!(got.label.as_bytes(), label.as_bytes());
}
