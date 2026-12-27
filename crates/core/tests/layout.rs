//! Layout on the page (UI primitives stage 5b, #670): what a block type
//! holds and which style keys it takes are data on its entry
//! (`BlockDef.layout`); a container's style values are named steps, some of
//! which change by screen size.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    Accepts, BlockData, BlockDef, Entity, Layout, ModuleBlock, ModuleBuilder, Slot, Variant, json,
};
use karb_core::settings::Registry;
use karb_core::site::change::{ApplyRules, ChangeOp, apply, apply_tree, apply_with};
use karb_core::site::node::{
    LEAF_STYLE, SHARED_STYLE, Style, page_accepts, style_allowed, style_schema,
};
use karb_core::site::translatable::{apply_page, merge, page_fields, untranslatable_blocks};
use karb_core::site::{Catalogue, Page, PageDoc, all_blocks, builtin_blocks, install};
use karb_core::theme::scale::{Columns, Responsive};
use karb_core::translation::{FieldValue, Translation, source_hash};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

fn style(v: Value) -> Result<Style, serde_json::Error> {
    serde_json::from_value(v)
}

#[test]
fn responsive_values_name_steps_only() {
    assert!(style(json!({"columns": "3"})).is_ok());
    let s = style(json!({"columns": {"base": "1", "desktop": "3"}})).unwrap();
    assert_eq!(
        s.columns,
        Some(Responsive::By {
            base: Columns::One,
            tablet: None,
            desktop: Some(Columns::Three)
        })
    );
    for bad in [
        json!({"columns": 3}),
        json!({"columns": "7"}),
        json!({"pad": "13px"}),
        json!({"pad": {"base": "13px"}}),
        json!({"direction": {"phone": "row"}}),
        json!({"direction": {"base": "row", "wide": "row"}}),
    ] {
        assert!(style(bad.clone()).is_err(), "{bad} should be refused");
    }
    let r = Responsive::By {
        base: Columns::One,
        tablet: None,
        desktop: Some(Columns::Three),
    };
    assert_eq!(
        r.per_screen(),
        [("", Columns::One), ("desktop", Columns::Three)]
    );
    assert_eq!(
        Responsive::One(Columns::Two).per_screen(),
        [("", Columns::Two)]
    );
}

#[test]
fn every_block_is_a_leaf_until_the_primitives() {
    karb_module_blocks::install();
    for b in all_blocks().into_iter().filter(|b| b.group != "layout") {
        assert_eq!(b.layout.accepts, Accepts::Nothing, "{}", b.type_);
        assert!(b.layout.style.is_empty(), "{}", b.type_);
        let d = b.describe();
        assert!(d.get("accepts").is_none(), "{}", b.type_);
        assert!(d.get("style").is_none(), "{}", b.type_);
    }
}

struct M {
    id: &'static str,
    f: fn(&mut ModuleBuilder),
}

impl Module for M {
    fn manifest(&self) -> &'static str {
        Box::leak(
            format!(
                "id = \"{}\"\nversion = \"0.1.0\"\nlabel = \"x\"\nkernel = \">=0.1\"\n",
                self.id
            )
            .into_boxed_str(),
        )
    }
    fn register(&self, m: &mut ModuleBuilder) {
        (self.f)(m)
    }
}

async fn boot(modules: Vec<Box<dyn Module>>) -> anyhow::Result<ModuleRegistry> {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path()).await.unwrap();
    let mut commands = Commands::new(Arc::new(RolePolicy));
    ModuleRegistry::build(
        modules,
        pool,
        &mut Registry::new(),
        &mut commands,
        &Capabilities::default(),
        Arc::new(karb_core::clock::SystemClock),
        Arc::new(karb_core::ids::UuidV7),
        karb_core::events::Bus::new(),
    )
    .await
}

const PLAIN: &[Variant] = &[Variant {
    id: "plain",
    label: "ساده",
    hint: "متن ساده.",
    description: "Plain.",
    template: "lc1/box.html",
    deprecated: false,
}];

#[tokio::test]
async fn a_module_container_is_refused() {
    let m = M {
        id: "lc1",
        f: |m| {
            m.block(ModuleBlock {
                def: BlockDef {
                    type_: "lc1_box",
                    label: "کادر",
                    hint: "یک کادر.",
                    icon: "squares",
                    group: "lc1",
                    description: "A box.",
                    schema: json!({"type": "object", "additionalProperties": false}),
                    variants: PLAIN,
                    slot: Slot::Page,
                    version: 1,
                    data: BlockData::NONE,
                    layout: Layout {
                        accepts: Accepts::PageBlocks,
                        style: &[],
                    },
                },
                group_label: "کادرها",
                fixture: json!({}),
            });
            m.templates(&[("lc1/box.html", "<div></div>")]);
        },
    };
    let e = match boot(vec![Box::new(m)]).await {
        Ok(_) => panic!("boot should fail"),
        Err(e) => e.to_string(),
    };
    assert!(e.contains("a module block is a leaf"), "{e}");
}

