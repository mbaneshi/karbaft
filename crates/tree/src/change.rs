//! Change: one list of operations on a page tree (`ChangeOp`), applied in
//! order and checked once at the end. Pure (page in, page out), so a
//! changeset can be simulated and previewed without writing. The dashboard
//! editor and the assistant both edit a page through it
//! (`docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 3).

use super::blocks::{acts_of, is_container};
use super::composition::{has_template, is_instance, is_piece, piece};
use super::node::{self, Node, PAGE, Path, SECTION, Style};
use super::page::Page;
use super::source::may_bind;
use karb_base::field_errors::FieldErrors;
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
    /// Replaces what a block that reads shows; `None` (null) clears it.
    Bind {
        id: String,
        #[serde(default)]
        bind: Option<Value>,
    },
    /// Replaces what a block that acts runs; `None` (null) clears it.
    On {
        id: String,
        #[serde(default)]
        on: Option<Value>,
    },
    /// A container's children take its place, in order; its style goes
    /// with it (UI primitives stage 5b).
    Unwrap { id: String },
    /// Puts the siblings `ids` (contiguous, in order) into `node`, a new empty
    /// container, at the place of the first (UI primitives stage 5b-2).
    Wrap { ids: Vec<String>, node: Node },
    /// Links a piece instance to another existing version (stage 5c).
    Pin { id: String, version: u32 },
    /// Replaces a piece instance by its expansion, as nodes the page owns.
    Detach { id: String },
}

/// The kinds, in this order; the shared case file lists the same.
pub const KINDS: [&str; 12] = [
    "add", "remove", "move", "set", "style", "variant", "bind", "on", "unwrap", "wrap", "pin",
    "detach",
];

/// What the site offers beside the rules every page follows: `layout` is the
/// page builder's switch (the `layout` settings group). Off, an `add` holding
/// a container or a piece and a `wrap` are refused with `layout.off`; nothing
/// else is (a stored instance stays pinnable and detachable).
#[derive(Debug, Clone, Copy, Default)]
pub struct ApplyRules {
    pub layout: bool,
}

