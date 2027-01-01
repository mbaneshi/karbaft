//! The module SDK boundary: a module crate (`crates/modules/*`) may use the
//! engine only through `karb_core::sdk`. Anything else it names from
//! `karb_core` fails this test, so the surface a Karb is built against stays
//! one reviewed list (`crates/core/src/sdk.rs`).

#[path = "support/shared_programs.rs"]
mod programs;

use programs::shared_programs;
use std::path::{Path, PathBuf};

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Libraries that were the kernel's or the server's: a module reaches what they
/// hold through `sdk`, or not at all.
const NOT_FOR_MODULES: [&str; 5] = [
    "karb_base",
    "karb_files",
    "karb_packs",
    "karb_sheet",
    "karb_tree",
];

/// The two shared programs that draw and store pages have to know a page's
/// nodes: they name these pure libraries, by name, and nothing else of the list
/// above (F, 31 December, 13:58). No module does.
const PAGE_PROGRAMS: [&str; 2] = ["pages", "public"];
const PURE_FOR_PAGE_PROGRAMS: [&str; 2] = ["karb_sheet", "karb_tree"];

/// What the files service names of the kernel beside the sdk, lines by name, and
/// why (F, 31 December, 21:57 UTC). Every number only falls.
const FILES_NAMES: [(&str, usize, &str); 10] = [
    ("storage", 1, "the contract of the bytes, which it fulfils"),
    (
        "asked",
        1,
        "who asks, for its addresses: no command, no door of the sdk",
    ),
    ("capability::files", 3, "the same: what a module is lent"),
    (
        "capability::Picture",
        1,
        "the same: what an assistant is shown",
    ),
    ("wallet", 1, "until the day of the money"),
    (
        "db::begin_write_in",
        9,
        "five writes log no event, and Tx refuses that",
    ),
    (
        "eventlog",
        1,
        "`storage.uploaded` names the declared type, a text",
    ),
    (
        "end_user",
        1,
        "whether an account is still there, asked once",
    ),
    ("clock::Clock", 1, "the sweep's"),
    ("ids::UuidV7", 1, "the sweep's"),
];

/// What a file of the crate in `dir` may name of [`NOT_FOR_MODULES`].
fn allowed_to(dir: &str) -> &'static [&'static str] {
    if PAGE_PROGRAMS.contains(&dir) {
        &PURE_FOR_PAGE_PROGRAMS
    } else {
        &[]
    }
}

/// Every `karb_core` path in `src` that does not go through `sdk`, as
/// `line: text`. Comments are skipped. `allowed`: see [`allowed_to`].
fn violations(src: &str, allowed: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for (n, line) in src.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        let closed = |name: &&str| !allowed.contains(name) && code.contains(*name);
        if NOT_FOR_MODULES.iter().any(closed) {
            out.push(format!("{}: {}", n + 1, line.trim()));
            continue;
        }
        let mut rest = code;
        while let Some(i) = rest.find("karb_core") {
            let after = rest[i + "karb_core".len()..].trim_start();
            let ok = after.strip_prefix("::").is_some_and(|p| {
                p.trim_start().starts_with("sdk")
                    && !p.trim_start()[3..].starts_with(|c: char| c.is_alphanumeric() || c == '_')
            });
            if !ok {
                out.push(format!("{}: {}", n + 1, line.trim()));
                break;
            }
            rest = &rest[i + "karb_core".len()..];
        }
    }
    out
}

#[test]
fn modules_use_only_the_sdk() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules");
    let mut files = Vec::new();
    rust_files(&modules, &mut files);
    // `all` is the binary's module list, not a module: it only names them.
    files.retain(|f| !f.starts_with(modules.join("all")));
    let mut files: Vec<(PathBuf, &[&str])> = files.into_iter().map(|f| (f, &[][..])).collect();
    // A shared program sees the kernel as a module does.
    for program in shared_programs(&modules.join("../..")) {
        let allowed = allowed_to(&program.file_name().unwrap().to_string_lossy());
        let mut own = Vec::new();
        // The tests of the files service make its sites and its wallet themselves.
        let src_only = program.ends_with("crates/files");
        rust_files(
            &if src_only {
                program.join("src")
            } else {
                program
            },
            &mut own,
        );
        files.extend(own.into_iter().map(|f| (f, allowed)));
    }
    assert!(
        files.len() >= 2,
        "found only {} module source files: the scan is broken",
        files.len()
    );
    let mut bad = Vec::new();
    let mut named = [0; FILES_NAMES.len()];
    let of_files = modules.join("../../crates/files");
    for (f, allowed) in &files {
        let src = std::fs::read_to_string(f).unwrap();
        for v in violations(&src, allowed) {
            let known = FILES_NAMES.iter().position(|(name, ..)| {
                f.starts_with(&of_files) && v.contains(&format!("karb_core::{name}"))
            });
            match known {
                Some(at) => named[at] += 1,
                None => bad.push(format!("{}:{v}", f.display())),
            }
        }
    }
    for ((name, listed, _), now) in FILES_NAMES.iter().zip(named) {
        assert_eq!(
            now, *listed,
            "lines of crates/files that name karb_core::{name}: the number only falls"
        );
    }
    assert!(
        bad.is_empty(),
        "module code must import the engine only through `karb_core::sdk` \
         (add what is missing to crates/core/src/sdk.rs, in review):\n{}",
        bad.join("\n")
    );
}

