//! A read of a module that names no caller (`modules.read`) is for what is
//! anyone's. Every place of the server that asks so is listed here; another
//! one passes a caller (`read_as`), or is added with its reason.

use std::path::Path;

/// File, and what follows `.read(` there.
const UNNAMED: &[(&str, &str)] = &[
    // The public site's own records.
    ("server/src/app.rs", "\"public\""),
    // The stored look, which every visitor sees.
    ("server/src/public.rs", "\"public\""),
    ("modules/all/src/lib.rs", "\"aliases\""),
    ("modules/all/src/lib.rs", "\"redirects\""),
];

fn found(dir: &Path, root: &Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found(&path, root, out);
            continue;
        }
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        // However the call is wrapped over lines.
        let code: String = text.split_whitespace().collect();
        for who in ["modules.read(", "registry.read("] {
            for after in code.split(who).skip(1) {
                let first = after.split([',', ')']).next().unwrap_or("");
                let file = path.strip_prefix(root).unwrap().display().to_string();
                out.push((file, first.to_owned()));
            }
        }
    }
}

#[test]
fn every_read_that_names_no_caller_is_listed() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut got = Vec::new();
    for dir in ["server/src", "modules/all/src"] {
        found(&crates.join(dir), crates, &mut got);
    }
    let mut listed: Vec<_> = UNNAMED
        .iter()
        .map(|(f, a)| (f.to_string(), a.to_string()))
        .collect();
    got.sort();
    listed.sort();
    assert_eq!(got, listed);
}
