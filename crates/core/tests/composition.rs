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

/// The owner of the pieces a test installs by hand: not the library, whose
/// entries `library::sync` replaces with a test database's rows.
fn t_owner() -> PieceOwner {
    PieceOwner::Module("t".into())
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
    install(t_owner(), v1.clone()).unwrap();
    install(t_owner(), v2).unwrap();
    assert!(piece(t, 1).is_some() && piece(t, 2).is_some());
    assert_eq!(latest(t).unwrap().version, 2);
    assert_eq!(versions(t), [1, 2]);
    install(t_owner(), v1.clone()).unwrap();
    let mut other = v1;
    other.label = "دیگر".into();
    let e = install(t_owner(), other).unwrap_err();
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
    install(t_owner(), fixture("price_row", t)).unwrap();
    let tpl = "lib_t_accept_tpl";
    let mut p = fixture("price_row", tpl);
    p.region = Region::PageTemplate;
    install(t_owner(), p).unwrap();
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
    install(t_owner(), fixture("price_row", t)).unwrap();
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
    install(t_owner(), fixture("price_row", t)).unwrap();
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
    install(t_owner(), fixture("card_list", t)).unwrap();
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
    install(t_owner(), posts_grid(t)).unwrap();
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
    install(t_owner(), fixture("price_row", inner)).unwrap();
    let outer = "lib_t_nest_outer";
    let mut p = fixture("price_row", outer);
    p.slots.clear();
    p.variants[0].body = node(json!({"id": "wrap", "type": "stack", "props": {},
        "children": [{"id": "in", "type": inner, "version": 1, "props": {"title": "{{props.title}}"}}]}));
    install(t_owner(), p).unwrap();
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
    install(t_owner(), fixture("price_row", t)).unwrap();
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
    install(t_owner(), fixture("price_row", t)).unwrap();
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

// --- the checks after expansion (Task 4) -------------------------------------

use karb_core::entity::Entity;
use karb_core::sdk::{PageFuture, Read};
use karb_core::site::composition::{check_body, check_cycles};
use karb_core::site::source::{self, SourceDecl, SourceQuery};

fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Ok(json!([])) })
}

/// `site.posts` as the server declares it, and `t.big` (at most 48 items).
fn sources() {
    blocks();
    let posts = SourceDecl {
        name: "site.posts",
        record: "post",
        label: "نوشته‌های وبلاگ",
        key: "posts",
        fields: &["slug", "title", "body", "published_at"],
        filters: &[],
        max_limit: 12,
        read: nothing,
    };
    source::register("site", posts).unwrap();
    let big = SourceDecl {
        name: "t.big",
        record: "post",
        label: "بزرگ",
        key: "items",
        fields: &["title"],
        filters: &[],
        max_limit: 48,
        read: nothing,
    };
    source::register("t", big).unwrap();
}

/// A piece of type `t` with props `title`, `name`, `c` (text) and `body`
/// as its one variant's body, no slots, one fixture.
fn with_body(t: &str, body: Value) -> PieceDef {
    let mut p = fixture("price_row", t);
    p.schema = json!({"type": "object", "additionalProperties": false, "properties": {
        "title": {"type": "string", "maxLength": 160},
        "name": {"type": "string", "maxLength": 40},
        "c": {"type": "string", "maxLength": 40}}});
    p.fixtures = vec![json!({"title": "x", "name": "n", "c": "c"})];
    p.slots.clear();
    p.variants[0].body = node(body);
    p
}

fn has(errors: &[(String, String)], ptr: &str, code: &str) -> bool {
    errors.contains(&(ptr.to_owned(), code.to_owned()))
}

fn heading_with(text: &str) -> Value {
    json!({"id": "h", "type": "heading", "props": {"text": text, "level": 2}})
}

fn boxed(children: Vec<Value>) -> Value {
    json!({"id": "b", "type": "box", "props": {}, "children": children})
}

const B: &str = "/variants/0/body";

#[test]
fn a_composition_body_is_checked_like_a_page() {
    sources();
    let body = boxed(vec![
        json!({"id": "u", "type": "nope", "props": {}}),
        json!({"id": "t", "type": "text", "props": {}}),
        json!({"id": "h", "type": "heading", "props": {"text": "x", "level": 9}}),
        json!({"id": "d", "type": "divider", "props": {}}),
        json!({"id": "d", "type": "divider", "props": {}}),
        json!({"id": "leaf", "type": "heading", "props": {"text": "x", "level": 2},
               "children": [{"id": "in", "type": "divider", "props": {}}]}),
        json!({"id": "bd", "type": "box", "props": {"backdrop": "/static/x.png"}}),
    ]);
    let got = check_body(&with_body("lib_t_like_page", body.clone()));
    let page = json!({"slug": "p", "title": "p", "published": true,
                      "doc": {"sections": [{"blocks": [body]}]}});
    let on_page: Vec<(String, String)> = karb_core::site::Page::check(&page)
        .into_iter()
        .map(|(p, c)| (p.replacen("/doc/sections/0/blocks/0", B, 1), c))
        .collect();
    assert!(!on_page.is_empty());
    for e in &on_page {
        assert!(got.contains(e), "{e:?} missing from {got:?}");
    }
    let at = |s: &str| format!("{B}/children/{s}");
    assert!(has(&got, &at("0/type"), "block.unknown"), "{got:?}");
    assert!(has(&got, &at("1/props/markdown"), "required"), "{got:?}");
    assert!(
        got.iter().any(|(p, _)| p.starts_with(&at("2/props/level"))),
        "{got:?}"
    );
    assert!(has(&got, &at("4/id"), "block.duplicate_id"), "{got:?}");
    assert!(has(&got, &at("5/children/0"), "node.parent"), "{got:?}");
    assert!(has(&got, &at("6/style/scrim"), "style.value"), "{got:?}");
}

