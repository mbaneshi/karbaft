//! Every word the server and the shared theme ask for by name has a text in
//! this build, in Persian, English and Portuguese. A module carries its own
//! words; a build without that module must not leave a word the server still
//! asks for (`??` on a visitor's page). Runs in every feature set CI builds.
//!
//! Not asked here: the templates only a module's own pages render (a theme's
//! folder named after a module, `themes/default/booking/`, and the open
//! booking block), and `booking.rs`'s
//! own `w(..)`, which are reached only while the module is built and on;
//! `booking_absent.rs` reads booking's addresses in this build instead.

use karb_core::{config::Config, text::Lang};
use karb_server::{app::build_app, wording::t};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// Templates rendered only by a module's own pages while it is on: a theme's
/// folder named after a module (`themes/storefront/shop/`), booking's pages
/// (`themes/default/booking/`), and the open booking block.
fn module_only(path: &Path) -> bool {
    let modules: BTreeSet<String> = std::fs::read_dir(Path::new(ROOT).join("crates/modules"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .chain(["booking".to_owned()])
        // The base catalogue's blocks are on every site.
        .filter(|m| m != "blocks")
        .collect();
    let rel = path
        .strip_prefix(Path::new(ROOT).join("themes"))
        .unwrap_or(path);
    let folder = rel
        .components()
        .nth(1)
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    folder.is_some_and(|f| modules.contains(&f) && rel.components().count() > 2)
        || path.ends_with("blocks/booking.html")
}

fn files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

fn is_key(k: &str) -> bool {
    k.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && k.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.')
}

/// Each `t("<key>")` in a template, not the end of a longer name. A key asked
/// as `t("x") if site.lang == "pt" else ..` is asked on a Portuguese site only.
fn in_template(text: &str, out: &mut BTreeSet<(String, String, bool)>, from: &str) {
    for (at, _) in text.match_indices("t(\"") {
        let before = text[..at].chars().next_back();
        if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
            continue;
        }
        if let Some((key, tail)) = text[at + 3..].split_once('"')
            && let Some(tail) = tail.strip_prefix(')')
            && is_key(key)
        {
            let pt_only = tail.trim_start().starts_with("if site.lang == \"pt\"");
            out.insert((key.to_owned(), from.to_owned(), pt_only));
        }
    }
}

/// `(key, where it is asked, asked on a Portuguese site only)`.
fn asked() -> BTreeSet<(String, String, bool)> {
    let mut out = BTreeSet::new();
    let mut templates = Vec::new();
    files(&Path::new(ROOT).join("themes"), "html", &mut templates);
    for path in templates.iter().filter(|p| !module_only(p)) {
        let text = std::fs::read_to_string(path).unwrap();
        let from = path
            .strip_prefix(ROOT)
            .unwrap_or(path)
            .display()
            .to_string();
        in_template(&text, &mut out, &from);
    }
    // The booking block's closed line is shown in any build that has the block.
    let block = std::fs::read_to_string(Path::new(ROOT).join("themes/default/blocks/booking.html"))
        .unwrap();
    for line in block.lines().filter(|l| l.contains("b.closed")) {
        for key in line.split('"').filter(|k| is_key(k) && k.contains('_')) {
            out.insert((
                key.to_owned(),
                "themes/default/blocks/booking.html (closed)".into(),
                false,
            ));
        }
    }
    let mut sources = Vec::new();
    files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        "rs",
        &mut sources,
    );
    for path in &sources {
        let text = std::fs::read_to_string(path).unwrap();
        let from = path
            .strip_prefix(ROOT)
            .unwrap_or(path)
            .display()
            .to_string();
        // `t(lang, "key")`, `wording::t(Lang::Fa, "key")`: a `t(` that is not
        // the end of a longer name.
        for (at, _) in text.match_indices("t(") {
            let before = text[..at].chars().next_back();
            if before.is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            let rest = &text[at + 2..];
            if let Some((first, rest)) = rest.split_once(", \"")
                && !first.contains(['(', ')', '"', '\n', ','])
                && let Some((key, tail)) = rest.split_once('"')
                && tail.starts_with(')')
                && is_key(key)
            {
                out.insert((key.to_owned(), from.clone(), false));
            }
        }
    }
    out
}

#[tokio::test]
async fn every_word_asked_has_a_text_in_this_build() {
    let dir = tempfile::tempdir().unwrap();
    // Registers every built module's own words.
    let _app = build_app(Config::minimal(dir.path())).await.unwrap();
    let asked = asked();
    // 62 distinct keys on 28 December 2026: far fewer means the scan broke.
    let distinct: BTreeSet<&str> = asked.iter().map(|(k, _, _)| k.as_str()).collect();
    assert!(
        distinct.len() > 50,
        "found almost nothing: {}",
        distinct.len()
    );
    let mut missing = Vec::new();
    for (key, from, pt_only) in &asked {
        let langs: &[Lang] = if *pt_only {
            &[Lang::Pt]
        } else {
            &[Lang::Fa, Lang::En, Lang::Pt]
        };
        for &lang in langs {
            if t(lang, key) == "??" {
                missing.push(format!("{key} ({}) asked in {from}", lang.as_str()));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "words asked with no text in this build:\n{}",
        missing.join("\n")
    );
}
