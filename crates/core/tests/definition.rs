//! The `x-` vocabulary and the Definition record (UI primitives stage 1,
//! `docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 1).

use karb_core::definition::{KeywordError, VOCABULARY, check_schema, ensure_schema};
use serde_json::json;

fn err(at: &str, keyword: &str, code: &'static str) -> KeywordError {
    KeywordError {
        at: at.to_owned(),
        keyword: keyword.to_owned(),
        code,
    }
}

#[test]
fn every_keyword_is_listed_once_and_starts_with_x() {
    assert_eq!(VOCABULARY.len(), 19);
    let mut names: Vec<&str> = VOCABULARY.iter().map(|k| k.name).collect();
    assert!(names.iter().all(|n| n.starts_with("x-")), "{names:?}");
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), VOCABULARY.len(), "a keyword is listed twice");
}

#[test]
fn a_known_keyword_with_the_right_value_passes() {
    let s = json!({"type": "object", "x-order": ["a"], "properties": {
        "a": {"type": "string", "x-label": "الف", "x-widget": "text"}
    }});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_misspelt_keyword_is_refused_with_its_pointer() {
    let s = json!({"properties": {"title": {"x-lable": "عنوان"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/title", "x-lable", "keyword.unknown")]
    );
}

#[test]
fn a_wrong_value_type_is_refused() {
    let s = json!({"x-order": "a", "x-menu-order": 1.5, "properties": {"a": {"x-hidden": "yes"}}});
    let mut got = check_schema(&s);
    got.sort_by(|a, b| a.keyword.cmp(&b.keyword));
    assert_eq!(
        got,
        vec![
            err("/properties/a", "x-hidden", "keyword.value"),
            err("", "x-menu-order", "keyword.value"),
            err("", "x-order", "keyword.value"),
        ]
    );
    assert_eq!(check_schema(&json!({"x-order": ["a", 1]})).len(), 1);
    assert_eq!(check_schema(&json!({"x-menu-order": 3})), vec![]);
}

#[test]
fn an_unknown_widget_is_refused() {
    let s = json!({"properties": {"a": {"x-widget": "slider"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a", "x-widget", "widget.unknown")]
    );
}

#[test]
fn an_unknown_semantic_type_is_refused() {
    let s = json!({"properties": {"a": {"x-type": "email"}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a", "x-type", "type.unknown")]
    );
    assert_eq!(
        check_schema(&json!({"properties": {"a": {"x-type": "phone"}}})),
        vec![]
    );
}

#[test]
fn the_walk_reaches_defs_items_and_any_of() {
    let s = json!({
        "$defs": {"Item": {"properties": {"x": {"x-bad1": 1}}}},
        "properties": {
            "list": {"items": {"x-bad2": 1}},
            "either": {"anyOf": [{"type": "null"}, {"x-bad3": 1}]}
        }
    });
    let mut got = check_schema(&s);
    got.sort_by(|a, b| a.keyword.cmp(&b.keyword));
    assert_eq!(
        got,
        vec![
            err("/$defs/Item/properties/x", "x-bad1", "keyword.unknown"),
            err("/properties/list/items", "x-bad2", "keyword.unknown"),
            err("/properties/either/anyOf/1", "x-bad3", "keyword.unknown"),
        ]
    );
}

#[test]
fn the_walk_never_descends_into_a_keyword_value() {
    let s = json!({"x-blocks": [{"schema": {"properties": {"t": {"x-bogus": 1}}}}]});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_property_named_like_a_keyword_is_a_name() {
    let s = json!({"properties": {"x-foo": {"type": "string"}}});
    assert_eq!(check_schema(&s), vec![]);
    let s =
        json!({"properties": {"a": {"enum": ["x-one"], "default": "x-one", "const": {"x-k": 1}}}});
    assert_eq!(check_schema(&s), vec![]);
}

#[test]
fn a_pointer_escapes_slash_and_tilde() {
    let s = json!({"properties": {"a/b~c": {"x-nope": true}}});
    assert_eq!(
        check_schema(&s),
        vec![err("/properties/a~1b~0c", "x-nope", "keyword.unknown")]
    );
}

#[test]
fn ensure_schema_names_the_module_the_type_and_the_pointer() {
    let s = json!({"properties": {"title": {"x-lable": "عنوان"}}});
    let e = ensure_schema("m1", "thing", &s).unwrap_err().to_string();
    for part in ["module m1", "thing", "x-lable", "/properties/title"] {
        assert!(e.contains(part), "{part} missing from: {e}");
    }
    assert!(ensure_schema("m1", "thing", &json!({"x-label": "ok"})).is_ok());
}