#[test]
fn a_raw_style_inside_a_composition_is_refused() {
    sources();
    for style in [json!({"pad": "13px"}), json!({"shadow": "m"})] {
        let mut v = serde_json::to_value(with_body("lib_t_raw_style", boxed(vec![]))).unwrap();
        v["variants"][0]["body"]["style"] = style.clone();
        assert!(serde_json::from_value::<PieceDef>(v).is_err(), "{style}");
    }
    let mut b = boxed(vec![]);
    b["style"] = json!({"columns": "2"});
    let got = check_body(&with_body("lib_t_raw_style", b));
    assert!(
        has(&got, &format!("{B}/style/columns"), "style.not_allowed"),
        "{got:?}"
    );
}

#[test]
fn a_bind_inside_a_composition_names_a_public_source() {
    sources();
    let posts = json!({"id": "p", "type": "posts", "props": {"count": 3},
                       "bind": {"from": "t.unknown"}});
    let got = check_body(&with_body("lib_t_bind_src", boxed(vec![posts])));
    assert!(
        has(&got, &format!("{B}/children/0/bind/from"), "bind.source"),
        "{got:?}"
    );
    let grid = json!({"id": "g", "type": "grid", "props": {}, "bind": {"from": "site.posts", "limit": 3},
                      "children": [heading_with("{{item.title}}")]});
    assert_eq!(check_body(&with_body("lib_t_bind_ok", grid)), []);
    let grid = json!({"id": "g", "type": "grid", "props": {},
                      "bind": {"from": "site.posts", "where": {"x": "{{props.c}}"}},
                      "children": [heading_with("{{item.title}}")]});
    let got = check_body(&with_body("lib_t_bind_where", grid));
    assert!(
        has(&got, &format!("{B}/bind/where/x"), "bind.where"),
        "{got:?}"
    );
}

#[test]
fn an_on_inside_a_composition_names_an_intake_command() {
    sources();
    let form = json!({"id": "f", "type": "form", "props": {"target": "lead"},
                      "on": {"submit": {"command": "page.change"}}});
    let got = check_body(&with_body("lib_t_on_cmd", boxed(vec![form])));
    assert!(
        has(
            &got,
            &format!("{B}/children/0/on/submit/command"),
            "on.command"
        ),
        "{got:?}"
    );
}

#[test]
fn props_flow_by_path_only() {
    sources();
    for (text, code) in [
        ("سلام {{props.name}}", "expr.path"),
        ("{{props.missing}}", "composition.prop"),
        ("{{ props.name }}", "expr.path"),
        ("{{props.a.b}}", "expr.path"),
        ("{{site.name}}", "expr.root"),
        ("{{item.title}}", "expr.root"),
        ("{{form.name}}", "expr.root"),
    ] {
        let got = check_body(&with_body("lib_t_paths", boxed(vec![heading_with(text)])));
        assert!(
            has(&got, &format!("{B}/children/0/props/text"), code),
            "{text}: {got:?}"
        );
    }
    let ok = check_body(&with_body(
        "lib_t_paths",
        boxed(vec![heading_with("{{props.name}}")]),
    ));
    assert_eq!(ok, []);
}

#[test]
fn an_item_path_names_a_declared_field() {
    sources();
    let grid = |text: &str| {
        json!({"id": "g", "type": "grid", "props": {}, "bind": {"from": "site.posts"},
               "children": [heading_with(text)]})
    };
    assert_eq!(
        check_body(&with_body("lib_t_item_ok", grid("{{item.title}}"))),
        []
    );
    let got = check_body(&with_body("lib_t_item_bad", grid("{{item.author_phone}}")));
    assert!(
        has(&got, &format!("{B}/children/0/props/text"), "repeat.field"),
        "{got:?}"
    );
    let mut p = fixture("card_list", "lib_t_item_list");
    p.variants[0].body.children[0].children[0].props["text"] = json!("{{item.nope}}");
    let got = check_body(&p);
    let at = format!("{B}/children/0/children/0/props/text");
    assert!(has(&got, &at, "repeat.field"), "{got:?}");
}

