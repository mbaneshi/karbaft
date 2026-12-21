//! A Node is one envelope for anything visible: `{id, type, variant, props,
//! style, bind, on, children}`, nested to any depth and walked one way.
//! A page is still stored as sections holding blocks; the tree is how the
//! kernel reads and checks it (`docs/superpowers/plans/2026-12-20-ui-primitives.md`,
//! primitive 2).

use super::blocks::{Slot, builtin_blocks, module_block};
use super::page::{Band, Block, PageDoc, Section, Spacing};
use crate::command::FieldErrors;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

/// The id of a page's root node. No block or section id can be empty.
pub const ROOT_ID: &str = "";
pub const PAGE: &str = "page";
pub const SECTION: &str = "section";
/// RFC §5.4 limits, checked by [`check_limits`].
pub const MAX_DEPTH: usize = 8;
pub const MAX_NODES: usize = 400;
pub const MAX_CHILDREN: usize = 48;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<String>,
    /// An object; `{}` for the root and a section without an anchor.
    #[serde(default)]
    pub props: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// Map stage 4. Refused until then (`node.bind`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bind: Option<Value>,
    /// Map stage 4. Refused until then (`node.on`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
}

/// A section's look, in today's two choices. Map stage 3 opens the other keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Style {
    /// Today's section `band`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<Band>,
    /// Today's section `spacing`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_block: Option<Spacing>,
}

/// Child indices from the root; the root's path is empty.
pub type Path = Vec<usize>;

impl Node {
    pub(crate) fn leaf(id: &str, type_: &str, variant: Option<String>, props: Value) -> Node {
        Node {
            id: id.to_owned(),
            type_: type_.to_owned(),
            variant,
            props,
            style: None,
            bind: None,
            on: None,
            children: vec![],
        }
    }

    /// Every node, root first, depth first, in document order.
    pub fn walk(&self) -> impl Iterator<Item = (Path, &Node)> {
        let mut out = vec![];
        let mut stack = vec![(Path::new(), self)];
        while let Some((path, n)) = stack.pop() {
            for (i, c) in n.children.iter().enumerate().rev() {
                let mut p = path.clone();
                p.push(i);
                stack.push((p, c));
            }
            out.push((path, n));
        }
        out.into_iter()
    }

    pub fn find(&self, id: &str) -> Option<(Path, &Node)> {
        self.walk().find(|(_, n)| n.id == id)
    }

    pub fn at(&self, path: &[usize]) -> Option<&Node> {
        path.iter().try_fold(self, |n, &i| n.children.get(i))
    }

    pub fn at_mut(&mut self, path: &[usize]) -> Option<&mut Node> {
        path.iter().try_fold(self, |n, &i| n.children.get_mut(i))
    }
}

/// Which child a parent accepts on a page in this stage: the root accepts a
/// section; a section accepts a page block (built in, `Slot::Page`, or a
/// module block); nothing else holds children. Stage 5 moves this into the
/// parent's Definition.
pub fn page_accepts(parent: &str, child: &str) -> bool {
    match parent {
        PAGE => child == SECTION,
        SECTION => {
            builtin_blocks()
                .iter()
                .any(|b| b.type_ == child && b.slot == Slot::Page)
                || module_block(child).is_some()
        }
        _ => false,
    }
}

/// Whether a node of this type may carry `style`: a section only, in this stage.
pub fn styled(type_: &str) -> bool {
    type_ == SECTION
}

/// Depth, node count and children per node, as `("/doc", code)` with codes
/// `node.depth`, `node.count`, `node.children`, each at most once.
pub fn check_limits(root: &Node) -> Vec<(String, String)> {
    let (mut depth, mut count, mut wide) = (false, 0, false);
    for (path, n) in root.walk() {
        depth |= path.len() + 1 > MAX_DEPTH;
        count += 1;
        wide |= n.children.len() > MAX_CHILDREN;
    }
    [
        (depth, "node.depth"),
        (count > MAX_NODES, "node.count"),
        (wide, "node.children"),
    ]
    .into_iter()
    .filter(|(bad, _)| *bad)
    .map(|(_, code)| ("/doc".to_owned(), code.to_owned()))
    .collect()
}

/// The rule behind [`section_ids`], over each section's own id (if any)
/// and every block id on the page.
fn derive_ids<'a>(own: &[Option<&'a str>], blocks: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut taken: HashSet<String> = own
        .iter()
        .flatten()
        .copied()
        .chain(blocks)
        .map(str::to_owned)
        .collect();
    let mut out = vec![];
    for (i, id) in own.iter().enumerate() {
        let id = id.map(str::to_owned).unwrap_or_else(|| {
            let base = format!("section-{}", i + 1);
            let mut id = base.clone();
            let mut k = 2;
            while taken.contains(&id) {
                id = format!("{base}-{k}");
                k += 1;
            }
            id
        });
        taken.insert(id.clone());
        out.push(id);
    }
    out
}

/// Each section's id, in order: its own, or derived. Derived:
/// "section-<1-based position>"; when that is taken by any explicit section
/// id or any block id on the page, "section-<position>-<k>" with the
/// smallest k from 2 not taken. Explicit ids are reserved before any id is
/// derived.
pub fn section_ids(doc: &PageDoc) -> Vec<String> {
    let own: Vec<Option<&str>> = doc.sections.iter().map(|s| s.id.as_deref()).collect();
    derive_ids(&own, doc.blocks().map(|b| b.id.as_str()))
}

fn refused(code: &str, id: &str, what: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert("/doc".into(), code.into(), format!("node \"{id}\": {what}"));
    e
}

