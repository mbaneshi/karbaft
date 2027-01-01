//! `Request::person` hands a module whoever is behind a call, a key's holder
//! too. The files that call it are named here, by a person who has read under
//! which `Who` each of them does.

use std::path::Path;

/// From `crates/` on. Daftar's reads are `Who::Staff`; its reveal, export and
/// query are `Who::Person`, as is the assistant's list of conversations.
const CALLERS: &[&str] = &[
    "assistant/src/brief.rs",
    "assistant/src/lib.rs",
    "assistant/src/links.rs",
    "daftar/src/part.rs",
];

fn sources(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn the_callers_of_person_are_named() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    sources(root, &mut files);
    assert!(files.len() > 100, "no sources were read");
    let mut calls = Vec::new();
    for file in files {
        let path = file.strip_prefix(root).unwrap();
        let path = path.to_string_lossy().replace('\\', "/");
        if !path.contains("/src/") || path.starts_with("core/") {
            continue;
        }
        let code = std::fs::read_to_string(&file).unwrap();
        if [".person()", "Request::person("]
            .iter()
            .any(|c| code.contains(c))
        {
            calls.push(path);
        }
    }
    calls.sort();
    assert_eq!(calls, CALLERS, "name a new caller of Request::person here");
}