#[test]
fn a_repeat_holds_one_child_and_no_repeat() {
    sources();
    let list = |children: Vec<Value>| {
        let mut p = fixture("card_list", "lib_t_repeat_rules");
        p.variants[0].body.children = children.into_iter().map(node).collect();
        check_body(&p)
    };
    let title =
        json!({"id": "t", "type": "heading", "props": {"text": "{{item.title}}", "level": 3}});
    let got = list(vec![
        title.clone(),
        json!({"id": "t2", "type": "divider", "props": {}}),
    ]);
    assert!(
        has(&got, &format!("{B}/children"), "repeat.child"),
        "{got:?}"
    );
    let inner = json!({"id": "in", "type": "stack", "props": {}, "bind": {"each": "{{props.cards}}"},
                       "children": [title.clone()]});
    let got = list(vec![boxed(vec![inner])]);
    assert!(
        has(
            &got,
            &format!("{B}/children/0/children/0/bind"),
            "repeat.nested"
        ),
        "{got:?}"
    );
    for inside in [
        json!({"id": "f", "type": "form", "props": {"target": "lead"}}),
        json!({"id": "bk", "type": "booking", "props": {}}),
        json!({"id": "ps", "type": "posts", "props": {"count": 3}}),
    ] {
        let got = list(vec![boxed(vec![title.clone(), inside.clone()])]);
        assert!(
            has(&got, &format!("{B}/children/0/children/1"), "repeat.inside"),
            "{inside}: {got:?}"
        );
    }
    let row = "lib_t_repeat_inner_row";
    install(t_owner(), fixture("price_row", row)).unwrap();
    let inst = json!({"id": "r", "type": row, "version": 1, "props": {"title": "x"}});
    let got = list(vec![boxed(vec![title.clone(), inst])]);
    assert!(
        has(&got, &format!("{B}/children/0/children/1"), "repeat.inside"),
        "{got:?}"
    );
    // On a page: `each` belongs to a piece; a leaf never binds.
    let grid = json!({"id": "g", "type": "grid", "props": {}, "bind": {"each": "{{props.cards}}"},
                      "children": [title.clone()]});
    let mut leaf = heading_with("x");
    leaf["bind"] = json!({"from": "site.posts"});
    let page = json!({"slug": "p", "title": "p", "published": true,
                      "doc": {"sections": [{"blocks": [grid, leaf]}]}});
    let got = karb_core::site::Page::check(&page);
    assert!(
        has(&got, "/doc/sections/0/blocks/0/bind/each", "repeat.each"),
        "{got:?}"
    );
    assert!(
        has(&got, "/doc/sections/0/blocks/1/bind", "node.bind"),
        "{got:?}"
    );
}

/// A page holding `blocks` in one section.
fn page_with(blocks: Vec<Value>) -> Value {
    json!({"slug": "p", "title": "p", "published": true, "doc": {"sections": [{"blocks": blocks}]}})
}

const P: &str = "/doc/sections/0/blocks/0";

#[test]
fn a_slot_accepts_only_its_declared_types() {
    sources();
    let t = "lib_t_slot_types";
    install(t_owner(), fixture("price_row", t)).unwrap();
    let fill = |name: &str, kids: Vec<Value>| json!({"id": format!("f-{name}"), "type": "slot", "props": {"name": name}, "children": kids});
    let inst = |fills: Vec<Value>| json!({"id": "pr1", "type": t, "version": 1, "props": {"title": "x"}, "children": fills});
    let ok = karb_core::site::Page::check(&page_with(vec![inst(vec![fill(
        "media",
        vec![image("i1")],
    )])]));
    assert_eq!(ok, []);
    let text = json!({"id": "t1", "type": "text", "props": {"markdown": "x"}});
    let got = karb_core::site::Page::check(&page_with(vec![inst(vec![fill("media", vec![text])])]));
    assert!(
        has(
            &got,
            &format!("{P}/children/0/children/0"),
            "composition.slot"
        ),
        "{got:?}"
    );
    let two = vec![image("i1"), image("i2")];
    let got = karb_core::site::Page::check(&page_with(vec![inst(vec![fill("media", two)])]));
    assert!(
        has(&got, &format!("{P}/children/0"), "composition.slot"),
        "{got:?}"
    );
    let got = karb_core::site::Page::check(&page_with(vec![inst(vec![fill("other", vec![])])]));
    assert!(
        has(&got, &format!("{P}/children/0"), "composition.slot"),
        "{got:?}"
    );
    let stray = json!({"id": "s", "type": "slot", "props": {"name": "media"}});
    let got = karb_core::site::Page::check(&page_with(vec![stray]));
    assert!(has(&got, &format!("{P}/type"), "block.unknown"), "{got:?}");
}

/// A stack holding four stacks of 36 dividers each, then one more: 150 nodes.
fn wide_body() -> Value {
    let col = |i: usize| {
        let kids: Vec<Value> = (0..36)
            .map(|k| json!({"id": format!("d{i}-{k}"), "type": "divider", "props": {}}))
            .collect();
        json!({"id": format!("c{i}"), "type": "stack", "props": {}, "children": kids})
    };
    let mut kids: Vec<Value> = (0..4).map(col).collect();
    kids.push(json!({"id": "last", "type": "divider", "props": {}}));
    json!({"id": "w", "type": "stack", "props": {}, "children": kids})
}

fn instances(t: &str, n: usize) -> Vec<Value> {
    (0..n)
        .map(|i| json!({"id": format!("i{i}"), "type": t, "version": 1, "props": {}}))
        .collect()
}

#[test]
fn limits_hold_after_expansion() {
    sources();
    let t = "lib_t_limits_wide";
    let p = with_body(t, wide_body());
    assert_eq!(check_body(&p), []);
    install(t_owner(), p).unwrap();
    let got = karb_core::site::Page::check(&page_with(instances(t, 3)));
    assert!(has(&got, "/doc", "node.count"), "{got:?}");
    assert_eq!(
        karb_core::site::Page::check(&page_with(instances(t, 2))),
        []
    );
    let deep = "lib_t_limits_deep";
    let chain = (0..5).rev().fold(json!({"id": "x", "type": "divider", "props": {}}), |inner, i| {
        json!({"id": format!("s{i}"), "type": "stack", "props": {}, "children": [inner]})
    });
    let p = with_body(deep, chain);
    assert_eq!(check_body(&p), []);
    install(t_owner(), p).unwrap();
    assert_eq!(
        karb_core::site::Page::check(&page_with(instances(deep, 1))),
        []
    );
    let nested = json!({"id": "o1", "type": "stack", "props": {}, "children": [
        {"id": "o2", "type": "stack", "props": {}, "children": instances(deep, 1)}]});
    let got = karb_core::site::Page::check(&page_with(vec![nested]));
    assert!(has(&got, "/doc", "node.depth"), "{got:?}");
}

