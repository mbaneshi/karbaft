//! Page sections from a module: what a module declares, the boot checks on
//! it, and what page validation and the catalogue then know.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    BlockData, BlockDef, BlockRead, Entity, Layout, ModuleBlock, ModuleBuilder, PageFuture, Read,
    Slot, SourceDecl, SourceQuery, Variant, json,
};
use karb_core::settings::Registry;
use karb_core::site::source;
use karb_core::site::{block_errors, module_block_catalogue};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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
        vec![],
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

fn module(id: &'static str, f: fn(&mut ModuleBuilder)) -> Box<dyn Module> {
    Box::new(M { id, f })
}

/// A block of module `id`: one text prop, one variant, its own template.
fn note(
    _id: &'static str,
    type_: &'static str,
    group: &'static str,
    tpl: &'static str,
) -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_,
            label: "یادداشت",
            hint: "یک متن کوتاه.",
            icon: "article",
            group,
            description: "A short note.",
            schema: json!({
                "type": "object",
                "properties": {"text": {"type": "string", "maxLength": 100}},
                "required": ["text"],
                "additionalProperties": false
            }),
            variants: Box::leak(Box::new([Variant {
                id: "plain",
                label: "ساده",
                hint: "متن ساده.",
                description: "Plain text.",
                template: tpl,
                deprecated: false,
            }])),
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        group_label: "یادداشت‌ها",
        fixture: json!({"text": "سلام"}),
    }
}

async fn error_of(f: fn(&mut ModuleBuilder), id: &'static str) -> String {
    match boot(vec![module(id, f)]).await {
        Ok(_) => panic!("boot should fail"),
        Err(e) => e.to_string(),
    }
}

#[tokio::test]
async fn a_declared_block_is_validated_and_listed() {
    boot(vec![module("mb1", |m| {
        m.block(note("mb1", "mb1_note", "mb1", "mb1/note.html"));
        m.templates(&[("mb1/note.html", "{{ block.props.text }}")]);
    })])
    .await
    .unwrap();
    assert_eq!(
        block_errors("mb1_note", &json!({"text": "x"})),
        Some(vec![])
    );
    let codes: Vec<String> = block_errors("mb1_note", &json!({}))
        .unwrap()
        .into_iter()
        .map(|e| e.1)
        .collect();
    assert_eq!(codes, vec!["required".to_owned()]);
    let entry = module_block_catalogue()
        .into_iter()
        .find(|b| b["type"] == "mb1_note")
        .expect("listed");
    assert_eq!(entry["group"], "mb1");
    assert_eq!(entry["fixtures"][0], json!({"text": "سلام"}));
    assert_eq!(entry["variants"][0]["id"], "plain");
}

#[tokio::test]
async fn bad_declarations_stop_the_boot_with_the_module_and_block_named() {
    let e = error_of(|m| m.block(note("mb2", "note", "mb2", "mb2/n.html")), "mb2").await;
    assert!(
        e.contains("mb2") && e.contains("note") && e.contains("mb2_"),
        "{e}"
    );
    let e = error_of(
        |m| m.block(note("mb3", "mb3_note", "intro", "mb3/n.html")),
        "mb3",
    )
    .await;
    assert!(e.contains("mb3_note") && e.contains("group"), "{e}");
    let e = error_of(
        |m| m.block(note("mb4", "mb4_note", "mb4", "mb4/n.html")),
        "mb4",
    )
    .await;
    assert!(e.contains("mb4_note") && e.contains("template"), "{e}");
    let e = error_of(
        |m| {
            let mut b = note("mb5", "mb5_note", "mb5", "mb5/n.html");
            b.def.schema = json!({"type": 12});
            m.block(b);
            m.templates(&[("mb5/n.html", "x")]);
        },
        "mb5",
    )
    .await;
    assert!(e.contains("mb5_note") && e.contains("schema"), "{e}");
    let e = error_of(
        |m| {
            let mut b = note("mb6", "mb6_note", "mb6", "mb6/n.html");
            b.def.variants = &[];
            m.block(b);
        },
        "mb6",
    )
    .await;
    assert!(e.contains("mb6_note") && e.contains("variant"), "{e}");
}

#[tokio::test]
async fn the_same_type_declared_twice_differently_is_refused() {
    let ok = |m: &mut ModuleBuilder| {
        m.block(note("mb7", "mb7_note", "mb7", "mb7/n.html"));
        m.templates(&[("mb7/n.html", "x")]);
    };
    boot(vec![module("mb7", ok)]).await.unwrap();
    boot(vec![module("mb7", ok)])
        .await
        .expect("the same declaration again is fine");
    let e = error_of(
        |m| {
            let mut b = note("mb7", "mb7_note", "mb7", "mb7/n.html");
            b.def.label = "چیز دیگر";
            m.block(b);
            m.templates(&[("mb7/n.html", "x")]);
        },
        "mb7",
    )
    .await;
    assert!(e.contains("mb7_note") && e.contains("differently"), "{e}");
}

