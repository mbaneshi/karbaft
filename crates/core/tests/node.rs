//! Node: one envelope for anything visible (UI primitives stage 2a, #670;
//! `docs/superpowers/plans/2026-12-20-ui-primitives-stage2-node-change.md`).

use karb_core::entity::Entity;
use karb_core::site::node::{
    self, Limits, MAX_CHILDREN, Node, PAGE, PAGE_LIMITS, ROOT_ID, SECTION, Style, check_limits,
    check_limits_with, doc_blocks, fill_section_ids, page_accepts, section_ids,
};
use karb_core::site::translatable::page_fields;
use karb_core::site::{Band, Block, Page, PageDoc, Section, Spacing, Surface};
use karb_core::theme::scale::{Screen, SpaceStep, WidthStep};
use serde_json::{Value, json};
use std::path::Path;

fn block(id: &str, type_: &str) -> Block {
    Block {
        id: id.into(),
        type_: type_.into(),
        variant: None,
        props: json!({}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children: vec![],
    }
}

fn two_level() -> PageDoc {
    let mut first = Section::of(vec![block("h1", "hero")]);
    first.band = Some(Surface::Band(Band::Muted));
    let mut second = Section::of(vec![block("t1", "text"), block("t2", "text")]);
    second.spacing = Some(Spacing::Loose);
    PageDoc {
        sections: vec![first, second],
    }
}

fn ids(n: &Node) -> Vec<&str> {
    n.children.iter().map(|c| c.id.as_str()).collect()
}

/// Every page of every pack as sites hold them today, as `(pack, page
/// value)`: the copies frozen before the packs moved to version 2 (stage
/// 5d-2), under `crates/server/tests/fixtures/packs-before-stage5/`.
fn pack_pages() -> Vec<(String, Value)> {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../server/tests/fixtures/packs-before-stage5");
    let mut dirs: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("pack.json").is_file())
        .collect();
    dirs.sort();
    assert!(!dirs.is_empty());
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

fn codes(e: karb_core::command::FieldErrors) -> Vec<String> {
    e.codes.into_values().collect()
}

#[test]
fn a_two_level_page_is_a_three_level_tree() {
    let root = two_level().to_node();
    assert_eq!(root.id, ROOT_ID);
    assert_eq!(root.type_, PAGE);
    assert_eq!(ids(&root), ["section-1", "section-2"]);
    assert!(root.children.iter().all(|s| s.type_ == SECTION));
    assert_eq!(
        root.children[0].style,
        Some(Style {
            surface: Some(Surface::Band(Band::Muted)),
            space_block: None,
            ..Style::default()
        })
    );
    assert_eq!(
        root.children[1].style,
        Some(Style {
            surface: None,
            space_block: Some(Spacing::Loose),
            ..Style::default()
        })
    );
    assert_eq!(ids(&root.children[1]), ["t1", "t2"]);
    assert_eq!(root.children[0].props, json!({}));
}

#[test]
fn the_round_trip_is_exact() {
    karb_module_blocks::install();
    let pages = pack_pages();
    for (pack, page) in &pages {
        let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
        let back = PageDoc::from_node(&doc.to_node())
            .unwrap_or_else(|e| panic!("{pack}/{}: {e:?}", page["slug"]));
        assert_eq!(back, doc, "{pack}/{}", page["slug"]);
    }
    assert!(pages.len() > 20, "{} pack pages", pages.len());
}

#[test]
fn walk_is_depth_first_in_document_order() {
    let root = two_level().to_node();
    let (paths, ids): (Vec<_>, Vec<_>) = root.walk().map(|(p, n)| (p, n.id.clone())).unzip();
    assert_eq!(ids, ["", "section-1", "h1", "section-2", "t1", "t2"]);
    let want: Vec<Vec<usize>> = vec![vec![], vec![0], vec![0, 0], vec![1], vec![1, 0], vec![1, 1]];
    assert_eq!(paths, want);
}

#[test]
fn find_returns_the_path() {
    let root = two_level().to_node();
    let (path, n) = root.find("t2").unwrap();
    assert_eq!((path, n.id.as_str()), (vec![1, 1], "t2"));
    assert!(root.find("nope").is_none());
    assert_eq!(root.find("").unwrap().1.type_, PAGE);
    assert_eq!(root.at(&[1, 0]).unwrap().id, "t1");
}

#[test]
fn derived_ids_skip_taken_ones() {
    let mut taken = Section::of(vec![]);
    taken.id = Some("section-1".into());
    let doc = PageDoc {
        sections: vec![
            Section::of(vec![]),
            taken,
            Section::of(vec![block("section-3", "text")]),
        ],
    };
    assert_eq!(
        section_ids(&doc),
        ["section-1-2", "section-1", "section-3-2"]
    );
}

#[test]
fn from_node_writes_only_ids_that_differ_from_the_derived_ones() {
    karb_module_blocks::install();
    let doc = PageDoc {
        sections: vec![
            Section::of(vec![block("a", "text")]),
            Section::of(vec![block("b", "text")]),
            Section::of(vec![block("c", "text")]),
        ],
    };
    let mut root = doc.to_node();
    root.children.swap(0, 1);
    let back = PageDoc::from_node(&root).unwrap();
    assert_eq!(back.sections[0].id.as_deref(), Some("section-2"));
    assert_eq!(back.sections[1].id.as_deref(), Some("section-1"));
    assert_eq!(back.sections[2].id, None);
    assert_eq!(back.sections[0].blocks[0].id, "b");
}

#[test]
fn from_node_refuses_what_todays_shape_cannot_hold() {
    karb_module_blocks::install();
    let base = two_level().to_node();
    let leaf = base.children[0].children[0].clone();

    let mut r = base.clone();
    r.children.push(leaf.clone());
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.parent"]);

    let mut r = base.clone();
    let inner = r.children[1].clone();
    r.children[0].children.push(inner);
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.parent"]);

    let mut r = base.clone();
    r.children[0].children[0].style = Some(Style {
        gap: Some(SpaceStep::M),
        ..Style::default()
    });
    assert_eq!(
        codes(PageDoc::from_node(&r).unwrap_err()),
        ["style.not_allowed"]
    );

    let mut r = base.clone();
    r.children[0].style = Some(Style {
        space_after: Some(SpaceStep::M),
        ..Style::default()
    });
    assert_eq!(
        codes(PageDoc::from_node(&r).unwrap_err()),
        ["style.not_allowed"]
    );

    let mut r = base.clone();
    r.children[1].bind = Some(json!({}));
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.bind"]);

    // A block that does not read cannot bind; one that reads can (stage 4).
    let mut r = base.clone();
    r.children[0].children[0].bind = Some(json!({"from": "site.posts"}));
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.bind"]);
    let mut r = base.clone();
    r.children[0].children[0].type_ = "posts".into();
    r.children[0].children[0].bind = Some(json!({"from": "site.posts"}));
    assert!(PageDoc::from_node(&r).is_ok());

    let mut r = base.clone();
    r.children[0].children[0].on = Some(json!({}));
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.on"]);
    // A block that acts may carry on (stage 4b); its content is Page::check's.
    let mut r = base.clone();
    r.children[0].children[0].type_ = "form".into();
    r.children[0].children[0].on = Some(json!({"submit": {"command": "lead.intake"}}));
    assert!(PageDoc::from_node(&r).is_ok());

    let mut r = base;
    r.children[0].props = json!({"x": 1});
    assert_eq!(codes(PageDoc::from_node(&r).unwrap_err()), ["node.props"]);
}

#[test]
fn page_accepts_only_todays_nesting() {
    karb_module_blocks::install();
    assert!(page_accepts("page", "section"));
    assert!(page_accepts("section", "hero"));
    assert!(!page_accepts("section", "header"));
    assert!(!page_accepts("hero", "text"));
    assert!(!page_accepts("page", "hero"));
}

fn node(id: &str, type_: &str, children: Vec<Node>) -> Node {
    Node {
        id: id.into(),
        type_: type_.into(),
        variant: None,
        props: json!({}),
        version: None,
        style: None,
        bind: None,
        on: None,
        children,
    }
}

#[test]
fn limits_are_counted() {
    let wide = node(
        ROOT_ID,
        PAGE,
        (0..=MAX_CHILDREN)
            .map(|i| node(&format!("s{i}"), SECTION, vec![]))
            .collect(),
    );
    assert_eq!(
        check_limits(&wide),
        [("/doc".to_owned(), "node.children".to_owned())]
    );

    let sections = (0..9)
        .map(|i| {
            let blocks = (0..44).map(|j| node(&format!("b{i}-{j}"), "text", vec![]));
            node(&format!("s{i}"), SECTION, blocks.collect())
        })
        .collect();
    let many = node(ROOT_ID, PAGE, sections);
    assert_eq!(many.walk().count(), 406);
    assert_eq!(
        check_limits(&many),
        [("/doc".to_owned(), "node.count".to_owned())]
    );

    let mut deep = node("n8", "box", vec![]);
    for i in (0..8).rev() {
        deep = node(&format!("n{i}"), "box", vec![deep]);
    }
    assert_eq!(deep.walk().map(|(p, _)| p.len()).max(), Some(8));
    assert_eq!(
        check_limits(&deep),
        [("/doc".to_owned(), "node.depth".to_owned())]
    );
    assert!(check_limits(&two_level().to_node()).is_empty());
}

#[test]
fn doc_blocks_tolerates_a_malformed_doc() {
    let doc = json!({"sections":[{"blocks":[{"id":"a"}]}, "x", {"blocks":"y"}]});
    let found = doc_blocks(&doc);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, "/sections/0/blocks/0");
    assert_eq!(found[0].1["id"], "a");
    assert!(doc_blocks(&json!("nope")).is_empty());
}

