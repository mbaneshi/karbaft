//! What a screen is made of: Definitions (what a type is), nodes (one visible
//! thing, nested), the dashboard's views and reads, and settings schemas.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// `GET`: the dashboard's view Definitions and reads ([`Views`]).
pub const VIEWS: &str = "/v1/views";
/// `GET`: the modules the caller may see, with their records ([`ModuleInfo`]s).
pub const MODULES: &str = "/v1/modules";
/// `GET`: the settings groups and their schemas ([`SettingsSchemas`]).
pub const SCHEMA: &str = "/v1/schema";

/// What a Definition describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Block,
    Record,
    Composition,
    View,
    /// A value this build does not know: a newer site's. Leave such a Definition out.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

/// A named hole of a piece, which each use fills with its own blocks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SlotDecl {
    pub name: String,
    pub label: String,
    /// Block types; `["page"]`: any page block.
    pub accepts: Vec<String>,
    pub max: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct VariantInfo {
    pub id: String,
    pub label: String,
    pub hint: String,
    pub description: String,
    /// A piece's node tree for this variant; absent on a block.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Value>,
}

/// One description of a type (a page block, a record, a piece or a view), in
/// the one format every screen and the assistant read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Definition {
    pub kind: Kind,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    pub version: u32,
    pub label: String,
    pub hint: String,
    pub description: String,
    pub icon: Option<String>,
    pub group: Option<String>,
    /// Where it may go: `page`, `header`, `footer` or `dashboard`. Absent
    /// for a record.
    pub region: Option<String>,
    /// JSON Schema plus the `x-` vocabulary.
    pub schema: Value,
    /// The first is the default. Empty for a record.
    pub variants: Vec<VariantInfo>,
    pub slots: Vec<SlotDecl>,
    pub fixtures: Vec<Value>,
    /// Present on a type that reads data.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reads: Option<Value>,
    /// Present on a type that runs an action.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acts: Option<Value>,
    /// Present on a type that holds others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts: Option<Value>,
    /// A container's own style keys, in form order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Value>,
    /// A record in [`MODULES`]: its name in the plural.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label_plural: Option<String>,
    /// A record in [`MODULES`]: the field a list shows as the row's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_field: Option<String>,
    /// A record in [`MODULES`]: the assistant may propose changes to it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_proposes: Option<bool>,
}

/// One visible thing, nested to any depth. `props`, `style`, `bind` and `on`
/// are checked by the site against the node's Definition; here they are
/// carried as they are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    #[serde(default)]
    pub props: Value,
    /// The piece version an instance is linked to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Value>,
    /// What a node that reads shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<Value>,
    /// What a node that acts runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

/// The form of a dashboard read's answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    /// One item, whose fields a path may name.
    Scalar,
    /// Rows, consumed whole by the view.
    Records,
    /// One item and one list of rows; a table takes the list.
    Listed,
    /// A value this build does not know: a newer site's. Do not offer such a read.
    #[serde(other)]
    #[schemars(skip)]
    Unknown,
}

/// A named read a view may show. The route keeps its own permission checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReadDecl {
    /// `<owner>.<name>`.
    pub name: String,
    pub label: String,
    pub shape: Shape,
    pub filters: Vec<String>,
    /// The item's fields a path may name; empty: consumed whole.
    pub fields: Vec<String>,
    /// e.g. `GET /v1/<owner>/<name>`.
    pub route: String,
    /// In words.
    pub permission: String,
    /// A module's own read: each part of its answer by key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parts: Option<BTreeMap<String, ReadPart>>,
}

/// One part of a module's read: one object, or rows of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ReadPart {
    /// Rows, not one object.
    pub list: bool,
    /// The object schema, with the words a record's has (`x-label`, `x-money`).
    pub schema: Value,
}

/// The answer of [`VIEWS`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Views {
    pub views: Vec<Definition>,
    pub reads: Vec<ReadDecl>,
}

/// One module, as [`MODULES`] lists it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ModuleInfo {
    pub id: String,
    pub version: String,
    pub label: String,
    pub enabled: bool,
    /// Why it is off, when the site knows.
    pub reason: Option<String>,
    /// Its records, each with `label_plural` and `title_field`.
    pub entities: Vec<Definition>,
    /// The module's settings groups.
    pub settings: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsGroup {
    pub group: String,
    pub label: String,
    pub schema: Value,
}

/// The answer of [`SCHEMA`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsSchemas {
    pub groups: Vec<SettingsGroup>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_node_nests_and_writes_back_what_it_read() {
        let raw = r#"{"id":"a","type":"view-grid","props":{"name":"x"},
                      "children":[{"id":"b","type":"view-text","props":{}}]}"#;
        let node: Node = serde_json::from_str(raw).unwrap();
        assert_eq!(node.children[0].type_, "view-text");
        let back: Node = serde_json::from_value(serde_json::to_value(&node).unwrap()).unwrap();
        assert_eq!(back, node);
    }
}
