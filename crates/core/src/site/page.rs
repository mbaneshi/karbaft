use super::blocks::{block_errors, builtin_blocks};
use super::slug_ok;
use crate::entity::Entity;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

/// Slugs the public router owns.
pub(crate) const RESERVED: [&str; 9] = [
    "admin", "v1", "static", "blog", "f", "healthz", "plans", "ar", "en",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Block {
    /// Short (`[a-z0-9-]`, 1..=40), unique within the page; form submissions
    /// refer to it.
    #[schemars(length(min = 1, max = 40))]
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    /// The layout variant (block contract v2); absent means the type's
    /// default, so v1 blocks keep rendering as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    pub props: Value,
}

/// A section's colour scheme: one of the band schemes the theme derives
/// (`[data-band]`), so every band stays readable in both modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(extend("x-labels" = ["روشن", "ملایم", "رنگ برند", "معکوس"]))]
pub enum Band {
    Light,
    Muted,
    Brand,
    Inverse,
}

impl Band {
    pub fn name(self) -> &'static str {
        match self {
            Band::Light => "light",
            Band::Muted => "muted",
            Band::Brand => "brand",
            Band::Inverse => "inverse",
        }
    }
}

/// Vertical room around a section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(extend("x-labels" = ["کم", "معمولی", "زیاد"]))]
pub enum Spacing {
    Tight,
    Normal,
    Loose,
}

impl Spacing {
    pub fn name(self) -> &'static str {
        match self {
            Spacing::Tight => "tight",
            Spacing::Normal => "normal",
            Spacing::Loose => "loose",
        }
    }
}

/// A layout band of blocks. `band` and `spacing` are optional: a section
/// without them renders exactly as a v1 section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Section {
    /// Stable within the page (`[a-z0-9-]`, 1..=40, unique with block ids).
    /// Absent on pages saved before UI stage 2: the id is then derived
    /// (`node::section_ids`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 40))]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub band: Option<Band>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<Spacing>,
    /// A link target for `/page#anchor`, a slug (`[a-z0-9-]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
    pub blocks: Vec<Block>,
}

impl Section {
    /// A plain section (no band, default spacing).
    pub fn of(blocks: Vec<Block>) -> Section {
        Section {
            id: None,
            band: None,
            spacing: None,
            anchor: None,
            blocks,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageDoc {
    pub sections: Vec<Section>,
}

impl PageDoc {
    /// Every block, in document order. The one walk over a typed page.
    pub fn blocks(&self) -> impl Iterator<Item = &Block> {
        self.sections.iter().flat_map(|s| &s.blocks)
    }

    pub fn block(&self, id: &str) -> Option<&Block> {
        self.blocks().find(|b| b.id == id)
    }
}

/// The page body, annotated for the dashboard: `x-widget: blocks` plus
/// `x-blocks` (type, label and props schema of every block) so a block editor
/// can be built from the schema alone. Annotations only; validation of block
/// types and props happens in `Page::check`, which reports precise codes.
fn doc_schema(g: &mut SchemaGenerator) -> Schema {
    let mut s = g.subschema_for::<PageDoc>();
    let blocks: Vec<Value> = builtin_blocks()
        .iter()
        .map(|b| b.describe())
        .chain(super::blocks::module_block_catalogue())
        .collect();
    let groups: Vec<Value> = super::blocks::GROUPS
        .iter()
        .map(|(id, label)| json!({"id": id, "label": label}))
        .chain(super::blocks::module_block_groups())
        .collect();
    s.insert("x-label".into(), json!("محتوا"));
    s.insert("x-widget".into(), json!("blocks"));
    s.insert("x-blocks".into(), Value::Array(blocks));
    s.insert("x-block-groups".into(), Value::Array(groups));
    s
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "slug", "doc", "published"],
    "x-icon" = "file",
    "x-description" = "صفحه‌های ثابت سایت، مثل «دربارهٔ ما» و «تماس»."
))]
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
        if !slug_ok(slug) || RESERVED.contains(&slug) || crate::module::is_public_prefix(slug) {
            out.push(("/slug".to_owned(), "slug".to_owned()));
        }
        let mut seen = HashSet::new();
        let sections = data["doc"]["sections"].as_array().into_iter().flatten();
        for (i, section) in sections.enumerate() {
            if let Some(a) = section["anchor"].as_str()
                && !slug_ok(a)
            {
                out.push((format!("/doc/sections/{i}/anchor"), "slug".to_owned()));
            }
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
                let def = builtin_blocks()
                    .iter()
                    .find(|b| b.type_ == type_)
                    .or_else(|| super::blocks::module_block(type_).map(|m| m.0));
                match def {
                    None => out.push((format!("{at}/type"), "block.unknown".to_owned())),
                    Some(def) => {
                        let variant = block.get("variant").and_then(Value::as_str);
                        if def.variant(variant).is_none() {
                            out.push((format!("{at}/variant"), "block.variant".to_owned()));
                        }
                        for (ptr, code) in block_errors(type_, &block["props"]).unwrap_or_default()
                        {
                            out.push((format!("{at}/props{ptr}"), code));
                        }
                    }
                }
            }
        }
        out
    }
}
