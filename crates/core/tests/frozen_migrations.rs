//! Applied migrations are immutable: sqlx stores each migration's checksum
//! in `_sqlx_migrations` and refuses to start when a released file changes
//! (even a comment). `FROZEN.sha256` records every released migration; a new
//! migration is added to it in the PR that creates it, and no recorded line
//! may ever change.

use sha2::{Digest, Sha256};
use std::path::Path;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn check(dir: &Path) {
    let list = std::fs::read_to_string(dir.join("FROZEN.sha256"))
        .unwrap_or_else(|e| panic!("{}: FROZEN.sha256 missing: {e}", dir.display()));
    let mut listed = std::collections::BTreeSet::new();
    for line in list.lines().filter(|l| !l.trim().is_empty()) {
        let (sum, name) = line.split_once("  ").expect("format: <sha256>  <file>");
        let body = std::fs::read(dir.join(name))
            .unwrap_or_else(|e| panic!("{name}: recorded migration missing: {e}"));
        assert_eq!(
            hex(&Sha256::digest(&body)),
            sum,
            "{name} changed after release; applied migrations are immutable (restore it, add a new migration instead)"
        );
        listed.insert(name.to_owned());
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".sql") {
            assert!(
                listed.contains(&name),
                "{name} is not in FROZEN.sha256; add `shasum -a 256 {name}` to it"
            );
        }
    }
}

#[test]
fn core_migrations_are_frozen() {
    check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations"));
}

#[test]
fn hub_migrations_are_frozen() {
    check(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../hub/migrations"));
}