#[test]
fn section_ids_do_not_touch_translation_paths() {
    karb_module_blocks::install();
    let mut page = json!({"slug": "a", "title": "عنوان", "doc": {"sections": [
        {"blocks": [{"id": "h", "type": "hero", "props": {"title": "یک"}}]},
        {"blocks": [{"id": "t", "type": "text", "props": {"markdown": "دو"}}]},
        {"blocks": [{"id": "f", "type": "faq", "props": {"items": [{"question": "سه", "answer": "چهار"}]}}]}
    ]}});
    let before = page_fields(&page);
    fill_section_ids(&mut page["doc"]);
    assert_eq!(page["doc"]["sections"][2]["id"], "section-3");
    assert_eq!(page_fields(&page), before);
    assert!(before.len() >= 3, "{before:?}");
}

#[test]
fn a_style_has_only_the_known_keys() {
    assert!(serde_json::from_value::<Style>(json!({"shadow": "m"})).is_err());
    let s: Style = serde_json::from_value(json!({"gap": "m"})).unwrap();
    assert_eq!(s.gap, Some(SpaceStep::M));
    let s: Style = serde_json::from_value(json!({"surface": "brand"})).unwrap();
    assert_eq!(s.surface, Some(Surface::Band(Band::Brand)));
}

#[test]
fn an_anchor_is_a_section_prop() {
    karb_module_blocks::install();
    let mut s = Section::of(vec![block("t", "text")]);
    s.anchor = Some("contact".into());
    let doc = PageDoc { sections: vec![s] };
    let root = doc.to_node();
    assert_eq!(root.children[0].props, json!({"anchor": "contact"}));
    assert_eq!(root.children[0].id, "section-1");
    assert_eq!(PageDoc::from_node(&root).unwrap(), doc);
    let _ = node::style_allowed(SECTION, "gap");
}

