//! A Definition is the one checked description of a type: a page block or a
//! record, its JSON Schema and the `x-` keywords that annotate it. Map:
//! `docs/superpowers/plans/2026-12-20-ui-primitives.md` (primitive 1).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Where a keyword may appear. Documentation for the table and its JSON
/// export; stage 1 checks names, value types and values, not placement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum On {
    Any,
    Field,
    Object,
    Enum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueKind {
    String,
    Bool,
    Integer,
    Strings,
    Object,
    Array,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Keyword {
    pub name: &'static str,
    pub on: On,
    pub value: ValueKind,
    /// One plain line.
    pub meaning: &'static str,
}

macro_rules! keywords {
    ($($name:literal, $on:ident, $value:ident, $meaning:literal;)+) => {
        &[$(Keyword { name: $name, on: On::$on, value: ValueKind::$value, meaning: $meaning }),+]
    };
}

/// Every `x-` keyword a schema served by Karb may carry. A keyword enters
/// this table only together with the code that reads it.
#[rustfmt::skip]
pub const VOCABULARY: &[Keyword] = keywords![
    "x-label", Any, String, "Persian label";
    "x-widget", Field, String, "which form widget, one of WIDGETS";
    "x-hint", Field, String, "one plain line under the field";
    "x-order", Object, Strings, "the visible fields, in form order";
    "x-labels", Enum, Strings, "Persian label per enum value, same order";
    "x-tones", Field, Object, "per value of a yes or no or an enum, its meaning: one of TONES";
    "x-ref", Field, String, "the id of a row of another record type";
    "x-icon", Object, String, "the menu icon of a record's list";
    "x-description", Object, String, "one plain Persian line on what a record holds";
    "x-hidden", Field, Bool, "saved, never shown on the form";
    "x-section", Object, String, "the menu section of a record";
    "x-type", Field, String, "a semantic type the kernel normalizes, one of TYPES";
    "x-menu", Object, Bool, "whether a record has a menu entry";
    "x-menu-order", Object, Integer, "the place of a record in its menu section";
    "x-menu-advanced", Object, Bool, "the menu entry sits under \"advanced\"";
    "x-show-when", Field, Object, "shown only while other fields hold given values";
    "x-blocks", Field, Array, "the block catalogue for a page editor (added by the kernel)";
    "x-block-groups", Field, Array, "the picker's groups for a page editor (added by the kernel)";
    "x-style", Field, Object, "the style keys each node kind accepts, with their steps (added by the kernel)";
    "x-style-kept", Field, Array, "style keys a stored block keeps and can lose, with no control to set them (added by the kernel)";
    "x-sources", Field, Array, "the public sources a block may read (added by the kernel)";
    "x-actions", Field, Array, "the intake commands a form may run (added by the kernel)";
    "x-compositions", Field, Array, "the site's pieces a page may place (added by the kernel)";
    "x-timezone", Field, String, "the site's timezone (added by the server)";
    "x-translatable", Field, Bool, "an owner's text that a translation may replace";
    "x-fact", Field, Bool, "a value shown as a fact: a path into a read, never a literal the assistant wrote";
    "x-agent", Field, Bool, "a field an agent may read through the record's generated reads";
    "x-money", Field, Bool, "a whole number in minor units; its currency is the record's own `currency` field if it has one, else the site's";
];

/// The values `x-widget` may name: the dashboard's `WIDGETS`
/// (`web/dashboard/src/lib/SchemaForm.svelte`), in the same order.
#[rustfmt::skip]
pub const WIDGETS: &[&str] = &[
    "text", "textarea", "datetime", "date", "image", "link", "color", "number",
    "boolean", "select", "markdown", "bale_link", "blocks", "image_file", "answers",
];

/// The meanings `x-tones` may give a value; never a colour.
pub const TONES: &[&str] = &["normal", "good", "attention"];

/// The values `x-type` may name.
pub const TYPES: &[&str] = &[crate::types::PHONE];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordError {
    /// JSON pointer of the schema node that carries the keyword.
    pub at: String,
    pub keyword: String,
    /// "keyword.unknown", "keyword.value", "widget.unknown", "type.unknown", "tone.unknown" or
    /// "money.type" (`x-money` on a field that is not an integer).
    pub code: &'static str,
}

impl std::fmt::Display for KeywordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {} at {}", self.code, self.keyword, self.at)
    }
}

