//! `karb-look` holds pure functions of values and nothing else, so that it
//! cannot become a second place where things are put: two libraries at most,
//! no reading or writing, no clock, no chance, and no name of the kernel.

#[path = "support/code_only.rs"]
mod code_only;

use std::path::{Path, PathBuf};

const LIBRARIES: [&str; 2] = ["serde", "serde_json"];

/// Words that reach outside a value, or whose answer may differ run to run.
const FORBIDDEN: [&str; 24] = [
    // Grouped or renamed `std` would hide the paths below.
    "std::{",
    "std as ",
    "std::fs",
    "std::io",
    "std::net",
    "std::env",
    "std::time",
    "std::process",
    "std::thread",
    "std::sync",
    "std::os",
    "std::path",
    "HashMap",
    "HashSet",
    "RandomState",
    "thread_local",
    "static ",
    "unsafe",
    "include_str",
    "include_bytes",
    "env!",
    "print",
    "extern crate",
    "karb_",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../look")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn it_depends_on_nothing_but_serde() {
    let manifest = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let mut section = "";
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            assert!(
                matches!(section, "[package]" | "[dependencies]" | "[lints.rust]"),
                "karb-look: {section} is not a section it may have"
            );
        } else if section == "[dependencies]" && !line.is_empty() && !line.starts_with('#') {
            let name = line.split([' ', '=', '.']).next().unwrap();
            assert!(
                LIBRARIES.contains(&name),
                "karb-look may not depend on {name}"
            );
        }
    }
}

#[test]
fn its_code_reaches_nothing_outside_a_value() {
    assert!(!root().join("build.rs").exists(), "no build script");
    let mut all = vec![];
    files(&root().join("src"), &mut all);
    assert!(!all.is_empty());
    for file in all {
        // The `'static` lifetime is not a `static` item.
        let code = code_only::code_only(&std::fs::read_to_string(&file).unwrap(), false)
            .replace("'static", "'_");
        for word in FORBIDDEN {
            assert!(!code.contains(word), "{}: `{word}`", file.display());
        }
    }
}