#[test]
fn lenient_skips_a_malformed_block_and_keeps_the_rest() {
    let v = json!({"slug": "a", "doc": {"sections": [{"id": "top", "blocks": [
        {"id": "x"},
        {"id": "t", "type": "text", "props": {}}
    ]}]}});
    let page = Page::lenient(&v).unwrap();
    assert_eq!(page.doc.sections.len(), 1);
    assert_eq!(page.doc.sections[0].id.as_deref(), Some("top"));
    let ids: Vec<&str> = page.doc.blocks().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["t"]);
    assert!(Page::lenient(&json!({"doc": {}})).is_none());
}

/// `public::lenient_page` as it stood at the Task 2 commit
/// (`crates/server/src/public.rs`), less its warning.
fn before(v: &Value) -> Option<Page> {
    let slug = v["slug"].as_str()?.to_owned();
    let title = v["title"].as_str().unwrap_or("").to_owned();
    let published = v["published"].as_bool().unwrap_or(false);
    let sections = v["doc"]["sections"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| Section {
            id: s["id"].as_str().map(str::to_owned),
            band: serde_json::from_value::<Surface>(s["band"].clone()).ok(),
            spacing: serde_json::from_value::<Spacing>(s["spacing"].clone()).ok(),
            anchor: s["anchor"].as_str().map(str::to_owned),
            gap: None,
            width: None,
            hide_below: None,
            hide_from: None,
            blocks: s["blocks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|b| serde_json::from_value::<Block>(b.clone()).ok())
                .collect(),
        })
        .collect();
    Some(Page {
        slug,
        title,
        doc: PageDoc { sections },
        published,
    })
}

#[test]
fn lenient_is_what_the_server_read_before() {
    let mut values: Vec<Value> = pack_pages().into_iter().map(|(_, p)| p).collect();
    values.push(
        json!({"slug": "m", "title": 3, "published": "yes", "doc": {"sections": [
            "x", {"band": "neon", "spacing": 7, "anchor": 1, "blocks": [{"id": "a"}, 5]},
            {"blocks": "y"}
        ]}}),
    );
    values.push(json!({"slug": "n", "doc": "not a doc"}));
    values.push(json!({"title": "no slug", "doc": {"sections": []}}));
    for v in &values {
        assert_eq!(Page::lenient(v), before(v), "{v}");
    }
}

#[test]
fn a_section_id_is_checked_like_a_block_id() {
    karb_module_blocks::install();
    let page = |sections: Value| {
        json!({"slug": "a", "title": "a", "published": true,
                                         "doc": {"sections": sections}})
    };
    let bad = page(json!([{"id": "Bad_Id", "blocks": []}]));
    assert_eq!(
        Page::check(&bad),
        [("/doc/sections/0/id".to_owned(), "block.id".to_owned())]
    );
    let dup = page(json!([{"id": "hero", "blocks": [
        {"id": "hero", "type": "text", "props": {"markdown": "x"}}
    ]}]));
    assert_eq!(
        Page::check(&dup),
        [(
            "/doc/sections/0/blocks/0/id".to_owned(),
            "block.duplicate_id".to_owned()
        )]
    );
    let many: Vec<Value> = (0..49).map(|_| json!({"blocks": []})).collect();
    assert_eq!(
        Page::check(&page(json!(many))),
        [("/doc".to_owned(), "node.children".to_owned())]
    );
}

#[test]
fn a_stored_section_id_is_allowed_by_the_page_schema() {
    // A binary from before this stage validates with the same rule, so it
    // accepts a stored id (and drops it on its next save of that page).
    let schema = karb_core::entity::EntityDef::of::<Page>("site").schema;
    let section = &schema["$defs"]["Section"];
    assert!(section.is_object(), "{schema}");
    assert_ne!(section["additionalProperties"], json!(false));
    assert_eq!(section["properties"]["id"]["maxLength"], 40);
}

#[test]
fn no_walker_knows_the_two_levels_by_hand() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
    for p in [
        "src/site/translatable.rs",
        "../server/src/language.rs",
        "../server/src/booking.rs",
        "../server/src/forms.rs",
        "../server/src/api/onboarding.rs",
    ] {
        let text = read(p);
        assert!(
            !text.contains("\"sections\""),
            "{p} walks \"sections\" by hand"
        );
        assert!(!text.contains(".sections"), "{p} walks .sections by hand");
    }
    let public = read("../server/src/public.rs");
    assert!(
        !public.contains("\"sections\""),
        "public.rs walks \"sections\""
    );
    // The render loop. The rule for neighbouring sections looks at the ones
    // that were drawn.
    assert_eq!(
        public.matches(".sections").count(),
        1,
        "public.rs: only the render loop reads .sections"
    );
}

