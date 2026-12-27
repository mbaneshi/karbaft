use super::action::BlockAct;
use super::blocks::{block_errors, builtin_blocks, question_list_errors};
use super::node;
use crate::entity::Entity;
use crate::public_page::{RESERVED, slug_ok};
use crate::theme::scale::{Screen, SpaceStep, WidthStep};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;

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
    /// The piece version an instance is linked to (UI primitives stage 5c);
    /// absent on every other block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    /// Steps of the site's scales (`space_after`, `hide_below`,
    /// `hide_from`); absent when none is set. Read leniently: a style this
    /// binary cannot read is dropped, never the block.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "node::lenient_style"
    )]
    pub style: Option<node::Style>,
    /// What the block reads instead of its Definition's default (map stage
    /// 4). Stored as given; checked by `Page::check`; absent on every page
    /// saved before this stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<Value>,
    /// What the block runs instead of its Definition's default (map stage
    /// 4); stored and checked like `bind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Value>,
    /// Children of a container (UI primitives stage 5b); absent on every page
    /// saved before it. Read leniently: a malformed child is skipped alone.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "node::lenient_children"
    )]
    pub children: Vec<Block>,
}

pub use crate::theme::Band;
pub use crate::theme::palette::Surface;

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
    pub band: Option<Surface>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<Spacing>,
    /// A link target for `/page#anchor`, a slug (`[a-z0-9-]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<String>,
    /// Room between its blocks, a space step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gap: Option<SpaceStep>,
    /// Its content's measure, a width step; `full` runs from edge to edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<WidthStep>,
    /// Hidden on screens narrower than this one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_below: Option<Screen>,
    /// Hidden on screens this wide and wider.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hide_from: Option<Screen>,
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
            gap: None,
            width: None,
            hide_below: None,
            hide_from: None,
            blocks,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageDoc {
    pub sections: Vec<Section>,
}