/// The installed `text` entry, as a declaration with `style` as its own keys.
fn text_with(style: &'static [&'static str]) -> Catalogue {
    karb_module_blocks::install();
    let b = builtin_blocks()
        .into_iter()
        .find(|b| b.type_ == "text")
        .unwrap();
    let def = BlockDef {
        type_: "text",
        label: b.label,
        hint: b.hint,
        icon: b.icon,
        group: b.group,
        description: b.description,
        schema: b.schema.clone(),
        variants: b.variants,
        slot: b.slot,
        version: b.version,
        data: b.data,
        layout: Layout {
            accepts: Accepts::PageBlocks,
            style,
        },
    };
    Catalogue {
        groups: karb_module_blocks::GROUPS.to_vec(),
        blocks: vec![ModuleBlock {
            fixture: b.fixture().clone(),
            def,
            group_label: "",
        }],
        twins: vec![],
    }
}

#[test]
fn a_layout_style_key_must_be_known() {
    for (keys, why) in [
        (&["blur"][..], "blur"),
        (&["width"][..], "width"),
        (&["gap", "gap"][..], "gap"),
    ] {
        let keys: &'static [&'static str] = Box::leak(keys.to_vec().into_boxed_slice());
        let e = install(text_with(keys)).unwrap_err().to_string();
        assert!(e.contains("base block text") && e.contains(why), "{e}");
    }
}

#[test]
fn a_leaf_may_declare_only_look_keys() {
    let why = "a leaf declares only look keys, a container none that is a leaf's alone";
    // A key of leaves alone (`size`): a container may not take it.
    let e = install(text_with(&["size"])).unwrap_err().to_string();
    assert!(e.contains("base block text") && e.contains(why), "{e}");
    let e = install(text_with(&["gap", "size"]))
        .unwrap_err()
        .to_string();
    assert!(e.contains(why), "{e}");
    // A leaf may not take a container's key.
    // A key of containers alone (`gap`, `pad`): a leaf may not take it.
    for keys in [&["gap"][..], &["size", "pad"][..]] {
        let keys: &'static [&'static str] = Box::leak(keys.to_vec().into_boxed_slice());
        let mut c = text_with(keys);
        c.blocks[0].def.layout.accepts = Accepts::Nothing;
        let e = install(c).unwrap_err().to_string();
        assert!(e.contains("base block text") && e.contains(why), "{e}");
    }
    // A key of both (`surface`): a container and a leaf take it. The keys
    // pass; what refuses these two is only that `text` is already held.
    for accepts in [Accepts::PageBlocks, Accepts::Nothing] {
        let mut c = text_with(&["surface"]);
        c.blocks[0].def.layout.accepts = accepts;
        let e = install(c).unwrap_err().to_string();
        assert!(!e.contains(why) && !e.contains("style key"), "{e}");
    }
    assert_eq!(LEAF_STYLE, ["size", "text_fill", "surface"]);
    assert_eq!(SHARED_STYLE, ["surface"]);
}

#[test]
fn a_container_may_not_declare_a_motion_key_as_its_own() {
    for k in ["enter", "hover", "scroll"] {
        let keys: &'static [&'static str] = Box::leak(vec![k].into_boxed_slice());
        let e = install(text_with(keys)).unwrap_err().to_string();
        assert!(
            e.contains(&format!(
                "base block text: style key {k} is unknown, a section's own or named twice"
            )),
            "{e}"
        );
    }
    for name in ["block", "motion"] {
        let mut c = text_with(&[]);
        c.blocks[0].def.type_ = name;
        let e = install(c).unwrap_err().to_string();
        assert!(e.contains("the name is a style kind"), "{e}");
    }
}

#[test]
fn the_primitives_declare_their_layout() {
    karb_module_blocks::install();
    let def = |t: &str| {
        builtin_blocks()
            .into_iter()
            .find(|b| b.type_ == t)
            .unwrap_or_else(|| panic!("{t} is in the catalogue"))
    };
    for (t, own) in [
        (
            "stack",
            &[
                "direction",
                "gap",
                "align",
                "justify",
                "sequence",
                "connector",
            ][..],
        ),
        (
            "grid",
            &[
                "columns",
                "tracks",
                "gap",
                "align",
                "flow",
                "sequence",
                "connector",
            ][..],
        ),
        (
            "box",
            &[
                "surface", "pad", "radius", "height", "scrim", "shadow", "gap", "align", "justify",
                "sequence",
            ][..],
        ),
    ] {
        let b = def(t);
        assert_eq!(b.group, "layout", "{t}");
        assert_eq!(b.layout.accepts, Accepts::PageBlocks, "{t}");
        assert_eq!(b.layout.style, own, "{t}");
    }
    for (t, own) in [
        ("heading", &["size", "text_fill"][..]),
        ("button", &["size"][..]),
        ("paragraph", &["size"][..]),
        ("icon", &["size"][..]),
        ("divider", &[][..]),
        ("badge", &["size", "surface"][..]),
    ] {
        let b = def(t);
        assert_eq!(b.group, "layout", "{t}");
        assert_eq!(b.layout.accepts, Accepts::Nothing, "{t}");
        assert_eq!(b.layout.style, own, "{t}");
        assert!(b.describe().get("accepts").is_none(), "{t}");
    }
    let d = def("stack").describe();
    assert_eq!(d["accepts"], json!("page"));
    assert_eq!(
        d["style"],
        json!([
            "direction",
            "gap",
            "align",
            "justify",
            "sequence",
            "connector"
        ])
    );
}