// ---- UI primitives stage 3b: style that names steps ----

#[test]
fn section_style_round_trips_through_the_tree() {
    karb_module_blocks::install();
    let mut s = Section::of(vec![block("h1", "hero"), block("t1", "text")]);
    s.gap = Some(SpaceStep::M);
    s.width = Some(WidthStep::Narrow);
    s.hide_below = Some(Screen::Tablet);
    s.blocks[1].style = Some(Style {
        space_after: Some(SpaceStep::L),
        ..Style::default()
    });
    let doc = PageDoc { sections: vec![s] };
    let root = doc.to_node();
    assert_eq!(
        root.children[0].style,
        Some(Style {
            gap: Some(SpaceStep::M),
            width: Some(WidthStep::Narrow),
            hide_below: Some(Screen::Tablet),
            ..Style::default()
        })
    );
    assert_eq!(
        root.children[0].children[1]
            .style
            .and_then(|s| s.space_after),
        Some(SpaceStep::L)
    );
    assert_eq!(root.children[0].children[0].style, None);
    assert_eq!(PageDoc::from_node(&root).unwrap(), doc);
    let v = serde_json::to_value(&doc).unwrap();
    let section = &v["sections"][0];
    assert_eq!(section["gap"], "m");
    assert_eq!(section["width"], "narrow");
    assert_eq!(section["hide_below"], "tablet");
    assert!(section.get("style").is_none());
    assert_eq!(section["blocks"][1]["style"], json!({"space_after": "l"}));
}

#[test]
fn a_block_without_style_is_stored_as_before() {
    karb_module_blocks::install();
    fn no_style(v: &Value) -> bool {
        match v {
            Value::Object(o) => !o.contains_key("style") && o.values().all(no_style),
            Value::Array(a) => a.iter().all(no_style),
            _ => true,
        }
    }
    for (pack, page) in pack_pages() {
        let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
        let back = serde_json::to_value(PageDoc::from_node(&doc.to_node()).unwrap()).unwrap();
        assert!(no_style(&back), "{pack}/{}", page["slug"]);
        assert_eq!(back, page["doc"], "{pack}/{}", page["slug"]);
    }
}

#[test]
fn a_raw_value_in_a_style_is_refused() {
    assert!(serde_json::from_value::<Style>(json!({"gap": "13px"})).is_err());
    assert!(serde_json::from_value::<Style>(json!({"gap": 12})).is_err());
    assert!(serde_json::from_value::<Style>(json!({"hide_below": "640px"})).is_err());
    let page = json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": [
        {"gap": "13px", "blocks": []}]}});
    let def = karb_core::entity::EntityDef::of::<Page>("site");
    let schema = jsonschema::validator_for(&def.schema).unwrap();
    assert!(!schema.is_valid(&page));
}

#[test]
fn hidden_everywhere_is_refused() {
    karb_module_blocks::install();
    let page = |sections: Value| json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": sections}});
    let section = page(json!([{"hide_below": "desktop", "hide_from": "tablet", "blocks": []}]));
    assert_eq!(
        Page::check(&section),
        [(
            "/doc/sections/0/hide_from".to_owned(),
            "style.value".to_owned()
        )]
    );
    let block = page(
        json!([{"blocks": [{"id": "t", "type": "text", "props": {"markdown": "x"},
        "style": {"hide_below": "tablet", "hide_from": "tablet"}}]}]),
    );
    assert_eq!(
        Page::check(&block),
        [(
            "/doc/sections/0/blocks/0/style/hide_from".to_owned(),
            "style.value".to_owned()
        )]
    );
    let fine = page(json!([{"hide_below": "tablet", "hide_from": "desktop", "blocks": []}]));
    assert!(Page::check(&fine).is_empty());
    let gap_on_block = page(json!([{"blocks": [{"id": "t", "type": "text",
        "props": {"markdown": "x"}, "style": {"gap": "m"}}]}]));
    assert_eq!(
        Page::check(&gap_on_block),
        [(
            "/doc/sections/0/blocks/0/style/gap".to_owned(),
            "style.not_allowed".to_owned()
        )]
    );
}

#[test]
fn section_and_block_schemas_allow_unknown_keys() {
    let schema = karb_core::entity::EntityDef::of::<Page>("site").schema;
    for def in ["Section", "Block"] {
        let d = &schema["$defs"][def];
        assert!(d.is_object(), "{def}");
        assert_ne!(d["additionalProperties"], json!(false), "{def}");
    }
    assert!(schema["$defs"]["Section"]["properties"]["gap"].is_object());
    assert!(schema["$defs"]["Block"]["properties"]["style"].is_object());
}

