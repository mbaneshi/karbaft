use super::blocks::{builtin_blocks, validators};
use super::slug_ok;
use crate::entity::Entity;
use crate::validate::schema_errors;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Slugs the public router owns.
const RESERVED: [&str; 7] = ["admin", "v1", "static", "blog", "f", "healthz", "plans"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Block {
    /// Short (`[a-z0-9-]`, 1..=40), unique within the page; form submissions
    /// refer to it.
    #[schemars(length(min = 1, max = 40))]
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    pub props: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Section {
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageDoc {
    pub sections: Vec<Section>,
}

/// The page body, annotated for the dashboard: `x-widget: blocks` plus
/// `x-blocks` (type, label and props schema of every block) so a block editor
/// can be built from the schema alone. Annotations only; validation of block
/// types and props happens in `Page::check`, which reports precise codes.
fn doc_schema(g: &mut SchemaGenerator) -> Schema {
    let mut s = g.subschema_for::<PageDoc>();
    let blocks: Vec<Value> = builtin_blocks()
        .iter()
        .map(|b| json!({"type": b.type_, "label": b.label, "schema": b.schema}))
        .collect();
    s.insert("x-label".into(), json!("محتوا"));
    s.insert("x-widget".into(), json!("blocks"));
    s.insert("x-blocks".into(), Value::Array(blocks));
    s
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Page {
    #[schemars(extend("x-label" = "نشانی", "x-widget" = "text"))]
    pub slug: String,
    #[schemars(
        length(min = 1, max = 200),
        extend("x-label" = "عنوان", "x-widget" = "text")
    )]
    pub title: String,
    #[schemars(schema_with = "doc_schema")]
    pub doc: PageDoc,
    #[schemars(extend("x-label" = "منتشر شود"))]
    pub published: bool,
}

impl Entity for Page {
    const TYPE: &'static str = "page";
    const LABEL: &'static str = "صفحه";
    const LABEL_PLURAL: &'static str = "صفحه‌ها";
    const TITLE_FIELD: &'static str = "title";
    /// Every field: page content is not personal, and revisions restore from these.
    const AUDIT_VALUES: &'static [&'static str] = &["slug", "title", "doc", "published"];

    fn check(data: &Value) -> Vec<(String, String)> {
        let mut out = vec![];
        let slug = data["slug"].as_str().unwrap_or("");
        if !slug_ok(slug) || RESERVED.contains(&slug) {
            out.push(("/slug".to_owned(), "slug".to_owned()));
        }
        let mut seen = HashSet::new();
        let sections = data["doc"]["sections"].as_array().into_iter().flatten();
        for (i, section) in sections.enumerate() {
            for (j, block) in section["blocks"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                let at = format!("/doc/sections/{i}/blocks/{j}");
                let id = block["id"].as_str().unwrap_or("");
                // URL-safe: the id goes unencoded into the form `action` and
                // the redirect fragment. Length is the schema's (1..=40).
                if !id.is_empty()
                    && !id
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
                {
                    out.push((format!("{at}/id"), "block.id".to_owned()));
                } else if !seen.insert(id.to_owned()) {
                    out.push((format!("{at}/id"), "block.duplicate_id".to_owned()));
                }
                let type_ = block["type"].as_str().unwrap_or("");
                match builtin_blocks().iter().position(|b| b.type_ == type_) {
                    None => out.push((format!("{at}/type"), "block.unknown".to_owned())),
                    Some(k) => {
                        for (ptr, code, _) in schema_errors(&validators()[k], &block["props"]) {
                            out.push((format!("{at}/props{ptr}"), code));
                        }
                    }
                }
            }
        }
        out
    }
}