// --- nesting at any depth in today's stored shape (Task 3) -------------------

fn page_of(blocks: Value) -> Value {
    json!({"slug": "x", "title": "x", "published": true,
           "doc": {"sections": [{"blocks": blocks}]}})
}

fn text(id: &str) -> Value {
    json!({"id": id, "type": "text", "props": {"markdown": "سلام"}})
}

fn heading(id: &str) -> Value {
    json!({"id": id, "type": "heading", "props": {"text": "تیتر", "level": 2}})
}

fn node(id: &str, type_: &str, children: Vec<Value>) -> Value {
    json!({"id": id, "type": type_, "props": {}, "children": children})
}

fn checks(page: &Value) -> Vec<(String, String)> {
    karb_module_blocks::install();
    Page::check(page)
}

fn has(page: &Value, ptr: &str, code: &str) -> bool {
    checks(page).contains(&(ptr.to_owned(), code.to_owned()))
}

/// Every object in `v`, at any depth, that has key `k`.
fn any_key(v: &Value, k: &str) -> bool {
    match v {
        Value::Object(o) => o.contains_key(k) || o.values().any(|x| any_key(x, k)),
        Value::Array(a) => a.iter().any(|x| any_key(x, k)),
        _ => false,
    }
}

#[test]
fn a_block_may_hold_children_and_round_trips() {
    karb_module_blocks::install();
    let image = json!({"id": "i1", "type": "image",
        "props": {"image_src": "/static/samples/room.svg", "image_alt": "اتاق"}});
    let stack = node(
        "s1",
        "stack",
        vec![heading("h1"), node("g1", "grid", vec![text("t1"), image])],
    );
    let doc_v = json!({"sections": [{"blocks": [stack]}]});
    let doc: PageDoc = serde_json::from_value(doc_v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), doc_v);
    let tree = doc.to_node();
    let depth = tree.walk().map(|(p, _)| p.len() + 1).max().unwrap();
    assert_eq!(depth, 5);
    assert_eq!(PageDoc::from_node(&tree).unwrap(), doc);
    let out = serde_json::to_value(&doc).unwrap();
    let s1 = &out["sections"][0]["blocks"][0];
    assert_eq!(s1["children"].as_array().unwrap().len(), 2);
    assert!(s1["children"][0].get("children").is_none());
    assert!(s1["children"][1]["children"][0].get("children").is_none());
    assert!(Page::check(&page_of(json!([s1.clone()]))).is_empty());
}

fn pack_pages() -> Vec<(String, Value)> {
    // Today's pack files, frozen before the packs moved to version 2 (stage
    // 5d-2): the stored pages this test means.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../server/tests/fixtures/packs-before-stage5");
    let mut dirs: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    dirs.sort();
    let mut out = vec![];
    for d in dirs {
        let pack: Value =
            serde_json::from_str(&std::fs::read_to_string(d.join("pack.json")).unwrap()).unwrap();
        let name = d.file_name().unwrap().to_string_lossy().into_owned();
        for page in pack["pages"].as_array().unwrap() {
            out.push((name.clone(), page.clone()));
        }
    }
    out
}

#[test]
fn a_page_without_children_is_stored_as_before() {
    karb_module_blocks::install();
    let pages = pack_pages();
    assert!(pages.len() > 20);
    for (pack, page) in &pages {
        let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
        let back = PageDoc::from_node(&doc.to_node()).unwrap();
        let back = serde_json::to_value(back).unwrap();
        assert_eq!(back, page["doc"], "{pack}/{}", page["slug"]);
        assert!(!any_key(&back, "children"), "{pack}/{}", page["slug"]);
    }
}

/// A chain of `n` stacks inside the section, ending in a text.
fn chain(n: usize) -> Value {
    (0..n).rev().fold(text("t0"), |inner, i| {
        node(&format!("s{i}"), "stack", vec![inner])
    })
}

#[test]
fn limits_count_nested_nodes() {
    // Root, section, five stacks and a text: depth 8, the limit.
    let ok = page_of(json!([chain(5)]));
    assert_eq!(checks(&ok), []);
    assert!(has(&page_of(json!([chain(6)])), "/doc", "node.depth"));
    let wide: Vec<Value> = (0..49).map(|i| text(&format!("t{i}"))).collect();
    let wide = page_of(json!([node("g0", "grid", wide)]));
    assert!(has(&wide, "/doc", "node.children"));
    // 9 grids of 44 texts: 1 + 1 + 9 + 396 = 407 nodes, each grid under 48.
    let grids: Vec<Value> = (0..9)
        .map(|g| {
            let kids = (0..44).map(|i| text(&format!("t{g}-{i}"))).collect();
            node(&format!("g{g}"), "grid", kids)
        })
        .collect();
    let many = page_of(json!(grids));
    assert!(has(&many, "/doc", "node.count"));
    assert!(!has(&many, "/doc", "node.children"));
}