#[test]
fn style_keys_by_node_kind() {
    karb_module_blocks::install();
    for k in [
        "surface",
        "space_block",
        "gap",
        "width",
        "hide_below",
        "hide_from",
    ] {
        assert!(node::style_allowed(SECTION, k), "{k}");
    }
    assert!(!node::style_allowed(SECTION, "space_after"));
    for k in ["space_after", "hide_below", "hide_from"] {
        assert!(node::style_allowed("text", k), "{k}");
    }
    assert!(!node::style_allowed("text", "gap"));
    assert!(!node::style_allowed(PAGE, "hide_below"));
    assert!(!node::style_allowed("header", "hide_below"));
    let s = node::style_schema();
    let keys = |kind: &str| {
        let mut k: Vec<String> = s[kind]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        k.sort();
        k
    };
    assert_eq!(
        keys("section"),
        [
            "gap",
            "hide_below",
            "hide_from",
            "space_block",
            "surface",
            "width"
        ]
    );
    assert_eq!(keys("block"), ["hide_below", "hide_from", "space_after"]);
}

// ---- UI primitives, gap G1: a full-width section ----

#[test]
fn a_section_takes_width_full_and_a_block_does_not() {
    karb_module_blocks::install();
    let s = node::style_schema();
    let width = &s["section"]["properties"]["width"];
    assert_eq!(width["enum"], json!(["narrow", "full", null]));
    assert_eq!(
        width["x-labels"],
        json!(["باریک، برای خواندن", "تمام پهنا، لبه تا لبه", "پیش‌فرض"])
    );
    for (kind, form) in s.as_object().unwrap() {
        if kind != "section" {
            assert!(form["properties"].get("width").is_none(), "{kind}");
        }
    }
    let page = |section: Value| json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": [section]}});
    let boxed = |style: Value| {
        json!({"id": "b1", "type": "box", "props": {}, "style": style,
            "children": [{"id": "t1", "type": "text", "props": {"markdown": "x"}}]})
    };
    let full = page(json!({"width": "full", "blocks": [boxed(json!({"pad": "l"}))]}));
    assert!(Page::check(&full).is_empty(), "{:?}", Page::check(&full));
    // Stored flat on the section, and exact through the tree.
    let p: Page = serde_json::from_value(full.clone()).unwrap();
    assert_eq!(p.doc.sections[0].width, Some(WidthStep::Full));
    let root = p.doc.to_node();
    assert_eq!(
        root.children[0].style.and_then(|s| s.width),
        Some(WidthStep::Full)
    );
    let back = PageDoc::from_node(&root).unwrap();
    assert_eq!(serde_json::to_value(back).unwrap(), full["doc"]);
    // A block takes no width, a box included; a raw value is no step.
    assert!(!node::style_allowed("box", "width"));
    let on_box = page(json!({"blocks": [boxed(json!({"width": "full"}))]}));
    assert_eq!(
        Page::check(&on_box),
        [(
            "/doc/sections/0/blocks/0/style/width".to_owned(),
            "style.not_allowed".to_owned()
        )]
    );
    assert!(serde_json::from_value::<Style>(json!({"width": "100vw"})).is_err());
}

/// What a binary without a step does with a stored page that holds it: the
/// step "wider" stands in here for `full` on an older binary.
#[test]
fn an_unknown_width_step_reads_as_no_width_and_only_that() {
    let stored = json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": [
        {"id": "top", "band": "muted", "spacing": "loose", "gap": "m", "width": "wider",
         "hide_below": "tablet", "anchor": "start", "blocks": [
            {"id": "t", "type": "text", "props": {"markdown": "x"},
             "style": {"space_after": "l"}}]}]}});
    // The public page's reader keeps everything but the width.
    let page = Page::lenient(&stored).unwrap();
    let s = &page.doc.sections[0];
    assert_eq!(s.width, None);
    assert_eq!(s.id.as_deref(), Some("top"));
    assert_eq!(s.band, Some(Surface::Band(Band::Muted)));
    assert_eq!(s.spacing, Some(Spacing::Loose));
    assert_eq!(s.gap, Some(SpaceStep::M));
    assert_eq!(s.hide_below, Some(Screen::Tablet));
    assert_eq!(s.anchor.as_deref(), Some("start"));
    assert_eq!(
        s.blocks[0].style.and_then(|st| st.space_after),
        Some(SpaceStep::L)
    );
    // The strict reader, which `page.change` uses, refuses the whole page.
    let e = serde_json::from_value::<Page>(stored).unwrap_err();
    assert!(e.to_string().contains("wider"), "{e}");
}

// ---- UI primitives stage 6a: motion as named steps ----

#[test]
fn motion_keys_are_allowed_on_every_page_block_only() {
    use karb_core::site::{Slot, builtin_blocks};
    karb_module_blocks::install();
    let page_blocks: Vec<&str> = builtin_blocks()
        .iter()
        .filter(|b| b.slot == Slot::Page)
        .map(|b| b.type_)
        .collect();
    for t in ["text", "hero", "stack", "grid", "box", "heading", "image"] {
        assert!(page_blocks.contains(&t), "{t}");
    }
    for t in &page_blocks {
        for k in ["enter", "hover", "scroll", "motion"] {
            assert!(node::style_allowed(t, k), "{t} {k}");
        }
    }
    for t in [SECTION, PAGE, "header", "footer", node::SLOT] {
        for k in ["enter", "hover", "scroll", "motion"] {
            assert!(!node::style_allowed(t, k), "{t} {k}");
        }
    }
    // A stored section has no style object: an `enter` beside its keys is
    // not a key it holds, so it is dropped on read and never rendered.
    let stored = json!({"slug": "a", "title": "a", "published": true, "doc": {"sections": [
        {"enter": "fade", "blocks": [{"id": "t", "type": "text", "props": {"markdown": "x"},
        "style": {"enter": "fade", "hover": "lift"}}]}]}});
    assert!(
        Page::check(&stored).is_empty(),
        "{:?}",
        Page::check(&stored)
    );
    let p: Page = serde_json::from_value(stored).unwrap();
    let v = serde_json::to_value(&p).unwrap();
    assert!(v["doc"]["sections"][0].get("enter").is_none());
    assert_eq!(
        v["doc"]["sections"][0]["blocks"][0]["style"],
        json!({"enter": "fade", "hover": "lift"})
    );
}