impl PageDoc {
    /// Every block at any depth, in document order (parents before
    /// children). The one walk over a typed page.
    pub fn blocks(&self) -> impl Iterator<Item = &Block> {
        let mut out = vec![];
        let mut stack: Vec<&Block> = self.sections.iter().flat_map(|s| &s.blocks).collect();
        stack.reverse();
        while let Some(b) = stack.pop() {
            out.push(b);
            stack.extend(b.children.iter().rev());
        }
        out.into_iter()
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
    s.insert("x-label".into(), json!("محتوا"));
    s.insert("x-widget".into(), json!("blocks"));
    s.insert("x-style".into(), node::style_schema());
    s.insert("x-style-kept".into(), json!(node::kept_keys()));
    with_catalogue(&mut s);
    s
}

/// `x-blocks` (every block type, built in then module, as registered now),
/// `x-block-groups`, `x-sources` and `x-actions`.
fn catalogue() -> [(&'static str, Value); 4] {
    let blocks: Vec<Value> = builtin_blocks()
        .iter()
        .map(|b| b.describe())
        .chain(super::blocks::module_block_catalogue())
        .map(|mut b| {
            let kept = node::kept_blocks();
            if b["type"].as_str().is_some_and(|t| kept.contains(&t)) {
                b["kept"] = json!(true);
            }
            b
        })
        .collect();
    let groups: Vec<Value> = super::blocks::catalogue_groups()
        .into_iter()
        .map(|(id, label)| json!({"id": id, "label": label}))
        .chain(super::blocks::module_block_groups())
        .collect();
    [
        ("x-blocks", Value::Array(blocks)),
        ("x-block-groups", Value::Array(groups)),
        ("x-sources", Value::Array(super::source::sources_json())),
        ("x-actions", Value::Array(super::action::actions_json())),
    ]
}

pub(crate) fn with_catalogue(s: &mut Schema) {
    for (k, v) in catalogue() {
        s.insert(k.into(), v);
    }
}

/// Replaces the catalogue on `properties.doc` of a page entity schema with
/// the one as it is now. The schema is built when the site module
/// registers, before any other module has registered its blocks; the
/// registry calls this once every block is in.
pub fn refresh_catalogue(schema: &mut Value) {
    if let Some(doc) = schema
        .pointer_mut("/properties/doc")
        .and_then(Value::as_object_mut)
    {
        doc.extend(catalogue().map(|(k, v)| (k.to_owned(), v)));
        doc.insert("x-style".into(), node::style_schema());
        doc.insert("x-style-kept".into(), json!(node::kept_keys()));
    }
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

impl Page {
    /// A stored page, block by block: a malformed block is skipped with a
    /// warning instead of failing the page; a bad band or spacing reads as
    /// absent. `None` without a slug. The only reader of a stored page.
    pub fn lenient(v: &Value) -> Option<Page> {
        let slug = v["slug"].as_str()?.to_owned();
        let read = |b: &Value| match serde_json::from_value::<Block>(b.clone()) {
            Ok(b) => Some(b),
            Err(e) => {
                tracing::warn!(page = %slug, error = %e, "malformed block; skipped");
                None
            }
        };
        let sections = v["doc"]["sections"].as_array().into_iter().flatten();
        let sections = sections.map(|s| Section {
            id: s["id"].as_str().map(str::to_owned),
            band: serde_json::from_value(s["band"].clone()).ok(),
            spacing: serde_json::from_value(s["spacing"].clone()).ok(),
            anchor: s["anchor"].as_str().map(str::to_owned),
            gap: serde_json::from_value(s["gap"].clone()).ok(),
            width: serde_json::from_value(s["width"].clone()).ok(),
            hide_below: serde_json::from_value(s["hide_below"].clone()).ok(),
            hide_from: serde_json::from_value(s["hide_from"].clone()).ok(),
            blocks: s["blocks"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(read)
                .collect(),
        });
        let doc = PageDoc {
            sections: sections.collect(),
        };
        Some(Page {
            title: v["title"].as_str().unwrap_or("").to_owned(),
            published: v["published"].as_bool().unwrap_or(false),
            doc,
            slug,
        })
    }
}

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
        check_doc(data, true)
    }
}

/// `Page::check`; `pieces`: also the page after expansion
/// (`composition::check_page`) when it holds a piece or a source repeat.
pub(crate) fn check_doc(data: &Value, pieces: bool) -> Vec<(String, String)> {
    use super::composition::{check_instance, check_page, is_instance};
    let mut out = vec![];
    let slug = data["slug"].as_str().unwrap_or("");
    if !slug_ok(slug) || RESERVED.contains(&slug) || crate::module::is_public_prefix(slug) {
        out.push(("/slug".to_owned(), "slug".to_owned()));
    }
    let mut seen = HashSet::new();
    let id_ok = |id: &str| {
        id.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    };
    // Stage 5c: pointers of the instances and of the source repeats so far.
    let (mut instances, mut repeats) = (vec![], vec![]);
    let mut blocks = node::doc_blocks(&data["doc"]).into_iter().peekable();
    let sections = data["doc"]["sections"].as_array().into_iter().flatten();
    for (i, section) in sections.enumerate() {
        if let Some(a) = section["anchor"].as_str()
            && !slug_ok(a)
        {
            out.push((format!("/doc/sections/{i}/anchor"), "slug".to_owned()));
        }
        if let Some(id) = section["id"].as_str() {
            if !id_ok(id) {
                out.push((format!("/doc/sections/{i}/id"), "block.id".to_owned()));
            } else if !seen.insert(id.to_owned()) {
                out.push((format!("/doc/sections/{i}/id"), "block.duplicate_id".into()));
            }
        }
        let mine = format!("/sections/{i}/");
        while let Some((ptr, block)) = blocks.next_if(|(p, _)| p.starts_with(&mine)) {
            let at = format!("/doc{ptr}");
            let id = block["id"].as_str().unwrap_or("");
            // URL-safe: the id goes unencoded into the form `action` and
            // the redirect fragment. Length is the schema's (1..=40).
            if !id.is_empty() && !id_ok(id) {
                out.push((format!("{at}/id"), "block.id".to_owned()));
            } else if !seen.insert(id.to_owned()) {
                out.push((format!("{at}/id"), "block.duplicate_id".to_owned()));
            }
            let type_ = block["type"].as_str().unwrap_or("");
            if type_ == node::SLOT {
                let up = ptr.rsplit_once("/children/").map(|(u, _)| u);
                if !up.is_some_and(|u| instances.iter().any(|i| i == u)) {
                    out.push((format!("{at}/type"), "block.unknown".to_owned()));
                }
                continue;
            }
            if is_instance(type_, block.get("version").is_some()) {
                instances.push(ptr.clone());
                out.extend(
                    check_instance(block)
                        .into_iter()
                        .map(|(p, c)| (format!("{at}{p}"), c)),
                );
                continue;
            }
            if block.get("version").is_some() {
                out.push((format!("{at}/version"), "composition.version".to_owned()));
            }
            if super::source::REPEATS.contains(&type_) && block["bind"]["from"].is_string() {
                repeats.push(ptr.clone());
            }
            let def = builtin_blocks()
                .into_iter()
                .find(|b| b.type_ == type_)
                .or_else(|| super::blocks::module_block(type_).map(|m| m.0));
            match def {
                None => out.push((format!("{at}/type"), "block.unknown".to_owned())),
                Some(def) => {
                    let variant = block.get("variant").and_then(Value::as_str);
                    if def.variant(variant).is_none() {
                        out.push((format!("{at}/variant"), "block.variant".to_owned()));
                    }
                    // An item path in a source repeat is filled and checked at render.
                    let repeated = repeats.iter().any(|r| ptr.starts_with(&format!("{r}/")));
                    let mut found = block_errors(type_, &block["props"]).unwrap_or_default();
                    found.extend(question_list_errors(&block["props"]));
                    // A form lists its fields only where it asks for consent.
                    let asks =
                        |a: BlockAct| variant.is_some_and(|v| a.consent_variants.contains(&v));
                    let listed = block["props"]["fields"]
                        .as_array()
                        .is_some_and(|l| !l.is_empty());
                    if listed && def.data.acts.is_some_and(|a| !asks(a)) {
                        found.push(("/fields".to_owned(), "form.fields_variant".to_owned()));
                    }
                    for (ptr, code) in found {
                        let v = block["props"].pointer(&ptr).and_then(Value::as_str);
                        if repeated && v.is_some_and(|s| s.starts_with("{{item.")) {
                            continue;
                        }
                        out.push((format!("{at}/props{ptr}"), code));
                    }
                }
            }
        }
    }
    out.extend(node::check_style(&data["doc"]));
    if let Some(page) = Page::lenient(data) {
        let tree = page.doc.to_node();
        out.extend(node::check_limits(&tree));
        out.extend(node::check_nesting(&tree));
        out.extend(super::layout::check_layout(&tree));
        out.extend(super::source::check_binds(&tree));
        out.extend(super::action::check_ons(&tree));
        if pieces && !(instances.is_empty() && repeats.is_empty()) {
            out.extend(check_page(&page));
            let mut seen = HashSet::new();
            out.retain(|e| seen.insert(e.clone()));
        }
    }
    out
}