#[tokio::test]
async fn a_container_accepts_only_what_it_declares() {
    karb_module_blocks::install();
    boot(vec![Box::new(M {
        id: "lc2",
        f: |m| {
            m.block(ModuleBlock {
                def: BlockDef {
                    type_: "lc2_note",
                    label: "یادداشت",
                    hint: "یک یادداشت.",
                    icon: "article",
                    group: "lc2",
                    description: "A note.",
                    schema: json!({"type": "object", "additionalProperties": false}),
                    variants: PLAIN2,
                    slot: Slot::Page,
                    version: 1,
                    data: BlockData::NONE,
                    layout: Layout::LEAF,
                },
                group_label: "یادداشت‌ها",
                fixture: json!({}),
            });
            m.templates(&[("lc2/note.html", "<p></p>")]);
        },
    })])
    .await
    .unwrap();
    for (parent, child) in [
        ("stack", "text"),
        ("grid", "form"),
        ("box", "stack"),
        ("stack", "lc2_note"),
    ] {
        assert!(page_accepts(parent, child), "{parent} takes {child}");
    }
    for (parent, child) in [
        ("stack", "section"),
        ("stack", "header"),
        ("stack", "page"),
        ("text", "text"),
        ("heading", "text"),
    ] {
        assert!(!page_accepts(parent, child), "{parent} refuses {child}");
    }
}

const PLAIN2: &[Variant] = &[Variant {
    id: "plain",
    label: "ساده",
    hint: "متن ساده.",
    description: "Plain.",
    template: "lc2/note.html",
    deprecated: false,
}];

#[test]
fn a_leaf_holds_no_children() {
    let mut t = text("t1");
    t["children"] = json!([heading("h1")]);
    let page = page_of(json!([t]));
    assert!(has(
        &page,
        "/doc/sections/0/blocks/0/children/0",
        "node.parent"
    ));
    let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
    let e = PageDoc::from_node(&doc.to_node()).unwrap_err();
    assert_eq!(e.codes.into_values().collect::<Vec<_>>(), ["node.parent"]);
}

#[test]
fn ids_are_unique_across_every_depth() {
    let page = page_of(json!([text("a1"), node("b1", "box", vec![heading("a1")])]));
    assert!(has(
        &page,
        "/doc/sections/0/blocks/1/children/0/id",
        "block.duplicate_id"
    ));
}

#[test]
fn a_malformed_child_is_skipped_alone() {
    karb_module_blocks::install();
    let page = page_of(json!([node(
        "s1",
        "stack",
        vec![json!({"id": "x"}), text("t1")]
    )]));
    let p = Page::lenient(&page).unwrap();
    let s1 = &p.doc.sections[0].blocks[0];
    assert_eq!(s1.id, "s1");
    let kids: Vec<&str> = s1.children.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(kids, ["t1"]);
}

#[test]
fn nested_nodes_translate_by_id() {
    karb_module_blocks::install();
    let mut page = page_of(json!([node(
        "g1",
        "grid",
        vec![node("x1", "box", vec![heading("h1")])]
    )]));
    let base = page_fields(&page);
    assert!(
        base.iter()
            .any(|(p, t)| p == "block:h1/text" && t == "تیتر")
    );
    let fields: BTreeMap<String, FieldValue> = [(
        "block:h1/text".to_owned(),
        FieldValue {
            text: "Heading".to_owned(),
            source_hash: source_hash("تیتر"),
        },
    )]
    .into();
    let tr = Translation {
        fields,
        published: true,
    };
    apply_page(&mut page, &merge(&base, &tr));
    let h = &page["doc"]["sections"][0]["blocks"][0]["children"][0]["children"][0];
    assert_eq!(h["props"]["text"], "Heading");
}

#[test]
fn a_container_does_not_block_a_translation() {
    karb_module_blocks::install();
    let page = page_of(json!([
        node("s1", "stack", vec![heading("h1")]),
        node("g1", "grid", vec![heading("h2")]),
        node("b1", "box", vec![heading("h3")]),
        json!({"id": "d1", "type": "divider", "props": {}}),
    ]));
    assert_eq!(untranslatable_blocks(&page), Vec::<String>::new());
}

#[test]
fn binds_and_ons_are_checked_at_any_depth() {
    // A heading cannot bind or carry `on`; the checks see it inside a box.
    let mut h = heading("h1");
    h["bind"] = json!({"from": "site.posts"});
    h["on"] = json!({"run": "lead.create"});
    let page = page_of(json!([node(
        "b1",
        "box",
        vec![node("s1", "stack", vec![h])]
    )]));
    let at = "/doc/sections/0/blocks/0/children/0/children/0";
    assert!(has(&page, &format!("{at}/bind"), "node.bind"));
    assert!(has(&page, &format!("{at}/on"), "node.on"));
}