/// Every keyword problem in `schema`, in walk order. Empty means it passes.
pub fn check_schema(schema: &Value) -> Vec<KeywordError> {
    let mut out = Vec::new();
    walk(schema, "", &mut out);
    out
}

fn value_fits(kind: ValueKind, v: &Value) -> bool {
    match kind {
        ValueKind::String => v.is_string(),
        ValueKind::Bool => v.is_boolean(),
        ValueKind::Integer => v.is_i64(),
        ValueKind::Strings => v.as_array().is_some_and(|a| a.iter().all(Value::is_string)),
        ValueKind::Object => v.is_object(),
        ValueKind::Array => v.is_array(),
    }
}

fn keyword_error(name: &str, v: &Value) -> Option<&'static str> {
    let Some(k) = VOCABULARY.iter().find(|k| k.name == name) else {
        return Some("keyword.unknown");
    };
    let named = |list: &[&str]| v.as_str().is_some_and(|s| list.contains(&s));
    if !value_fits(k.value, v) {
        Some("keyword.value")
    } else if name == "x-widget" && !named(WIDGETS) {
        Some("widget.unknown")
    } else if name == "x-type" && !named(TYPES) {
        Some("type.unknown")
    } else if name == "x-tones"
        && !v
            .as_object()
            .into_iter()
            .flatten()
            .all(|(_, t)| t.as_str().is_some_and(|t| TONES.contains(&t)))
    {
        Some("tone.unknown")
    } else {
        None
    }
}

fn boolean_words(node: &serde_json::Map<String, Value>, v: &Value) -> bool {
    node.get("type").is_some_and(|t| t == "boolean")
        && v.as_object().is_some_and(|o| {
            o.len() == 2
                && ["true", "false"]
                    .iter()
                    .all(|k| o.get(*k).is_some_and(Value::is_string))
        })
}

/// A schema node typed `integer`, alone or next to `null` (an optional amount).
fn integer_typed(node: &serde_json::Map<String, Value>) -> bool {
    match node.get("type") {
        Some(Value::String(t)) => t == "integer",
        Some(Value::Array(types)) => types.iter().any(|t| t == "integer"),
        _ => false,
    }
}

fn walk(node: &Value, at: &str, out: &mut Vec<KeywordError>) {
    let Some(o) = node.as_object() else { return };
    for (key, v) in o {
        if key.starts_with("x-") {
            // A yes or no names its two words by wording key, not by list.
            if key == "x-labels" && boolean_words(o, v) {
                continue;
            }
            if let Some(code) = keyword_error(key, v) {
                out.push(KeywordError {
                    at: at.to_owned(),
                    keyword: key.clone(),
                    code,
                });
            } else if key == "x-money" && *v == Value::Bool(true) && !integer_typed(o) {
                out.push(KeywordError {
                    at: at.to_owned(),
                    keyword: key.clone(),
                    code: "money.type",
                });
            }
            continue;
        }
        let here = format!("{at}/{key}");
        match key.as_str() {
            "properties" | "$defs" | "definitions" | "patternProperties" => {
                for (name, sub) in v.as_object().into_iter().flatten() {
                    let name = name.replace('~', "~0").replace('/', "~1");
                    walk(sub, &format!("{here}/{name}"), out);
                }
            }
            "items" | "additionalProperties" | "not" | "if" | "then" | "else" | "contains" => {
                walk(v, &here, out)
            }
            "anyOf" | "oneOf" | "allOf" | "prefixItems" => {
                for (i, sub) in v.as_array().into_iter().flatten().enumerate() {
                    walk(sub, &format!("{here}/{i}"), out);
                }
            }
            _ => {}
        }
    }
}

