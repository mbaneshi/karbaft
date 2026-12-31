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
    karb_base::hash::sha256_hex(text.as_bytes())[..16].to_owned()
}

/// What a merge found: the text to show per path, which paths have no
/// translation (they show the base text) and which were translated from
/// text that has since changed (they keep showing the translation).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Merged {
    pub values: BTreeMap<String, String>,
    pub missing: Vec<String>,
    pub stale: Vec<String>,
}

pub fn merge(base: &[(String, String)], tr: &Translation) -> Merged {
    let mut m = Merged::default();
    for (path, from) in base {
        match tr.fields.get(path).filter(|f| !f.text.is_empty()) {
            Some(f) => {
                if f.source_hash != source_hash(from) {
                    m.stale.push(path.clone());
                }
                m.values.insert(path.clone(), f.text.clone());
            }
            None => {
                m.missing.push(path.clone());
                m.values.insert(path.clone(), from.clone());
            }
        }
    }
    m
}