// --- style per type and the layout rules (Task 4) ----------------------------

#[test]
fn style_keys_follow_the_type() {
    karb_module_blocks::install();
    for (t, k) in [
        ("stack", "direction"),
        ("grid", "columns"),
        ("box", "scrim"),
        ("box", "surface"),
        ("stack", "space_after"),
    ] {
        assert!(style_allowed(t, k), "{t} takes {k}");
    }
    for (t, k) in [
        ("text", "direction"),
        ("stack", "columns"),
        ("section", "columns"),
        ("heading", "gap"),
    ] {
        assert!(!style_allowed(t, k), "{t} refuses {k}");
    }
    let page = page_of(json!([node("g1", "grid", vec![]), text("t1")]));
    let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
    let root = doc.to_node();
    let style = |id: &str, v: Value| ChangeOp::Style {
        id: id.into(),
        style: v,
    };
    let run = |op: ChangeOp| apply_tree(&root, &[op], &page_accepts, &style_allowed);
    let ok = run(style("g1", json!({"columns": "3"}))).unwrap();
    let g = ok.find("g1").unwrap().1;
    assert_eq!(
        serde_json::to_value(g.style).unwrap(),
        json!({"columns": "3"})
    );
    let code = |e: karb_core::command::FieldErrors| e.codes.into_values().collect::<Vec<_>>();
    assert_eq!(
        code(run(style("t1", json!({"columns": "3"}))).unwrap_err()),
        ["style.not_allowed"]
    );
    assert_eq!(
        code(run(style("g1", json!({"blur": "m"}))).unwrap_err()),
        ["style.unknown"]
    );
}

const SECTION_FORM: &str = r#"{"additionalProperties": false, "properties": {"gap": {"enum": ["0", "2xs", "xs", "s", "m", "l", "xl", "2xl", "3xl", null], "type": ["string", "null"], "x-label": "فاصلهٔ میان بلوک‌ها", "x-labels": ["صفر", "بسیار بسیار کم", "بسیار کم", "کم", "معمولی", "زیاد", "بسیار زیاد", "بسیار بسیار زیاد", "بیشترین", "پیش‌فرض"]}, "hide_below": {"enum": ["small", "tablet", "desktop", null], "type": ["string", "null"], "x-label": "پنهان در صفحه‌های کوچک‌تر از", "x-labels": ["گوشی کوچک", "تبلت", "رایانه", "پیش‌فرض"]}, "hide_from": {"enum": ["small", "tablet", "desktop", null], "type": ["string", "null"], "x-label": "پنهان از این اندازه به بالا", "x-labels": ["گوشی کوچک", "تبلت", "رایانه", "پیش‌فرض"]}, "space_block": {"enum": ["tight", "normal", "loose", null], "type": ["string", "null"], "x-label": "فاصلهٔ بالا و پایین", "x-labels": ["کم", "معمولی", "زیاد", "پیش‌فرض"]}, "surface": {"enum": ["light", "muted", "brand", "inverse", "tone-1", "tone-2", "tone-3", "tone-4", "tone-5", "tone-6", "blend-1", "blend-2", "blend-3", null], "type": ["string", "null"], "x-label": "رنگ زمینه", "x-labels": ["روشن", "ملایم", "رنگ برند", "معکوس", "رنگ ۱", "رنگ ۲", "رنگ ۳", "رنگ ۴", "رنگ ۵", "رنگ ۶", "آمیزهٔ ۱", "آمیزهٔ ۲", "آمیزهٔ ۳", "پیش‌فرض"]}, "width": {"enum": ["narrow", "full", null], "type": ["string", "null"], "x-label": "پهنای محتوا", "x-labels": ["باریک، برای خواندن", "تمام پهنا، لبه تا لبه", "پیش‌فرض"]}}, "type": "object", "x-order": ["surface", "space_block", "gap", "width", "hide_below", "hide_from"]}"#;
const BLOCK_FORM: &str = r#"{"additionalProperties": false, "properties": {"hide_below": {"enum": ["small", "tablet", "desktop", null], "type": ["string", "null"], "x-label": "پنهان در صفحه‌های کوچک‌تر از", "x-labels": ["گوشی کوچک", "تبلت", "رایانه", "پیش‌فرض"]}, "hide_from": {"enum": ["small", "tablet", "desktop", null], "type": ["string", "null"], "x-label": "پنهان از این اندازه به بالا", "x-labels": ["گوشی کوچک", "تبلت", "رایانه", "پیش‌فرض"]}, "space_after": {"enum": ["0", "2xs", "xs", "s", "m", "l", "xl", "2xl", "3xl", null], "type": ["string", "null"], "x-label": "فاصلهٔ پس از بلوک", "x-labels": ["صفر", "بسیار بسیار کم", "بسیار کم", "کم", "معمولی", "زیاد", "بسیار زیاد", "بسیار بسیار زیاد", "بیشترین", "پیش‌فرض"]}}, "type": "object", "x-order": ["space_after", "hide_below", "hide_from"]}"#;