/// `bind`, `on` and children a parent does not accept, for any node.
fn refuse_common(parent: &str, n: &Node) -> Result<(), FieldErrors> {
    if !page_accepts(parent, &n.type_) {
        return Err(refused("node.parent", &n.id, "not accepted by its parent"));
    }
    if n.bind.is_some() {
        return Err(refused("node.bind", &n.id, "bind waits for map stage 4"));
    }
    if n.on.is_some() {
        return Err(refused("node.on", &n.id, "on waits for map stage 4"));
    }
    if n.style.is_some() && !styled(&n.type_) {
        return Err(refused(
            "style.not_allowed",
            &n.id,
            "only a section has a style",
        ));
    }
    Ok(())
}

impl PageDoc {
    /// The tree: a root ([`ROOT_ID`], [`PAGE`]) holding one [`SECTION`] node
    /// per section (id from [`section_ids`], props `{}` or `{"anchor": ..}`,
    /// style from band and spacing), each holding its blocks.
    pub fn to_node(&self) -> Node {
        let mut root = Node::leaf(ROOT_ID, PAGE, None, json!({}));
        for (s, id) in self.sections.iter().zip(section_ids(self)) {
            let mut props = Map::new();
            if let Some(a) = &s.anchor {
                props.insert("anchor".into(), json!(a));
            }
            let mut n = Node::leaf(&id, SECTION, None, Value::Object(props));
            if s.band.is_some() || s.spacing.is_some() {
                n.style = Some(Style {
                    surface: s.band,
                    space_block: s.spacing,
                });
            }
            n.children = s
                .blocks
                .iter()
                .map(|b| Node::leaf(&b.id, &b.type_, b.variant.clone(), b.props.clone()))
                .collect();
            root.children.push(n);
        }
        root
    }

    /// The inverse of [`PageDoc::to_node`]. A section's id is written only
    /// when it differs from the id [`section_ids`] would derive for it at
    /// its position in the result. Errors (pointer "/doc"): `node.parent`,
    /// `style.not_allowed`, `node.props`, `node.variant`, `node.bind`, `node.on`.
    pub fn from_node(root: &Node) -> Result<PageDoc, FieldErrors> {
        if root.type_ != PAGE || root.bind.is_some() || root.on.is_some() || root.style.is_some() {
            return Err(refused(
                "node.parent",
                &root.id,
                "the root must be a plain page",
            ));
        }
        let mut sections = vec![];
        for s in &root.children {
            refuse_common(PAGE, s)?;
            if s.variant.is_some() {
                return Err(refused("node.variant", &s.id, "a section has no variant"));
            }
            let anchor = match &s.props {
                Value::Null => None,
                Value::Object(p) if p.iter().all(|(k, v)| k == "anchor" && v.is_string()) => {
                    p.get("anchor").and_then(Value::as_str).map(str::to_owned)
                }
                _ => {
                    return Err(refused(
                        "node.props",
                        &s.id,
                        "a section's only prop is anchor",
                    ));
                }
            };
            let mut blocks = vec![];
            for b in &s.children {
                refuse_common(SECTION, b)?;
                if let Some(c) = b.children.first() {
                    return Err(refused("node.parent", &c.id, "a block holds no children"));
                }
                blocks.push(Block {
                    id: b.id.clone(),
                    type_: b.type_.clone(),
                    variant: b.variant.clone(),
                    props: b.props.clone(),
                });
            }
            let style = s.style.unwrap_or_default();
            sections.push(Section {
                id: Some(s.id.clone()),
                band: style.surface,
                spacing: style.space_block,
                anchor,
                blocks,
            });
        }
        let mut doc = PageDoc { sections };
        let want = section_ids(&doc);
        for i in 0..doc.sections.len() {
            let own = doc.sections[i].id.take();
            if section_ids(&doc) != want {
                doc.sections[i].id = own;
            }
        }
        Ok(doc)
    }
}

/// Every block of a stored page's `doc` value, in order, with its pointer
/// under the doc ("/sections/{i}/blocks/{j}"). A section that is not an
/// object or whose blocks are not a list is skipped.
pub fn doc_blocks(doc: &Value) -> Vec<(String, &Value)> {
    let sections = doc["sections"].as_array().into_iter().flatten().enumerate();
    sections
        .flat_map(|(i, s)| {
            let blocks = s["blocks"].as_array().into_iter().flatten().enumerate();
            blocks.map(move |(j, b)| (format!("/sections/{i}/blocks/{j}"), b))
        })
        .collect()
}

pub fn doc_blocks_mut(doc: &mut Value) -> Vec<&mut Value> {
    doc.get_mut("sections")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
        .filter_map(|s| s.get_mut("blocks").and_then(Value::as_array_mut))
        .flatten()
        .collect()
}

/// Writes every derived section id into a `doc` value (for readers that
/// need ids). Leaves a malformed doc as it is.
pub fn fill_section_ids(doc: &mut Value) {
    let ids = {
        let sections = doc["sections"].as_array().into_iter().flatten();
        let own: Vec<Option<&str>> = sections.map(|s| s["id"].as_str()).collect();
        let blocks = doc_blocks(doc);
        derive_ids(&own, blocks.iter().filter_map(|(_, b)| b["id"].as_str()))
    };
    let sections = doc.get_mut("sections").and_then(Value::as_array_mut);
    for (s, id) in sections.into_iter().flatten().zip(ids) {
        if let Some(o) = s.as_object_mut()
            && !o.get("id").is_some_and(Value::is_string)
        {
            o.insert("id".into(), Value::String(id));
        }
    }
}
