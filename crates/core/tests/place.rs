//! Kind `place`: where a block stands in its parent (`span`, `span_rows`, `stay`). The keys are
//! read and checked like every by-screen key; they are kept and draw nothing where the parent does
//! not use them, so no move, unwrap or flatten ever fails on them.

use karb_core::sdk::json;
use karb_core::site::PageDoc;
use karb_core::site::change::{ChangeOp, apply_tree};
use karb_core::site::node::{
    PLACE_STYLE, STYLE_KEYS, Style, WRITES_PLACE_KEYS, page_accepts, style_allowed, style_schema,
};
use karb_core::theme::scale::{Responsive, Span, SpanRows, Stay};
use serde_json::Value;

fn style(v: Value) -> Result<Style, serde_json::Error> {
    serde_json::from_value(v)
}

fn root(blocks: Value) -> karb_core::site::node::Node {
    let page = json!({"sections": [{"blocks": blocks}]});
    serde_json::from_value::<PageDoc>(page).unwrap().to_node()
}

fn text(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "سلام"}})
}

fn container(id: &str, type_: &str, children: Vec<Value>) -> Value {
    json!({"id": id, "type": type_, "props": {}, "children": children})
}

#[test]
fn the_kind_has_three_members_and_no_other_form_changes() {
    karb_module_blocks::install();
    assert_eq!(PLACE_STYLE, ["span", "span_rows", "stay"]);
    assert_eq!(&STYLE_KEYS[STYLE_KEYS.len() - 3..], PLACE_STYLE);
    let s = style_schema();
    // While the keys are only read there is no form to set them with.
    let form = if WRITES_PLACE_KEYS {
        json!(PLACE_STYLE)
    } else {
        json!(null)
    };
    assert_eq!(s["place"]["x-order"], form);
    for form in ["block", "motion"] {
        for k in PLACE_STYLE {
            assert!(s[form]["properties"].get(k).is_none(), "{form} {k}");
        }
    }
}

#[test]
fn every_page_block_may_carry_the_kind_and_a_section_may_not() {
    karb_module_blocks::install();
    for t in ["text", "heading", "grid", "stack", "box", "image"] {
        for k in PLACE_STYLE {
            assert!(style_allowed(t, k), "{t} {k}");
        }
    }
    for k in PLACE_STYLE {
        assert!(!style_allowed("section", k), "{k}");
    }
}

#[test]
fn the_members_name_steps_only_and_may_change_by_screen() {
    for ok in ["1", "2", "3", "4", "full"] {
        assert!(style(json!({"span": ok})).is_ok(), "{ok}");
    }
    for ok in ["1", "2"] {
        assert!(style(json!({"span_rows": ok})).is_ok(), "{ok}");
    }
    for ok in ["off", "on"] {
        assert!(style(json!({"stay": ok})).is_ok(), "{ok}");
    }
    let s = style(
        json!({"span": {"base": "full", "desktop": "2"}, "span_rows": "2",
        "stay": {"base": "off", "tablet": "on"}}),
    )
    .unwrap();
    assert_eq!(
        s.span,
        Some(Responsive::By {
            base: Span::Full,
            tablet: None,
            desktop: Some(Span::Two)
        })
    );
    assert_eq!(s.span_rows, Some(Responsive::One(SpanRows::Two)));
    assert_eq!(
        s.stay,
        Some(Responsive::By {
            base: Stay::Off,
            tablet: Some(Stay::On),
            desktop: None
        })
    );
    for bad in [
        json!({"span": 2}),
        json!({"span": "5"}),
        json!({"span": "2x2"}),
        json!({"span": {"phone": "2"}}),
        json!({"span_rows": "3"}),
        json!({"span_rows": "tall"}),
        json!({"stay": "yes"}),
        json!({"stay": true}),
    ] {
        assert!(style(bad.clone()).is_err(), "{bad} should be refused");
    }
}

#[test]
fn a_member_by_screen_without_its_base_is_refused() {
    karb_module_blocks::install();
    let r = root(json!([container("g", "grid", vec![text("a")])]));
    for key in ["span", "span_rows", "stay"] {
        let value = if key == "span_rows" {
            "2"
        } else if key == "span" {
            "full"
        } else {
            "on"
        };
        let op = ChangeOp::Style {
            id: "a".into(),
            style: json!({ key: {"desktop": value} }),
        };
        assert!(
            apply_tree(&r, &[op], &page_accepts, &style_allowed).is_err(),
            "{key}"
        );
        let op = ChangeOp::Style {
            id: "a".into(),
            style: json!({ key: {"base": value} }),
        };
        let page = apply_tree(&r, &[op], &page_accepts, &style_allowed).unwrap();
        let found = karb_core::site::layout::check_layout(&page);
        assert!(
            found
                .iter()
                .any(|(at, code)| at.ends_with(&format!("/style/{key}")) && code == "style.value"),
            "{key}: {found:?}"
        );
    }
}

#[test]
fn the_kind_is_kept_where_its_parent_does_not_use_it() {
    karb_module_blocks::install();
    let r = root(json!([
        container("g", "grid", vec![text("a")]),
        container("s", "stack", vec![text("b")]),
        text("c"),
    ]));
    let set = |id: &str| ChangeOp::Style {
        id: id.into(),
        style: json!({"span": "2", "span_rows": "2", "stay": "on"}),
    };
    for id in ["a", "b", "c", "g"] {
        let ok = apply_tree(&r, &[set(id)], &page_accepts, &style_allowed)
            .unwrap_or_else(|e| panic!("{id}: {e:?}"));
        assert_eq!(
            serde_json::to_value(ok.find(id).unwrap().1.style).unwrap(),
            json!({"span": "2", "span_rows": "2", "stay": "on"})
        );
    }
}

#[test]
fn a_block_that_carries_the_kind_moves_out_of_a_grid_and_keeps_it() {
    karb_module_blocks::install();
    let mut a = text("a");
    a["style"] = json!({"span": "2"});
    let r = root(json!([
        container("g", "grid", vec![a]),
        container("s", "stack", vec![]),
    ]));
    let mv = ChangeOp::Move {
        id: "a".into(),
        parent: "s".into(),
        after: None,
    };
    let moved = apply_tree(&r, &[mv], &page_accepts, &style_allowed).unwrap();
    assert_eq!(
        serde_json::to_value(moved.find("a").unwrap().1.style).unwrap(),
        json!({"span": "2"})
    );
}
