//! The block catalogue and its validation, frozen: taken before the page
//! blocks left the kernel for `crates/modules/blocks` (UI primitives stage
//! 5a, #670), on the unchanged code.
//!
//! Every entry as the dashboard and the assistant read it (the page schema's
//! catalogue and the one `page.change` carries), every variant's template,
//! every block's translatable fields and fixture, and what validation says
//! about each fixture, an empty object, an unknown prop and an image without
//! alt text. A change that only moves code must leave both files byte for
//! byte the same: for such a change a diff is a bug, so never refresh them
//! to make a test pass. A change that alters the catalogue on purpose (a new
//! block, variant or prop) refreshes them with
//! `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots`
//! and says so in its pull request.
#![cfg(all(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses"
))]

use karb_core::config::Config;
use karb_core::site::blocks::block_translatable;
use karb_core::site::change::PageChangeInput;
use karb_core::site::{all_blocks, block_errors, module_block_catalogue, module_block_groups};
use karb_server::app::{AppState, build_app};
use serde_json::{Value, json};

/// The catalogue keys a page schema carries.
const KEYS: [&str; 4] = ["x-blocks", "x-block-groups", "x-sources", "x-actions"];

/// Boots a site with every module, so the table is as the server has it.
async fn booted() -> (axum::Router, tempfile::TempDir, AppState) {
    let dir = tempfile::tempdir().unwrap();
    let (app, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    (app, dir, state)
}

fn golden(file: &str, body: &str) {
    let path = format!(
        "{}/tests/fixtures/golden/{file}",
        env!("CARGO_MANIFEST_DIR")
    );
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(&path, body).unwrap();
    }
    let want = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("missing {path}; run with UPDATE_GOLDEN=1"));
    assert_eq!(
        body, want,
        "{file} changed. If this change alters the block catalogue on purpose, refresh it with \
         `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots` and say so in the \
         pull request; if it only moves code, this is a regression"
    );
}

/// A type's translatable fields as JSON; `null` when it has none.
fn translatable(type_: &str) -> Value {
    match block_translatable(type_) {
        Some(t) => json!({"props": t.props, "lists": t.lists}),
        None => Value::Null,
    }
}

/// The catalogue keys, without the layout primitives (their own golden is
/// `layout_catalogue.json`, decision B11).
fn pick(v: &Value) -> Value {
    let mut out = serde_json::Map::new();
    for k in KEYS {
        let mut v = v[k].clone();
        if let Some(a) = v.as_array_mut() {
            a.retain(|e| e["group"] != "layout" && e["id"] != "layout");
        }
        out.insert(k.to_owned(), v);
    }
    Value::Object(out)
}

/// Every block type: the built-in ones, then the module ones, each with its fixture.
fn every_type() -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = all_blocks()
        .iter()
        .filter(|b| b.group != "layout")
        .map(|b| (b.type_.to_owned(), b.fixture().clone()))
        .collect();
    for m in module_block_catalogue() {
        let fixture = m["fixtures"][0].clone();
        out.push((m["type"].as_str().unwrap().to_owned(), fixture));
    }
    out
}

#[tokio::test]
async fn the_catalogue_is_unchanged() {
    let (_app, _dir, state) = booted().await;
    let page = state.modules.entity("page").expect("the page entity");
    let doc = &page.schema["properties"]["doc"];
    let change = serde_json::to_value(schemars::schema_for!(PageChangeInput)).unwrap();
    let mut blocks: Vec<Value> = all_blocks()
        .iter()
        .filter(|b| b.group != "layout")
        .map(|b| {
            let variants: Vec<Value> = b
                .variants
                .iter()
                .map(|v| json!({"id": v.id, "template": v.template, "deprecated": v.deprecated}))
                .collect();
            json!({
                "type": b.type_,
                "slot": b.slot.name(),
                "version": b.version,
                "variants": variants,
                "translatable": translatable(b.type_),
                "fixture": b.fixture(),
            })
        })
        .collect();
    for m in module_block_catalogue() {
        let t = m["type"].as_str().unwrap();
        let def = karb_core::site::module_block(t).expect("module block").0;
        let variants: Vec<Value> = def
            .variants
            .iter()
            .map(|v| json!({"id": v.id, "template": v.template, "deprecated": v.deprecated}))
            .collect();
        blocks.push(json!({
            "type": t,
            "slot": def.slot.name(),
            "version": def.version,
            "variants": variants,
            "translatable": translatable(t),
            "fixture": m["fixtures"][0],
        }));
    }
    let body = json!({
        "page_schema_catalogue": pick(doc),
        "change_ops_catalogue": pick(&change["properties"]["ops"]),
        "blocks": blocks,
        "module_groups": module_block_groups(),
    });
    golden(
        "catalogue.json",
        &(serde_json::to_string_pretty(&body).unwrap() + "\n"),
    );
}