#[test]
fn the_motion_form_lists_its_steps() {
    karb_core::site::node::write_look_in_tests();
    karb_core::site::node::write_scroll_in_tests();
    karb_core::site::node::write_motion_in_tests();
    karb_module_blocks::install();
    let s = node::style_schema();
    let m = &s["motion"];
    assert_eq!(m["x-order"], json!(["enter", "hover", "scroll", "motion"]));
    assert_eq!(m["additionalProperties"], json!(false));
    assert_eq!(m["type"], json!("object"));
    let enter = &m["properties"]["enter"];
    assert_eq!(enter["enum"], json!(["fade", "rise", "zoom", null]));
    assert_eq!(
        enter["x-labels"],
        json!(["پیدا شدن", "بالا آمدن", "بزرگ شدن", "پیش‌فرض"])
    );
    let hover = &m["properties"]["hover"];
    assert_eq!(
        hover["enum"],
        json!(["lift", "glow", "grow", "underline", "bar", null])
    );
    assert_eq!(
        hover["x-labels"],
        json!([
            "برخاستن",
            "درخشش",
            "بزرگ‌شدن",
            "خط زیر پیوند",
            "نوار زیر پیوند",
            "پیش‌فرض"
        ])
    );
    let scroll = &m["properties"]["scroll"];
    assert_eq!(scroll["enum"], json!(["drift", null]));
    assert_eq!(scroll["x-labels"], json!(["آهسته‌تر از صفحه", "پیش‌فرض"]));
    for k in ["enter", "hover", "scroll", "motion"] {
        let p = &m["properties"][k];
        assert!(p["x-label"].is_string(), "{k}");
        assert!(p["x-hint"].is_string(), "{k}");
        assert!(p.get("description").is_none(), "{k}");
    }
    assert_eq!(karb_core::definition::check_schema(m), vec![]);
    assert!(s["block"]["properties"].get("enter").is_none());
}

// ---- UI primitives stage 4a: a binding on a block that reads ----

#[test]
fn a_bind_round_trips_through_the_tree() {
    karb_module_blocks::install();
    let mut posts = block("news", "posts");
    posts.bind = Some(json!({"from": "site.posts", "limit": 5}));
    let doc = PageDoc {
        sections: vec![Section::of(vec![posts])],
    };
    let root = doc.to_node();
    assert_eq!(
        root.children[0].children[0].bind,
        Some(json!({"from": "site.posts", "limit": 5}))
    );
    assert_eq!(PageDoc::from_node(&root).unwrap(), doc);
}

#[test]
fn a_block_without_bind_is_stored_as_before() {
    karb_module_blocks::install();
    for (pack, page) in pack_pages() {
        let doc: PageDoc = serde_json::from_value(page["doc"].clone()).unwrap();
        let back = serde_json::to_value(PageDoc::from_node(&doc.to_node()).unwrap()).unwrap();
        assert!(!back.to_string().contains("\"bind\""), "{pack}: {back}");
    }
    let stored = json!({"id": "t1", "type": "text", "props": {"markdown": "x"}});
    let b: Block = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(b.bind, None);
    assert_eq!(serde_json::to_value(&b).unwrap(), stored);
}

#[test]
fn a_reading_block_needs_its_source_at_save() {
    karb_module_blocks::install();
    // No source is registered in this test binary: the posts block's
    // Definition names `site.posts`, which the server declares.
    let page = json!({"slug": "p", "title": "t", "published": true, "doc": {"sections": [
        {"blocks": [{"id": "news", "type": "posts", "props": {}}]}
    ]}});
    assert_eq!(
        Page::check(&page),
        vec![(
            "/doc/sections/0/blocks/0".to_owned(),
            "bind.source".to_owned()
        )]
    );
}

#[test]
fn check_limits_with_takes_its_bounds() {
    let wide = node(
        ROOT_ID,
        PAGE,
        (0..=MAX_CHILDREN)
            .map(|i| node(&format!("s{i}"), SECTION, vec![]))
            .collect(),
    );
    assert_eq!(check_limits_with(&wide, &PAGE_LIMITS), check_limits(&wide));
    let three = node(
        ROOT_ID,
        PAGE,
        (0..3)
            .map(|i| node(&format!("s{i}"), SECTION, vec![]))
            .collect(),
    );
    let small = Limits {
        depth: 8,
        nodes: 3,
        children: 24,
    };
    let at = |code: &str| vec![("/doc".to_owned(), code.to_owned())];
    assert_eq!(check_limits_with(&three, &small), at("node.count"));
    let flat = Limits { depth: 1, ..small };
    let flat = Limits { nodes: 400, ..flat };
    assert_eq!(check_limits_with(&three, &flat), at("node.depth"));
}

// ---- Steps on a node (#670 package 1): a block's style is read key by key ----

