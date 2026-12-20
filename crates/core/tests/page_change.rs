//! Change: one list of operations on a page tree, applied and checked on the
//! server (UI primitives stage 2b, #670;
//! `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md`).

use karb_core::command::FieldErrors;
use karb_core::site::change::{ChangeOp, KINDS, PageFields, apply, apply_tree};
use karb_core::site::node::{self, Node, ROOT_ID};
use karb_core::site::{Page, PageDoc};
use serde_json::{Value, json};
use std::path::Path;

fn fixture() -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/page_ops.json");
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn page(doc: &Value) -> Page {
    serde_json::from_value(json!({"slug": "p", "title": "t", "published": true, "doc": doc}))
        .unwrap()
}

fn ops(v: Value) -> Vec<ChangeOp> {
    serde_json::from_value(v).unwrap()
}

fn codes(e: FieldErrors) -> Vec<(String, String)> {
    e.codes.into_iter().collect()
}

fn one(p: &str, code: &str) -> Vec<(String, String)> {
    vec![(p.to_owned(), code.to_owned())]
}

/// Three sections: a hero; two texts (muted band); a closing text.
fn home() -> Page {
    page(&json!({"sections": [
        {"blocks": [{"id": "hero", "type": "hero", "props": {"title": "سلام"}}]},
        {"band": "muted", "blocks": [
            {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
            {"id": "t2", "type": "text", "props": {"markdown": "دو"}}]},
        {"blocks": [{"id": "tail", "type": "text", "props": {"markdown": "پایان"}}]}
    ]}))
}

fn err(p: &Page, v: Value) -> Vec<(String, String)> {
    codes(apply(p, &ops(v), None).unwrap_err())
}

#[test]
fn every_shared_case_applies() {
    let f = fixture();
    let cases = f["cases"].as_array().unwrap();
    assert!(cases.len() >= 19, "{} cases", cases.len());
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let list: Vec<ChangeOp> = serde_json::from_value(case["ops"].clone())
            .unwrap_or_else(|e| panic!("{name}: ops do not parse: {e}"));
        let got = apply(&page(&case["before"]), &list, None)
            .unwrap_or_else(|e| panic!("{name}: {:?}", e.codes));
        assert_eq!(
            got.doc.to_node(),
            page(&case["after"]).doc.to_node(),
            "{name}"
        );
    }
}

#[test]
fn the_kinds_are_the_shared_kinds() {
    let kinds: Vec<String> = serde_json::from_value(fixture()["kinds"].clone()).unwrap();
    assert_eq!(kinds, KINDS);
}

#[test]
fn every_kind_has_a_case() {
    let f = fixture();
    for kind in KINDS {
        let used = f["cases"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["ops"].as_array().unwrap().iter().any(|o| o["op"] == kind));
        assert!(used, "no case uses {kind}");
    }
}

#[test]
fn derived_ids_match_the_shared_cases() {
    for case in fixture()["ids"].as_array().unwrap() {
        let doc: PageDoc = serde_json::from_value(case["doc"].clone()).unwrap();
        let want: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
        assert_eq!(node::section_ids(&doc), want, "{}", case["name"]);
    }
}

#[test]
fn add_after_none_is_first() {
    let out = apply(
        &home(),
        &ops(json!([{"op": "add", "parent": "section-2", "after": null,
            "node": {"id": "n1", "type": "text", "props": {"markdown": "نو"}}}])),
        None,
    )
    .unwrap();
    let ids: Vec<&str> = out.doc.sections[1]
        .blocks
        .iter()
        .map(|b| b.id.as_str())
        .collect();
    assert_eq!(ids, ["n1", "t1", "t2"]);
}

fn boxed(id: &str, children: Vec<Node>) -> Node {
    Node {
        id: id.into(),
        type_: "box".into(),
        variant: None,
        props: json!({}),
        style: None,
        bind: None,
        on: None,
        children,
    }
}

#[test]
fn a_move_four_levels_down_works() {
    // root > a > b > c, and x at the root: four levels, built by hand
    // because page_accepts takes only today's two.
    let mut root = boxed(
        ROOT_ID,
        vec![
            boxed("a", vec![boxed("b", vec![boxed("c", vec![])])]),
            boxed("x", vec![]),
        ],
    );
    root.type_ = "page".into();
    let out = apply_tree(
        &root,
        &ops(json!([{"op": "move", "id": "x", "parent": "c", "after": null}])),
        &|_, _| true,
        &|_| false,
    )
    .unwrap();
    let (path, _) = out.find("x").unwrap();
    assert_eq!(path, vec![0, 0, 0, 0]);
    assert_eq!(out.children.len(), 1);
    // the input is untouched
    assert_eq!(root.children.len(), 2);
}

