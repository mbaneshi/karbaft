//! The contract stays light: no database, web server or async runtime may
//! become a dependency of it.

const ALLOWED: &[&str] = &["http", "schemars", "serde", "serde_json", "thiserror"];

#[test]
fn the_crate_has_no_other_dependency() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the manifest reads");
    let mut section = "";
    let mut seen = 0;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            section = line;
            continue;
        }
        if !section.contains("dependencies") || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let name = line.split(['=', ' ', '.']).next().unwrap_or_default();
        assert!(
            ALLOWED.contains(&name),
            "{name} is not on the contract's dependency list ({section})"
        );
        seen += 1;
    }
    assert!(seen > 0, "no dependency was read from the manifest");
}
