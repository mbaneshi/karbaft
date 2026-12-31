//! `karb-tree`, the pure part of the page tree, lies under the kernel: no
//! database and no name of the kernel.

#[path = "support/code_only.rs"]
mod code_only;

use std::path::Path;

const LIBRARIES: [&str; 8] = [
    "anyhow",
    "jsonschema",
    "karb-base",
    "karb-theme",
    "schemars",
    "serde",
    "serde_json",
    "tracing",
];

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tree")
}

#[test]
fn it_depends_on_these_libraries_and_no_crate_of_ours() {
    let manifest = std::fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let mut section = "";
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            assert!(
                matches!(section, "[package]" | "[dependencies]" | "[lints.rust]"),
                "karb-tree: {section} is not a section it may have"
            );
        } else if section == "[dependencies]" && !line.is_empty() && !line.starts_with('#') {
            let name = line.split([' ', '=', '.']).next().unwrap();
            assert!(
                LIBRARIES.contains(&name),
                "karb-tree may not depend on {name}"
            );
        }
    }
}

#[test]
fn its_code_names_no_crate_above_it() {
    assert!(!root().join("build.rs").exists(), "no build script");
    let mut seen = 0;
    for entry in std::fs::read_dir(root().join("src")).unwrap() {
        let path = entry.unwrap().path();
        assert!(
            path.is_file(),
            "{}: a new folder is read too",
            path.display()
        );
        let code = code_only::code_only(&std::fs::read_to_string(&path).unwrap(), false);
        for word in ["karb_core", "sqlx"] {
            assert!(!code.contains(word), "{}: `{word}`", path.display());
        }
        seen += 1;
    }
    assert!(seen > 0);
}