#[test]
fn the_section_and_block_style_forms_are_unchanged() {
    karb_module_blocks::install();
    let s = style_schema();
    let lit = |t: &str| serde_json::from_str::<Value>(t).unwrap();
    // The section form of stage 5b, plus `hold` (a held scene), last.
    let mut section = lit(SECTION_FORM);
    section["properties"]["hold"] = json!({"enum": ["short", "long", null], "type": ["string", "null"],
        "x-label": "ماندن صحنه در دید", "x-labels": ["یک صفحه", "دو صفحه", "پیش‌فرض"]});
    section["x-order"]
        .as_array_mut()
        .unwrap()
        .push(json!("hold"));
    assert_eq!(s["section"], section);
    assert_eq!(s["block"], lit(BLOCK_FORM));
    for (t, own) in [
        (
            "stack",
            &[
                "direction",
                "gap",
                "align",
                "justify",
                "sequence",
                "connector",
            ][..],
        ),
        (
            "grid",
            &[
                "columns",
                "tracks",
                "gap",
                "align",
                "flow",
                "sequence",
                "connector",
            ][..],
        ),
        (
            "box",
            &[
                "surface", "pad", "radius", "height", "scrim", "shadow", "gap", "align", "justify",
                "sequence",
            ][..],
        ),
    ] {
        let mut order = vec!["space_after", "hide_below", "hide_from"];
        order.extend(own);
        assert_eq!(s[t]["x-order"], json!(order), "{t}");
        assert_eq!(s[t]["additionalProperties"], json!(false), "{t}");
    }
    let cols = &s["grid"]["properties"]["columns"];
    let arms = cols["anyOf"].as_array().expect("columns is an anyOf");
    assert_eq!(arms.len(), 2);
    assert_eq!(arms[0]["enum"], json!(["1", "2", "3", "4", "5", "6", null]));
    assert_eq!(arms[1]["type"], json!("object"));
    assert_eq!(arms[1]["required"], json!(["base"]));
    assert_eq!(arms[1]["additionalProperties"], json!(false));
    let by: Vec<&String> = arms[1]["properties"].as_object().unwrap().keys().collect();
    assert_eq!(by, ["base", "desktop", "tablet"]);
    assert_eq!(cols["x-label"], json!("شمار ستون‌ها"));
    // A text leaf's form is a block's keys and its size (#670 package 1).
    for t in ["heading", "paragraph", "button"] {
        let mut order = vec!["space_after", "hide_below", "hide_from", "size"];
        // Only a heading's letters can be filled with a blend.
        if t == "heading" {
            order.push("text_fill");
        }
        assert_eq!(s[t]["x-order"], json!(order), "{t}");
        let size = &s[t]["properties"]["size"];
        assert_eq!(
            size["enum"],
            json!(["sm", "md", "lg", "xl", "2xl", "display", null]),
            "{t}"
        );
        assert_eq!(size["x-label"], json!("اندازهٔ نوشته"), "{t}");
    }
    for t in ["divider", "text"] {
        assert!(s.get(t).is_none(), "{t} has no form of its own");
    }
}

fn boxed(props: Value, style: Value) -> Value {
    let mut b = node("b1", "box", vec![text("t1")]);
    b["props"] = props;
    if !style.is_null() {
        b["style"] = style;
    }
    page_of(json!([b]))
}

#[test]
fn a_backdrop_needs_inverse_and_a_scrim() {
    let at = "/doc/sections/0/blocks/0";
    let room = json!({"backdrop": "/static/samples/room.svg"});
    let bare = boxed(room.clone(), Value::Null);
    assert!(has(&bare, &format!("{at}/style/surface"), "style.value"));
    assert!(has(&bare, &format!("{at}/style/scrim"), "style.value"));
    let good = boxed(room, json!({"surface": "inverse", "scrim": "strong"}));
    assert_eq!(checks(&good), []);
    let muted = boxed(
        json!({"backdrop": "/static/samples/room.svg"}),
        json!({"surface": "muted", "scrim": "strong"}),
    );
    assert!(has(&muted, &format!("{at}/style/surface"), "style.value"));
    let foreign = boxed(
        json!({"backdrop": "https://example.com/a.jpg"}),
        json!({"surface": "inverse", "scrim": "strong"}),
    );
    assert!(has(&foreign, &format!("{at}/props/backdrop"), "pattern"));
}

#[test]
fn tracks_and_columns_do_not_mix() {
    let mut g = node("g1", "grid", vec![text("t1")]);
    g["style"] = json!({"tracks": "start_wide", "columns": "2"});
    let page = page_of(json!([g.clone()]));
    assert!(has(
        &page,
        "/doc/sections/0/blocks/0/style/tracks",
        "style.value"
    ));
    g["style"] = json!({"tracks": "start_wide"});
    assert_eq!(checks(&page_of(json!([g]))), []);
}

