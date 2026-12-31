//! The panel names a field's choices from `enum` beside `x-labels`. A
//! documented enum variant turns the schema into `oneOf`, and the list of
//! choices silently disappears: every labelled field must keep its `enum`.
//!
//! One field has none to keep: a yes/no, whose own `type` is `boolean` (or
//! that with `null`), names its two answers, yes first. The founder said yes to
//! this on 2026-12-31, 14:28 Tehran (relayed by session 5): without it
//! `published` and `active` could not be said in their own words.
//!
//! It also keeps the sales desk's test fed with the deal's real schema:
//! `KARB_UPDATE_MAP=1 cargo test -p karb-modules --test enum_labels`.
#![cfg(all(feature = "leads", feature = "appointments", feature = "shop"))]

use karb_core::sdk::Value;
use karb_core::sdk::testkit::TestSite;
use std::path::Path;

/// Its own `type` says it: one reached through `oneOf`, or with no type, is not
/// taken for a yes/no.
fn yes_no(v: &Value) -> bool {
    let of = |t: &Value| t.as_str().is_some_and(|t| t == "boolean" || t == "null");
    match v.get("type") {
        Some(Value::Array(t)) => t.iter().all(of) && t.iter().any(|t| t == "boolean"),
        Some(t) => t == "boolean",
        None => false,
    }
}

fn check(at: &str, v: &Value, checked: &mut usize) {
    if let Some(labels) = v.get("x-labels").and_then(Value::as_array) {
        // A field that may be left empty also lists `null`.
        let values = if yes_no(v) {
            Some(2)
        } else {
            v.get("enum")
                .and_then(Value::as_array)
                .map(|e| e.iter().filter(|v| !v.is_null()).count())
        };
        assert_eq!(
            values,
            Some(labels.len()),
            "{at}: x-labels without a matching enum, or a yes/no without two: {v}"
        );
        *checked += 1;
    }
    match v {
        Value::Object(o) => o
            .iter()
            .for_each(|(k, v)| check(&format!("{at}/{k}"), v, checked)),
        Value::Array(a) => a.iter().for_each(|v| check(at, v, checked)),
        _ => {}
    }
}

#[tokio::test]
async fn every_labelled_field_has_an_enum_of_the_same_length() {
    let site = TestSite::new(karb_modules::all()).await;
    let mut checked = 0;
    for command in site.commands().as_array().expect("commands") {
        let Some(type_) = command["name"]
            .as_str()
            .and_then(|n| n.strip_suffix(".create"))
            // A record type has no dot: `mcp.key.create` is a command of its
            // own, not a record's.
            .filter(|t| !t.contains('.'))
        else {
            continue;
        };
        check(type_, &site.def(type_).schema, &mut checked);
    }
    assert!(checked > 20, "only {checked} labelled fields were seen");

    let real = serde_json::to_string_pretty(&site.def("crm_opportunity").schema).unwrap() + "\n";
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../web/dashboard/src/routes/sales/opportunity.schema.json");
    if std::env::var_os("KARB_UPDATE_MAP").is_some() {
        std::fs::write(&path, &real).expect("write the schema");
        return;
    }
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default())
        .unwrap_or_default();
    assert_eq!(
        kept,
        site.def("crm_opportunity").schema,
        "regenerate the schema (see the top of this file)"
    );
}
