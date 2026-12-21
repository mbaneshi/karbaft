//! The block table (UI primitives stage 5a, #670): one table holds every
//! block with its owner (the base catalogue, the kernel's chrome, modules);
//! the base catalogue is installed and removed as one declaration.
//!
//! The table is process-wide and the tests of this file run on threads of
//! one process: each holds `LOCK` and leaves the table as it found it.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    BlockData, BlockDef, Entity, ModuleBlock, ModuleBuilder, Slot, Variant, json,
};
use karb_core::settings::Registry;
use karb_core::site::{
    Catalogue, Page, all_blocks, block_def, block_errors, builtin_blocks, catalogue_groups,
    install, module_block, remove_module_blocks, uninstall,
};
use std::sync::{Arc, Mutex, MutexGuard};

static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

const PAGE_TYPES: [&str; 17] = [
    "hero",
    "text",
    "cards",
    "image_text",
    "image",
    "gallery",
    "services",
    "team",
    "testimonials",
    "faq",
    "hours",
    "contact",
    "actions",
    "before_after",
    "posts",
    "form",
    "booking",
];

fn copy(b: &BlockDef) -> BlockDef {
    BlockDef {
        type_: b.type_,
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
    }
}

/// The installed base catalogue, rebuilt as a declaration.
fn kernel_like() -> Catalogue {
    let groups = catalogue_groups()
        .into_iter()
        .filter(|(g, _)| *g != "chrome")
        .collect();
    let blocks = builtin_blocks()
        .into_iter()
        .map(|b| ModuleBlock {
            def: copy(b),
            group_label: "",
            fixture: b.fixture().clone(),
        })
        .collect();
    Catalogue { groups, blocks }
}

fn types() -> Vec<&'static str> {
    all_blocks().iter().map(|b| b.type_).collect()
}

/// Puts the saved base catalogue back when dropped, even if a test fails.
struct Restore(Option<Catalogue>);

impl Drop for Restore {
    fn drop(&mut self) {
        if let Some(c) = self.0.take() {
            install(c).expect("re-install");
        }
    }
}

/// Takes the base catalogue out, runs `f`, and puts the same one back.
fn without_base(f: impl FnOnce()) {
    let _restore = Restore(Some(kernel_like()));
    assert_eq!(uninstall(), 17);
    f();
}

#[test]
fn the_kernel_fills_the_table_once() {
    let _g = lock();
    let mut want: Vec<&str> = PAGE_TYPES.to_vec();
    want.extend(["header", "footer"]);
    assert_eq!(types(), want);
    assert_eq!(types(), want);
    let page: Vec<&str> = builtin_blocks().iter().map(|b| b.type_).collect();
    assert_eq!(page, PAGE_TYPES);
    assert_eq!(block_def("header").unwrap().slot, Slot::Header);
}

#[test]
fn installing_the_same_catalogue_twice_is_a_no_op() {
    let _g = lock();
    let before = types();
    install(kernel_like()).expect("the same declaration");
    assert_eq!(types(), before);
}

#[test]
fn a_catalogue_declared_differently_is_refused() {
    let _g = lock();
    let mut c = kernel_like();
    c.blocks[2].def.label = "کارت‌های دیگر";
    let e = install(c).unwrap_err().to_string();
    assert!(e.contains("cards"), "{e}");
    let mut c = kernel_like();
    c.groups[0].1 = "دیگر";
    assert!(install(c).is_err());
}

#[test]
fn a_catalogue_type_may_not_shadow_a_kernel_type() {
    let _g = lock();
    let tries: Vec<(&str, Catalogue)> = ["header", "section", "page"]
        .into_iter()
        .map(|t| {
            let mut c = hero_only();
            c.blocks[0].def.type_ = t;
            (t, c)
        })
        .collect();
    without_base(|| {
        for (t, c) in tries {
            let e = install(c).unwrap_err().to_string();
            assert!(e.contains(t), "{t}: {e}");
            assert_eq!(builtin_blocks().len(), 0);
        }
    });
}

/// A one-block catalogue: today's hero.
fn hero_only() -> Catalogue {
    let mut c = kernel_like();
    c.blocks.truncate(1);
    c
}

