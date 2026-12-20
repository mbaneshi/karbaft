//! Change: one list of operations on a page tree (`ChangeOp`), applied in
//! order and checked once at the end. Pure (page in, page out), so a
//! changeset can be simulated and previewed without writing. The dashboard
//! editor and the assistant both edit a page through it
//! (`docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 3).

use super::node::{self, Node, PAGE, Path, SECTION, Style};
use super::page::Page;
use crate::command::FieldErrors;
use crate::entity::Entity;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashSet;

/// One operation on a page tree. Named `ChangeOp` because `changeset::Op` (a
/// queued command call) already exists. `after: None` means first among the
/// parent's children.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ChangeOp {
    /// Insert `node` (with its children) under `parent`, after the child `after`.
    Add {
        parent: String,
        #[serde(default)]
        after: Option<String>,
        node: Node,
    },
    /// Delete a node and everything inside it.
    Remove { id: String },
    /// Put a node under `parent`, after the child `after`.
    Move {
        id: String,
        parent: String,
        #[serde(default)]
        after: Option<String>,
    },
    /// Shallow merge into props; a null value removes the key.
    Set { id: String, props: Value },
    /// Shallow merge into style; a null value removes the key.
    Style { id: String, style: Value },
    /// `None`: the type's default layout.
    Variant {
        id: String,
        #[serde(default)]
        variant: Option<String>,
    },
}

/// The kinds, in this order; the shared case file lists the same.
pub const KINDS: [&str; 6] = ["add", "remove", "move", "set", "style", "variant"];

/// The style keys open in this stage (map stage 3 opens the rest).
const STYLE_KEYS: [&str; 2] = ["surface", "space_block"];

pub(crate) fn one(pointer: &str, code: &str, message: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    e
}

fn id_ok(id: &str) -> bool {
    (1..=40).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn merge(into: &Value, patch: &Map<String, Value>) -> Value {
    let mut out = into.as_object().cloned().unwrap_or_default();
    for (k, v) in patch {
        if v.is_null() {
            out.remove(k);
        } else {
            out.insert(k.clone(), v.clone());
        }
    }
    Value::Object(out)
}

/// A new node and everything inside it: ids well formed and free, nesting
/// accepted, no `bind` or `on`, style only where allowed, props objects.
fn check_new(
    tree: &Node,
    parent: &str,
    new: &Node,
    at: &str,
    accepts: &dyn Fn(&str, &str) -> bool,
    styled: &dyn Fn(&str) -> bool,
) -> Result<(), FieldErrors> {
    let mut seen = HashSet::new();
    let mut stack = vec![(parent.to_owned(), new, at.to_owned())];
    while let Some((parent, n, at)) = stack.pop() {
        let (code, ptr, what) = if !accepts(&parent, &n.type_) {
            ("node.parent", "", "not accepted by its parent")
        } else if !id_ok(&n.id) {
            ("node.id", "/id", "an id is [a-z0-9-], 1 to 40 characters")
        } else if tree.find(&n.id).is_some() || !seen.insert(n.id.as_str()) {
            ("node.taken", "/id", "this id is already used on the page")
        } else if n.bind.is_some() {
            ("node.bind", "", "bind waits for map stage 4")
        } else if n.on.is_some() {
            ("node.on", "", "on waits for map stage 4")
        } else if n.style.is_some() && !styled(&n.type_) {
            ("style.not_allowed", "/style", "this node has no style")
        } else if n.variant.is_some() && (n.type_ == PAGE || n.type_ == SECTION) {
            ("node.variant", "/variant", "a section has no variant")
        } else if !(n.props.is_object() || n.props.is_null()) {
            ("type", "/props", "props must be an object")
        } else {
            for (i, c) in n.children.iter().enumerate() {
                stack.push((n.type_.clone(), c, format!("{at}/children/{i}")));
            }
            continue;
        };
        // An unaccepted top node is reported on the op's parent.
        let ptr = match (code, at.ends_with("/node")) {
            ("node.parent", true) => at.trim_end_matches("/node").to_owned() + "/parent",
            _ => format!("{at}{ptr}"),
        };
        return Err(one(&ptr, code, what));
    }
    Ok(())
}

/// Where `after` puts a new child of the node at `parent`: the index after
/// it, or 0 for `None`.
fn slot(tree: &Node, parent: &Path, after: Option<&str>, at: &str) -> Result<usize, FieldErrors> {
    let Some(after) = after else { return Ok(0) };
    let kids = &tree.at(parent).expect("parent path").children;
    match kids.iter().position(|c| c.id == after) {
        Some(k) => Ok(k + 1),
        None if tree.find(after).is_none() => Err(one(
            &format!("{at}/after"),
            "node.not_found",
            "no node with this id",
        )),
        None => Err(one(
            &format!("{at}/after"),
            "node.after",
            "after must be a child of parent",
        )),
    }
}

fn found<'a>(
    tree: &'a Node,
    id: &str,
    at: &str,
    field: &str,
) -> Result<(Path, &'a Node), FieldErrors> {
    tree.find(id).ok_or_else(|| {
        one(
            &format!("{at}/{field}"),
            "node.not_found",
            "no node with this id",
        )
    })
}