#[test]
fn the_bound_count_is_counted_after_expansion() {
    sources();
    let t = "lib_t_bound_three";
    let posts = |i: usize| json!({"id": format!("p{i}"), "type": "posts", "props": {"count": 3}});
    let p = with_body(t, boxed((0..3).map(posts).collect()));
    assert_eq!(check_body(&p), []);
    install(t_owner(), p).unwrap();
    let got = karb_core::site::Page::check(&page_with(instances(t, 3)));
    assert!(has(&got, "/doc", "bind.count"), "{got:?}");
    assert_eq!(
        karb_core::site::Page::check(&page_with(instances(t, 2))),
        []
    );
}

/// card_list with `maxItems` on its list and a template of `n` nodes.
fn list_of(t: &str, max_items: u64, n: usize) -> PieceDef {
    let mut p = fixture("card_list", t);
    p.schema["properties"]["cards"]["maxItems"] = json!(max_items);
    let card = &mut p.variants[0].body.children[0];
    for k in 1..n.saturating_sub(1) {
        card.children.push(node(
            json!({"id": format!("x{k}"), "type": "divider", "props": {}}),
        ));
    }
    p
}

#[test]
fn a_repeat_over_a_list_prop_is_bounded_by_its_schema() {
    sources();
    let got = check_body(&list_of("lib_t_list_49", 49, 2));
    assert!(
        has(&got, "/schema/properties/cards", "composition.prop"),
        "{got:?}"
    );
    let got = check_body(&list_of("lib_t_list_48", 48, 9));
    assert!(has(&got, B, "node.count"), "{got:?}");
    assert_eq!(check_body(&list_of("lib_t_list_20", 20, 9)), []);
}

#[test]
fn a_repeat_over_a_source_is_bounded_by_its_limit() {
    sources();
    let grid = |bind: Value| {
        let kids: Vec<Value> = (0..8)
            .map(|k| json!({"id": format!("x{k}"), "type": "divider", "props": {}}))
            .collect();
        json!({"id": "g", "type": "grid", "props": {}, "bind": bind,
               "children": [{"id": "card", "type": "box", "props": {}, "children": kids}]})
    };
    let got = check_body(&with_body("lib_t_src_48", grid(json!({"from": "t.big"}))));
    assert!(has(&got, B, "node.count"), "{got:?}");
    let ok = check_body(&with_body(
        "lib_t_src_6",
        grid(json!({"from": "t.big", "limit": 6})),
    ));
    assert_eq!(ok, []);
}

#[test]
fn a_composition_that_contains_itself_is_refused() {
    sources();
    let t = "lib_t_self";
    let p = with_body(
        t,
        boxed(vec![
            json!({"id": "me", "type": t, "version": 1, "props": {}}),
        ]),
    );
    let got = check_cycles(&p, &[]);
    assert!(
        has(&got, &format!("{B}/children/0"), "composition.cycle"),
        "{got:?}"
    );
}

#[test]
fn a_cycle_through_another_composition_is_refused() {
    sources();
    let (a, b) = ("lib_t_cycle_a", "lib_t_cycle_b");
    let pa = with_body(
        a,
        boxed(vec![
            json!({"id": "x", "type": b, "version": 1, "props": {}}),
        ]),
    );
    let pb = with_body(
        b,
        boxed(vec![
            json!({"id": "y", "type": a, "version": 1, "props": {}}),
        ]),
    );
    let batch = [pa.clone(), pb];
    let got = check_cycles(&pa, &batch);
    assert!(
        has(&got, &format!("{B}/children/0"), "composition.cycle"),
        "{got:?}"
    );
    let pb = with_body(b, boxed(vec![]));
    assert_eq!(check_cycles(&pa, &[pa.clone(), pb]), []);
}

#[test]
fn ids_must_stay_unique_after_expansion() {
    sources();
    let t = "lib_t_unique_row";
    install(t_owner(), fixture("price_row", t)).unwrap();
    let clash = json!({"id": "pr1-title", "type": "heading", "props": {"text": "x", "level": 2}});
    let inst = json!({"id": "pr1", "type": t, "version": 1, "props": {"title": "x"}});
    let got = karb_core::site::Page::check(&page_with(vec![clash, inst]));
    assert!(
        has(&got, "/doc/sections/0/blocks/1/id", "block.duplicate_id"),
        "{got:?}"
    );
}

#[test]
fn an_instance_must_name_an_existing_version() {
    sources();
    let t = "lib_t_version_row";
    install(t_owner(), fixture("price_row", t)).unwrap();
    let check = |b: Value| karb_core::site::Page::check(&page_with(vec![b]));
    let got = check(json!({"id": "pr1", "type": t, "props": {"title": "x"}}));
    assert!(
        has(&got, &format!("{P}/version"), "composition.version"),
        "{got:?}"
    );
    let got = check(json!({"id": "pr1", "type": t, "version": 9, "props": {"title": "x"}}));
    assert!(
        has(&got, &format!("{P}/version"), "composition.version"),
        "{got:?}"
    );
    let got = check(json!({"id": "t", "type": "text", "version": 2, "props": {"markdown": "x"}}));
    assert!(
        has(&got, &format!("{P}/version"), "composition.version"),
        "{got:?}"
    );
    let got = check(json!({"id": "pr1", "type": t, "version": 1, "props": {"title": 3}}));
    assert!(has(&got, &format!("{P}/props/title"), "type"), "{got:?}");
}

