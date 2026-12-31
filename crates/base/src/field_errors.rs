//! The field errors an invalid input carries.

use std::collections::BTreeMap;

/// Validation failures keyed by JSON pointer (`""` for the root): English
/// messages for developers, and the failing JSON-Schema keyword (or
/// `invalid`) for machines. Derefs to the messages.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FieldErrors {
    pub messages: BTreeMap<String, String>,
    pub codes: BTreeMap<String, String>,
}

impl FieldErrors {
    pub fn root(code: &str, message: String) -> FieldErrors {
        let mut e = FieldErrors::default();
        e.insert(String::new(), code.to_owned(), message);
        e
    }

    /// Keeps the first error seen for a pointer.
    pub fn insert(&mut self, pointer: String, code: String, message: String) {
        if !self.messages.contains_key(&pointer) {
            self.codes.insert(pointer.clone(), code);
            self.messages.insert(pointer, message);
        }
    }
}

impl std::ops::Deref for FieldErrors {
    type Target = BTreeMap<String, String>;
    fn deref(&self) -> &Self::Target {
        &self.messages
    }
}
