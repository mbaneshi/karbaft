//! Wording a module supplies for its own public pages (ADR 0028, slice 4):
//! `key → [(language code, text), …]`, as many languages as the module has
//! written. The theme's `t()` looks a key up here when its own catalogue has
//! none, so a module's templates speak the page's language without the module
//! knowing the server. Which language stands in for a missing one is the
//! server's choice, not this table's.

use std::sync::RwLock;

/// A module's wording: each key with its texts, by language code (`fa`,
/// `ar`, `en`, `pt`, …). A language a key does not list is missing for it.
pub type Entries = &'static [(&'static str, &'static [(&'static str, &'static str)])];

static TABLE: RwLock<Vec<Entries>> = RwLock::new(Vec::new());

/// Adds a module's entries (once per table, however often the module is built).
pub fn register(entries: Entries) {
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
        .find(|(k, _)| *k == key)
        .and_then(|(_, texts)| texts.iter().find(|(c, _)| *c == code))
        .map(|(_, text)| *text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLANTED: Entries = &[(
        "toy.hello",
        &[("fa", "سلام"), ("en", "Hello"), ("de", "Hallo")],
    )];

    #[test]
    fn a_language_is_there_only_where_the_module_wrote_it() {
        register(PLANTED);
        assert_eq!(text("toy.hello", "de"), Some("Hallo"));
        assert_eq!(text("toy.hello", "fa"), Some("سلام"));
        assert_eq!(text("toy.hello", "ar"), None);
        assert_eq!(text("toy.nothing", "en"), None);
    }
}