fn errors(type_: &str, v: &Value) -> String {
    let e = block_errors(type_, v).expect("a known type");
    if e.is_empty() {
        return "-".to_owned();
    }
    e.iter()
        .map(|(p, c)| format!("{p}:{c}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// The fixture with the alt text of its first image set to blank, if it has one.
fn without_alt(fixture: &Value) -> Option<Value> {
    let blank = |o: &mut serde_json::Map<String, Value>| -> bool {
        let stem = o
            .keys()
            .find_map(|k| k.strip_suffix("_src").map(str::to_owned));
        match stem {
            Some(stem) => {
                o.insert(format!("{stem}_alt"), json!(" "));
                true
            }
            None => false,
        }
    };
    let mut v = fixture.clone();
    let o = v.as_object_mut()?;
    if blank(o) {
        return Some(v);
    }
    let first = o
        .get_mut("items")?
        .as_array_mut()?
        .first_mut()?
        .as_object_mut()?;
    blank(first).then_some(v)
}

#[tokio::test]
async fn block_validation_is_unchanged() {
    let (_app, _dir, _state) = booted().await;
    let mut out = String::new();
    for (t, fixture) in every_type() {
        out += &format!("{t} fixture {}\n", errors(&t, &fixture));
        out += &format!("{t} empty {}\n", errors(&t, &json!({})));
        let mut unknown = fixture.clone();
        unknown["zz_unknown"] = json!(1);
        out += &format!("{t} unknown {}\n", errors(&t, &unknown));
        if let Some(v) = without_alt(&fixture) {
            out += &format!("{t} no_alt {}\n", errors(&t, &v));
        }
    }
    golden("block_errors.txt", &out);
}

#[test]
fn every_catalogue_template_is_in_the_default_theme() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../themes/default");
    karb_modules::install_catalogue();
    let mut n = 0;
    for b in all_blocks() {
        for v in b.variants {
            let path = root.join(v.template);
            assert!(path.is_file(), "{}/{}: {}", b.type_, v.id, path.display());
            n += 1;
        }
    }
    assert_eq!(n, 68, "every variant of the 35 built-in types");
}

/// The layout primitives (UI primitives stage 5b, decision B11; the rail, 4-4): each
/// The eight layout entries (UI primitives stage 5b, decision B11): each
/// entry as `the_catalogue_is_unchanged` describes one, with its whole
/// Definition, and its validation lines as `block_validation_is_unchanged`
/// writes them.
#[tokio::test]
async fn the_layout_catalogue_is_stable() {
    let (_app, _dir, _state) = booted().await;
    let layout: Vec<_> = all_blocks()
        .into_iter()
        .filter(|b| b.group == "layout")
        .collect();
    assert_eq!(layout.len(), 15);
    let mut entries = vec![];
    let mut lines = String::new();
    for b in layout {
        let variants: Vec<Value> = b
            .variants
            .iter()
            .map(|v| json!({"id": v.id, "template": v.template, "deprecated": v.deprecated}))
            .collect();
        entries.push(json!({
            "type": b.type_,
            "slot": b.slot.name(),
            "version": b.version,
            "variants": variants,
            "translatable": translatable(b.type_),
            "fixture": b.fixture(),
            "definition": b.describe(),
        }));
        let (t, fixture) = (b.type_, b.fixture());
        lines += &format!("{t} fixture {}\n", errors(t, fixture));
        lines += &format!("{t} empty {}\n", errors(t, &json!({})));
        let mut unknown = fixture.clone();
        unknown["zz_unknown"] = json!(1);
        lines += &format!("{t} unknown {}\n", errors(t, &unknown));
    }
    golden(
        "layout_catalogue.json",
        &(serde_json::to_string_pretty(&entries).unwrap() + "\n"),
    );
    golden("layout_block_errors.txt", &lines);
}
