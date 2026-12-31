//! `licenses.derive`: the base kit and the licence families, computed from the
//! catalogue (rules that equal rah-andaz's own on its real data, see the plan).

use karb_core::sdk::testkit::TestSite as Site;
use karb_core::sdk::{CommandError, Value, json, sqlx};
use karb_module_licenses::{BASE_KIT_SHARE, Licenses, Recipe, RecipeItem, derive};

fn it(kind: &str, label: &str, by: Option<&str>, mode: Option<&str>) -> RecipeItem {
    RecipeItem {
        kind: kind.to_owned(),
        label: label.to_owned(),
        answered_by: by.map(str::to_owned),
        mode: mode.map(str::to_owned),
    }
}

fn inquiry(label: &str) -> RecipeItem {
    it("inquiry", label, Some("سازمان"), Some("برخط"))
}

fn rec(id: &str, has_guide: bool, items: Vec<RecipeItem>) -> Recipe {
    Recipe {
        id: id.to_owned(),
        title: format!("مجوز {id}"),
        has_guide,
        items,
    }
}

#[test]
fn base_kit_is_the_half_share_of_licences_with_a_guide() {
    assert_eq!(BASE_KIT_SHARE, 0.5);
    let licences = vec![
        rec("1", true, vec![inquiry("الف"), inquiry("ب")]),
        rec("2", true, vec![inquiry("الف")]),
        rec("3", true, vec![inquiry("پ")]),
        rec("4", true, vec![inquiry("پ")]),
        // No guide: neither in the numerator nor in the denominator.
        rec("5", false, vec![inquiry("ب"), inquiry("ت")]),
        rec("6", false, vec![inquiry("ب"), inquiry("ت")]),
        rec("7", false, vec![inquiry("ب"), inquiry("ت")]),
    ];
    let d = derive(&licences);
    let kit: Vec<&str> = d
        .checks
        .iter()
        .filter(|c| c.is_base_kit)
        .map(|c| c.label.as_str())
        .collect();
    assert_eq!(kit, ["الف", "پ"], "2 of 4 guided licences is exactly half");
    let b = d.checks.iter().find(|c| c.label == "ب").unwrap();
    assert!(!b.is_base_kit, "1 of 4 guided licences");
    assert_eq!(b.license_count, 4, "all licences asking for it are counted");
}

#[test]
fn licences_with_the_same_recipe_share_a_family() {
    let a = vec![
        inquiry("الف"),
        it("condition", "شرط", None, None),
        it("document", "مدرک", None, None),
    ];
    let b = vec![
        it("document", "مدرک", None, None),
        inquiry("الف"),
        it("condition", "شرط", None, None),
    ];
    let c = vec![inquiry("الف"), it("condition", "شرط دیگر", None, None)];
    let d = derive(&[rec("20", true, a), rec("10", true, b), rec("30", true, c)]);
    assert_eq!(
        d.family_of["10"], "10",
        "the family id is its smallest member id"
    );
    assert_eq!(d.family_of["20"], "10");
    assert_eq!(d.family_of["30"], "30");
    let f = d.families.iter().find(|f| f.id == "10").unwrap();
    assert_eq!(f.size, 2);
}

#[test]
fn recipe_ignores_order_duplicates_and_costs() {
    let a = vec![
        inquiry("الف"),
        inquiry("الف"),
        it("cost", "هزینه", None, None),
    ];
    let b = vec![inquiry(" الف "), it("cost", "هزینهٔ دیگر", None, None)];
    let d = derive(&[rec("1", true, a), rec("2", true, b)]);
    assert_eq!(
        d.family_of["1"], d.family_of["2"],
        "duplicates, padding and costs do not matter"
    );
}

#[test]
fn an_empty_recipe_has_no_family() {
    let only_costs = vec![it("cost", "هزینه", None, None)];
    let d = derive(&[
        rec("1", true, vec![]),
        rec("2", true, vec![]),
        rec("3", true, only_costs),
    ]);
    assert!(
        d.family_of.is_empty(),
        "no family for licences with nothing to compare"
    );
    assert!(d.families.is_empty());
}

#[test]
fn empty_catalogue_and_no_guides_do_not_fail() {
    let d = derive(&[]);
    assert!(d.checks.is_empty() && d.families.is_empty());
    let d = derive(&[rec("1", false, vec![inquiry("الف")])]);
    assert!(
        d.checks.iter().all(|c| !c.is_base_kit),
        "no guided licence, no base kit"
    );
    assert_eq!(d.checks.len(), 1);
}

