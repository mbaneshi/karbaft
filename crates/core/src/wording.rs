//! Wording a module supplies for its own public pages (ADR 0028, slice 4):
//! `key → [fa, ar, en]`, keys namespaced `<module>.<name>`. The theme's `t()`
//! looks a key up here when its own catalogue has none, so a module's
//! templates speak the page's language without the module knowing the server.

use std::sync::RwLock;

pub type Entries = &'static [(&'static str, [&'static str; 3])];

static TABLE: RwLock<Vec<Entries>> = RwLock::new(Vec::new());

/// Adds a module's entries (once per table, however often the module is built).
pub fn register(entries: Entries) {
    let mut t = TABLE.write().expect("wording lock");
    if !t.iter().any(|e| std::ptr::eq(*e, entries)) {
        t.push(entries);
    }
}

/// The text of `key` in language `idx` (0 fa, 1 ar, 2 en).
pub fn text(key: &str, idx: usize) -> Option<&'static str> {
    let t = TABLE.read().expect("wording lock");
    t.iter()
        .flat_map(|e| e.iter())
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.get(idx).copied())
}
