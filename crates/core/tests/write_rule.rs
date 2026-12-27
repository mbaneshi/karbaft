//! #608: every write begins in the write queue (`db::begin_write`,
//! `db::begin_write_in`). A direct `begin_with(...)` or a raw
//! `"BEGIN IMMEDIATE"` outside the places below would skip the queue and meet
//! SQLite's unordered wait for the lock again. A deferred `pool.begin()` that
//! turns out to write cannot be found by reading text: it is still a read
//! when it only reads, so this rule covers what it can see.
//!
//! Known exception, not found by this rule: `crates/modules/fleet/src/usage.rs`
//! opens a plain `pool.begin()` that writes. Modules write through the sdk, so
//! it becomes its own small step (an sdk function), later.

use std::path::{Path, PathBuf};

/// Where a direct begin is allowed, and why.
const ALLOWED: &[(&str, &str)] = &[
    (
        "crates/core/src/db.rs",
        "the queue itself: begin_write and begin_write_in",
    ),
    (
        "crates/engine/src/schema.rs",
        "migrations at boot, one statement list on one connection, before any writer exists",
    ),
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            let name = path.file_name().unwrap().to_string_lossy();
            if name == "tests" || name == "target" || name == "benches" || name == "examples" {
                continue;
            }
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_write_begins_outside_the_queue() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for krate in std::fs::read_dir(root.join("crates")).unwrap() {
        let src = krate.unwrap().path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    // The modules directory holds crates one level down.
    for krate in std::fs::read_dir(root.join("crates/modules")).unwrap() {
        let src = krate.unwrap().path().join("src");
        if src.is_dir() {
            rust_files(&src, &mut files);
        }
    }
    assert!(files.len() > 100, "the walk found {} files", files.len());
    let mut found = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if ALLOWED.iter().any(|(p, _)| *p == rel) {
            continue;
        }
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") {
                continue;
            }
            if code.contains("begin_with(") || code.contains("\"BEGIN IMMEDIATE\"") {
                found.push(format!("{rel}:{}: {}", n + 1, code));
            }
        }
    }
    assert!(
        found.is_empty(),
        "a write begins outside the write queue (use karb_core::db::begin_write_in, or \
         begin_write for CommandError); allowed only: {ALLOWED:?}\n{}",
        found.join("\n")
    );
}
