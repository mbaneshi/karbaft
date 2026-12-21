//! Pieces (compositions) on the page (UI primitives stage 5c, #670): a piece
//! is a Definition version whose variants carry a body; it is checked by
//! expansion with the page's own checks, and placed linked to a version.
//!
//! The piece registry is process-wide (one process serves one database, ADR
//! 0020) and the tests of this binary share it, so every test installs its
//! pieces under a type name of its own (`lib_t_<test>_<name>`).

use karb_core::site::composition::{
    self, PieceDef, PieceOwner, Region, install, is_piece, latest, piece, versions, with_drafts,
};
use karb_core::site::node::{page_accepts, style_allowed};
use serde_json::{Value, json};

/// A test piece from `tests/fixtures/pieces/<file>.json`, under `type_`.
fn fixture(file: &str, type_: &str) -> PieceDef {
    let path = format!(
        "{}/tests/fixtures/pieces/{file}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    v["type"] = json!(type_);
    serde_json::from_value(v).unwrap()
}

fn blocks() {
    karb_module_blocks::install();
}

#[test]
fn a_piece_round_trips_and_describes_itself() {
    let p = fixture("price_row", "lib_t_round_row");
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(serde_json::from_value::<PieceDef>(v).unwrap(), p);
    let d = p.definition().to_json();
    assert_eq!(d["kind"], "composition");
    assert_eq!(d["type"], "lib_t_round_row");
    assert_eq!(d["version"], 1);
    assert_eq!(d["region"], "page");
    assert_eq!(d["slots"][0]["name"], "media");
    assert_eq!(d["variants"][0]["body"]["type"], "box");
    assert!(karb_core::definition::check_schema(&d["schema"]).is_empty());
    let mut bad = serde_json::to_value(&p).unwrap();
    bad["x"] = json!(1);
    assert!(serde_json::from_value::<PieceDef>(bad).is_err());
}

#[test]
fn the_registry_keys_by_type_and_version() {
    let t = "lib_t_registry_row";
    let v1 = fixture("price_row", t);
    let mut v2 = v1.clone();
    v2.version = 2;
    install(PieceOwner::Library, v1.clone()).unwrap();
    install(PieceOwner::Library, v2).unwrap();
    assert!(piece(t, 1).is_some() && piece(t, 2).is_some());
    assert_eq!(latest(t).unwrap().version, 2);
    assert_eq!(versions(t), [1, 2]);
    install(PieceOwner::Library, v1.clone()).unwrap();
    let mut other = v1;
    other.label = "دیگر".into();
    let e = install(PieceOwner::Library, other).unwrap_err();
    assert!(e.to_string().contains("declared differently"), "{e}");
    assert!(piece(t, 3).is_none());
    assert!(!is_piece("text"));
    assert!(composition::remove(t, 2));
    assert_eq!(versions(t), [1]);
}

#[test]
fn the_overlay_is_seen_only_inside_its_call() {
    let t = "lib_t_overlay_row";
    let mut v3 = fixture("price_row", t);
    v3.version = 3;
    assert!(with_drafts(std::slice::from_ref(&v3), || piece(t, 3).is_some()));
    assert!(piece(t, 3).is_none());
    let r = std::panic::catch_unwind(|| {
        with_drafts(std::slice::from_ref(&v3), || panic!("inside"));
    });
    assert!(r.is_err());
    assert!(piece(t, 3).is_none());
    assert!(!is_piece(t));
}

#[test]
fn a_piece_is_accepted_where_a_page_block_is() {
    blocks();
    let t = "lib_t_accept_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    let tpl = "lib_t_accept_tpl";
    let mut p = fixture("price_row", tpl);
    p.region = Region::PageTemplate;
    install(PieceOwner::Library, p).unwrap();
    assert!(page_accepts("section", t));
    assert!(page_accepts("stack", t));
    assert!(!page_accepts("section", tpl));
    assert!(!page_accepts("stack", tpl));
    assert!(page_accepts(t, "slot"));
    assert!(!page_accepts(t, "text"));
    assert!(page_accepts("slot", "text"));
    assert!(page_accepts("slot", t));
    assert!(!page_accepts("section", "slot"));
    assert!(style_allowed(t, "space_after"));
    assert!(!style_allowed(t, "columns"));
    assert!(!style_allowed("slot", "space_after"));
}

// --- expansion (Task 3) ------------------------------------------------------

use karb_core::site::expand::{detached, expand, expanded, fill_item};
use karb_core::site::{Block, Node, Page};

fn node(v: Value) -> Node {
    serde_json::from_value(v).unwrap()
}

fn image(id: &str) -> Value {
    json!({"id": id, "type": "image",
           "props": {"image_src": "/static/samples/room.svg", "image_alt": "اتاق"}})
}

/// An instance of `t` at version 1 with `props` and an image in its slot.
fn row(id: &str, t: &str, props: Value) -> Value {
    json!({"id": id, "type": t, "version": 1, "props": props,
           "children": [{"id": format!("{id}-media"), "type": "slot", "props": {"name": "media"},
                         "children": [image("i1")]}]})
}

fn ids(nodes: &[Node]) -> Vec<String> {
    let mut out = vec![];
    for n in nodes {
        out.extend(n.walk().map(|(_, x)| x.id.clone()));
    }
    out
}

#[test]
fn an_instance_expands_with_its_props() {
    blocks();
    let t = "lib_t_expand_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    let inst = node(row("pr1", t, json!({"title": "قیمت‌ها", "body": "متن"})));
    let out = expand(&inst).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(ids(&out), ["pr1-box", "pr1-title", "pr1-body", "i1"]);
    let b = &out[0];
    assert_eq!(b.type_, "box");
    assert_eq!(b.children[0].props, json!({"text": "قیمت‌ها", "level": 3}));
    assert_eq!(b.children[1].props, json!({"markdown": "متن"}));
    assert_eq!(b.children[2].type_, "image");
}

#[test]
fn a_node_whose_path_is_empty_renders_nothing() {
    blocks();
    let t = "lib_t_empty_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    for props in [
        json!({"title": "x"}),
        json!({"title": "x", "body": ""}),
        json!({"title": "x", "body": null}),
    ] {
        let out = expand(&node(row("pr1", t, props.clone()))).unwrap();
        assert_eq!(ids(&out), ["pr1-box", "pr1-title", "i1"], "{props}");
    }
}