#[test]
fn the_scanner_catches_what_it_should() {
    assert!(violations("use karb_core::sdk::{Entity, Module};", &[]).is_empty());
    assert!(violations("use karb_core :: sdk::Ctx;", &[]).is_empty());
    assert!(violations("// karb_core::entity in a comment", &[]).is_empty());
    assert_eq!(violations("use karb_core::entity::Entity;", &[]).len(), 1);
    assert_eq!(
        violations("use karb_core::{sdk::Ctx, notify};", &[]).len(),
        1
    );
    assert_eq!(violations("use karb_core::sdkx::Ctx;", &[]).len(), 1);
    assert_eq!(violations("use karb_core;", &[]).len(), 1);
    for name in NOT_FOR_MODULES {
        assert_eq!(violations(&format!("use {name}::x::Y;"), &[]).len(), 1);
    }
    assert_eq!(
        violations("x(karb_core::sdk::json!({}), karb_core::db::open)", &[]).len(),
        1
    );
    // The page programs name the two pure libraries, and no other; the kernel
    // stays behind `sdk` for them, on the same line too.
    for program in PAGE_PROGRAMS {
        let may = allowed_to(program);
        assert!(violations("use karb_tree::page::Page;", may).is_empty());
        assert!(violations("use karb_sheet::style;", may).is_empty());
        assert_eq!(violations("use karb_base::x;", may).len(), 1);
        assert_eq!(violations("use karb_packs::x;", may).len(), 1);
        let kernel = "x(karb_tree::node::MAX_NODES, karb_core::db::open)";
        assert_eq!(violations(kernel, may).len(), 1);
    }
    for other in ["brand", "visits", "leads"] {
        assert_eq!(
            violations("use karb_tree::page::Page;", allowed_to(other)).len(),
            1
        );
    }
}

/// Who acts is the kernel's to say: a module that built its own actor could
/// name any customer. Its tests may.
#[test]
fn no_module_builds_an_actor() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules");
    let mut files = Vec::new();
    rust_files(&modules, &mut files);
    files.retain(|f| !f.ends_with("tests.rs") && !f.components().any(|c| c.as_os_str() == "tests"));
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap();
        let code = src.split("#[cfg(test)]\nmod ").next().unwrap_or("");
        let built = code.lines().find(|l| {
            let l = l.trim_start();
            l.contains("Actor {") && !l.starts_with("//") && !l.contains("-> ")
        });
        assert_eq!(built, None, "{} builds an actor", f.display());
    }
}

/// A connection passes by the owner of a row: a module with a customer's
/// record type takes none and names no `sqlx`.
#[test]
fn a_module_with_a_customers_type_takes_no_connection() {
    let modules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../modules");
    for module in std::fs::read_dir(modules).unwrap() {
        let src = module.unwrap().path().join("src");
        if !src.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        rust_files(&src, &mut files);
        files.retain(|f| !f.ends_with("tests.rs"));
        let read = |f: &PathBuf| std::fs::read_to_string(f).unwrap();
        let code: Vec<String> = files.iter().map(read).collect();
        if !code.iter().any(|c| c.contains("const CUSTOMER: Option<")) {
            continue;
        }
        for (f, c) in files.iter().zip(&code) {
            let c = c.split("#[cfg(test)]\nmod ").next().unwrap_or("");
            for word in [".conn()", "::conn", "sqlx", "SqliteConnection"] {
                let f = f.display();
                assert!(!c.contains(word), "{f} takes a connection: {word}");
            }
        }
    }
}

/// What asks any module anything (`Reads::ask_as_host`), and what holds it, is
/// the host's: a module that got one would be past its own `asks`.
#[test]
fn the_hosts_question_to_a_module_is_no_sdk_name() {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sdk.rs");
    let sdk = std::fs::read_to_string(sdk).unwrap();
    let code = sdk.lines().map(|l| l.split("//").next().unwrap_or(""));
    let code: String = code.collect::<Vec<_>>().join("\n");
    let words: Vec<&str> = code
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .collect();
    assert!(words.contains(&"NamedRead"));
    for hosts in ["Reads", "ModuleRegistry"] {
        assert!(!words.contains(&hosts), "core::sdk gives out {hosts}");
    }
}
