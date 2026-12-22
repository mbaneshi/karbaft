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

// ---- v2: gateway, mode, answered_by, receiver_types ----

async fn rows(s: &Site, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(s.pool()).await.unwrap()
}

fn inquiry(seq: i64, label: &str, gateway: &str, mode: &str, by: &str) -> Value {
    json!({"kind": "inquiry", "seq": seq, "label": label, "description": null, "amount": null,
           "gateway": gateway, "mode": mode, "answered_by": by})
}

fn with_receivers(mut l: Value, receiver_types: &str) -> Value {
    l["receiver_types"] = json!(receiver_types);
    l
}

#[tokio::test]
async fn a_stage_1_batch_still_imports() {
    let s = site().await;
    let batch = json!({"licenses": [license("1", "الف", json!([
        item("condition", 1, "شرط"), item("inquiry", 2, "استعلام")]))]});
    s.run("licenses.import", batch).await.unwrap();
    assert_eq!(count(&s, "licenses_item").await, 2);
    assert_eq!(rows(&s, "SELECT count(*) FROM licenses_item_meta").await, 0);
    assert_eq!(
        rows(&s, "SELECT count(*) FROM licenses_license_meta").await,
        0
    );
}

#[tokio::test]
async fn v2_fields_are_stored_as_written() {
    let s = site().await;
    let by = "وزارت کشور / سازمان ثبت\u{200c}احوال";
    let l = with_receivers(
        license(
            "1",
            "الف",
            json!([inquiry(1, "استعلام", "درگاه ملی مجوزها", "غیر برخط", by)]),
        ),
        "اشخاص حقیقی، اشخاص حقوقی",
    );
    s.run("licenses.import", json!({"licenses": [l]}))
        .await
        .unwrap();
    let row: (Option<String>, Option<String>, Option<String>) = sqlx::query_as(
        "SELECT gateway, mode, answered_by FROM licenses_item_meta
         WHERE license_id = '1' AND kind = 'inquiry' AND seq = 1",
    )
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert_eq!(row.0.as_deref(), Some("درگاه ملی مجوزها"));
    assert_eq!(row.1.as_deref(), Some("غیر برخط"));
    assert_eq!(
        row.2.as_deref().map(str::as_bytes),
        Some(by.as_bytes()),
        "byte for byte"
    );
    let rt: String = sqlx::query_scalar(
        "SELECT receiver_types FROM licenses_license_meta WHERE license_id = '1'",
    )
    .fetch_one(s.pool())
    .await
    .unwrap();
    assert_eq!(rt, "اشخاص حقیقی، اشخاص حقوقی");
}

#[tokio::test]
async fn reimport_replaces_the_meta_and_clears_the_family_id() {
    let s = site().await;
    let first = with_receivers(
        license(
            "1",
            "الف",
            json!([inquiry(1, "استعلام", "درگاه", "برخط", "الف")]),
        ),
        "اشخاص حقیقی",
    );
    s.run("licenses.import", json!({"licenses": [first]}))
        .await
        .unwrap();
    // What `licenses.derive` would have written.
    sqlx::query("UPDATE licenses_license_meta SET family_id = 'f' WHERE license_id = '1'")
        .execute(s.pool())
        .await
        .unwrap();
    let again = license("1", "الف", json!([item("condition", 1, "شرط")]));
    s.run("licenses.import", json!({"licenses": [again]}))
        .await
        .unwrap();
    assert_eq!(
        rows(&s, "SELECT count(*) FROM licenses_item_meta").await,
        0,
        "old meta gone"
    );
    assert_eq!(
        rows(
            &s,
            "SELECT count(*) FROM licenses_license_meta WHERE family_id IS NOT NULL"
        )
        .await,
        0,
        "a replaced licence is not in a family until derive runs again"
    );
}

#[tokio::test]
async fn an_over_long_field_is_refused_and_nothing_is_stored() {
    let s = site().await;
    let long = "ب".repeat(201);
    let ok = license("1", "الف", json!([item("condition", 1, "شرط")]));
    let bad_item = license(
        "2",
        "ب",
        json!([inquiry(1, "استعلام", &long, "برخط", "الف")]),
    );
    let err = s
        .run(
            "licenses.import",
            json!({"licenses": [ok.clone(), bad_item]}),
        )
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
    let bad_licence = with_receivers(license("3", "ج", json!([])), &long);
    let err = s
        .run("licenses.import", json!({"licenses": [ok, bad_licence]}))
        .await
        .unwrap_err();
    assert!(matches!(err, CommandError::Invalid(_)), "{err:?}");
    assert_eq!(count(&s, "licenses_license").await, 0);
    assert_eq!(rows(&s, "SELECT count(*) FROM licenses_item_meta").await, 0);
}