#[test]
fn a_list_repeat_unrolls_with_item_paths() {
    blocks();
    let t = "lib_t_unroll_list";
    install(PieceOwner::Library, fixture("card_list", t)).unwrap();
    let inst = json!({"id": "c1", "type": t, "version": 1,
                      "props": {"cards": [{"title": "a"}, {"title": "b"}]}});
    let out = expand(&node(inst)).unwrap();
    assert_eq!(
        ids(&out),
        [
            "c1-list",
            "c1-card-1",
            "c1-title-1",
            "c1-card-2",
            "c1-title-2"
        ]
    );
    assert!(out[0].bind.is_none());
    assert_eq!(out[0].children[1].children[0].props["text"], "b");
    let inst = json!({"id": "c1", "type": t, "version": 1, "props": {"cards": []}});
    let out = expand(&node(inst)).unwrap();
    assert_eq!(ids(&out), ["c1-list"]);
}

/// A piece whose body is a grid repeating over `site.posts`.
fn posts_grid(t: &str) -> PieceDef {
    let mut p = fixture("card_list", t);
    p.schema = json!({"type": "object", "additionalProperties": false, "properties": {}});
    p.fixtures = vec![json!({})];
    p.variants[0].body.bind = Some(json!({"from": "site.posts", "limit": 3}));
    p
}

