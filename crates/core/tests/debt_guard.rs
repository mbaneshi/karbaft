//! Numbers that grow when nothing holds them, each held here so it may only
//! fall (the founder, 2026-12-28: a repair must stop the debt from coming back
//! by itself). They are read from the source with a lexer, not with grep:
//! comments, test code (`#[cfg(test)]`, `tests/` folders, `tests.rs`) and, where
//! it matters, the inside of strings are left out.
//!
//! A number that rises fails with one sentence on what to do instead. A number
//! that falls fails too, asking for the new one: lower it here. There is no
//! list of exceptions; a raise needs a reason written beside the number, in a
//! pull request that says so.
//!
//! Counted on the tree it runs on, not on a release.
//!
//! When a count's definition changes, the old trees are recounted by the new
//! definition and the three columns are rewritten beside the constant: a number
//! that fell because the way of counting changed is not a gain (the first
//! version of the circle count undercounted and looked like one).

#[path = "support/code_only.rs"]
mod code_only;

use code_only::code_only as lex;
use std::path::{Path, PathBuf};

// --- the numbers ---------------------------------------------------------

/// Raw `sqlx::query*` calls in the modules' source. A module reads and writes
/// through its own functions; every raw query is one more place the table's
/// shape is known outside its owner.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 346 / 389 / 387.
const MODULE_RAW_QUERIES: usize = 387;
/// Names `core::sdk` exports (every name in a `pub use`, and each `pub mod`).
/// Each is a promise to every module.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 85 / 93 / 93.
const SDK_NAMES: usize = 93;
/// Module crates that depend on another module's crate for `karb-module-crm`.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 2 / 3 / 3.
const MODULES_USING_CRM: usize = 3;
/// Lines outside the kernel that name a language (`Lang::Fa` and so on).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 72 / 78 / 78.
const LANGUAGE_LINES_OUTSIDE_THE_KERNEL: usize = 78;
/// Ways to register something in `ModuleBuilder` (`pub fn` of its `impl`).
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 16 / 16 / 16.
const WAYS_TO_REGISTER: usize = 16;
/// Server lines that know a module in any of three ways: SQL that names its
/// table, a typed call (`karb_module_*`), or its id written as a string. One
/// sum, each line once, so a tie that only changes its kind is no progress.
/// By this definition: v0.18.35 / dev b812767b8 / bundle 08924f46 = 166 / 160 / 151.
const SERVER_TO_MODULE_LINES: usize = 151;

// --- reading the tree ------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `.rs` file under `dir` that is production code: not in a `tests` or
/// `target` folder, not `tests.rs`.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "tests" && name != "target" {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") && name != "tests.rs" {
            out.push(path);
        }
    }
}

fn src_files(crate_dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    rust_files(&crate_dir.join("src"), &mut out);
    out.sort();
    out
}

fn module_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root().join("crates/modules"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.join("module.toml").exists())
        .collect();
    dirs.sort();
    dirs
}

fn module_id(dir: &Path) -> String {
    let toml = std::fs::read_to_string(dir.join("module.toml")).unwrap();
    let line = toml
        .lines()
        .find(|l| l.trim_start().starts_with("id"))
        .unwrap();
    line.split('"').nth(1).unwrap().to_owned()
}