#[test]
fn a_base_block_needs_a_blocks_template_and_a_known_group() {
    let _g = lock();
    let mut bad = hero_only();
    bad.blocks[0].def.type_ = "zz_hero";
    let v: &'static [Variant] = Box::leak(Box::new([Variant {
        template: "x/hero.html",
        ..bad.blocks[0].def.variants[0]
    }]));
    bad.blocks[0].def.variants = v;
    without_base(|| {
        let e = install(bad).unwrap_err().to_string();
        assert!(e.contains("x/hero.html"), "{e}");
    });
    let mut bad = hero_only();
    bad.blocks[0].def.type_ = "zz_hero";
    bad.blocks[0].def.group = "nope";
    without_base(|| {
        let e = install(bad).unwrap_err().to_string();
        assert!(e.contains("nope"), "{e}");
    });
    let mut bad = hero_only();
    bad.groups.push(("chrome", "x"));
    without_base(|| assert!(install(bad).is_err()));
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

/// Boots a registry with module `id` declaring one block, `<id>_note`.
fn boot_with_note(id: &'static str, f: fn(&mut ModuleBuilder)) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(dir.path()).await.unwrap();
        let mut commands = Commands::new(Arc::new(RolePolicy));
        ModuleRegistry::build(
            vec![Box::new(M { id, f })],
            pool,
            &mut Registry::new(),
            &mut commands,
            &Capabilities::default(),
            Arc::new(karb_core::clock::SystemClock),
            Arc::new(karb_core::ids::UuidV7),
            karb_core::events::Bus::new(),
        )
        .await
        .expect("boot");
    });
}

fn note(type_: &'static str, group: &'static str, tpl: &'static str) -> ModuleBlock {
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
            data: BlockData::NONE,
        },
        group_label: "یادداشت‌ها",
        fixture: json!({"text": "سلام"}),
    }
}

#[test]
fn uninstall_removes_the_base_and_keeps_the_rest() {
    let _g = lock();
    boot_with_note("cat1", |m| {
        m.block(note("cat1_note", "cat1", "cat1/note.html"));
        m.templates(&[("cat1/note.html", "{{ block.props.text }}")]);
    });
    without_base(|| {
        assert_eq!(types(), ["header", "footer"]);
        assert!(module_block("cat1_note").is_some());
        assert!(block_errors("hero", &json!({"title": "x"})).is_none());
        assert!(block_errors("cat1_note", &json!({"text": "x"})).is_some());
    });
    assert_eq!(builtin_blocks().len(), 17);
    assert_eq!(remove_module_blocks("cat1"), 1);
}

#[test]
fn remove_module_blocks_removes_only_that_module() {
    let _g = lock();
    boot_with_note("cat2", |m| {
        m.block(note("cat2_note", "cat2", "cat2/note.html"));
        m.templates(&[("cat2/note.html", "{{ block.props.text }}")]);
    });
    boot_with_note("cat3", |m| {
        m.block(note("cat3_note", "cat3", "cat3/note.html"));
        m.templates(&[("cat3/note.html", "{{ block.props.text }}")]);
    });
    let before = types();
    assert_eq!(remove_module_blocks("cat2"), 1);
    assert!(module_block("cat2_note").is_none());
    assert!(module_block("cat3_note").is_some());
    assert_eq!(types(), before);
    assert_eq!(remove_module_blocks("cat2"), 0);
    assert_eq!(remove_module_blocks("cat3"), 1);
}

#[test]
fn a_page_naming_a_removed_type_is_refused() {
    let _g = lock();
    let page = json!({"slug": "x", "title": "x", "published": true, "doc": {"sections": [
        {"id": "s1", "blocks": [{"id": "b1", "type": "hero", "props": {"title": "x"}}]}
    ]}});
    let unknown = (
        "/doc/sections/0/blocks/0/type".to_owned(),
        "block.unknown".to_owned(),
    );
    assert!(!Page::check(&page).contains(&unknown));
    without_base(|| assert!(Page::check(&page).contains(&unknown)));
    assert!(!Page::check(&page).contains(&unknown));
}