#[test]
fn a_source_repeat_is_left_for_the_renderer() {
    blocks();
    let t = "lib_t_source_grid";
    install(PieceOwner::Library, posts_grid(t)).unwrap();
    let out = expand(&node(
        json!({"id": "g", "type": t, "version": 1, "props": {}}),
    ))
    .unwrap();
    assert_eq!(out[0].bind, Some(json!({"from": "site.posts", "limit": 3})));
    assert_eq!(ids(&out), ["g-list", "g-card", "g-title"]);
    let tpl: Block =
        serde_json::from_value(serde_json::to_value(&out[0].children[0]).unwrap()).unwrap();
    let one = fill_item(&tpl, &json!({"title": "x"}), 2).unwrap();
    assert_eq!(one.id, "g-card-2");
    assert_eq!(one.children[0].id, "g-title-2");
    assert_eq!(one.children[0].props["text"], "x");
    let none = fill_item(&tpl, &json!({}), 2).unwrap();
    assert!(none.children.is_empty());
    let top: Block =
        serde_json::from_value(serde_json::to_value(&out[0].children[0].children[0]).unwrap())
            .unwrap();
    assert!(fill_item(&top, &json!({}), 1).is_none());
}

#[test]
fn pieces_inside_pieces_expand_with_their_own_pins() {
    blocks();
    let inner = "lib_t_nest_row";
    install(PieceOwner::Library, fixture("price_row", inner)).unwrap();
    let outer = "lib_t_nest_outer";
    let mut p = fixture("price_row", outer);
    p.slots.clear();
    p.variants[0].body = node(json!({"id": "wrap", "type": "stack", "props": {},
        "children": [{"id": "in", "type": inner, "version": 1, "props": {"title": "{{props.title}}"}}]}));
    install(PieceOwner::Library, p).unwrap();
    let page = Page::lenient(&json!({"slug": "p", "title": "p", "published": true,
        "doc": {"sections": [{"blocks": [{"id": "o1", "type": outer, "version": 1, "props": {"title": "t"}}]}]}}))
    .unwrap();
    let out = expanded(&page);
    let got: Vec<String> = out.doc.blocks().map(|b| b.id.clone()).collect();
    assert_eq!(got, ["o1-wrap", "o1-in-box", "o1-in-title"]);
    assert_eq!(out.doc.blocks().nth(2).unwrap().props["text"], "t");
}

#[test]
fn detach_gives_plain_nodes_with_free_ids() {
    blocks();
    let t = "lib_t_detach_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    let page = Page::lenient(&json!({"slug": "p", "title": "p", "published": true,
        "doc": {"sections": [{"blocks": [
            {"id": "title", "type": "heading", "props": {"text": "x", "level": 2}},
            row("pr1", t, json!({"title": "t", "body": "b"}))]}]}}))
    .unwrap();
    let tree = page.doc.to_node();
    let inst = tree.find("pr1").unwrap().1.clone();
    let out = detached(&tree, &inst).unwrap();
    assert_eq!(ids(&out), ["box", "title-2", "body", "i1"]);
    for n in &out {
        for (_, x) in n.walk() {
            assert!(x.version.is_none() && x.type_ != "slot" && x.id.len() <= 40);
        }
    }
}

#[test]
fn an_unknown_version_expands_to_none() {
    blocks();
    let t = "lib_t_unknown_row";
    install(PieceOwner::Library, fixture("price_row", t)).unwrap();
    let mut v = row("pr1", t, json!({"title": "x"}));
    v["version"] = json!(9);
    assert!(expand(&node(v)).is_none());
}

#[test]
fn expanded_is_the_identity_without_pieces() {
    blocks();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut n = 0;
    for d in std::fs::read_dir(root).unwrap() {
        let f = d.unwrap().path().join("pack.json");
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        for page in pack["pages"].as_array().into_iter().flatten() {
            let p = Page::lenient(page).unwrap();
            assert_eq!(expanded(&p), p, "{}", f.display());
            n += 1;
        }
    }
    assert!(n > 20);
}