fn detach(tree: &mut Node, path: &Path) -> Node {
    let (last, up) = path.split_last().expect("not the root");
    tree.at_mut(up).expect("path").children.remove(*last)
}

fn apply_one(
    tree: &mut Node,
    op: &ChangeOp,
    at: &str,
    accepts: &dyn Fn(&str, &str) -> bool,
    styled: &dyn Fn(&str) -> bool,
) -> Result<(), FieldErrors> {
    let not_root = |id: &str, field: &str| {
        if id == node::ROOT_ID {
            Err(one(
                &format!("{at}/{field}"),
                "node.root",
                "the page itself",
            ))
        } else {
            Ok(())
        }
    };
    match op {
        ChangeOp::Add {
            parent,
            after,
            node: new,
        } => {
            let (ppath, p) = found(tree, parent, at, "parent")?;
            check_new(
                tree,
                &p.type_.clone(),
                new,
                &format!("{at}/node"),
                accepts,
                styled,
            )?;
            let k = slot(tree, &ppath, after.as_deref(), at)?;
            let mut new = new.clone();
            if new.props.is_null() {
                new.props = Value::Object(Map::new());
            }
            tree.at_mut(&ppath).expect("path").children.insert(k, new);
        }
        ChangeOp::Remove { id } => {
            not_root(id, "id")?;
            let (path, _) = found(tree, id, at, "id")?;
            detach(tree, &path);
        }
        ChangeOp::Move { id, parent, after } => {
            not_root(id, "id")?;
            let (path, n) = found(tree, id, at, "id")?;
            let (ppath, p) = found(tree, parent, at, "parent")?;
            if ppath.starts_with(&path) {
                return Err(one(
                    &format!("{at}/parent"),
                    "node.cycle",
                    "a node cannot move into itself",
                ));
            }
            if !accepts(&p.type_, &n.type_) {
                return Err(one(
                    &format!("{at}/parent"),
                    "node.parent",
                    "not accepted by this parent",
                ));
            }
            if after.as_deref() == Some(id.as_str()) {
                return Err(one(
                    &format!("{at}/after"),
                    "node.after",
                    "a node cannot follow itself",
                ));
            }
            let moved = detach(tree, &path);
            let (ppath, _) = tree.find(parent).expect("parent outside the moved node");
            let k = slot(tree, &ppath, after.as_deref(), at)?;
            tree.at_mut(&ppath).expect("path").children.insert(k, moved);
        }
        ChangeOp::Set { id, props } => {
            not_root(id, "id")?;
            let (path, _) = found(tree, id, at, "id")?;
            let Some(patch) = props.as_object() else {
                return Err(one(
                    &format!("{at}/props"),
                    "type",
                    "props must be an object",
                ));
            };
            let n = tree.at_mut(&path).expect("path");
            n.props = merge(&n.props, patch);
        }
        ChangeOp::Style { id, style } => {
            let (path, n) = found(tree, id, at, "id")?;
            let Some(patch) = style.as_object() else {
                return Err(one(
                    &format!("{at}/style"),
                    "type",
                    "style must be an object",
                ));
            };
            if !styled(&n.type_) {
                return Err(one(
                    &format!("{at}/style"),
                    "style.not_allowed",
                    "this node has no style",
                ));
            }
            if let Some(k) = patch.keys().find(|k| !STYLE_KEYS.contains(&k.as_str())) {
                return Err(one(
                    &format!("{at}/style/{k}"),
                    "style.unknown",
                    "this style key waits for map stage 3",
                ));
            }
            let now = serde_json::to_value(n.style.unwrap_or_default()).expect("style");
            let style: Style = serde_json::from_value(merge(&now, patch))
                .map_err(|e| one(&format!("{at}/style"), "style.value", &e.to_string()))?;
            tree.at_mut(&path).expect("path").style = (style != Style::default()).then_some(style);
        }
        ChangeOp::Variant { id, variant } => {
            let (path, n) = found(tree, id, at, "id")?;
            if n.type_ == PAGE || n.type_ == SECTION {
                return Err(one(
                    &format!("{at}/variant"),
                    "node.variant",
                    "a section has no variant",
                ));
            }
            tree.at_mut(&path).expect("path").variant = variant.clone();
        }
    }
    Ok(())
}