/// `layout.off` at the first op that makes a new container or a new piece
/// (an `add` of an instance, a `pin` of a stored template to its twin).
pub fn gate(page: &Page, ops: &[ChangeOp]) -> Result<(), FieldErrors> {
    let off = |at: String| Err(one(&at, "layout.off", "the page builder is off"));
    for (n, op) in ops.iter().enumerate() {
        match op {
            ChangeOp::Wrap { .. } => return off(format!("/ops/{n}")),
            ChangeOp::Add { node, .. } => {
                let mut stack = vec![(node, format!("/ops/{n}/node"))];
                while let Some((x, at)) = stack.pop() {
                    if is_container(&x.type_) || is_instance(&x.type_, x.version.is_some()) {
                        return off(format!("{at}/type"));
                    }
                    let kids = x.children.iter().enumerate().rev();
                    stack.extend(kids.map(|(i, c)| (c, format!("{at}/children/{i}"))));
                }
            }
            ChangeOp::Pin { id, version } if *version > 1 => {
                let tree = page.doc.to_node();
                if tree.find(id).is_none_or(|(_, n)| n.version.is_none()) {
                    return off(format!("/ops/{n}/version"));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// Every answer `apply_tree` asks of the tree's kind (UI primitives stage
/// 6b-1): a page's answers, or another tree's (a dashboard view tree).
pub struct TreeRules<'a> {
    /// `(parent type, child type)`.
    pub accepts: &'a dyn Fn(&str, &str) -> bool,
    /// `(type, style key)`.
    pub style_allowed: &'a dyn Fn(&str, &str) -> bool,
    pub may_bind: &'a dyn Fn(&str) -> bool,
    pub acts: &'a dyn Fn(&str) -> bool,
    /// Unwrap and wrap take only a container.
    pub is_container: &'a dyn Fn(&str) -> bool,
    pub has_variant: &'a dyn Fn(&str) -> bool,
    /// Pieces exist: `version`, `pin` and `detach` (page: true).
    pub pieces: bool,
    pub limits: node::Limits,
}

fn page_acts(t: &str) -> bool {
    acts_of(t).is_some()
}

fn page_has_variant(t: &str) -> bool {
    t != PAGE && t != SECTION
}

impl<'a> TreeRules<'a> {
    /// Today's page answers, with the given nesting and style functions.
    pub fn page(
        accepts: &'a dyn Fn(&str, &str) -> bool,
        style_allowed: &'a dyn Fn(&str, &str) -> bool,
    ) -> TreeRules<'a> {
        TreeRules {
            accepts,
            style_allowed,
            may_bind: &may_bind,
            acts: &page_acts,
            is_container: &is_container,
            has_variant: &page_has_variant,
            pieces: true,
            limits: node::PAGE_LIMITS,
        }
    }
}

pub fn one(pointer: &str, code: &str, message: &str) -> FieldErrors {
    let mut e = FieldErrors::default();
    e.insert(pointer.to_owned(), code.to_owned(), message.to_owned());
    e
}

pub fn id_ok(id: &str) -> bool {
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
/// accepted, `bind` only on a block that reads, `on` only on one that acts,
/// style only where allowed, props objects.
fn check_new(
    tree: &Node,
    parent: &str,
    new: &Node,
    at: &str,
    rules: &TreeRules,
) -> Result<(), FieldErrors> {
    let fits = |n: &Node| {
        n.style
            .is_none_or(|s| s.keys().iter().all(|k| (rules.style_allowed)(&n.type_, k)))
    };
    let bad_version = |n: &Node| {
        if !rules.pieces {
            return n.version.is_some();
        }
        n.version.map_or(is_instance(&n.type_, false), |v| {
            piece(&n.type_, v).is_none()
        })
    };
    let mut seen = HashSet::new();
    let mut stack = vec![(parent.to_owned(), new, at.to_owned())];
    while let Some((parent, n, at)) = stack.pop() {
        let (code, ptr, what) = if !(rules.accepts)(&parent, &n.type_) {
            ("node.parent", "", "not accepted by its parent")
        } else if !id_ok(&n.id) {
            ("node.id", "/id", "an id is [a-z0-9-], 1 to 40 characters")
        } else if tree.find(&n.id).is_some() || !seen.insert(n.id.as_str()) {
            ("node.taken", "/id", "this id is already used on the page")
        } else if bad_version(n) {
            let what = "a piece names an existing version, and only a piece does";
            ("composition.version", "/version", what)
        } else if n.bind.is_some() && !(rules.may_bind)(&n.type_) {
            ("node.bind", "", "only a block that reads may bind")
        } else if n.on.is_some() && !(rules.acts)(&n.type_) {
            ("node.on", "", "only a block that acts may carry on")
        } else if !fits(n) {
            (
                "style.not_allowed",
                "/style",
                "a style key this node does not take",
            )
        } else if n.variant.is_some() && !(rules.has_variant)(&n.type_) {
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
    rules: &TreeRules,
) -> Result<(), FieldErrors> {
    let (accepts, style_allowed) = (rules.accepts, rules.style_allowed);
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
            check_new(tree, &p.type_.clone(), new, &format!("{at}/node"), rules)?;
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
            if let Some(k) = patch
                .keys()
                .find(|k| !node::STYLE_KEYS.contains(&k.as_str()))
            {
                return Err(one(
                    &format!("{at}/style/{k}"),
                    "style.unknown",
                    "no such style key",
                ));
            }
            let takes_style = known_keys().any(|k| style_allowed(&n.type_, k));
            if !takes_style || patch.keys().any(|k| !style_allowed(&n.type_, k)) {
                return Err(one(
                    &format!("{at}/style"),
                    "style.not_allowed",
                    "a style key this node does not take",
                ));
            }
            let now = serde_json::to_value(n.style.unwrap_or_default()).expect("style");
            let style: Style = serde_json::from_value(merge(&now, patch))
                .map_err(|e| one(&format!("{at}/style"), "style.value", &e.to_string()))?;
            tree.at_mut(&path).expect("path").style = (style != Style::default()).then_some(style);
        }
        ChangeOp::Variant { id, variant } => {
            let (path, n) = found(tree, id, at, "id")?;
            if !(rules.has_variant)(&n.type_) {
                return Err(one(
                    &format!("{at}/variant"),
                    "node.variant",
                    "a section has no variant",
                ));
            }
            tree.at_mut(&path).expect("path").variant = variant.clone();
        }
        ChangeOp::Bind { id, bind } => {
            let (path, n) = found(tree, id, at, "id")?;
            if !(rules.may_bind)(&n.type_) {
                return Err(one(
                    &format!("{at}/bind"),
                    "node.bind",
                    "only a block that reads may bind",
                ));
            }
            tree.at_mut(&path).expect("path").bind = bind.clone().filter(|b| !b.is_null());
        }
        ChangeOp::On { id, on } => {
            let (path, n) = found(tree, id, at, "id")?;
            if !(rules.acts)(&n.type_) {
                return Err(one(
                    &format!("{at}/on"),
                    "node.on",
                    "only a block that acts may carry on",
                ));
            }
            tree.at_mut(&path).expect("path").on = on.clone().filter(|o| !o.is_null());
        }
        ChangeOp::Unwrap { id } => {
            not_root(id, "id")?;
            let (path, n) = found(tree, id, at, "id")?;
            if !(rules.is_container)(&n.type_) {
                return Err(one(
                    &format!("{at}/id"),
                    "unwrap.container",
                    "only a container can be unwrapped",
                ));
            }
            let (k, up) = path.split_last().expect("not the root");
            let parent = tree.at(up).expect("path").type_.clone();
            if n.children.iter().any(|c| !accepts(&parent, &c.type_)) {
                return Err(one(
                    &format!("{at}/id"),
                    "node.parent",
                    "its parent does not accept what it holds",
                ));
            }
            let kids = detach(tree, &path).children;
            let at_parent = &mut tree.at_mut(up).expect("path").children;
            at_parent.splice(*k..*k, kids);
        }
        ChangeOp::Wrap { ids, node: new } => {
            let mut paths = Vec::new();
            for (k, id) in ids.iter().enumerate() {
                not_root(id, &format!("ids/{k}"))?;
                paths.push(found(tree, id, at, &format!("ids/{k}"))?.0);
            }
            let first = paths.first().and_then(|p| p.split_last());
            let in_row = |(k0, up): (&usize, &[usize])| {
                let at_k = |(n, p): (usize, &Path)| p.split_last() == Some((&(k0 + n), up));
                paths.iter().enumerate().all(at_k)
            };
            let Some((k0, up)) = first.filter(|f| in_row(*f)) else {
                let what = "contiguous siblings of one parent, in order";
                return Err(one(&format!("{at}/ids"), "wrap.siblings", what));
            };
            let (k0, up) = (*k0, up.to_vec());
            let what = "an empty container";
            if !(rules.is_container)(&new.type_) {
                return Err(one(&format!("{at}/node/type"), "wrap.container", what));
            }
            if !new.children.is_empty() {
                return Err(one(&format!("{at}/node/children"), "wrap.container", what));
            }
            let parent = tree.at(&up).expect("path").type_.clone();
            check_new(tree, &parent, new, &format!("{at}/node"), rules)?;
            let siblings = &mut tree.at_mut(&up).expect("path").children;
            if let Some(k) = siblings[k0..k0 + ids.len()]
                .iter()
                .position(|c| !accepts(&new.type_, &c.type_))
            {
                let what = "not accepted by the container";
                return Err(one(&format!("{at}/ids/{k}"), "node.parent", what));
            }
            let mut boxed = new.clone();
            if boxed.props.is_null() {
                boxed.props = Value::Object(Map::new());
            }
            boxed.children = siblings.drain(k0..k0 + ids.len()).collect();
            siblings.insert(k0, boxed);
        }
        ChangeOp::Pin { id, version } => {
            let (path, n) = found(tree, id, at, "id")?;
            if !rules.pieces
                || !is_piece(&n.type_)
                || n.version.is_none() && !has_template(&n.type_)
            {
                return Err(one(&format!("{at}/id"), "pin.instance", "not a piece"));
            }
            // Version 1 of a templated type is its template: no key (stage 5d).
            let template = *version == 1 && has_template(&n.type_);
            if !template && piece(&n.type_, *version).is_none() {
                let what = "no such version";
                return Err(one(&format!("{at}/version"), "composition.version", what));
            }
            tree.at_mut(&path).expect("path").version = (!template).then_some(*version);
        }
        ChangeOp::Detach { id } => {
            let (path, n) = found(tree, id, at, "id")?;
            if !rules.pieces || !is_piece(&n.type_) || n.version.is_none() {
                return Err(one(&format!("{at}/id"), "detach.instance", "not a piece"));
            }
            let Some(nodes) = super::expand::detached(tree, n) else {
                let what = "its version is not in the library";
                return Err(one(&format!("{at}/id"), "composition.version", what));
            };
            let (k, up) = path.split_last().expect("not the root");
            let siblings = &mut tree.at_mut(up).expect("path").children;
            siblings.splice(*k..=*k, nodes);
        }
    }
    Ok(())
}

fn known_keys() -> impl Iterator<Item = &'static str> {
    node::STYLE_KEYS.into_iter()
}

/// Applies `ops` in order to a copy of `root`. Pure. `accepts(parent_type,
/// child_type)` and `style_allowed(type, key)` decide nesting and style. Errors name
/// the first failing op at "/ops/{n}/{field}" (codes `node.not_found`,
/// `node.root`, `node.taken`, `node.id`, `node.parent`, `node.cycle`,
/// `node.after`, `node.variant`, `style.not_allowed`, `style.unknown`,
/// `style.value`, `type`, `node.bind`, `node.on`, `unwrap.container`,
/// `wrap.siblings`, `wrap.container`, `pin.instance`, `detach.instance`,
/// `composition.version`); then
/// `check_limits`. Every other answer is the page's ([`TreeRules::page`]).
pub fn apply_tree(
    root: &Node,
    ops: &[ChangeOp],
    accepts: &dyn Fn(&str, &str) -> bool,
    style_allowed: &dyn Fn(&str, &str) -> bool,
) -> Result<Node, FieldErrors> {
    apply_tree_with(root, ops, &TreeRules::page(accepts, style_allowed))
}

/// [`apply_tree`] under the given rules, then the rules' limits.
pub fn apply_tree_with(
    root: &Node,
    ops: &[ChangeOp],
    rules: &TreeRules,
) -> Result<Node, FieldErrors> {
    let mut tree = root.clone();
    for (n, op) in ops.iter().enumerate() {
        apply_one(&mut tree, op, &format!("/ops/{n}"), rules)?;
    }
    let mut e = FieldErrors::default();
    for (ptr, code) in node::check_limits_with(&tree, &rules.limits) {
        e.insert(ptr, code.clone(), code);
    }
    if e.is_empty() { Ok(tree) } else { Err(e) }
}