#[test]
fn the_errors_name_the_op() {
    let h = home();
    let set = json!({"op": "set", "id": "hero", "props": {"title": "x"}});
    assert_eq!(
        err(&h, json!([set, {"op": "remove", "id": "nope"}])),
        one("/ops/1/id", "node.not_found")
    );
    assert_eq!(
        err(&h, json!([{"op": "remove", "id": ""}])),
        one("/ops/0/id", "node.root")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "", "after": null,
                "node": {"id": "h2", "type": "hero", "props": {"title": "x"}}}])
        ),
        one("/ops/0/parent", "node.parent")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "section-1", "parent": "section-1", "after": null}])
        ),
        one("/ops/0/parent", "node.cycle")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "hero"}])
        ),
        one("/ops/0/after", "node.after")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "move", "id": "t1", "parent": "section-2", "after": "t1"}])
        ),
        one("/ops/0/after", "node.after")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "t1", "type": "text", "props": {"markdown": "x"}}}])
        ),
        one("/ops/0/node/id", "node.taken")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "Bad_Id", "type": "text", "props": {"markdown": "x"}}}])
        ),
        one("/ops/0/node/id", "node.id")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "variant", "id": "section-1", "variant": "x"}])
        ),
        one("/ops/0/variant", "node.variant")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "hero", "style": {"surface": "brand"}}])
        ),
        one("/ops/0/style", "style.not_allowed")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"gap": "m"}}])
        ),
        one("/ops/0/style/gap", "style.unknown")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "style", "id": "section-1", "style": {"surface": "neon"}}])
        ),
        one("/ops/0/style", "style.value")
    );
    assert_eq!(
        err(&h, json!([{"op": "set", "id": "hero", "props": "title"}])),
        one("/ops/0/props", "type")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "bind": {}}}])
        ),
        one("/ops/0/node", "node.bind")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "add", "parent": "section-2", "after": null,
                "node": {"id": "n1", "type": "text", "props": {"markdown": "x"}, "on": {}}}])
        ),
        one("/ops/0/node", "node.on")
    );
}

#[test]
fn the_end_check_reports_page_pointers() {
    let h = home();
    assert_eq!(
        err(
            &h,
            json!([{"op": "set", "id": "hero", "props": {"title": ""}}])
        ),
        one("/doc/sections/0/blocks/0/props/title", "minLength")
    );
    assert_eq!(
        err(
            &h,
            json!([{"op": "variant", "id": "hero", "variant": "nope"}])
        ),
        one("/doc/sections/0/blocks/0/variant", "block.variant")
    );
}

#[test]
fn a_props_change_stores_the_page_exactly_as_before() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/dental/pack.json");
    let pack: Value = serde_json::from_str(&std::fs::read_to_string(root).unwrap()).unwrap();
    let home: Page = serde_json::from_value(pack["pages"][0].clone()).unwrap();
    let first = home.doc.blocks().next().unwrap().id.clone();
    let before = serde_json::to_value(&home).unwrap();
    let out = apply(
        &home,
        &ops(json!([{"op": "set", "id": first, "props": {}}])),
        None,
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&out).unwrap(), before);
    assert!(
        out.doc.sections.iter().all(|s| s.id.is_none()),
        "no section id is written"
    );
}

#[test]
fn fields_change_with_the_operations() {
    let fields = PageFields {
        title: Some("عنوان نو".into()),
        slug: None,
        published: Some(false),
    };
    let out = apply(&home(), &[], Some(&fields)).unwrap();
    assert_eq!((out.title.as_str(), out.published), ("عنوان نو", false));
    assert_eq!(out.slug, "p");
    let bad = PageFields {
        slug: Some("admin".into()),
        ..PageFields::default()
    };
    assert_eq!(
        codes(apply(&home(), &[], Some(&bad)).unwrap_err()),
        one("/slug", "slug")
    );
}

#[test]
fn the_tree_is_left_unchanged_on_error() {
    let h = home();
    let copy = h.clone();
    let list = ops(json!([
        {"op": "remove", "id": "t1"},
        {"op": "remove", "id": "nope"}
    ]));
    assert!(apply(&h, &list, None).is_err());
    assert_eq!(h, copy);
}
