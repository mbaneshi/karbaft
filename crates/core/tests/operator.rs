//! `Actor::operator` is the person at the server's command line, recorded as
//! `operator:cli`: only the command line may make one, never anything that
//! answers a request.

use karb_core::auth::{Actor, ActorKind};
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

#[test]
fn the_operator_is_a_person_with_the_listed_rights() {
    let a = Actor::operator(&["data:read"]);
    assert_eq!(
        (a.sub.as_str(), a.username.as_str()),
        ("operator:cli", "operator")
    );
    assert_eq!(
        (a.kind, a.perms),
        (ActorKind::Human, vec!["data:read".to_owned()])
    );
}

#[test]
#[should_panic(expected = "rights are listed")]
fn the_operator_is_never_given_all() {
    Actor::operator(&["*:*"]);
}

/// What each command typed at the server holds: a longer list is read here.
#[test]
fn the_command_line_lists_these_rights() {
    let main = Path::new(env!("CARGO_MANIFEST_DIR")).join("../server/src/main.rs");
    let code: String = std::fs::read_to_string(main)
        .expect("main.rs")
        .split_whitespace()
        .collect();
    let lists: Vec<&str> = code
        .split("Actor::operator(&[")
        .skip(1)
        .map(|after| {
            after
                .split(']')
                .next()
                .unwrap_or_default()
                .trim_end_matches(',')
        })
        .collect();
    assert_eq!(
        lists,
        [
            r#""translation:write""#,
            r#""data:read""#,
            "wallet::TOPUP_PERMISSION,wallet::PRICES_PERMISSION",
        ]
    );
    assert!(!code.contains(".perms"), "no rights added after the maker");
}
