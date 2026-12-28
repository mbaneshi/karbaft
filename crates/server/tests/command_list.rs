//! The commands of the smallest build, one by one, in every build.
//!
//! `names.txt` holds every command of the full build and is compared there
//! only. This holds the ones no optional module brings (`commands_base.txt`:
//! name, permission, autonomy, whether a visitor may call it, a fingerprint of
//! its input, or `look` where the input holds page blocks: those change with
//! every new style and are held by `shapes.txt`), in whatever build the tests run: a row of the server that
//! registers in another way must offer the same commands wherever it did.
//!
//! - The build without features has exactly these lines.
//! - Every other build has them too, and what it has besides stands in
//!   `names.txt`. The fingerprint is not compared there: a module's blocks
//!   are part of what a page may hold.
//!
//! A command of a new optional module needs no line here. For a new one of
//! the server or the kernel run the smallest build with
//! `KARB_WRITE_COMMANDS=1`. `KARB_DUMP_COMMANDS=<file>` writes the whole list
//! of any build, with descriptions and inputs, to compare before with after.

use karb_core::config::Config;
use karb_server::app::build_app;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

const BASE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/commands_base.txt");

/// No optional module is in this build.
fn smallest() -> bool {
    let all = karb_modules::all();
    let ids: Vec<&str> = all
        .iter()
        .filter_map(|m| m.manifest().lines().find_map(|l| l.strip_prefix("id = ")))
        .map(|id| id.trim_matches('"'))
        .collect();
    ids == ["faq", "crm", "fleet", "knowledge"]
}

fn lines(text: &str) -> BTreeSet<String> {
    let kept = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    kept.map(str::to_owned).collect()
}

fn text(c: &Value, key: &str) -> String {
    c[key].as_str().unwrap_or_default().to_owned()
}

/// `name permission autonomy`, as `names.txt` writes it.
fn short(line: &str) -> String {
    line.split(' ').take(3).collect::<Vec<_>>().join(" ")
}

#[tokio::test]
async fn the_smallest_builds_commands_are_in_every_build() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let list = state.commands.list();
    if let Some(file) = std::env::var_os("KARB_DUMP_COMMANDS") {
        std::fs::write(file, serde_json::to_string_pretty(&list).unwrap()).unwrap();
    }
    let commands = list.as_array().unwrap();
    let mut now = BTreeSet::new();
    for c in commands {
        let who = if c["visitor"] == true { "visitor" } else { "-" };
        let input = if c["input_schema"]["$defs"]["HeightStep"].is_object() {
            "look".to_owned()
        } else {
            let hash = Sha256::digest(c["input_schema"].to_string());
            hash.iter().take(6).map(|b| format!("{b:02x}")).collect()
        };
        now.insert(format!(
            "{} {} {} {who} {input}",
            text(c, "name"),
            text(c, "permission"),
            text(c, "autonomy"),
        ));
    }
    if smallest() && std::env::var_os("KARB_WRITE_COMMANDS").is_some() {
        let all: String = now.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(BASE, all).unwrap();
    }
    let base = lines(&std::fs::read_to_string(BASE).unwrap());
    if smallest() {
        let gone: Vec<_> = base.difference(&now).collect();
        let new: Vec<_> = now.difference(&base).collect();
        assert!(
            gone.is_empty() && new.is_empty(),
            "gone or changed: {gone:#?}\nnew: {new:#?}"
        );
        return;
    }
    let part = |l: &String| l.rsplit_once(' ').unwrap().0.to_owned();
    let here: BTreeSet<String> = now.iter().map(part).collect();
    let gone: Vec<_> = base
        .iter()
        .map(part)
        .filter(|l| !here.contains(l))
        .collect();
    assert!(gone.is_empty(), "gone or changed: {gone:#?}");
    let named = lines(include_str!("names.txt"));
    let base: BTreeSet<String> = base.iter().map(|l| short(l)).collect();
    let unknown: Vec<_> = now
        .iter()
        .map(|l| short(l))
        .filter(|l| !base.contains(l) && !named.contains(&format!("command {l}")))
        .collect();
    assert!(unknown.is_empty(), "not in names.txt: {unknown:#?}");
}

/// A row of the server that registers through a module's builder is no module
/// of its own: nothing to switch, nothing on the modules page, no stored row.
/// `site` is listed for its records alone.
#[tokio::test]
async fn only_the_compiled_modules_are_modules() {
    let dir = tempfile::tempdir().unwrap();
    let (_, state) = build_app(Config::minimal(dir.path())).await.unwrap();
    let mut wanted: Vec<String> = karb_modules::all()
        .iter()
        .map(|m| karb_core::module::Module::manifest(m.as_ref()))
        .filter_map(|m| m.lines().find_map(|l| l.strip_prefix("id = ")))
        .map(|id| id.trim_matches('"').to_owned())
        .collect();
    wanted.sort();
    let compiled = wanted.clone();
    wanted.push("site".to_owned());
    wanted.sort();
    let list = state.modules.list();
    let mut shown: Vec<String> = list
        .as_array()
        .unwrap()
        .iter()
        .map(|m| text(m, "id"))
        .collect();
    shown.sort();
    assert_eq!(shown, wanted);
    let stored: Vec<String> = sqlx::query_scalar("SELECT module FROM site_modules ORDER BY module")
        .fetch_all(&state.pool)
        .await
        .unwrap();
    assert_eq!(stored, compiled);
    for part in ["site", "inbound"] {
        assert!(state.modules.is_built_in(part), "{part}");
    }
    assert!(!compiled.iter().any(|m| state.modules.is_built_in(m)));
}
