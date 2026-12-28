//! `Actor::operator` is the person at the server's command line. It is a
//! system actor, so it runs the commands declared for jobs: only the command
//! line may make one, never anything that answers a request.

use std::path::{Path, PathBuf};

/// The files under `crates/` that may call it.
const COMMAND_LINE: &[&str] = &["server/src/main.rs"];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.map(|e| e.expect("a directory entry").path()) {
        if path.is_dir() {
            if !["tests", "target"].iter().any(|d| path.ends_with(d)) {
                rust_files(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn only_the_command_line_makes_an_operator() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();
    rust_files(&crates, &mut files);
    let mut callers: Vec<String> = files
        .iter()
        .filter(|f| {
            std::fs::read_to_string(f)
                .expect("a source file")
                .lines()
                .any(|l| {
                    let code = l.split("//").next().unwrap_or_default();
                    code.contains("Actor::operator(")
                })
        })
        .map(|f| {
            let name = f.strip_prefix(&crates).expect("under crates/");
            name.to_string_lossy().into_owned()
        })
        .collect();
    callers.sort();
    assert_eq!(callers, COMMAND_LINE, "who calls Actor::operator");
}