#[test]
fn enter_and_scroll_do_not_mix() {
    let mut t = text("t1");
    t["style"] = json!({"enter": "rise", "scroll": "drift"});
    let page = page_of(json!([t.clone()]));
    assert!(has(
        &page,
        "/doc/sections/0/blocks/0/style/scroll",
        "style.value"
    ));
    for one in [json!({"scroll": "drift"}), json!({"enter": "rise"})] {
        t["style"] = one;
        assert_eq!(checks(&page_of(json!([t.clone()]))), []);
    }
}

#[test]
fn a_held_section_holds_one_block_with_at_least_two_entering_blocks() {
    let held = |blocks: Value| {
        json!({"slug": "x", "title": "x", "published": true,
               "doc": {"sections": [{"hold": "short", "blocks": blocks}]}})
    };
    let entering = |id: &str| {
        let mut t = text(id);
        t["style"] = json!({"enter": "rise"});
        t
    };
    let scene = |kids: Vec<Value>| node("scene", "box", kids);
    // Two blocks that both stay would lie on each other; none would be an empty stretch.
    for blocks in [
        json!([scene(vec![entering("a"), entering("b")]), text("t2")]),
        json!([]),
    ] {
        assert!(has(&held(blocks), "/doc/sections/0/hold", "style.value"));
    }
    // With fewer than two entering blocks nothing would play: an empty stretch of scrolling.
    for kids in [vec![text("t1")], vec![entering("a"), text("t2")]] {
        assert!(has(
            &held(json!([scene(kids)])),
            "/doc/sections/0/hold",
            "style.value"
        ));
    }
    // Two, at any depth, are enough.
    let nested = node("inner", "stack", vec![entering("b")]);
    assert_eq!(
        checks(&held(json!([scene(vec![entering("a"), nested])]))),
        []
    );
    // A section that is not held may hold any number.
    assert_eq!(checks(&page_of(json!([text("t1"), text("t2")]))), []);
}

#[test]
fn a_base_alone_is_refused() {
    let mut g = node("g1", "grid", vec![text("t1")]);
    g["style"] = json!({"columns": {"base": "2"}});
    let page = page_of(json!([g.clone()]));
    assert!(has(
        &page,
        "/doc/sections/0/blocks/0/style/columns",
        "style.value"
    ));
    g["style"] = json!({"columns": {"base": "1", "tablet": "2"}});
    assert_eq!(checks(&page_of(json!([g]))), []);
}

// ---- the switch (UI primitives stage 5b-2) ----

#[test]
fn the_layout_switch_gates_new_containers_only() {
    karb_module_blocks::install();
    let stored = json!({"slug": "p", "title": "t", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
        {"id": "s1", "type": "stack", "props": {}, "children": [
            {"id": "h1", "type": "heading", "props": {"text": "تیتر"}}]}
    ]}]}});
    let p: Page = serde_json::from_value(stored).unwrap();
    let ops = |v: Value| -> Vec<ChangeOp> { serde_json::from_value(v).unwrap() };
    let refused = |v: Value| -> Vec<(String, String)> {
        apply(&p, &ops(v), None)
            .unwrap_err()
            .codes
            .into_iter()
            .collect()
    };
    let one = |ptr: &str| vec![(ptr.to_owned(), "layout.off".to_owned())];
    assert_eq!(
        refused(json!([{"op": "add", "parent": "section-1", "after": "t1",
                        "node": {"id": "s2", "type": "stack", "props": {}}}])),
        one("/ops/0/node/type")
    );
    assert_eq!(
        refused(json!([{"op": "add", "parent": "page", "after": "section-1",
                        "node": {"id": "x", "type": "section", "props": {}, "children": [
                            {"id": "g1", "type": "grid", "props": {}}]}}])),
        one("/ops/0/node/children/0/type")
    );
    let wrap =
        json!([{"op": "wrap", "ids": ["t1"], "node": {"id": "b1", "type": "box", "props": {}}}]);
    assert_eq!(refused(wrap.clone()), one("/ops/0"));
    assert!(apply_with(&p, &ops(wrap), None, ApplyRules { layout: true }).is_ok());
    for allowed in [
        json!([{"op": "add", "parent": "section-1", "after": "t1",
                "node": {"id": "h2", "type": "heading", "props": {"text": "دو"}}}]),
        json!([{"op": "add", "parent": "s1", "after": "h1",
                "node": {"id": "b2", "type": "button", "props": {"label": "برو", "href": "/x"}}}]),
        json!([{"op": "add", "parent": "section-1", "node": {"id": "d1", "type": "divider", "props": {}}}]),
        json!([{"op": "set", "id": "h1", "props": {"text": "نو"}}]),
        json!([{"op": "style", "id": "s1", "style": {"direction": "row"}}]),
        json!([{"op": "variant", "id": "s1", "variant": null}]),
        json!([{"op": "move", "id": "t1", "parent": "s1", "after": "h1"}]),
        json!([{"op": "unwrap", "id": "s1"}]),
        json!([{"op": "remove", "id": "s1"}]),
    ] {
        let r = apply(&p, &ops(allowed.clone()), None);
        assert!(r.is_ok(), "{allowed}: {:?}", r.err());
    }
}

