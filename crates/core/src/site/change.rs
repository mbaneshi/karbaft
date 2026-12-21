//! Change: one list of operations on a page tree (`ChangeOp`), applied in
//! order and checked once at the end. Pure (page in, page out), so a
//! changeset can be simulated and previewed without writing. The dashboard
//! editor and the assistant both edit a page through it
//! (`docs/superpowers/plans/2026-12-20-ui-primitives.md`, primitive 3).

use super::blocks::{acts_of, is_container, reads_of};
use super::node::{self, Node, PAGE, Path, SECTION, Style};
use super::page::{Block, Page, PageDoc};
use crate::command::{Autonomy, Command, CommandError, ErasedCommand, FieldErrors};
use crate::ctx::Ctx;
use crate::entity::{Entity, EntityDef, EntityStore};
use async_trait::async_trait;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::Arc;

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
}

/// The kinds, in this order; the shared case file lists the same.
pub const KINDS: [&str; 9] = [
    "add", "remove", "move", "set", "style", "variant", "bind", "on", "unwrap",
];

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
/// accepted, `bind` only on a block that reads, `on` only on one that acts,
/// style only where allowed, props objects.
fn check_new(
    tree: &Node,
    parent: &str,
    new: &Node,
    at: &str,
    accepts: &dyn Fn(&str, &str) -> bool,
    style_allowed: &dyn Fn(&str, &str) -> bool,
) -> Result<(), FieldErrors> {
    let fits = |n: &Node| {
        n.style
            .is_none_or(|s| s.keys().iter().all(|k| style_allowed(&n.type_, k)))
    };
    let mut seen = HashSet::new();
    let mut stack = vec![(parent.to_owned(), new, at.to_owned())];
    while let Some((parent, n, at)) = stack.pop() {
        let (code, ptr, what) = if !accepts(&parent, &n.type_) {
            ("node.parent", "", "not accepted by its parent")
        } else if !id_ok(&n.id) {
            ("node.id", "/id", "an id is [a-z0-9-], 1 to 40 characters")
        } else if tree.find(&n.id).is_some() || !seen.insert(n.id.as_str()) {
            ("node.taken", "/id", "this id is already used on the page")
        } else if n.bind.is_some() && reads_of(&n.type_).is_none() {
            ("node.bind", "", "only a block that reads may bind")
        } else if n.on.is_some() && acts_of(&n.type_).is_none() {
            ("node.on", "", "only a block that acts may carry on")
        } else if !fits(n) {
            (
                "style.not_allowed",
                "/style",
                "a style key this node does not take",
            )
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
    style_allowed: &dyn Fn(&str, &str) -> bool,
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
                style_allowed,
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
            if n.type_ == PAGE || n.type_ == SECTION {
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
            if reads_of(&n.type_).is_none() {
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
            if acts_of(&n.type_).is_none() {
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
            if !is_container(&n.type_) {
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
/// `style.value`, `type`, `node.bind`, `node.on`, `unwrap.container`); then
/// `check_limits`.
pub fn apply_tree(
    root: &Node,
    ops: &[ChangeOp],
    accepts: &dyn Fn(&str, &str) -> bool,
    style_allowed: &dyn Fn(&str, &str) -> bool,
) -> Result<Node, FieldErrors> {
    let mut tree = root.clone();
    for (n, op) in ops.iter().enumerate() {
        apply_one(&mut tree, op, &format!("/ops/{n}"), accepts, style_allowed)?;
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

/// The operations on the page's tree and the fields, without the end check.
fn edit(page: &Page, ops: &[ChangeOp], fields: Option<&PageFields>) -> Result<Page, FieldErrors> {
    let tree = apply_tree(
        &page.doc.to_node(),
        ops,
        &node::page_accepts,
        &node::style_allowed,
    )?;
    let mut out = page.clone();
    out.doc = PageDoc::from_node(&tree)?;
    let f = fields.cloned().unwrap_or_default();
    out.title = f.title.unwrap_or(out.title);
    out.slug = f.slug.unwrap_or(out.slug);
    out.published = f.published.unwrap_or(out.published);
    Ok(out)
}

/// `Page::check` on the edited page, keeping the errors whose pointer starts
/// with `under`, rewritten to start with `to`.
fn check(page: &Page, under: &str, to: &str) -> Result<(), FieldErrors> {
    let mut e = FieldErrors::default();
    for (ptr, code) in Page::check(&serde_json::to_value(page).expect("page serializes")) {
        if let Some(rest) = ptr.strip_prefix(under) {
            e.insert(format!("{to}{rest}"), code.clone(), code);
        }
    }
    if e.is_empty() { Ok(()) } else { Err(e) }
}

/// The operations on the page's tree, then the fields, then `Page::check`
/// on the whole page: its errors keep the pointers a whole-page save
/// reports (`/doc/sections/{i}/blocks/{j}/...`, `/slug`).
pub fn apply(
    page: &Page,
    ops: &[ChangeOp],
    fields: Option<&PageFields>,
) -> Result<Page, FieldErrors> {
    let out = edit(page, ops, fields)?;
    check(&out, "", "")?;
    Ok(out)
}

/// Where a block sits: (section index, block index).
fn locate(page: &Page, id: &str) -> Option<(usize, usize)> {
    let mut at = page.doc.sections.iter().enumerate();
    at.find_map(|(i, s)| s.blocks.iter().position(|b| b.id == id).map(|j| (i, j)))
}

/// Alias of `Set` (decision N3): shallow-merges `props` into the block's
/// props; a null value removes the key. Errors as before this stage.
pub fn set_block(page: &Page, block_id: &str, props: &Value) -> Result<Page, FieldErrors> {
    let Some((i, j)) = locate(page, block_id) else {
        return Err(one("/block_id", "block.not_found", "no block with this id"));
    };
    if !props.is_object() {
        return Err(one("/props", "type", "props must be an object"));
    }
    let op = ChangeOp::Set {
        id: block_id.to_owned(),
        props: props.clone(),
    };
    let out = edit(page, &[op], None)?;
    check(
        &out,
        &format!("/doc/sections/{i}/blocks/{j}/props"),
        "/props",
    )?;
    Ok(out)
}

/// Alias of `Add` (decision N3): a new section holding `block`, after the
/// section containing `after`, or last. Errors as before this stage.
pub fn add_block(page: &Page, after: Option<&str>, block: &Block) -> Result<Page, FieldErrors> {
    let ids = node::section_ids(&page.doc);
    let (at, prev) = match after {
        None => (ids.len(), ids.last().cloned()),
        Some(a) => match locate(page, a) {
            Some((i, _)) => (i + 1, Some(ids[i].clone())),
            None => return Err(one("/after", "block.not_found", "no block with this id")),
        },
    };
    let tree = page.doc.to_node();
    let fresh = (1..)
        .map(|n| format!("section-{n}"))
        .find(|id| tree.find(id).is_none())
        .expect("a free id");
    let mut section = Node::leaf(&fresh, SECTION, None, Value::Object(Map::new()));
    let mut leaf = Node::leaf(
        &block.id,
        &block.type_,
        block.variant.clone(),
        block.props.clone(),
    );
    leaf.style = block.style;
    leaf.bind = block.bind.clone();
    leaf.on = block.on.clone();
    section.children = vec![leaf];
    let op = ChangeOp::Add {
        parent: node::ROOT_ID.to_owned(),
        after: prev,
        node: section,
    };
    let out = edit(page, &[op], None).map_err(|e| {
        let (ptr, code) = match e.codes.values().next().map(String::as_str) {
            Some("node.taken") => ("/block/id", "block.taken"),
            Some("node.id") => ("/block/id", "block.id"),
            Some("node.parent") => ("/block/type", "block.type"),
            _ => return e,
        };
        one(ptr, code, code)
    })?;
    check(&out, &format!("/doc/sections/{at}/blocks/0"), "/block").map_err(|e| {
        e.codes
            .into_iter()
            .fold(FieldErrors::default(), |mut out, (p, c)| {
                let c = if c == "block.unknown" {
                    "block.type".to_owned()
                } else {
                    c
                };
                out.insert(p, c.clone(), c);
                out
            })
    })?;
    Ok(out)
}

/// The operation list's schema, carrying the block catalogue as the page
/// schema does. Built when the schema is asked for, so module blocks are in.
/// The `style` of a `style` op lists every key with its steps (the union of
/// every node kind's: the section's, the block's, then each container's).
fn ops_schema(g: &mut SchemaGenerator) -> Schema {
    let mut s = g.subschema_for::<Vec<ChangeOp>>();
    super::page::with_catalogue(&mut s);
    let kinds = node::style_schema();
    let mut union = kinds["section"].clone();
    let others = kinds.as_object().into_iter().flatten();
    let others = others.filter(|(kind, _)| *kind != "section");
    for (k, v) in others.flat_map(|(_, f)| f["properties"].as_object().into_iter().flatten()) {
        if union["properties"].get(k).is_none() {
            union["properties"][k] = v.clone();
        }
    }
    let has = |k: &&str| union["properties"].get(*k).is_some();
    let order: Vec<&str> = node::STYLE_KEYS.into_iter().filter(has).collect();
    union["x-order"] = json!(order);
    let ops = g.definitions_mut().get_mut("ChangeOp");
    let variants = ops
        .and_then(|o| o.get_mut("oneOf"))
        .and_then(Value::as_array_mut);
    for v in variants.into_iter().flatten() {
        if v.pointer("/properties/op/const") == Some(&json!("style")) {
            v["properties"]["style"] = union.clone();
        }
    }
    s
}

/// A change's operation list, parsed, plus the JSON exactly as the caller
/// sent it: a page version keeps the latter (S7-3). Derefs to the ops.
#[derive(Debug, Clone)]
pub struct Ops {
    list: Vec<ChangeOp>,
    raw: Value,
}

impl Ops {
    /// The ops as the caller sent them.
    pub fn raw(&self) -> &Value {
        &self.raw
    }
}

impl std::ops::Deref for Ops {
    type Target = [ChangeOp];
    fn deref(&self) -> &[ChangeOp] {
        &self.list
    }
}

impl<'de> Deserialize<'de> for Ops {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Ops, D::Error> {
        let raw = Value::deserialize(d)?;
        let list = serde_json::from_value(raw.clone()).map_err(serde::de::Error::custom)?;
        Ok(Ops { list, raw })
    }
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct PageChangeInput {
    pub page_id: String,
    pub version: i64,
    #[schemars(schema_with = "ops_schema")]
    pub ops: Ops,
    #[serde(default)]
    pub page: Option<PageFields>,
}

#[derive(Deserialize, JsonSchema)]
pub struct SetBlockInput {
    pub page_id: String,
    pub version: i64,
    pub block_id: String,
    pub props: Value,
}

#[derive(Deserialize, JsonSchema)]
pub struct AddBlockInput {
    pub page_id: String,
    pub version: i64,
    pub after: Option<String>,
    pub block: Block,
}

struct Store {
    store: EntityStore,
    def: Arc<EntityDef>,
}

impl Store {
    async fn run(
        &self,
        ctx: &Ctx,
        id: &str,
        version: i64,
        ops: Option<&Value>,
        f: impl FnOnce(&Page) -> Result<Page, FieldErrors>,
    ) -> Result<Value, CommandError> {
        let row = self.store.get(&self.def, id).await?;
        let row = row.ok_or(CommandError::EntityNotFound)?;
        let page: Page = serde_json::from_value(row["data"].clone())
            .map_err(|e| CommandError::Other(anyhow::anyhow!("stored page corrupt: {e}")))?;
        let page = f(&page).map_err(CommandError::Invalid)?;
        let data = serde_json::to_value(page).map_err(|e| anyhow::anyhow!(e))?;
        let version = self
            .store
            .update(ctx, &self.def, id, data, version, ops)
            .await?;
        Ok(json!({"id": id, "version": version}))
    }
}

struct PageChange(Store);
struct SetBlock(Store);
struct AddBlock(Store);

#[async_trait]
impl Command for PageChange {
    const NAME: &'static str = "page.change";
    const DESCRIPTION: &'static str = "Edit one page with a list of operations (add, remove, move, set, style, variant, bind, on, unwrap), applied in order and checked once; optimistic lock by version.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = PageChangeInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: PageChangeInput) -> Result<Value, CommandError> {
        let (ops, fields) = (&i.ops, i.page.as_ref());
        // The version keeps the ops as given (S7-3).
        self.0
            .run(ctx, &i.page_id, i.version, Some(ops.raw()), |p| {
                apply(p, ops, fields)
            })
            .await
    }
}

#[async_trait]
impl Command for SetBlock {
    const NAME: &'static str = "page.set_block";
    const DESCRIPTION: &'static str = "Change props of one block on a page (shallow merge, null removes a key); optimistic lock by version. Alias of page.change; prefer page.change.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = SetBlockInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: SetBlockInput) -> Result<Value, CommandError> {
        let (id, props) = (&i.block_id, &i.props);
        self.0
            .run(ctx, &i.page_id, i.version, None, |p| {
                set_block(p, id, props)
            })
            .await
    }
}

#[async_trait]
impl Command for AddBlock {
    const NAME: &'static str = "page.add_block";
    const DESCRIPTION: &'static str = "Add a block as a new section after the section holding `after` (or last); optimistic lock by version. Alias of page.change; prefer page.change.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = AddBlockInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: AddBlockInput) -> Result<Value, CommandError> {
        let (after, block) = (i.after.as_deref(), &i.block);
        self.0
            .run(ctx, &i.page_id, i.version, None, |p| {
                add_block(p, after, block)
            })
            .await
    }
}

/// "page.change", "page.set_block", "page.add_block"; `defs` must contain
/// the `page` entity.
pub fn commands(store: &EntityStore, defs: &[Arc<EntityDef>]) -> Vec<Box<dyn ErasedCommand>> {
    let def = defs.iter().find(|d| d.type_ == Page::TYPE);
    let def = def.expect("page entity registered").clone();
    let s = || Store {
        store: store.clone(),
        def: def.clone(),
    };
    vec![
        Box::new(PageChange(s())),
        Box::new(SetBlock(s())),
        Box::new(AddBlock(s())),
    ]
}