/// [`check_schema`] as a boot error naming the module and the type.
pub fn ensure_schema(module: &str, type_: &str, schema: &Value) -> anyhow::Result<()> {
    let errors = check_schema(schema);
    anyhow::ensure!(
        errors.is_empty(),
        "module {module}: {type_}: {}",
        errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("; ")
    );
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Translatable {
    /// Top-level props, in field order.
    pub props: Vec<String>,
    /// `(list prop, item props)`, in field order.
    pub lists: Vec<(String, Vec<String>)>,
}

/// The properties of an object schema: the names in its `x-order`, then the
/// others by name.
fn fields(obj: &Value) -> Vec<(&str, &Value)> {
    let props = obj["properties"].as_object();
    let ordered = obj["x-order"].as_array().into_iter().flatten();
    let mut names: Vec<&str> = ordered
        .filter_map(Value::as_str)
        .filter(|n| props.is_some_and(|p| p.contains_key(*n)))
        .collect();
    for k in props.into_iter().flat_map(|p| p.keys()) {
        if !names.contains(&k.as_str()) {
            names.push(k);
        }
    }
    names
        .into_iter()
        .map(|n| (n, &obj["properties"][n]))
        .collect()
}

fn marked(obj: &Value) -> Vec<String> {
    let fields = fields(obj).into_iter();
    fields
        .filter(|(_, f)| f["x-translatable"] == true)
        .map(|(n, _)| n.to_owned())
        .collect()
}

/// The fields marked `x-translatable: true` in an object schema, in the
/// order of [`fields`]. A property with `items` is a list; its items follow
/// a local `#/$defs/<name>` reference, and the list counts only when an item
/// field is marked.
pub fn translatable(schema: &Value) -> Translatable {
    let mut t = Translatable::default();
    for (name, field) in fields(schema) {
        let Some(items) = field.get("items") else {
            if field["x-translatable"] == true {
                t.props.push(name.to_owned());
            }
            continue;
        };
        let def = items["$ref"]
            .as_str()
            .and_then(|r| r.strip_prefix("#/$defs/"));
        let item_fields = marked(def.map_or(items, |d| &schema["$defs"][d]));
        if !item_fields.is_empty() {
            t.lists.push((name.to_owned(), item_fields));
        }
    }
    t
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Block,
    Record,
    Composition,
    View,
}

/// A named hole of a piece (UI primitives stage 5c): each use fills it with
/// its own blocks, of the types `accepts` names (`["page"]`: any page block).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SlotDecl {
    pub name: String,
    pub label: String,
    pub accepts: Vec<String>,
    /// 1..=48.
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VariantInfo {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub description: String,
    /// A piece's node tree for this variant (stage 5c); absent on a block.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

/// One description of a type, a page block or a record, in one format.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Definition {
    pub kind: Kind,
    #[serde(rename = "type")]
    pub type_: String,
    pub version: u32,
    pub label: String,
    pub hint: String,
    pub description: String,
    pub icon: Option<String>,
    pub group: Option<String>,
    /// Where a block may go: "page", "header" or "footer". `None` for a record.
    pub region: Option<&'static str>,
    /// JSON Schema plus the vocabulary.
    pub schema: Value,
    /// Not deprecated, first is the default. Empty for a record.
    pub variants: Vec<VariantInfo>,
    /// Named holes of a piece (stage 5c); empty for a block and a record.
    pub slots: Vec<SlotDecl>,
    pub fixtures: Vec<Value>,
    /// `{source, limit_prop, default_limit, where_props}` of a block that
    /// reads (map stage 4); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reads: Option<Value>,
    /// `{target_prop, posts, consent_variants}` of a block that runs an
    /// action (map stage 4); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub acts: Option<Value>,
    /// `"page"` for a block that holds page blocks (stage 5b); absent for a leaf.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts: Option<Value>,
    /// A container's own style keys, in form order; absent when none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Value>,
}

impl Definition {
    /// The served form, as the dashboard and the agent read it.
    pub fn to_json(&self) -> Value {
        serde_json::to_value(self).expect("a Definition serializes")
    }
}
