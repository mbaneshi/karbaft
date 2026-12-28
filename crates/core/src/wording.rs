//! Wording a module supplies for its own public pages (ADR 0028, slice 4):
//! `language code → [(key, text), …]`, one block for each language the module
//! has written, so a new language is a new block. The theme's `t()` looks a key up here when its own catalogue has
//! none, so a module's templates speak the page's language without the module
//! knowing the server. Which language stands in for a missing one is the
//! server's choice, not this table's.

use std::sync::RwLock;

/// A module's wording: each language code (`fa`, `ar`, `en`, `pt`, …) with its
/// texts by key. A key a language does not list is missing for it.
pub type Entries = &'static [(&'static str, &'static [(&'static str, &'static str)])];

static TABLE: RwLock<Vec<Entries>> = RwLock::new(Vec::new());

/// Adds a module's entries (once per table, however often the module is built).
pub fn register(entries: Entries) {
    // A table written key first has this very type and would lose its words
    // in silence: a key has a `.` or a `_`, a language code has neither.
    assert!(
        entries.iter().all(|(code, _)| !code.contains(['.', '_'])),
        "a word table is language -> [(key, text)]"
    );
    let mut t = TABLE.write().expect("wording lock");
    if !t.iter().any(|e| std::ptr::eq(*e, entries)) {
        t.push(entries);
    }
}

/// Every table registered so far, for a test that reads them all.
pub fn tables() -> Vec<Entries> {
    TABLE.read().expect("wording lock").clone()
}

/// The text of `key` in the language `code`, if a module wrote one.
pub fn text(key: &str, code: &str) -> Option<&'static str> {
    let t = TABLE.read().expect("wording lock");
    t.iter()
        .flat_map(|e| e.iter())
        .filter(|(c, _)| *c == code)
        .flat_map(|(_, texts)| texts.iter())
        .find(|(k, _)| *k == key)
        .map(|(_, text)| *text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANTED: Entries = &[
        ("fa", &[("toy.hello", "سلام")]),
        ("en", &[("toy.hello", "Hello")]),
        ("de", &[("toy.hello", "Hallo")]),
    ];

    #[test]
    #[should_panic(expected = "a word table is language")]
    fn a_table_written_key_first_is_refused() {
        register(&[("toy.hello", &[("fa", "سلام")])]);
    }

    #[test]
    fn a_language_is_there_only_where_the_module_wrote_it() {
        register(PLANTED);
        assert_eq!(text("toy.hello", "de"), Some("Hallo"));
        assert_eq!(text("toy.hello", "fa"), Some("سلام"));
        assert_eq!(text("toy.hello", "ar"), None);
        assert_eq!(text("toy.nothing", "en"), None);
    }
}