#[tokio::test]
async fn a_page_may_use_a_module_block_and_the_picker_lists_its_group() {
    use karb_core::entity::Entity;
    use karb_core::site::{Page, module_block_groups};
    boot(vec![module("mb8", |m| {
        m.block(note("mb8", "mb8_note", "mb8", "mb8/n.html"));
        m.templates(&[("mb8/n.html", "x")]);
    })])
    .await
    .unwrap();
    let page = |props: serde_json::Value, variant: &str| {
        json!({"slug": "p", "title": "t", "published": true, "doc": {"sections": [{"blocks": [
            {"id": "n1", "type": "mb8_note", "variant": variant, "props": props}
        ]}]}})
    };
    assert_eq!(Page::check(&page(json!({"text": "سلام"}), "plain")), vec![]);
    let bad = Page::check(&page(json!({"text": 5}), "plain"));
    assert!(
        bad.iter().any(|(p, _)| p.ends_with("/props/text")),
        "{bad:?}"
    );
    let v = Page::check(&page(json!({"text": "x"}), "nope"));
    assert!(v.iter().any(|(_, c)| c == "block.variant"), "{v:?}");
    assert!(
        module_block_groups()
            .iter()
            .any(|g| g["id"] == "mb8" && g["label"] == "یادداشت‌ها")
    );
}

// ---- UI primitives stage 4a: a module block reads its own module's source ----

#[derive(Serialize, Deserialize, JsonSchema)]
struct Row {
    title: String,
}

impl Entity for Row {
    const TYPE: &'static str = "mb_row";
    const LABEL: &'static str = "ردیف";
    const LABEL_PLURAL: &'static str = "ردیف‌ها";
    const TITLE_FIELD: &'static str = "title";
}

fn nothing<'a>(_: &'a mut Read, _: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async { Ok(json!([])) })
}

fn rows(name: &'static str) -> SourceDecl {
    SourceDecl {
        name,
        record: "mb_row",
        label: "ردیف‌ها",
        key: "rows",
        fields: &["title"],
        filters: &[],
        max_limit: 3,
        read: nothing,
    }
}

/// A note block of module `id` that reads `source`.
fn reading(id: &'static str, source: &'static str) -> ModuleBlock {
    let type_: &'static str = Box::leak(format!("{id}_note").into_boxed_str());
    let tpl: &'static str = Box::leak(format!("{id}/n.html").into_boxed_str());
    let mut b = note(id, type_, id, tpl);
    b.def.data = BlockData {
        reads: Some(BlockRead {
            source,
            limit_prop: None,
            default_limit: 1,
            where_props: &[],
        }),
        acts: None,
        asks: None,
    };
    b
}

#[tokio::test]
async fn a_module_block_must_read_its_own_modules_source() {
    let e = error_of(
        |m| {
            m.entity::<Row>();
            m.block(reading("mb9", "mb10.rows"));
            m.templates(&[("mb9/n.html", "x")]);
        },
        "mb9",
    )
    .await;
    assert!(
        e.contains("mb9") && e.contains("mb9_note") && e.contains("mb10.rows"),
        "{e}"
    );
    // Its own module's name, but a source the module does not declare.
    let e = error_of(
        |m| {
            m.entity::<Row>();
            m.block(reading("mb11", "mb11.rows"));
            m.templates(&[("mb11/n.html", "x")]);
        },
        "mb11",
    )
    .await;
    assert!(e.contains("mb11_note") && e.contains("mb11.rows"), "{e}");
    boot(vec![module("mb12", |m| {
        m.entity::<Row>();
        m.source(rows("mb12.rows"));
        m.block(reading("mb12", "mb12.rows"));
        m.templates(&[("mb12/n.html", "x")]);
    })])
    .await
    .unwrap();
    assert_eq!(
        karb_core::site::reads_of("mb12_note").map(|r| r.source),
        Some("mb12.rows")
    );
}

#[tokio::test]
async fn a_source_is_removed_with_its_owner() {
    source::register("mb13", rows("mb13.rows")).unwrap();
    assert!(source::source("mb13.rows").is_some());
    source::remove("mb13");
    assert!(source::source("mb13.rows").is_none());
}
