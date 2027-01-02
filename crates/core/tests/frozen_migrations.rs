//! Applied migrations are immutable: sqlx stores each migration's checksum
//! in `_sqlx_migrations` and refuses to start when a released file changes
//! (even a comment). So every migration's SHA-256 is recorded in the pull
//! request that creates it, and a recorded checksum may never change.
//!
//! Where it is recorded:
//! - a new migration has its own small file, `migrations/frozen/<migration
//!   file>.sha256`, holding the checksum. One file per migration, so two
//!   pull requests never edit the same line;
//! - migrations from before 2026-12-22 are lines of `FROZEN.sha256`. That
//!   list is closed: it does not grow.
//!
//! How a new migration is named: `<UTC time, YYYYMMDDHHMMSS>_<name>.sql`,
//! which is what `sqlx migrate add` writes. Two lanes cannot pick the same
//! number, and sqlx applies a pending migration whatever its place in the
//! order. The older four-digit names stay as they are.

use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::Path;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sum_of(dir: &Path, name: &str) -> String {
    let body = std::fs::read(dir.join(name))
        .unwrap_or_else(|e| panic!("{name}: recorded migration missing: {e}"));
    hex(&Sha256::digest(&body))
}

/// The digits before the first `_`: the migration's version.
fn version(name: &str) -> &str {
    name.split_once('_').map_or("", |(v, _)| v)
}

const CHANGED: &str = "changed after release; applied migrations are immutable (restore it, add a new migration instead)";

fn check(dir: &Path) {
    let mut recorded = BTreeSet::new();

    // The closed list of older migrations.
    let list = std::fs::read_to_string(dir.join("FROZEN.sha256"))
        .unwrap_or_else(|e| panic!("{}: FROZEN.sha256 missing: {e}", dir.display()));
    for line in list.lines().filter(|l| !l.trim().is_empty()) {
        let (sum, name) = line.split_once("  ").expect("format: <sha256>  <file>");
        assert_eq!(sum_of(dir, name), sum, "{name} {CHANGED}");
        assert_eq!(
            version(name).len(),
            4,
            "{name}: FROZEN.sha256 is closed; record a new migration in frozen/{name}.sha256"
        );
        recorded.insert(name.to_owned());
    }

    // One file per newer migration.
    if let Ok(entries) = std::fs::read_dir(dir.join("frozen")) {
        for entry in entries {
            let file = entry.unwrap().file_name().into_string().unwrap();
            let name = file
                .strip_suffix(".sha256")
                .unwrap_or_else(|| panic!("frozen/{file}: expected <migration file>.sha256"));
            let text = std::fs::read_to_string(dir.join("frozen").join(&file)).unwrap();
            let sum = text.split_whitespace().next().unwrap_or("");
            assert_eq!(sum_of(dir, name), sum, "{name} {CHANGED}");
            let v = version(name);
            assert!(
                v.len() == 14 && v.bytes().all(|b| b.is_ascii_digit()),
                "{name}: name a new migration <UTC time, YYYYMMDDHHMMSS>_<name>.sql"
            );
            assert!(recorded.insert(name.to_owned()), "{name} is recorded twice");
        }
    }

    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".sql") {
            assert!(
                recorded.contains(&name),
                "{name} has no recorded checksum; run `shasum -a 256 {name} > frozen/{name}.sha256` in its folder"
            );
        }
    }
}

#[test]
#[ignore = "the kernel's tables are open until the lock, step 13 of docs/foundation/PROGRESS.md"]
fn core_migrations_are_frozen() {
    check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations"));
}

#[test]
fn hub_migrations_are_frozen() {
    check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../hub/migrations"));
}