// --- the library (Task 5) ----------------------------------------------------

use karb_core::auth::{ActorKind, create_user};
use karb_core::command::{CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::module::{Capabilities, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::settings::Registry;
use karb_core::site::{SiteModule, library};

/// The library tests replace the process-wide library from their own
/// database, so they run one at a time.
static LIB: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Site {
    _dir: tempfile::TempDir,
    pool: sqlx::SqlitePool,
    commands: Commands,
    owner: Ctx,
}

async fn site(layout: bool) -> Site {
    sources();
    let dir = tempfile::tempdir().unwrap();
    let pool = karb_core::db::open(dir.path()).await.unwrap();
    let pw = format!("pw-{}-{}", std::process::id(), chrono_free_nanos());
    let admin = create_user(&pool, "admin", &pw, "admin").await.unwrap();
    assert_eq!(admin.kind, ActorKind::Human);
    let mut commands = Commands::new(std::sync::Arc::new(RolePolicy));
    ModuleRegistry::build(
        vec![Box::new(SiteModule)],
        pool.clone(),
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        std::sync::Arc::new(karb_core::clock::SystemClock),
        std::sync::Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
    .unwrap();
    if layout {
        sqlx::query(r#"INSERT INTO settings ("group", value, version) VALUES ('layout', '{"enabled":true}', 1)"#)
            .execute(&pool)
            .await
            .unwrap();
    }
    library::load(&pool).await.unwrap();
    Site {
        _dir: dir,
        pool,
        commands,
        owner: Ctx::system(admin),
    }
}

/// Nanoseconds of the clock, for a password made at run time.
fn chrono_free_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

async fn save(s: &Site, p: &PieceDef, base: u32) -> Result<Value, CommandError> {
    let input = json!({"piece": p, "base_version": base});
    s.commands.run(&s.owner, "composition.save", input).await
}

fn codes(e: &CommandError) -> Vec<(String, String)> {
    match e {
        CommandError::Invalid(f) => f
            .codes
            .iter()
            .map(|(p, c)| (p.clone(), c.clone()))
            .collect(),
        other => vec![(String::new(), other.to_string())],
    }
}

async fn place(s: &Site, slug: &str, t: &str, version: u32) -> String {
    let doc = json!({"sections": [{"blocks": [row("pr1", t, json!({"title": "x"}))]}]});
    let mut doc = doc;
    doc["sections"][0]["blocks"][0]["version"] = json!(version);
    let data = json!({"slug": slug, "title": "p", "published": true, "doc": doc});
    let out = s
        .commands
        .run(&s.owner, "page.create", json!({"data": data}))
        .await
        .unwrap();
    out["id"].as_str().unwrap().to_owned()
}

async fn rows(s: &Site) -> Vec<(String, i64, String)> {
    sqlx::query_as("SELECT id, version, data FROM site_composition ORDER BY data")
        .fetch_all(&s.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn save_makes_the_next_version_and_moves_nothing() {
    let _l = LIB.lock().await;
    let s = site(true).await;
    let t = "lib_save_row";
    let p = fixture("price_row", t);
    let out = save(&s, &p, 0).await.unwrap();
    assert_eq!(out, json!({"type": t, "version": 1}));
    assert_eq!(versions(t), [1]);
    let page = place(&s, "a", t, 1).await;
    let out = save(&s, &p, 1).await.unwrap();
    assert_eq!(out["version"], 2);
    assert_eq!(versions(t), [1, 2]);
    let e = save(&s, &p, 1).await.unwrap_err();
    assert!(
        matches!(e, CommandError::EntityConflict { current: 2 }),
        "{e:?}"
    );
    let (data,): (String,) = sqlx::query_as("SELECT data FROM site_page WHERE id = ?")
        .bind(&page)
        .fetch_one(&s.pool)
        .await
        .unwrap();
    assert!(data.contains(r#""version":1"#), "{data}");
}

#[tokio::test]
async fn saving_a_piece_waits_for_the_page_builder() {
    let _l = LIB.lock().await;
    let s = site(false).await;
    let e = save(&s, &fixture("price_row", "lib_off_row"), 0)
        .await
        .unwrap_err();
    assert!(codes(&e).iter().any(|(_, c)| c == "layout.off"), "{e:?}");
    assert!(rows(&s).await.is_empty());
}

#[tokio::test]
async fn a_version_is_immutable() {
    let _l = LIB.lock().await;
    let s = site(true).await;
    let t = "lib_immutable_row";
    save(&s, &fixture("price_row", t), 0).await.unwrap();
    let (id, version, data) = rows(&s).await.remove(0);
    let mut changed: Value = serde_json::from_str(&data).unwrap();
    changed["label"] = json!("دیگر");
    let input = json!({"id": id, "version": version, "data": changed});
    let e = s
        .commands
        .run(&s.owner, "composition.update", input)
        .await
        .unwrap_err();
    assert!(
        e.to_string().contains("never edited") || format!("{e:?}").contains("never edited"),
        "{e:?}"
    );
    assert_eq!(rows(&s).await[0].2, data);
    assert_eq!(piece(t, 1).unwrap().label, fixture("price_row", t).label);
}

#[tokio::test]
async fn a_used_version_cannot_be_removed() {
    let _l = LIB.lock().await;
    let s = site(true).await;
    let t = "lib_used_row";
    save(&s, &fixture("price_row", t), 0).await.unwrap();
    let page = place(&s, "used", t, 1).await;
    let remove = json!({"type": t, "version": 1});
    let e = s
        .commands
        .run(&s.owner, "composition.remove", remove.clone())
        .await
        .unwrap_err();
    assert!(
        codes(&e).iter().any(|(_, c)| c == "composition.used"),
        "{e:?}"
    );
    let (id, version, _) = rows(&s).await.remove(0);
    let del = json!({"id": id, "version": version});
    assert!(
        s.commands
            .run(&s.owner, "composition.delete", del)
            .await
            .is_err()
    );
    assert_eq!(rows(&s).await.len(), 1);
    let detach = json!({"page_id": page, "version": 1, "ops": [{"op": "detach", "id": "pr1"}]});
    s.commands
        .run(&s.owner, "page.change", detach)
        .await
        .unwrap();
    s.commands
        .run(&s.owner, "composition.remove", remove)
        .await
        .unwrap();
    assert!(rows(&s).await.is_empty());
    assert!(piece(t, 1).is_none());
}

#[tokio::test]
async fn composition_paths_are_the_only_writers_of_pieces() {
    let _l = LIB.lock().await;
    let s = site(true).await;
    let mut bad = fixture("price_row", "lib_bad_row");
    bad.variants[0].body.type_ = "nope".into();
    let e = save(&s, &bad, 0).await.unwrap_err();
    let at = |e: &CommandError| {
        codes(e)
            .iter()
            .any(|(p, c)| p.ends_with("/variants/0/body/type") && c == "block.unknown")
    };
    assert!(at(&e), "{e:?}");
    let e = s
        .commands
        .run(&s.owner, "composition.create", json!({"data": bad}))
        .await
        .unwrap_err();
    assert!(at(&e), "{e:?}");
    let mut conn = s.pool.acquire().await.unwrap();
    let e = library::install_batch(&mut conn, &s.owner, std::slice::from_ref(&bad), true)
        .await
        .unwrap_err();
    assert!(at(&e), "{e:?}");
    drop(conn);
    assert!(rows(&s).await.is_empty());
}

#[tokio::test]
async fn the_library_loads_at_boot() {
    let _l = LIB.lock().await;
    let s = site(true).await;
    let t = "lib_boot_row";
    save(&s, &fixture("price_row", t), 0).await.unwrap();
    save(&s, &fixture("price_row", t), 1).await.unwrap();
    composition::replace_library(vec![]);
    assert!(versions(t).is_empty());
    library::load(&s.pool).await.unwrap();
    assert_eq!(versions(t), [1, 2]);
}

// --- twins: an instance carries a version (UI primitives stage 5d) ----------

use karb_core::site::change::{ApplyRules, ChangeOp, apply, apply_with};
use karb_core::site::composition::{has_template, is_instance};
use karb_core::site::translatable::{page_fields, untranslatable_blocks};

/// A `hero` twin (version 2) in the registry. From Task 5 on the blocks
/// crate installs the real twin with the catalogue; until then this stand-in
/// of the same type and version is installed, never both (the real one
/// first if it is there, so the two never clash).
fn hero_twin() {
    blocks();
    if piece("hero", 2).is_some() {
        return;
    }
    let def = karb_core::site::blocks::block_def("hero").unwrap();
    let body = json!({"id": "title", "type": "heading",
                      "props": {"text": "{{props.title}}", "level": 1}});
    let variants: Vec<Value> = def
        .variants
        .iter()
        .map(|v| json!({"id": v.id, "label": v.label, "body": body}))
        .collect();
    let p = json!({"type": "hero", "version": 2, "label": def.label, "region": "page",
                   "schema": def.schema, "variants": variants, "fixtures": [def.fixture()]});
    install(PieceOwner::Base, serde_json::from_value(p).unwrap()).unwrap();
}

fn hero(id: &str, version: Option<u32>) -> Value {
    let mut h = json!({"id": id, "type": "hero", "props": {"title": format!("تیتر {id}")}});
    if let Some(v) = version {
        h["version"] = json!(v);
    }
    h
}

fn checked(blocks: Vec<Value>) -> Vec<(String, String)> {
    karb_core::site::Page::check(&page_with(blocks))
}

#[test]
fn a_templated_type_without_a_version_is_its_template() {
    hero_twin();
    sources();
    assert!(is_piece("hero") && has_template("hero"));
    assert!(!is_instance("hero", false) && is_instance("hero", true));
    assert!(!has_template("lib_t_none") && !is_instance("text", true));
    // Every pack page checks as it did: the heroes there carry no version.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs");
    let mut n = 0;
    for d in std::fs::read_dir(root).unwrap() {
        let Ok(text) = std::fs::read_to_string(d.unwrap().path().join("pack.json")) else {
            continue;
        };
        let pack: Value = serde_json::from_str(&text).unwrap();
        for page in pack["pages"].as_array().into_iter().flatten() {
            let got = karb_core::site::Page::check(page);
            assert!(
                got.iter().all(|(_, c)| !c.starts_with("composition.")),
                "{got:?}"
            );
            let p = Page::lenient(page).unwrap();
            assert_eq!(expanded(&p), p);
            n += 1;
        }
    }
    assert!(n > 20);
    assert!(checked(vec![hero("h1", None)]).is_empty());
    assert!(checked(vec![hero("h1", Some(2))]).is_empty());
    for v in [1, 9] {
        let got = checked(vec![hero("h1", Some(v))]);
        assert_eq!(
            got,
            [(format!("{P}/version"), "composition.version".to_owned())]
        );
    }
    let mut bad = hero("h1", Some(2));
    bad["props"]["title"] = json!(5);
    assert!(has(
        &checked(vec![bad]),
        &format!("{P}/props/title"),
        "type"
    ));
    // The translatable paths of a template hero are its block's.
    let page = page_with(vec![hero("h1", None)]);
    assert_eq!(
        page_fields(&page),
        [
            ("title".to_owned(), "p".to_owned()),
            ("block:h1/title".to_owned(), "تیتر h1".to_owned())
        ]
    );
    assert!(untranslatable_blocks(&page).is_empty());
}

#[test]
fn the_instance_test_is_the_same_everywhere() {
    hero_twin();
    sources();
    let (template, twin) = (hero("h1", None), hero("h2", Some(2)));
    let stack = json!({"id": "s1", "type": "stack", "props": {},
                       "children": [template.clone(), twin.clone()]});
    let page = page_with(vec![stack]);
    // check_nesting and Page::check: the template is a leaf, the twin an instance.
    assert!(karb_core::site::Page::check(&page).is_empty());
    // expanded: the template stays, the twin becomes its body.
    let p = Page::lenient(&page).unwrap();
    let ex = expanded(&p);
    let kids: Vec<String> = ex.doc.sections[0].blocks[0]
        .children
        .iter()
        .map(|b| format!("{}:{}", b.id, b.type_))
        .collect();
    assert_eq!(kids, ["h1:hero", "h2-title:heading"]);
    // repeat_errors: a template inside a list repeat is allowed, a twin is not.
    let repeat = |child: Value| {
        node(json!({"id": "r", "type": "stack", "props": {},
                    "bind": {"each": "{{props.items}}"}, "children": [child]}))
    };
    assert!(source::repeat_errors(&repeat(template.clone()), true).is_empty());
    assert_eq!(
        source::repeat_errors(&repeat(twin.clone()), true),
        [("/children/0".to_owned(), "repeat.inside".to_owned())]
    );
    // Translation: the same paths for both.
    let fields = page_fields(&page);
    assert!(fields.iter().any(|(k, _)| k == "block:h1/title"));
    assert!(fields.iter().any(|(k, _)| k == "block:h2/title"));
    assert!(untranslatable_blocks(&page).is_empty());
    // The gate (switch off): adding the template is allowed, the twin is not.
    let stored = Page::lenient(&page_with(vec![text_block("t1")])).unwrap();
    let ops = |v: Value| -> Vec<ChangeOp> { serde_json::from_value(v).unwrap() };
    let add = |node: Value| {
        ops(json!([{"op": "add", "parent": "section-1", "after": "t1", "node": node}]))
    };
    assert!(apply(&stored, &add(template.clone()), None).is_ok());
    let e = apply(&stored, &add(twin.clone()), None).unwrap_err();
    assert_eq!(
        e.codes.get("/ops/0/node/type"),
        Some(&"layout.off".to_owned())
    );
    assert!(apply_with(&stored, &add(twin), None, ApplyRules { layout: true }).is_ok());
    // Detach: a template is not an instance.
    let placed = Page::lenient(&page).unwrap();
    let e = apply(&placed, &ops(json!([{"op": "detach", "id": "h1"}])), None).unwrap_err();
    assert_eq!(
        e.codes.get("/ops/0/id"),
        Some(&"detach.instance".to_owned())
    );
    assert!(apply(&placed, &ops(json!([{"op": "detach", "id": "h2"}])), None).is_ok());
}

fn text_block(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "یک"}})
}

// --- twins install with the catalogue (UI primitives stage 5d, Task 3) -------

use karb_core::site::composition::install_twins;

/// A hero twin file at `version` (a version no other test uses): bodies of
/// one heading and one paragraph, one extra fixture.
fn twin_file(version: u32) -> Value {
    let body = json!({"id": "words", "type": "stack", "props": {}, "children": [
        {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 1}},
        {"id": "sub", "type": "paragraph", "variant": "lead", "props": {"text": "{{props.subtitle}}"}}]});
    json!({"type": "hero", "version": version, "variants": [
        {"id": "centered", "body": body}, {"id": "split", "body": body}, {"id": "plain", "body": body}],
        "fixtures": [{"title": "کلینیک نمونه"}]})
}

fn refused(twin: Value) -> String {
    install_twins(vec![twin]).unwrap_err().to_string()
}

#[test]
fn a_twin_keeps_its_blocks_variants_and_schema() {
    blocks();
    install_twins(vec![twin_file(7)]).unwrap();
    let p = piece("hero", 7).unwrap();
    let def = karb_core::site::blocks::block_def("hero").unwrap();
    assert_eq!(p.schema, def.schema);
    let ids: Vec<&str> = p.variants.iter().map(|v| v.id.as_str()).collect();
    assert_eq!(ids, ["centered", "split", "plain"]);
    for (v, b) in p.variants.iter().zip(def.variants) {
        assert_eq!((v.label.as_str(), v.hint.as_str()), (b.label, b.hint));
    }
    assert_eq!(p.label, def.label);
    assert_eq!(&p.fixtures[0], def.fixture());
    assert_eq!(p.fixtures.len(), 2);
    assert_eq!(p.region, Region::Page);
    assert!(p.slots.is_empty());
    install_twins(vec![twin_file(7)]).unwrap();
    assert_eq!(versions("hero").iter().filter(|v| **v == 7).count(), 1);
}

#[test]
fn a_bad_twin_stops_the_install() {
    blocks();
    let with = |f: &dyn Fn(&mut Value)| {
        let mut t = twin_file(8);
        f(&mut t);
        refused(t)
    };
    let e = with(&|t| t["variants"][0]["body"]["type"] = json!("nope"));
    assert!(
        e.contains("twin hero@8") && e.contains("/variants/0/body") && e.contains("block.unknown"),
        "{e}"
    );
    let e = with(&|t| t["version"] = json!(1));
    assert!(e.contains("twin hero@1"), "{e}");
    let e = with(&|t| t["type"] = json!("lib_x"));
    assert!(e.contains("twin lib_x@8"), "{e}");
    let e = with(&|t| t["type"] = json!("header"));
    assert!(e.contains("twin header@8"), "{e}");
    let e = with(&|t| t["variants"].as_array_mut().unwrap().swap(0, 1));
    assert!(e.contains("twin hero@8") && e.contains("variants"), "{e}");
    let e = with(&|t| {
        t["variants"].as_array_mut().unwrap().pop();
    });
    assert!(e.contains("twin hero@8") && e.contains("variants"), "{e}");
    let e = with(&|t| {
        t["variants"][1]["body"]["children"][0]["props"]["text"] = json!("{{props.nope}}")
    });
    assert!(
        e.contains("/variants/1/body/children/0/props/text composition.prop"),
        "{e}"
    );
    let e = with(&|t| {
        t["variants"][2]["body"] =
            json!({"id": "me", "type": "hero", "version": 8, "props": {"title": "x"}})
    });
    assert!(e.contains("/variants/2/body composition.cycle"), "{e}");
    assert!(piece("hero", 8).is_none());
}

#[test]
fn a_twin_is_checked_like_a_page() {
    blocks();
    let mut t = twin_file(9);
    t["variants"][0]["body"]["style"] = json!({"pad": "13px"});
    let e = refused(t);
    assert!(
        e.contains("twin hero@9") && e.contains("/variants/0/body"),
        "{e}"
    );
    let mut t = twin_file(9);
    t["variants"][0]["body"]["children"][0]["props"]["level"] = json!(9);
    let e = refused(t);
    assert!(e.contains("/variants/0/body/children/0/props/level"), "{e}");
    assert!(piece("hero", 9).is_none());
}

// --- paths: optional keys, list items behind $ref (stage 5d, Task 4) ---------

/// A piece of type `t` with a list prop `items` of `{title, href?}` whose
/// one item node is a heading with text `{{item.title}}` and href `{{item.href}}`.
fn linked_list(t: &str) -> PieceDef {
    let mut p = fixture("price_row", t);
    p.schema = json!({"type": "object", "additionalProperties": false, "properties": {
        "items": {"type": "array", "maxItems": 4, "items": {"type": "object", "properties": {
            "title": {"type": "string", "maxLength": 100},
            "href": {"type": "string", "pattern": "^(#|/|https?://|mailto:|tel:|sms:)"}}}}}});
    p.slots.clear();
    p.fixtures = vec![json!({"items": [{"title": "x"}]})];
    p.variants[0].body = node(json!({"id": "list", "type": "stack", "props": {},
        "bind": {"each": "{{props.items}}"}, "children": [
            {"id": "h", "type": "heading", "props": {"text": "{{item.title}}", "href": "{{item.href}}", "level": 3}}]}));
    p
}

#[test]
fn an_empty_optional_path_drops_the_key_not_the_node() {
    blocks();
    let t = "lib_t_optional_list";
    install(t_owner(), linked_list(t)).unwrap();
    let inst = node(json!({"id": "l1", "type": t, "version": 1,
        "props": {"items": [{"title": "بی‌پیوند"}, {"title": "با پیوند", "href": "/x"}, {"title": "تهی", "href": ""}]}}));
    let out = expand(&inst).unwrap();
    let hs = &out[0].children;
    assert_eq!(hs.len(), 3);
    assert_eq!(hs[0].props, json!({"text": "بی‌پیوند", "level": 3}));
    assert_eq!(
        hs[1].props,
        json!({"text": "با پیوند", "href": "/x", "level": 3})
    );
    assert_eq!(hs[2].props, json!({"text": "تهی", "level": 3}));
}

#[test]
fn an_empty_required_path_still_drops_the_node() {
    blocks();
    let t = "lib_t_required_list";
    install(t_owner(), linked_list(t)).unwrap();
    let inst = node(json!({"id": "l1", "type": t, "version": 1,
        "props": {"items": [{"href": "/x"}, {"title": "", "href": "/y"}, {"title": "یک"}]}}));
    let out = expand(&inst).unwrap();
    let ids: Vec<&str> = out[0].children.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["l1-h-3"]);
}

#[test]
fn an_item_path_follows_a_ref() {
    blocks();
    let cards = karb_core::site::blocks::block_def("cards").unwrap();
    assert!(cards.schema["properties"]["items"]["items"]["$ref"].is_string());
    let with_item = |field: &str| {
        let mut p = with_body(
            "lib_t_ref_cards",
            json!({"id": "g", "type": "grid", "props": {},
            "bind": {"each": "{{props.items}}"}, "children": [
                {"id": "h", "type": "heading", "props": {"text": format!("{{{{item.{field}}}}}"), "level": 3}}]}),
        );
        p.schema = cards.schema.clone();
        p.fixtures = vec![cards.fixture().clone()];
        check_body(&p)
    };
    let got = with_item("title");
    assert!(got.iter().all(|(_, c)| c != "repeat.field"), "{got:?}");
    let got = with_item("nope");
    assert!(
        has(&got, &format!("{B}/children/0/props/text"), "repeat.field"),
        "{got:?}"
    );
}