// --- pieces (UI primitives stage 5c, #670) -----------------------------------

#[test]
fn a_version_round_trips_and_is_absent_by_default() {
    karb_module_blocks::install();
    let b = json!({"id": "pr1", "type": "text", "version": 3, "props": {"markdown": "x"}});
    let doc_v = json!({"sections": [{"blocks": [b]}]});
    let doc: PageDoc = serde_json::from_value(doc_v.clone()).unwrap();
    assert_eq!(doc.sections[0].blocks[0].version, Some(3));
    assert_eq!(serde_json::to_value(&doc).unwrap(), doc_v);
    let tree = doc.to_node();
    assert_eq!(tree.find("pr1").unwrap().1.version, Some(3));
    let back = PageDoc::from_node(&tree).unwrap();
    assert_eq!(serde_json::to_value(back).unwrap(), doc_v);
    for (pack, page) in pack_pages() {
        let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
        let back = serde_json::to_value(PageDoc::from_node(&doc.to_node()).unwrap()).unwrap();
        assert!(!any_key(&back, "version"), "{pack}/{}", page["slug"]);
    }
}

#[test]
fn the_layout_switch_gates_new_pieces_only() {
    karb_module_blocks::install();
    let t = "lib_t_switch_row";
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/pieces/price_row.json");
    let mut p: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    p["type"] = json!(t);
    let owner = karb_core::site::composition::PieceOwner::Module("t".into());
    karb_core::site::composition::install(owner, serde_json::from_value(p).unwrap()).unwrap();
    let inst = json!({"id": "pr1", "type": t, "version": 1, "props": {"title": "x"}});
    let ops = |v: Value| -> Vec<ChangeOp> { serde_json::from_value(v).unwrap() };
    let empty: Page = serde_json::from_value(page_of(json!([text("t1")]))).unwrap();
    let add =
        ops(json!([{"op": "add", "parent": "section-1", "after": "t1", "node": inst.clone()}]));
    let e = apply(&empty, &add, None).unwrap_err();
    let got: Vec<(String, String)> = e.codes.into_iter().collect();
    assert_eq!(
        got,
        [("/ops/0/node/type".to_owned(), "layout.off".to_owned())]
    );
    let stored: Page = serde_json::from_value(page_of(json!([text("t1"), inst]))).unwrap();
    for op in [
        json!({"op": "pin", "id": "pr1", "version": 1}),
        json!({"op": "set", "id": "pr1", "props": {"title": "y"}}),
        json!({"op": "style", "id": "pr1", "style": {"space_after": "l"}}),
        json!({"op": "move", "id": "pr1", "parent": "section-1", "after": null}),
        json!({"op": "detach", "id": "pr1"}),
        json!({"op": "remove", "id": "pr1"}),
    ] {
        let r = apply(&stored, &ops(json!([op.clone()])), None);
        assert!(r.is_ok(), "{op}: {:?}", r.err().map(|e| e.codes));
    }
}

// --- twins (UI primitives stage 5d, #670) -------------------------------------

/// The `hero` twin (version 2): the blocks crate installs it with the
/// base catalogue (UI primitives stage 5d).
fn hero_twin() {
    karb_module_blocks::install();
    assert!(karb_core::site::composition::piece("hero", 2).is_some());
}

#[test]
fn the_layout_switch_gates_new_twins_only() {
    hero_twin();
    let stored = json!({"slug": "p", "title": "t", "published": true, "doc": {"sections": [{"blocks": [
        {"id": "t1", "type": "text", "props": {"markdown": "یک"}},
        {"id": "h1", "type": "hero", "version": 2, "props": {"title": "سلام"}}
    ]}]}});
    let p: Page = serde_json::from_value(stored).unwrap();
    let ops = |v: Value| -> Vec<ChangeOp> { serde_json::from_value(v).unwrap() };
    assert!(
        apply(
            &p,
            &ops(json!([{"op": "add", "parent": "section-1", "after": "t1",
            "node": {"id": "h2", "type": "hero", "props": {"title": "دو"}}}])),
            None
        )
        .is_ok()
    );
    let e = apply(
        &p,
        &ops(json!([{"op": "add", "parent": "section-1", "after": "t1",
            "node": {"id": "h2", "type": "hero", "version": 2, "props": {"title": "دو"}}}])),
        None,
    )
    .unwrap_err();
    assert_eq!(
        e.codes.get("/ops/0/node/type").map(String::as_str),
        Some("layout.off")
    );
    for allowed in [
        json!([{"op": "set", "id": "h1", "props": {"title": "نو"}}]),
        json!([{"op": "style", "id": "h1", "style": {"space_after": "l"}}]),
        json!([{"op": "move", "id": "h1", "parent": "section-1", "after": null}]),
        json!([{"op": "remove", "id": "h1"}]),
        json!([{"op": "detach", "id": "h1"}]),
        json!([{"op": "pin", "id": "h1", "version": 1}]),
    ] {
        let r = apply(&p, &ops(allowed.clone()), None);
        assert!(r.is_ok(), "{allowed}: {:?}", r.err());
    }
}
