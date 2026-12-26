//! The stage 2 check: for 20 real licences the roadmap keeps every item once,
//! counts match, and text is byte for byte what the row holds.

use std::collections::BTreeMap;
use std::time::Instant;

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{Read, Value, json};
use karb_module_journeys::{Facts, Item, Journeys, LICENSES, Roadmap, build, from_license};
use karb_module_licenses::Licenses;

const SAMPLE: &str = include_str!("fixtures/sample-licenses.jsonl");

fn sample() -> Vec<Value> {
    SAMPLE
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

async fn loaded() -> Site {
    let s = Site::new(vec![Box::new(Licenses), Box::new(Journeys)]).await;
    for l in sample() {
        s.run("licenses.import", json!({"licenses": [l]}))
            .await
            .unwrap();
    }
    s
}

fn flat(r: &Roadmap) -> Vec<&Item> {
    r.stages
        .iter()
        .flat_map(|s| s.items.iter().map(|m| &m.item))
        .collect()
}

#[tokio::test]
async fn roadmap_keeps_every_item_once_for_every_sample() {
    let s = loaded().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    for l in sample() {
        let id = l["id"].as_str().unwrap();
        let (_, items) = from_license(&mut read, id).await.unwrap().unwrap();
        assert_eq!(items.len(), l["items"].as_array().unwrap().len(), "{id}");
        let r = build(&LICENSES, &items, &Facts::default());
        let mut got: Vec<&str> = flat(&r).iter().map(|i| i.key.as_str()).collect();
        let mut want: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
        got.sort();
        want.sort();
        assert_eq!(got, want, "every item once: {id}");
    }
}

#[tokio::test]
async fn stage_counts_equal_kind_counts() {
    let s = loaded().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    for l in sample() {
        let id = l["id"].as_str().unwrap();
        let (_, items) = from_license(&mut read, id).await.unwrap().unwrap();
        let r = build(&LICENSES, &items, &Facts::default());
        let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
        for i in &items {
            *by_kind.entry(i.kind.as_str()).or_default() += 1;
        }
        for (kind, stage) in [
            ("inquiry", "checks"),
            ("document", "documents"),
            ("condition", "conditions"),
            ("cost", "costs"),
        ] {
            assert_eq!(
                r.counts[stage],
                by_kind.get(kind).copied().unwrap_or(0),
                "{id} {kind}"
            );
        }
        assert_eq!(r.counts.values().sum::<usize>(), items.len(), "{id}");
    }
}

#[tokio::test]
async fn text_is_byte_identical_to_the_row() {
    let s = loaded().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let applicants = ["person", "company", "foreign"];
    for l in sample() {
        let id = l["id"].as_str().unwrap();
        let mut stored: BTreeMap<String, (String, Option<String>, Option<String>)> =
            BTreeMap::new();
        for i in l["items"].as_array().unwrap() {
            let key = format!("{id}:{}:{}", i["kind"].as_str().unwrap(), i["seq"]);
            stored.insert(
                key,
                (
                    i["label"].as_str().unwrap().to_owned(),
                    i["description"].as_str().map(str::to_owned),
                    i["amount"].as_str().map(str::to_owned),
                ),
            );
        }
        let (_, items) = from_license(&mut read, id).await.unwrap().unwrap();
        for who in applicants {
            let mut facts = Facts::default();
            facts.0.insert("applicant".to_owned(), who.to_owned());
            let r = build(&LICENSES, &items, &facts);
            for it in flat(&r) {
                let (label, description, amount) = &stored[&it.key];
                assert_eq!(it.label.as_bytes(), label.as_bytes(), "{}", it.key);
                assert_eq!(&it.description, description, "{}", it.key);
                assert_eq!(&it.amount, amount, "{}", it.key);
            }
            assert_eq!(
                flat(&r).len(),
                items.len(),
                "marking never drops: {id} {who}"
            );
        }
    }
}

#[tokio::test]
async fn a_large_licence_builds_under_50_ms() {
    let s = loaded().await;
    let mut read = Read::begin(s.pool()).await.unwrap();
    let big = sample()
        .into_iter()
        .max_by_key(|l| l["items"].as_array().unwrap().len())
        .unwrap();
    let (_, items) = from_license(&mut read, big["id"].as_str().unwrap())
        .await
        .unwrap()
        .unwrap();
    assert!(items.len() >= 100);
    // The best of five: a busy machine may take the processor away in one.
    let mut best = std::time::Duration::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        let r = build(&LICENSES, &items, &Facts::default());
        best = best.min(t.elapsed());
        assert_eq!(flat(&r).len(), items.len());
    }
    assert!(best.as_millis() < 50, "took {best:?}");
}

#[test]
fn duplicate_kind_and_seq_does_not_panic() {
    let one = |label: &str| Item {
        key: "x:document:1".to_owned(),
        kind: "document".to_owned(),
        label: label.to_owned(),
        description: None,
        amount: None,
    };
    let items = vec![one("الف"), one("ب")];
    let r = build(&LICENSES, &items, &Facts::default());
    assert_eq!(r.counts["documents"], 2, "both kept, in input order");
    assert_eq!(flat(&r)[0].label, "الف");
}
