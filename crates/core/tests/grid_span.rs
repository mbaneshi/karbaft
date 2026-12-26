//! `span` (a direct child of a grid takes columns, rows or the whole row, per
//! screen): the key is read, checked and refused outside a grid.

use karb_core::sdk::{Entity, json};
use karb_core::site::change::{ChangeOp, apply_tree};
use karb_core::site::node::{STYLE_KEYS, Style, page_accepts, style_allowed, style_schema};
use karb_core::site::{Page, PageDoc};
use karb_core::theme::scale::{Responsive, Span};
use serde_json::Value;

fn style(v: Value) -> Result<Style, serde_json::Error> {
    serde_json::from_value(v)
}

fn page_of(blocks: Value) -> Value {
    json!({"slug": "x", "title": "x", "published": true,
           "doc": {"sections": [{"blocks": blocks}]}})
}

fn text(id: &str, span: Option<Value>) -> Value {
    let mut t = json!({"id": id, "type": "text", "props": {"markdown": "سلام"}});
    if let Some(s) = span {
        t["style"] = json!({"span": s});
    }
    t
}

fn container(id: &str, type_: &str, children: Vec<Value>) -> Value {
    json!({"id": id, "type": type_, "props": {}, "children": children})
}

fn root(blocks: Value) -> karb_core::site::node::Node {
    let page = page_of(blocks);
    let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
    doc.to_node()
}

fn codes(e: karb_core::command::FieldErrors) -> Vec<String> {
    e.codes.into_values().collect()
}

#[test]
fn span_names_steps_only_and_may_change_by_screen() {
    for ok in ["1", "2", "3", "4", "full", "1x2", "2x2"] {
        assert!(style(json!({"span": ok})).is_ok(), "{ok}");
    }
    let s = style(json!({"span": {"base": "full", "desktop": "2x2"}})).unwrap();
    assert_eq!(
        s.span,
        Some(Responsive::By {
            base: Span::Full,
            tablet: None,
            desktop: Some(Span::TwoByTwo)
        })
    );
    for bad in [
        json!({"span": 2}),
        json!({"span": "5"}),
        json!({"span": "3x3"}),
        json!({"span": "wide"}),
        json!({"span": {"phone": "2"}}),
    ] {
        assert!(style(bad.clone()).is_err(), "{bad} should be refused");
    }
    assert_eq!(STYLE_KEYS[20], "span");
}

#[test]
fn every_block_may_carry_span_and_a_section_may_not() {
    karb_module_blocks::install();
    for t in ["text", "heading", "grid", "stack", "box", "image"] {
        assert!(style_allowed(t, "span"), "{t}");
    }
    assert!(!style_allowed("section", "span"));
    assert!(!style_allowed("page", "span"));
    let s = style_schema();
    assert_eq!(s["child"]["x-order"], json!(["span"]));
    // The section, block and motion forms do not change.
    assert!(s["block"]["properties"].get("span").is_none());
    assert!(s["motion"]["properties"].get("span").is_none());
}

#[test]
fn a_child_of_a_grid_takes_span_and_no_other_parent_does() {
    karb_module_blocks::install();
    let r = root(json!([
        container("g1", "grid", vec![text("a", None)]),
        container("s1", "stack", vec![text("b", None)]),
        text("c", None),
    ]));
    let set = |id: &str| ChangeOp::Style {
        id: id.into(),
        style: json!({"span": "2"}),
    };
    let run = |op: ChangeOp| apply_tree(&r, &[op], &page_accepts, &style_allowed);
    let ok = run(set("a")).unwrap();
    assert_eq!(
        serde_json::to_value(ok.find("a").unwrap().1.style).unwrap(),
        json!({"span": "2"})
    );
    for id in ["b", "c", "g1"] {
        assert_eq!(
            codes(run(set(id)).unwrap_err()),
            ["style.not_allowed"],
            "{id}"
        );
    }
    // Clearing it is allowed anywhere.
    let clear = ChangeOp::Style {
        id: "b".into(),
        style: json!({"span": null}),
    };
    assert!(apply_tree(&r, &[clear], &page_accepts, &style_allowed).is_ok());
}

#[test]
fn a_new_block_with_span_needs_a_grid_parent() {
    karb_module_blocks::install();
    let r = root(json!([
        container("g1", "grid", vec![]),
        container("s1", "stack", vec![]),
    ]));
    let add = |parent: &str| ChangeOp::Add {
        parent: parent.into(),
        after: None,
        node: serde_json::from_value(text("n", Some(json!("full")))).unwrap(),
    };
    let run = |op: ChangeOp| apply_tree(&r, &[op], &page_accepts, &style_allowed);
    assert!(run(add("g1")).is_ok());
    assert_eq!(codes(run(add("s1")).unwrap_err()), ["style.not_allowed"]);
}

#[test]
fn moving_a_card_with_span_out_of_a_grid_is_refused_until_it_is_cleared() {
    karb_module_blocks::install();
    let r = root(json!([
        container("g1", "grid", vec![text("a", Some(json!("2")))]),
        container("s1", "stack", vec![]),
    ]));
    let mv = ChangeOp::Move {
        id: "a".into(),
        parent: "s1".into(),
        after: None,
    };
    assert_eq!(
        codes(apply_tree(&r, &[mv], &page_accepts, &style_allowed).unwrap_err()),
        ["style.not_allowed"]
    );
    let into_grid = ChangeOp::Move {
        id: "a".into(),
        parent: "g1".into(),
        after: None,
    };
    assert!(apply_tree(&r, &[into_grid], &page_accepts, &style_allowed).is_ok());
}

#[test]
fn a_stored_page_with_span_outside_a_grid_is_reported() {
    karb_module_blocks::install();
    let page = page_of(json!([
        container(
            "g1",
            "grid",
            vec![text("a", Some(json!({"base": "1", "tablet": "2"})))]
        ),
        container("s1", "stack", vec![text("b", Some(json!("2")))]),
    ]));
    let found = Page::check(&page);
    let at = |ptr: &str| found.contains(&(ptr.to_owned(), "style.not_allowed".to_owned()));
    assert!(
        at("/doc/sections/0/blocks/1/children/0/style/span"),
        "{found:?}"
    );
    assert!(
        !at("/doc/sections/0/blocks/0/children/0/style/span"),
        "{found:?}"
    );
}
