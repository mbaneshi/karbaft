//! Layout on the page (UI primitives stage 5b, #670): what a block type
//! holds and which style keys it takes are data on its entry
//! (`BlockDef.layout`); a container's style values are named steps, some of
//! which change by screen size.

use karb_core::command::Commands;
use karb_core::db;
use karb_core::module::{Capabilities, Module, ModuleRegistry};
use karb_core::policy::RolePolicy;
use karb_core::sdk::{
    Accepts, BlockData, BlockDef, Layout, ModuleBlock, ModuleBuilder, Slot, Variant, json,
};
use karb_core::settings::Registry;
use karb_core::site::node::Style;
use karb_core::site::{Catalogue, all_blocks, builtin_blocks, install};
use karb_core::theme::scale::{Columns, Responsive};
use serde_json::Value;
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
    }
}

#[test]
fn a_layout_style_key_must_be_known() {
    for (keys, why) in [
        (&["shadow"][..], "shadow"),
        (&["width"][..], "width"),
        (&["gap", "gap"][..], "gap"),
    ] {
        let keys: &'static [&'static str] = Box::leak(keys.to_vec().into_boxed_slice());
        let e = install(text_with(keys)).unwrap_err().to_string();
        assert!(e.contains("base block text") && e.contains(why), "{e}");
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
        ("stack", &["direction", "gap", "align", "justify"][..]),
        ("grid", &["columns", "tracks", "gap", "align"][..]),
        (
            "box",
            &[
                "surface", "pad", "radius", "height", "scrim", "gap", "align",
            ][..],
        ),
    ] {
        let b = def(t);
        assert_eq!(b.group, "layout", "{t}");
        assert_eq!(b.layout.accepts, Accepts::PageBlocks, "{t}");
        assert_eq!(b.layout.style, own, "{t}");
    }
    for t in ["heading", "button", "divider"] {
        let b = def(t);
        assert_eq!(b.group, "layout", "{t}");
        assert_eq!(b.layout.accepts, Accepts::Nothing, "{t}");
        assert!(b.layout.style.is_empty(), "{t}");
        assert!(b.describe().get("accepts").is_none(), "{t}");
    }
    let d = def("stack").describe();
    assert_eq!(d["accepts"], json!("page"));
    assert_eq!(d["style"], json!(["direction", "gap", "align", "justify"]));
}