#[tokio::test]
async fn applicant_flags_follow_receiver_types() {
    let s = site().await;
    let cases = [
        ("1", "اشخاص حقیقی", (1, 0, 0)),
        ("2", "اشخاص حقوقی", (0, 1, 0)),
        ("3", "اتباع خارجی حقیقی، اتباع خارجی حقوقی", (0, 0, 1)),
        (
            "4",
            "اشخاص حقیقی، اشخاص حقوقی، اتباع خارجی حقیقی",
            (1, 1, 1),
        ),
        ("5", "something new", (0, 0, 0)),
    ];
    for (id, text, _) in cases {
        let l = with_receivers(license(id, "ت", json!([])), text);
        s.run("licenses.import", json!({"licenses": [l]}))
            .await
            .unwrap();
    }
    for (id, _, want) in cases {
        let got: (i64, i64, i64) = sqlx::query_as(
            "SELECT for_person, for_company, for_foreign FROM licenses_license_meta
             WHERE license_id = ?",
        )
        .bind(id)
        .fetch_one(s.pool())
        .await
        .unwrap();
        assert_eq!(got, want, "{id}");
    }
}

#[tokio::test]
async fn unknown_fields_are_still_refused() {
    let s = site().await;
    let mut item_with_extra = item("condition", 1, "شرط");
    item_with_extra["bogus"] = json!("x");
    let l = license("1", "الف", json!([item_with_extra]));
    assert!(
        s.run("licenses.import", json!({"licenses": [l]}))
            .await
            .is_err()
    );
    let mut licence_with_extra = license("2", "ب", json!([]));
    licence_with_extra["bogus"] = json!("x");
    assert!(
        s.run("licenses.import", json!({"licenses": [licence_with_extra]}))
            .await
            .is_err()
    );
    assert_eq!(count(&s, "licenses_license").await, 0);
}

// --- v3: what the finder reads.

type FinderRow = (String, String, String, i64, i64, Option<i64>);

async fn finder_row(s: &Site, id: &str) -> Option<FinderRow> {
    sqlx::query_as(
        "SELECT title_n, tags_n, issuer_n, requirement_count, offline_check_count,
                issue_working_days FROM licenses_finder WHERE license_id = ?",
    )
    .bind(id)
    .fetch_optional(s.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn the_import_writes_what_the_finder_reads() {
    let s = site().await;
    let mut l = license(
        "1",
        "پروانه كسب (رستوران)",
        json!([
        item("condition", 1, "حداقل سن ۱۸ سال"),
        item("condition", 2, "* شرایط ابطال پروانه"),
        item("document", 1, "کارت ملی"),
        {"kind": "inquiry", "seq": 1, "label": "استعلام اماکن", "mode": "غیر برخط"},
        {"kind": "inquiry", "seq": 2, "label": "استعلام پست", "mode": "برخط"},
        item("cost", 1, "هزینه صدور")]),
    );
    l["tags"] = json!("غذا، پذيرايي");
    s.run("licenses.import", json!({"licenses": [l]}))
        .await
        .unwrap();
    // Folded for search; four real requirements (the revocation rule and the
    // cost are not), one inquiry offline; "7 روز کاری" is seven working days.
    assert_eq!(
        finder_row(&s, "1").await,
        Some((
            "پروانه کسب رستوران".to_owned(),
            "غذا پذیرایی".to_owned(),
            "اتحادیه".to_owned(),
            4,
            1,
            Some(7)
        ))
    );
    // A second import of the licence replaces the row.
    let mut again = license("1", "مجوز تازه", json!([]));
    again["issue_duration"] = json!(null);
    s.run("licenses.import", json!({"licenses": [again]}))
        .await
        .unwrap();
    assert_eq!(
        finder_row(&s, "1").await,
        Some((
            "مجوز تازه".to_owned(),
            String::new(),
            "اتحادیه".to_owned(),
            0,
            0,
            None
        ))
    );
    assert_eq!(rows(&s, "SELECT count(*) FROM licenses_finder").await, 1);
}

#[tokio::test]
async fn sector_names_are_stored_and_renamed() {
    let s = site().await;
    s.run(
        "licenses.import",
        json!({"licenses": [], "sectors": [{"slug": "food", "name": "غذا"}]}),
    )
    .await
    .unwrap();
    s.run(
        "licenses.import",
        json!({"licenses": [], "sectors": [{"slug": "food", "name": "غذا و خوراکی"},
                                             {"slug": "retail", "name": "فروشگاه"}]}),
    )
    .await
    .unwrap();
    let names: Vec<(String, String)> =
        sqlx::query_as("SELECT slug, name FROM licenses_sector ORDER BY slug")
            .fetch_all(s.pool())
            .await
            .unwrap();
    assert_eq!(
        names,
        [
            ("food".to_owned(), "غذا و خوراکی".to_owned()),
            ("retail".to_owned(), "فروشگاه".to_owned())
        ]
    );
    // A sector with no name is refused.
    let e = s
        .run(
            "licenses.import",
            json!({"licenses": [], "sectors": [{"slug": "x", "name": " "}]}),
        )
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");
}

#[tokio::test]
async fn an_over_long_tag_list_is_refused() {
    let s = site().await;
    let mut l = license("1", "الف", json!([]));
    l["tags"] = json!("ت".repeat(2001));
    let e = s
        .run("licenses.import", json!({"licenses": [l]}))
        .await
        .unwrap_err();
    assert!(matches!(e, CommandError::Invalid(_)), "{e:?}");
    assert_eq!(count(&s, "licenses_license").await, 0);
}
