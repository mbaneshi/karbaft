//! Every word a module registers (`ModuleBuilder::wording`) has its Persian
//! and its English, and a Portuguese page gets Portuguese for it: the
//! module's own, or the server's table for it. A missing one does not show as
//! `??`: a Persian or Portuguese page quietly shows English, which nobody
//! would report. Red instead, naming the key.
//!
//! Portuguese not written yet is listed in a fixture that may only shrink: a
//! key missing from the list is red, and so is a key the list names that now
//! has its Portuguese.

use karb_core::{config::Config, text::Lang, wording};
use karb_server::{app::build_app, wording::t};
use std::collections::{BTreeMap, BTreeSet};

/// Whether this build carries a module that registers words.
const WORDS_BUILT: bool = cfg!(any(
    feature = "leads",
    feature = "appointments",
    feature = "shop",
    feature = "licenses",
    feature = "journeys",
    feature = "work"
));

const NO_PORTUGUESE_YET: &str = include_str!("fixtures/module_words_no_portuguese.txt");

#[tokio::test]
async fn every_module_word_has_persian_english_and_portuguese() {
    let dir = tempfile::tempdir().unwrap();
    // Registers every built module's words.
    let _app = build_app(Config::minimal(dir.path())).await.unwrap();
    let (mut no_fa, mut no_en, mut no_pt) = (Vec::new(), Vec::new(), BTreeSet::new());
    let mut keys = 0;
    // Each key with the languages that list it, from every table.
    let mut words: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for table in wording::tables() {
        for (code, texts) in table {
            for (key, _) in *texts {
                words.entry(*key).or_default().push(*code);
            }
        }
    }
    for (key, codes) in &words {
        keys += 1;
        let has = |code: &str| codes.contains(&code);
        let mut unique = codes.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), codes.len(), "{key} names a language twice");
        if !has("fa") {
            no_fa.push(*key);
        }
        if !has("en") {
            no_en.push(*key);
        }
        // As a page asks: Portuguese is missing when it falls back to English.
        if !has("pt") && t(Lang::Pt, key) == t(Lang::En, key) {
            no_pt.insert(key.to_string());
        }
    }
    // A leads-only build registers a handful; with every module, over 200.
    assert!(keys > 0 || !WORDS_BUILT, "read no words at all");
    assert!(no_fa.is_empty(), "no Persian for: {no_fa:?}");
    assert!(no_en.is_empty(), "no English for: {no_en:?}");
    let listed: BTreeSet<String> = NO_PORTUGUESE_YET
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect();
    let new: Vec<_> = no_pt.difference(&listed).collect();
    assert!(
        new.is_empty(),
        "no Portuguese for (write it, or list it): {new:?}"
    );
    // In a build without a module its keys are not registered: only a key that
    // is registered and now has its Portuguese must leave the list.
    let registered: BTreeSet<String> = words.keys().map(|k| k.to_string()).collect();
    let written: Vec<_> = listed
        .iter()
        .filter(|k| registered.contains(*k) && !no_pt.contains(*k))
        .collect();
    assert!(
        written.is_empty(),
        "these have their Portuguese now: take them off the list: {written:?}"
    );
}
