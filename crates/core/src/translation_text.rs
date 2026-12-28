//! The record a translation is kept in: text fields by path, each with the
//! hash of the text it was made from. Their own file so the page builder's
//! translatable fields can use them without needing the translation store.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldValue {
    pub text: String,
    /// `source_hash` of the base text this was translated from.
    pub source_hash: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translation {
    pub fields: BTreeMap<String, FieldValue>,
    pub published: bool,
}

/// The first 16 hex digits of the SHA-256 of `text`.
pub fn source_hash(text: &str) -> String {
    crate::hash::sha256_hex(text.as_bytes())[..16].to_owned()
}