/// Applies `ops` in order to a copy of `root`. Pure. `accepts(parent_type,
/// child_type)` and `styled(type)` decide nesting and style. Errors name
/// the first failing op at "/ops/{n}/{field}" (codes `node.not_found`,
/// `node.root`, `node.taken`, `node.id`, `node.parent`, `node.cycle`,
/// `node.after`, `node.variant`, `style.not_allowed`, `style.unknown`,
/// `style.value`, `type`, `node.bind`, `node.on`); then `check_limits`.
pub fn apply_tree(
    root: &Node,
    ops: &[ChangeOp],
    accepts: &dyn Fn(&str, &str) -> bool,
    styled: &dyn Fn(&str) -> bool,
) -> Result<Node, FieldErrors> {
    let mut tree = root.clone();
    for (n, op) in ops.iter().enumerate() {
        apply_one(&mut tree, op, &format!("/ops/{n}"), accepts, styled)?;
    }
    let mut e = FieldErrors::default();
    for (ptr, code) in node::check_limits(&tree) {
        e.insert(ptr, code.clone(), code);
    }
    if e.is_empty() { Ok(tree) } else { Err(e) }
}

/// Page fields a change may set beside its operations (the editor's title,
/// address and published switch, saved in the same version).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PageFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
}

/// The operations on the page's tree, then the fields, then `Page::check`
/// on the whole page: its errors keep the pointers a whole-page save
/// reports (`/doc/sections/{i}/blocks/{j}/...`, `/slug`).
pub fn apply(
    page: &Page,
    ops: &[ChangeOp],
    fields: Option<&PageFields>,
) -> Result<Page, FieldErrors> {
    let tree = apply_tree(&page.doc.to_node(), ops, &node::page_accepts, &node::styled)?;
    let mut out = page.clone();
    out.doc = super::page::PageDoc::from_node(&tree)?;
    if let Some(f) = fields {
        if let Some(t) = &f.title {
            out.title = t.clone();
        }
        if let Some(s) = &f.slug {
            out.slug = s.clone();
        }
        if let Some(p) = f.published {
            out.published = p;
        }
    }
    let mut e = FieldErrors::default();
    for (ptr, code) in Page::check(&serde_json::to_value(&out).expect("page serializes")) {
        e.insert(ptr, code.clone(), code);
    }
    if e.is_empty() { Ok(out) } else { Err(e) }
}
