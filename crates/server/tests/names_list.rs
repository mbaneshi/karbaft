//! Every command name (with its permission and autonomy), record type,
//! permission, settings group, job, subscription, block type (with its
//! variants) and style key this build carries, kept in `tests/names.txt` and
//! compared here. All of them are read from the registries the build fills.
//!
//! It does NOT hold: event names, role names, form targets, and permission
//! strings that code checks by hand.
//!
//! These names reach stored data (event-log rows, roles, pack seeds, pending
//! proposals and changesets, page content) and the API, so one that vanishes
//! or changes meaning breaks a site that is already running. A new name is a
//! new line, added by hand; a line that is gone, or whose permission or
//! autonomy changed, fails here. Nothing is renamed by this file: it records
//! the names as they are.
//!
//! The names are today's short ones, kept as a tripwire, not as approval:
//! module-qualified names (ADR 0022) are not settled, and each old name stays
//! listed as the alias it will become.
//!
//! The list is made with the default features plus `mcp`, `charges`,
//! `content` and `channels` (the CI leg of `api_contract`), and without
//! `cad`. A module behind another feature would add lines, so run it with
//! exactly that set. To see the whole list as the build has it,
//! run with `KARB_PRINT_NAMES=1`.
#![cfg(all(
    feature = "mcp",
    feature = "shop",
    feature = "appointments",
    feature = "leads",
    feature = "channels",
    feature = "charges",
    feature = "content"
))]

use karb_core::config::Config;
use karb_core::site::blocks::{all_blocks, module_block_catalogue, style_of};
use karb_core::site::node::STYLE_KEYS;
use karb_server::app::build_app;
use serde_json::Value;
use std::collections::BTreeSet;

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}

#[tokio::test]
async fn the_names_of_this_build_are_the_listed_ones() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let mut now = BTreeSet::new();
    for c in state.commands.list().as_array().unwrap() {
        now.insert(format!(
            "command {} {} {}",
            text(&c["name"]),
            text(&c["permission"]),
            text(&c["autonomy"])
        ));
    }
    for m in state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().into_iter().flatten() {
            now.insert(format!("entity {} {}", text(&m["id"]), text(&e["type"])));
        }
    }
    // Permissions: those the commands ask for, the visitor's intake ones, and
    // `<type>:read` of every record type (what the module list checks).
    for c in state.commands.list().as_array().unwrap() {
        now.insert(format!("permission {}", text(&c["permission"])));
    }
    for p in state.modules.intake_perms() {
        now.insert(format!("permission {p}"));
    }
    for m in state.modules.list().as_array().unwrap() {
        for e in m["entities"].as_array().into_iter().flatten() {
            now.insert(format!("permission {}:read", text(&e["type"])));
        }
    }
    for g in state.registry.schemas()["groups"].as_array().unwrap() {
        now.insert(format!("settings {}", text(&g["group"])));
    }
    for (module, j) in state.modules.jobs() {
        now.insert(format!("job {module} {} {}", j.name, j.command));
    }
    for (module, s) in state.modules.subscriptions() {
        now.insert(format!(
            "subscription {module} {} {} {}",
            s.name, s.event, s.command
        ));
    }
    // Block types (built in, then the modules'), their variants, and the style
    // keys: every key one can name, and each block type's own.
    let mut blocks: Vec<(String, Vec<String>)> = all_blocks()
        .iter()
        .map(|b| {
            let v = b.variants.iter().map(|v| v.id.to_owned()).collect();
            (b.type_.to_owned(), v)
        })
        .collect();
    for b in module_block_catalogue() {
        let v = b["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| text(&v["id"]).to_owned())
            .collect();
        blocks.push((text(&b["type"]).to_owned(), v));
    }
    // One line per block type, per variant and per own style key, so an added
    // variant or key is one "+" and any "-" is a name that really went.
    for (type_, variants) in blocks {
        now.insert(format!("block {type_}"));
        for v in variants {
            now.insert(format!("variant {type_} {v}"));
        }
        for k in style_of(&type_).unwrap_or_default() {
            now.insert(format!("blockstyle {type_} {k}"));
        }
    }
    for k in STYLE_KEYS {
        now.insert(format!("style {k}"));
    }
    if std::env::var_os("KARB_PRINT_NAMES").is_some() {
        for line in &now {
            println!("{line}");
        }
    }
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/names.txt");
    let kept: BTreeSet<String> = std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let gone: Vec<_> = kept.difference(&now).collect();
    let new: Vec<_> = now.difference(&kept).collect();
    assert!(
        gone.is_empty() && new.is_empty(),
        "\nlisted but gone or changed (a stored name must keep resolving):\n{}\n\
         new, not listed (add the line to crates/server/tests/names.txt):\n{}\n",
        gone.iter()
            .map(|l| format!("  - {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
        new.iter()
            .map(|l| format!("  + {l}"))
            .collect::<Vec<_>>()
            .join("\n"),
    );
}
