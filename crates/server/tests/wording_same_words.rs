//! Every fixed word of the public site, in all four languages, is the same
//! text before and after wording moved into the modules that own it. The
//! expected list was recorded from `dev` b812767b8 (`WORDING_RECORD=1`
//! writes it again): the server's keys and every module's, as the theme's
//! `t()` answers them with every module built.

use karb_core::capability::Capabilities;
use karb_core::config::Config;
use karb_core::module::Module;
use karb_core::site::SiteModule;
use karb_core::text::Lang;
use karb_server::app::build_state;
use karb_server::wording::t;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wording_same_words.txt")
}

/// The keys as the source has them where this list was recorded: the
/// server's match arms and Portuguese table, and the modules' tables.
fn keys_in_source() -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for line in include_str!("../../words/src/wording.rs").lines() {
        let line = line.trim_start();
        if let Some((key, _)) = line.strip_prefix('"').and_then(|l| l.split_once("\" => ")) {
            keys.insert(key.to_owned());
        }
    }
    for source in [
        include_str!("../../words/src/wording_pt.rs"),
        include_str!("../../modules/shop/src/pages.rs"),
        include_str!("../../modules/shop/src/order_pages.rs"),
        include_str!("../../modules/appointments/src/block.rs"),
    ] {
        for part in source.split("(\n").flat_map(|p| p.split('(')).skip(1) {
            let part = part.trim_start();
            let Some(rest) = part.strip_prefix('"') else {
                continue;
            };
            let Some((key, after)) = rest.split_once('"') else {
                continue;
            };
            let after = after.trim_start();
            let is_key = key.contains('.') || key.starts_with("bk_");
            if is_key
                && key
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_')
                && after.starts_with(',')
            {
                keys.insert(key.to_owned());
            }
        }
    }
    keys
}

/// The word tables of the modules this build leaves out: nobody registers
/// their words here, so nobody is asked for them.
fn left_out() -> Vec<&'static str> {
    let mut tables = Vec::new();
    if cfg!(not(feature = "appointments")) {
        tables.push(include_str!("../../modules/appointments/src/block.rs"));
        tables.push(include_str!(
            "../../modules/appointments/src/booking_words.rs"
        ));
    }
    if cfg!(not(feature = "shop")) {
        tables.push(include_str!("../../modules/shop/src/pages.rs"));
        tables.push(include_str!("../../modules/shop/src/order_pages.rs"));
    }
    tables
}

fn line(lang: Lang, key: &str) -> String {
    format!(
        "{}\t{key}\t{}\n",
        lang.as_str(),
        t(lang, key).replace('\n', "\\n")
    )
}

#[tokio::test]
async fn every_word_is_the_same_in_every_language() {
    // Built once, so every module has registered its wording.
    let dir = tempfile::tempdir().unwrap();
    let mut modules: Vec<Box<dyn Module>> = vec![Box::new(SiteModule)];
    modules.extend(karb_modules::all());
    let _state = build_state(
        Config::minimal(dir.path()),
        modules,
        Capabilities::default(),
    )
    .await
    .unwrap();
    // Which code this is. Each side must be its own build, from its own
    // folder (a shared build folder can link the other side's library).
    // Written with the home folder as `~`, so the fixture names no one's home;
    // compared the same way.
    let home = std::env::var("HOME").unwrap_or_default();
    let built_from = match env!("CARGO_MANIFEST_DIR").strip_prefix(home.as_str()) {
        Some(rest) if !home.is_empty() => format!("~{rest}"),
        _ => env!("CARGO_MANIFEST_DIR").to_owned(),
    };
    // The linked kernel's wording shape: languages named in an entry (after)
    // or a fixed three (before). Read from the library itself, so a stale one
    // shows.
    let moved = std::any::type_name::<karb_core::wording::Entries>().contains("[(&str, &str)]");
    if std::env::var_os("WORDING_RECORD").is_some() {
        assert!(!moved, "recording must run on the code before the move");
        let mut out = format!("# built from {built_from}\n");
        for key in keys_in_source() {
            for lang in [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt] {
                out.push_str(&line(lang, &key));
            }
        }
        std::fs::write(fixture(), out).unwrap();
    }
    let recorded = std::fs::read_to_string(fixture()).expect("record the fixture first");
    let (header, want) = recorded.split_once('\n').expect("a header line");
    let recorded_from = header.strip_prefix("# built from ").expect("the header");
    if std::env::var_os("WORDING_RECORD").is_none() {
        assert_ne!(
            recorded_from, built_from,
            "both sides were built from the same folder"
        );
        assert!(
            moved,
            "this build does not carry the moved words: a stale library?"
        );
    }
    // Only the lines that differ are named: the key and its language, with
    // the text before and now.
    let mut changed = Vec::new();
    let left_out = left_out();
    let mut asked = 0;
    for row in want.lines() {
        let mut cols = row.splitn(3, '\t');
        let (code, key) = (cols.next().unwrap(), cols.next().unwrap());
        let quoted = format!("\"{key}\"");
        if left_out.iter().any(|table| table.contains(&quoted)) {
            continue;
        }
        asked += 1;
        let lang = [Lang::Fa, Lang::Ar, Lang::En, Lang::Pt]
            .into_iter()
            .find(|l| l.as_str() == code)
            .unwrap();
        let now = line(lang, key);
        if now.trim_end_matches('\n') != row {
            changed.push(format!("before: {row}\n   now: {}", now.trim_end()));
        }
    }
    assert!(want.lines().count() > 600, "{}", want.lines().count());
    if left_out.is_empty() {
        assert_eq!(asked, want.lines().count(), "every word is asked");
    }
    println!("{asked} of {} asked", want.lines().count());
    assert!(
        changed.is_empty(),
        "{} words changed:\n{}",
        changed.len(),
        changed.join("\n")
    );
}
