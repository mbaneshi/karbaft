//! Translations kept beside the record they translate (ADR 0028, slice 2a).
//! A translation is a set of text fields keyed by a path (`title`,
//! `block:<id>/<prop>`), each remembering a hash of the base text it was
//! made from, so a changed source can be flagged stale.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write;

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
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().take(8).fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}