#[test]
fn offline_is_a_mode_containing_ghayr_and_blank_is_neither() {
    let licences = vec![rec(
        "1",
        true,
        vec![
            it("inquiry", "برخط", Some("الف"), Some("برخط")),
            it("inquiry", "غیربرخط", Some("الف"), Some("غیر برخط")),
            it("inquiry", "خالی", Some("الف"), None),
            it("inquiry", "تازه", Some("الف"), Some("حضوری")),
        ],
    )];
    let d = derive(&licences);
    let offline = |l: &str| d.checks.iter().find(|c| c.label == l).unwrap().offline;
    assert!(!offline("برخط"));
    assert!(offline("غیربرخط"));
    assert!(!offline("خالی"));
    assert!(
        !offline("تازه"),
        "unknown words are kept, not guessed to be offline"
    );
}

#[test]
fn authority_is_the_most_common_answerer() {
    let rows = |by: &str| vec![it("inquiry", "الف", Some(by), Some("برخط"))];
    let d = derive(&[
        rec("1", true, rows("ب")),
        rec("2", true, rows("ب")),
        rec("3", true, rows("الف")),
    ]);
    assert_eq!(d.checks[0].answered_by.as_deref(), Some("ب"));
    let tie = derive(&[rec("1", true, rows("ب")), rec("2", true, rows("الف"))]);
    assert_eq!(
        tie.checks[0].answered_by.as_deref(),
        Some("الف"),
        "ties go to the first alphabetically"
    );
}

// ---- the command ----

fn licence(id: &str, guide: Option<&str>, items: Value) -> Value {
    json!({
        "id": id, "title": format!("مجوز {id}"), "sector": "صنفی", "guide": guide,
        "source_url": format!("https://example.test/{id}"),
        "retrieved_at": "2026-11-25T19:06:48Z", "items": items,
    })
}

fn q(label: &str, by: &str) -> Value {
    json!({"kind": "inquiry", "seq": 1, "label": label, "gateway": "درگاه", "mode": "برخط", "answered_by": by})
}

async fn loaded() -> Site {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    let batch = json!({"licenses": [
        licence("1", Some("راهنما"), json!([q("الف", "سازمان")])),
        licence("2", Some("راهنما"), json!([q("الف", "سازمان")])),
        licence("3", None, json!([q("ب", "سازمان")])),
        licence("4", Some("راهنما"), json!([])),
    ]});
    s.run("licenses.import", batch).await.unwrap();
    s
}

async fn dump(
    s: &Site,
) -> (
    Vec<(String, Option<String>, i64, i64, i64)>,
    Vec<(String, i64, String)>,
    Vec<(String, Option<String>)>,
) {
    let checks = sqlx::query_as("SELECT label, answered_by, offline, license_count, is_base_kit FROM licenses_check ORDER BY label")
        .fetch_all(s.pool()).await.unwrap();
    let fams = sqlx::query_as("SELECT id, size, sample_title FROM licenses_family ORDER BY id")
        .fetch_all(s.pool())
        .await
        .unwrap();
    let meta = sqlx::query_as(
        "SELECT license_id, family_id FROM licenses_license_meta ORDER BY license_id",
    )
    .fetch_all(s.pool())
    .await
    .unwrap();
    (checks, fams, meta)
}

#[tokio::test]
async fn derive_writes_checks_families_and_family_ids() {
    let s = loaded().await;
    let out = s.run("licenses.derive", json!({})).await.unwrap();
    assert_eq!(out["families"], 2, "{out}");
    let (checks, fams, meta) = dump(&s).await;
    assert_eq!(checks.len(), 2);
    assert!(
        checks.iter().any(|c| c.0 == "الف" && c.4 == 1),
        "الف is asked by 2 of 3 guided licences"
    );
    assert_eq!(fams.len(), 2);
    assert_eq!(
        meta.iter().find(|m| m.0 == "2").unwrap().1.as_deref(),
        Some("1")
    );
    assert!(
        meta.iter().all(|m| m.0 != "4"),
        "a licence with an empty recipe has no meta row"
    );
}

#[tokio::test]
async fn derive_twice_gives_the_same_rows() {
    let s = loaded().await;
    s.run("licenses.derive", json!({})).await.unwrap();
    let first = dump(&s).await;
    s.run("licenses.derive", json!({})).await.unwrap();
    assert_eq!(first, dump(&s).await);
}