/// Every page of every pack directory in the repository, as `(pack, page value)`.
fn every_pack_page() -> Vec<(String, Value)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut out = vec![];
    for dir in [
        "packs",
        "sites",
        "crates/server/tests/fixtures/packs-before-stage5",
        "crates/server/tests/fixtures/proof",
    ] {
        let mut packs: Vec<_> = std::fs::read_dir(root.join(dir))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.join("pack.json").is_file())
            .collect();
        packs.sort();
        assert!(!packs.is_empty(), "{dir}");
        for d in packs {
            let text = std::fs::read_to_string(d.join("pack.json")).unwrap();
            let pack: Value = serde_json::from_str(&text).unwrap();
            for page in pack["pages"].as_array().into_iter().flatten() {
                out.push((d.display().to_string(), page.clone()));
            }
        }
    }
    out
}

#[test]
fn every_stored_style_in_the_shipped_packs_reads_whole() {
    let mut styles = 0;
    for (pack, page) in every_pack_page() {
        for (at, b) in doc_blocks(&page["doc"]) {
            if b.get("style").is_some_and(|s| !s.is_null()) {
                styles += 1;
                let read = serde_json::from_value::<Style>(b["style"].clone());
                assert!(read.is_ok(), "{pack} {} {at}: {read:?}", page["slug"]);
            }
        }
    }
    assert!(styles > 0);
}

#[test]
fn a_style_that_reads_whole_reads_the_same_key_by_key() {
    karb_module_blocks::install();
    for (pack, page) in every_pack_page() {
        for (at, b) in doc_blocks(&page["doc"]) {
            let Some(style) = b.get("style").filter(|s| !s.is_null()) else {
                continue;
            };
            let whole: Option<Style> = serde_json::from_value(style.clone()).unwrap();
            assert_eq!(node::read_style(style), whole, "{pack} {at}");
            // Key by key gives the same style: every key, alone, reads.
            let mut merged = serde_json::Map::new();
            for (k, x) in style.as_object().unwrap() {
                let alone: Style = serde_json::from_value(json!({ k: x })).unwrap();
                merged.extend(
                    serde_json::to_value(alone)
                        .unwrap()
                        .as_object()
                        .unwrap()
                        .clone(),
                );
            }
            let again: Style = serde_json::from_value(Value::Object(merged)).unwrap();
            assert_eq!(Some(again), whole, "{pack} {at}");
        }
        assert!(node::style_problems(&page["doc"]).is_empty(), "{pack}");
    }
}

fn styled(style: Value) -> Value {
    json!({"sections": [{"blocks": [
        {"id": "b1", "type": "box", "props": {}, "style": style, "children": [
            {"id": "h1", "type": "heading", "props": {"text": "تیتر"},
                "style": {"size": "9xl", "space_after": "l"}}]}]}]})
}

#[test]
fn one_bad_style_key_is_dropped_alone() {
    karb_module_blocks::install();
    // A key a later version writes, and a step this version does not have.
    let doc = styled(json!({"pad": "xl", "glow": "soft", "surface": "tone-9", "radius": "card"}));
    let page =
        Page::lenient(&json!({"slug": "a", "title": "t", "published": true, "doc": doc})).unwrap();
    let b = page.doc.block("b1").unwrap().style.unwrap();
    let want: Style = serde_json::from_value(json!({"pad": "xl", "radius": "card"})).unwrap();
    assert_eq!(b, want);
    let h = page.doc.block("h1").unwrap().style.unwrap();
    assert_eq!(
        h,
        serde_json::from_value(json!({"space_after": "l"})).unwrap()
    );
    // What is not a style at all still reads as none, as before.
    for none in [json!(null), json!("pad"), json!(3), json!({"glow": 1})] {
        assert_eq!(node::read_style(&none), None, "{none}");
    }
    assert_eq!(node::read_style(&json!({})), Some(Style::default()));
}

