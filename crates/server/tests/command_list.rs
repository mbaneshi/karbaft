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
use karb_server::app::{build_app, build_state, capabilities};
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
    for part in [
        "site",
        "inbound",
        "hooks",
        "plans",
        "translations",
        "jobs",
        "colleagues",
        "pay",
    ] {
        assert!(state.modules.is_built_in(part), "{part}");
    }
    assert!(!compiled.iter().any(|m| state.modules.is_built_in(m)));
}

/// Every section a site's file may hold that a command could depend on. The
/// addresses are of nobody: a build only starts the server's parts.
const HOME: &str = r#"
[bale]
token = "x"
api_base = "http://192.0.2.1/"
[[ai]]
id = "a"
api_base = "http://192.0.2.1/v1"
model = "m"
token = "x"
[[sms]]
provider = "kavenegar"
key_file = "KEY"
[zibal]
merchant = "x"
[wallet]
[operator]
name = "x"
[end_users]
[control_room]
signing_key_file = "KEY"
"#;

/// The other tests here start a site with an empty file. A site's file adds
/// providers, a wallet, a control room; it adds no command and takes none
/// away, so what they hold is held for every site. The foreign lane, a brand
/// of its own and so a process of its own: `command_list_foreign.rs`.
#[tokio::test]
async fn a_sites_file_changes_no_command() {
    let bare = tempfile::tempdir().unwrap();
    let (_, bare) = build_app(Config::minimal(bare.path())).await.unwrap();
    let dir = tempfile::tempdir().unwrap();
    let key = dir.path().join("key");
    std::fs::write(&key, "x").unwrap();
    let file = dir.path().join("site.toml");
    let head = format!(
        "data_dir = {:?}\nbind = \"127.0.0.1:0\"\nbase_url = \"http://127.0.0.1/\"\n",
        dir.path()
    );
    let sections = HOME.replace("KEY", key.to_str().unwrap());
    std::fs::write(&file, head + &sections).unwrap();
    let config = Config::load(&file).unwrap();
    let caps = capabilities(&config).unwrap();
    assert!(caps.payments().is_some() && caps.has("messenger") && caps.has("sms"));
    let state = build_state(config, karb_modules::all(), caps)
        .await
        .unwrap();
    assert_eq!(state.commands.list(), bare.commands.list());
}

/// A built-in part has no switch, no price, and may map a record onto a
/// table of the kernel's migrations. The server's list alone gives that, so a
/// new part there is written here too, by somebody who means it.
#[test]
fn the_built_in_parts_are_the_ones_named_here() {
    let app = include_str!("../src/app.rs");
    let (_, list) = app
        .split_once("let built_in: Vec<Box<dyn Module>> =")
        .unwrap();
    let list: String = list.split_once(';').unwrap().0.split_whitespace().collect();
    let named = [
        "Box::new(SiteModule)",
        "Box::new(karb_pages::Pages)",
        "Box::new(karb_public::Public{notes:crate::brand::note,})",
        "Box::new(events)",
        "Box::new(karb_notices::Notices)",
        "Box::new(karb_files::Files{storage:files.storage.clone(),\
         cap:config.storage.site_cap_bytes,links:config.base_url.join(\"s/\")?.to_string(),})",
        "Box::new(karb_views::Views)",
        "Box::new(karb_daftar::Daftar::new(daftar.clone()))",
        "Box::new(karb_assistant::Assistant::new(karb_engine::chat::History::new(pool.clone()),brief_reader.clone(),desk.clone(),))",
        "part!(\"colleagues\",crate::colleagues::register)",
        "part!(\"hooks\",crate::hooks::register)",
        "part!(\"pay\",pay)",
        "part!(\"plans\",plan_part)",
        "part!(\"jobs\",crate::supervise::register)",
        "part!(\"translations\",translations)",
    ];
    assert_eq!(
        list.trim_end_matches(",]"),
        format!("vec![{}", named.join(","))
    );
    assert_eq!(
        app.matches("built_in").count(),
        3,
        "it is filled in one place"
    );
}

/// Files that still hand `site` in among their modules, as they all did once.
/// The server takes it once; when none is left, the lines that do go, and a
/// module named twice stops the start again. Only downwards.
const HAND_IN_SITE: usize = 109;

#[test]
fn fewer_files_hand_site_in() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut open = vec![root.join("src"), root.join("tests")];
    let mut files = Vec::new();
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|e| e == "rs")
                && !path.ends_with("src/app.rs")
                && !path.ends_with("tests/command_list.rs")
                && std::fs::read_to_string(&path)
                    .unwrap()
                    .contains("SiteModule")
            {
                files.push(path);
            }
        }
    }
    let n = files.len();
    assert_eq!(
        n, HAND_IN_SITE,
        "more: leave `site` out of the modules, the server gives it; fewer: write {n} here"
    );
}