#[tokio::test]
async fn the_audit_event_has_counts_not_labels() {
    let s = loaded().await;
    s.run("licenses.derive", json!({})).await.unwrap();
    let events = s.events("derive").await;
    assert_eq!(events.len(), 1, "{events:?}");
    let text = format!("{events:?}");
    assert!(!text.contains("الف") && !text.contains("سازمان"), "{text}");
}

#[tokio::test]
async fn only_the_owner_can_derive() {
    let s = loaded().await;
    for who in [s.agent(), s.visitor()] {
        let r = s.run_as(&who, "licenses.derive", json!({})).await;
        assert!(r.is_err(), "{:?} derived", who.kind);
    }
    let bad = s.run("licenses.derive", json!({"extra": 1})).await;
    assert!(matches!(bad, Err(CommandError::Invalid(_))), "{bad:?}");
}

// ---- derive on the last import line (the operator path: `karb data import`
// only runs `*.import` commands, so `licenses.derive` is not reachable there) ----

fn four(derive: bool) -> Value {
    let mut batch = json!({"licenses": [
        licence("1", Some("راهنما"), json!([q("الف", "سازمان")])),
        licence("2", Some("راهنما"), json!([q("الف", "سازمان")])),
        licence("3", None, json!([q("ب", "سازمان")])),
        licence("4", Some("راهنما"), json!([])),
    ]});
    if derive {
        batch["derive"] = json!(true);
    }
    batch
}

#[tokio::test]
async fn the_import_can_derive_on_its_last_batch() {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    let out = s.run("licenses.import", four(true)).await.unwrap();
    assert_eq!(out["imported"], 4);
    assert_eq!(out["derived"]["families"], 2, "{out}");
    let (checks, fams, meta) = dump(&s).await;
    assert_eq!(checks.len(), 2);
    assert_eq!(fams.len(), 2);
    assert_eq!(
        meta.iter().find(|m| m.0 == "2").unwrap().1.as_deref(),
        Some("1")
    );
}

#[tokio::test]
async fn an_import_without_the_flag_does_not_derive() {
    let s = Site::new(vec![Box::new(Licenses)]).await;
    let out = s.run("licenses.import", four(false)).await.unwrap();
    assert!(out.get("derived").is_none(), "{out}");
    let (checks, fams, meta) = dump(&s).await;
    assert!(checks.is_empty() && fams.is_empty());
    assert!(meta.iter().all(|m| m.1.is_none()));
}

#[tokio::test]
async fn deriving_in_the_import_equals_deriving_after_it() {
    let a = Site::new(vec![Box::new(Licenses)]).await;
    a.run("licenses.import", four(true)).await.unwrap();
    let b = Site::new(vec![Box::new(Licenses)]).await;
    b.run("licenses.import", four(false)).await.unwrap();
    b.run("licenses.derive", json!({})).await.unwrap();
    assert_eq!(dump(&a).await, dump(&b).await);
}

#[tokio::test]
async fn a_later_derive_removes_what_is_gone_and_clears_its_family() {
    let s = loaded().await;
    s.run("licenses.derive", json!({})).await.unwrap();
    // Licence 3 now asks for something else, and 2 for nothing.
    let batch = json!({"licenses": [
        licence("2", Some("راهنما"), json!([])),
        licence("3", None, json!([q("پ", "سازمان")])),
    ]});
    s.run("licenses.import", batch).await.unwrap();
    s.run("licenses.derive", json!({})).await.unwrap();
    let (checks, families, members) = dump(&s).await;
    let labels: Vec<&str> = checks.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(labels, ["الف", "پ"]);
    let ids: Vec<&str> = families.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(ids, ["1", "3"]);
    let of = |id: &str| members.iter().find(|m| m.0 == id).and_then(|m| m.1.clone());
    assert_eq!(of("1").as_deref(), Some("1"));
    assert_eq!(of("2"), None);
    assert_eq!(of("3").as_deref(), Some("3"));

    // A licence that only a derive knows of loses its family too.
    let batch = json!({"licenses": [licence("1", Some("راهنما"), json!([]))]});
    s.run("licenses.import", batch).await.unwrap();
    s.run("licenses.derive", json!({})).await.unwrap();
    let (checks, families, _) = dump(&s).await;
    assert_eq!(checks.len(), 1);
    assert_eq!(families.len(), 1);
}