#[test]
fn style_problems_names_each_bad_key() {
    karb_module_blocks::install();
    let doc = styled(json!({"pad": "xl", "glow": "soft", "surface": "tone-9"}));
    assert_eq!(
        node::style_problems(&doc),
        [
            ("/doc/sections/0/blocks/0/style/glow", "style.unknown"),
            ("/doc/sections/0/blocks/0/style/surface", "style.value"),
            (
                "/doc/sections/0/blocks/0/children/0/style/size",
                "style.value"
            ),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
    );
    assert!(
        node::style_problems(&styled(json!({"pad": "xl"})))[..1]
            .iter()
            .all(|(at, _)| at.ends_with("/style/size"))
    );
}

#[test]
fn size_is_taken_by_the_kinds_that_declare_it() {
    karb_module_blocks::install();
    for t in ["heading", "paragraph", "button"] {
        assert!(node::style_allowed(t, "size"), "{t}");
        assert!(node::style_allowed(t, "space_after"), "{t}");
        assert!(!node::style_allowed(t, "surface"), "{t}");
    }
    for t in [
        "text", "hero", "divider", "image", "stack", "grid", "box", SECTION, PAGE,
    ] {
        assert!(!node::style_allowed(t, "size"), "{t}");
    }
    for k in ["size", "surface", "space_after", "hover"] {
        assert!(node::style_allowed("badge", k), "{k}");
    }
    assert!(!node::style_allowed("badge", "pad"));
    assert_eq!(node::STYLE_KEYS.len(), 29);
    assert_eq!(node::STYLE_KEYS[22], "scroll");
    assert_eq!(node::STYLE_KEYS[23], "motion");
    assert_eq!(node::STYLE_KEYS[24], "size");
    assert_eq!(node::STYLE_KEYS[25], "text_fill");
    assert_eq!(&node::STYLE_KEYS[26..], ["span", "span_rows", "stay"]);
    assert_eq!(node::LEAF_STYLE, ["size", "surface", "text_fill"]);
    let s: Style = serde_json::from_value(json!({"size": "2xl"})).unwrap();
    assert_eq!(serde_json::to_value(s).unwrap(), json!({"size": "2xl"}));
    for raw in ["2rem", "32px", "huge", "3xl", "1.5"] {
        assert!(
            serde_json::from_value::<Style>(json!({"size": raw})).is_err(),
            "{raw}"
        );
    }
}

#[test]
fn a_section_and_a_box_take_a_palette_step() {
    karb_module_blocks::install();
    let doc = json!({"sections": [{"band": "blend-1", "blocks": [
        {"id": "b1", "type": "box", "props": {}, "style": {"surface": "tone-2", "pad": "xl"},
            "children": [{"id": "p1", "type": "paragraph", "props": {"text": "متن"}}]}]}]});
    let page: Page =
        serde_json::from_value(json!({"slug": "a", "title": "t", "published": true, "doc": doc}))
            .unwrap();
    assert_eq!(page.doc.sections[0].band.unwrap().name(), "blend-1");
    // Stored flat, as the same strings, and exact through the tree.
    let stored = serde_json::to_value(&page.doc).unwrap();
    assert_eq!(stored, doc);
    let root = page.doc.to_node();
    assert_eq!(
        root.children[0].style.unwrap().surface.unwrap().name(),
        "blend-1"
    );
    assert_eq!(PageDoc::from_node(&root).unwrap(), page.doc);
    assert!(node::check_style(&doc).is_empty());
    // Every surface name reads; the four bands are the names they were.
    for s in Surface::all() {
        let read: Surface = serde_json::from_value(json!(s.name())).unwrap();
        assert_eq!(read, s);
    }
    let names: Vec<&str> = Surface::all().into_iter().map(Surface::name).collect();
    assert_eq!(names[..4], ["light", "muted", "brand", "inverse"]);
    assert_eq!(names.len(), 13);
}

#[test]
fn an_unknown_surface_reads_as_no_band_and_only_that() {
    let v = json!({"slug": "a", "title": "t", "published": true, "doc": {"sections": [
        {"band": "tone-9", "spacing": "loose", "gap": "m", "blocks": []},
        {"band": "#ff0000", "blocks": []}]}});
    let page = Page::lenient(&v).unwrap();
    let s = &page.doc.sections[0];
    assert_eq!(s.band, None);
    assert_eq!(s.spacing, Some(Spacing::Loose));
    assert_eq!(s.gap, Some(SpaceStep::M));
    assert_eq!(page.doc.sections[1].band, None);
}

#[test]
fn a_stored_piece_loses_only_the_style_key_it_cannot_read() {
    // A piece body is a Node: reading a STORED piece drops an unreadable style key alone, in the
    // body and in a child; the same text written (PieceDef itself) is still refused.
    let mut v: Value =
        serde_json::from_str(include_str!("fixtures/pieces/price_row.json")).unwrap();
    v["variants"][0]["body"]["style"] = json!({"gap": "m", "from_a_newer_binary": "x"});
    v["variants"][0]["body"]["children"][0]["style"] = json!({"nonsense": 1});
    let raw = v.to_string();
    assert!(serde_json::from_str::<karb_core::site::composition::PieceDef>(&raw).is_err());
    let p = karb_core::site::library::read_stored(&raw).unwrap();
    let body = &p.variants[0].body;
    assert_eq!(body.style.unwrap().gap, Some(SpaceStep::M));
    assert!(body.children[0].style.is_none());
}

#[test]
fn letters_filled_with_a_blend_are_for_large_headings_only() {
    let page = |style: Value| {
        json!({"sections": [{"blocks": [
            {"id": "h", "type": "heading", "props": {"text": "تیتر", "level": 1}, "style": style}]}]})
    };
    // At `xl` and larger: accepted. Smaller, or no size: `style.value`.
    for size in ["xl", "2xl", "display"] {
        let errs = node::check_style(&page(json!({"size": size, "text_fill": "blend-1"})));
        assert!(errs.is_empty(), "{size}: {errs:?}");
    }
    for style in [
        json!({"size": "lg", "text_fill": "blend-1"}),
        json!({"text_fill": "blend-2"}),
    ] {
        let errs = node::check_style(&page(style));
        assert_eq!(
            errs,
            vec![(
                "/doc/sections/0/blocks/0/style/text_fill".to_owned(),
                "style.value".to_owned()
            )]
        );
    }
    // Only a heading takes it.
    for t in [
        "paragraph",
        "button",
        "text",
        "hero",
        "box",
        "stack",
        "grid",
    ] {
        assert!(!node::style_allowed(t, "text_fill"), "{t}");
    }
    assert!(node::style_allowed("heading", "text_fill"));
    // A raw colour or an unknown blend is not a value.
    for raw in ["#ff0000", "blend-9", "linear-gradient(red,blue)"] {
        assert!(
            serde_json::from_value::<Style>(json!({"text_fill": raw})).is_err(),
            "{raw}"
        );
    }
}