/// Every crate directory outside the kernel: `crates/*` except `core`, and the
/// module and provider crates.
fn crates_outside_the_kernel() -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root().join("crates")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name == "core" {
            continue;
        }
        if name == "modules" || name == "providers" {
            for sub in std::fs::read_dir(&path).unwrap() {
                out.push(sub.unwrap().path());
            }
        } else {
            out.push(path);
        }
    }
    out.sort();
    out
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn occurrences(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

fn lines_with(code: &str, test: impl Fn(&str) -> bool) -> usize {
    code.lines().filter(|l| test(l)).count()
}

// --- the counts ------------------------------------------------------------

fn module_raw_queries() -> usize {
    let mut n = 0;
    for dir in module_dirs() {
        for file in src_files(&dir) {
            n += occurrences(&lex(&read(&file), false), "sqlx::query");
        }
    }
    n
}

/// `a::b::{c, d as e}` -> `[c, e]`; a glob counts as one name.
fn use_names(tree: &str) -> usize {
    let tree = tree.trim();
    if let Some(open) = tree.find('{') {
        let close = tree.rfind('}').unwrap();
        let inner = &tree[open + 1..close];
        let (mut depth, mut start, mut n) = (0, 0, 0);
        for (i, ch) in inner.char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => depth -= 1,
                ',' if depth == 0 => {
                    n += use_names(&inner[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        n + use_names(&inner[start..])
    } else if tree.is_empty() || tree.ends_with("self") {
        0
    } else {
        1
    }
}

fn sdk_names() -> usize {
    let code = lex(&read(&root().join("crates/core/src/sdk.rs")), false);
    let mut n = 0;
    let mut rest = code.as_str();
    while let Some(at) = rest.find("pub use ") {
        let after = &rest[at + "pub use ".len()..];
        let end = after.find(';').unwrap();
        n += use_names(&after[..end]);
        rest = &after[end..];
    }
    n + occurrences(&code, "pub mod ")
}

fn modules_using_crm() -> usize {
    module_dirs()
        .iter()
        .filter(|dir| {
            let toml = read(&dir.join("Cargo.toml"));
            let deps = toml.split("[dev-dependencies]").next().unwrap();
            deps.lines()
                .any(|l| l.trim_start().starts_with("karb-module-crm"))
        })
        .count()
}

fn language_lines_outside_the_kernel() -> usize {
    let mut n = 0;
    for dir in crates_outside_the_kernel() {
        for file in src_files(&dir) {
            n += lines_with(&lex(&read(&file), false), |l| {
                l.match_indices("Lang::").any(|(at, _)| {
                    l[at + 6..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase())
                })
            });
        }
    }
    n
}

/// The `pub fn`s directly in `impl ModuleBuilder { ... }`.
fn ways_to_register() -> usize {
    let code = lex(&read(&root().join("crates/core/src/module.rs")), false);
    let at = code
        .find("impl ModuleBuilder {")
        .expect("impl ModuleBuilder");
    let body = &code[at + "impl ModuleBuilder {".len()..];
    let (mut depth, mut n) = (1, 0);
    for (i, ch) in body.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth == 1 && body[i..].starts_with("pub fn ") => n += 1,
            _ => {}
        }
    }
    n
}

fn server_to_module_lines() -> usize {
    let ids: Vec<String> = module_dirs().iter().map(|d| module_id(d)).collect();
    let mut n = 0;
    for file in src_files(&root().join("crates/server")) {
        let source = lex(&read(&file), true);
        n += lines_with(&source, |l| {
            l.contains("karb_module_")
                || names_a_module_table(l, &ids)
                || writes_a_module_id(l, &ids)
        });
    }
    n
}

/// A string on the line that is exactly a module's id (`"shop"`).
fn writes_a_module_id(line: &str, ids: &[String]) -> bool {
    ids.iter().any(|id| line.contains(&format!("\"{id}\"")))
}

/// SQL on the line names `<module id>_...` after FROM, INTO, UPDATE, JOIN or TABLE.
fn names_a_module_table(line: &str, ids: &[String]) -> bool {
    for key in ["FROM ", "INTO ", "UPDATE ", "JOIN ", "TABLE "] {
        for (at, _) in line.match_indices(key) {
            let name = line[at + key.len()..].trim_start_matches(['"', '`', '[']);
            if ids.iter().any(|id| name.starts_with(&format!("{id}_"))) {
                return true;
            }
        }
    }
    false
}

// --- the guards --------------------------------------------------------------

fn hold(what: &str, now: usize, listed: usize, instead: &str) {
    assert!(
        now <= listed,
        "{what}: {now}, {listed} listed. It may only fall. Instead: {instead}"
    );
    assert!(
        now >= listed,
        "{what}: {now}, {listed} listed. It fell: lower the number in crates/core/tests/debt_guard.rs"
    );
}

#[test]
fn raw_queries_in_modules_may_only_fall() {
    hold(
        "raw sqlx::query calls in modules' source",
        module_raw_queries(),
        MODULE_RAW_QUERIES,
        "put the query in the owning module's one function for that table and call it",
    );
}

#[test]
fn the_sdk_may_only_shrink() {
    hold(
        "names core::sdk exports",
        sdk_names(),
        SDK_NAMES,
        "keep the type in the module that needs it; the sdk is a promise to every module (FD-69)",
    );
}

#[test]
fn modules_using_crm_may_only_fall() {
    hold(
        "module crates that depend on karb-module-crm",
        modules_using_crm(),
        MODULES_USING_CRM,
        "ask crm through its stored records or a kernel door, not through its code",
    );
}

#[test]
fn languages_named_outside_the_kernel_may_only_fall() {
    hold(
        "lines outside the kernel that name a language",
        language_lines_outside_the_kernel(),
        LANGUAGE_LINES_OUTSIDE_THE_KERNEL,
        "ask the kernel for the site's language or the words for it; do not match on Lang here",
    );
}

#[test]
fn the_ways_to_register_may_only_fall() {
    hold(
        "ways to register in ModuleBuilder",
        ways_to_register(),
        WAYS_TO_REGISTER,
        "declare it through a way that exists; a new way is a decision for the kernel's owner",
    );
}

#[test]
fn the_server_names_modules_no_more_than_before() {
    hold(
        "server lines that name a module crate or a module's table",
        server_to_module_lines(),
        SERVER_TO_MODULE_LINES,
        "ask the module through a door it registers, so the server names no module",
    );
}

#[test]
fn print_the_counts() {
    // Not a guard: `cargo test --test debt_guard print_the_counts -- --nocapture`
    // shows today's numbers when a baseline has to be set.
    println!(
        "MODULE_RAW_QUERIES={} SDK_NAMES={} MODULES_USING_CRM={} LANGUAGE_LINES={} WAYS_TO_REGISTER={} SERVER_TO_MODULE_LINES={}",
        module_raw_queries(),
        sdk_names(),
        modules_using_crm(),
        language_lines_outside_the_kernel(),
        ways_to_register(),
        server_to_module_lines(),
    );
}
