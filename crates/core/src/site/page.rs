//! Pages: `karb_tree::page`, stored as the kernel's record.

use crate::entity::Entity;
use crate::module::is_public_prefix;
use crate::public_page::{RESERVED, slug_ok};
pub use karb_tree::page::*;
use serde_json::Value;

impl Entity for Page {
    const TYPE: &'static str = "page";
    const LABEL: &'static str = "صفحه";
    const LABEL_PLURAL: &'static str = "صفحه‌ها";
    const TITLE_FIELD: &'static str = "title";
    /// Every field: page content is not personal, and revisions restore from these.
    const AUDIT_VALUES: &'static [&'static str] = &["slug", "title", "doc", "published"];
    /// Every saved change of a page keeps a version (stage 7, #725).
    const VERSIONED: bool = true;

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        // The address is the stored page's own rule: the kernel knows which
        // ones are taken. The document is checked by the tree.
        let slug = data["slug"].as_str().unwrap_or("");
        if !slug_ok(slug) || RESERVED.contains(&slug) || is_public_prefix(slug) {
            out.push(("/slug".to_owned(), "slug".to_owned()));
        }
        out.extend(check_doc(data, true));
        out
    }
}
