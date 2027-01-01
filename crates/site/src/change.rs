//! Change: the operations on a page tree are `karb_tree::change`; here are
//! the edit of a stored page, checked by `Page::check`, and its commands.

use async_trait::async_trait;
use karb_core::command::{Autonomy, Command, CommandError, ErasedCommand, FieldErrors};
use karb_core::ctx::Ctx;
use karb_core::entity::{Entity, EntityDef, EntityStore};
use karb_core::site::blocks::is_container;
use karb_core::site::composition::has_template;
use karb_core::site::node::{self, Node, SECTION};
use karb_core::site::page::{Block, Page, PageDoc};
pub use karb_tree::change::*;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::sync::Arc;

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
/// With the page builder off (`apply_with` with the switch off).
pub fn apply(
    page: &Page,
    ops: &[ChangeOp],
    fields: Option<&PageFields>,
) -> Result<Page, FieldErrors> {
    apply_with(page, ops, fields, ApplyRules::default())
}

/// `apply` under the site's `rules` (the page builder's switch).
pub fn apply_with(
    page: &Page,
    ops: &[ChangeOp],
    fields: Option<&PageFields>,
    rules: ApplyRules,
) -> Result<Page, FieldErrors> {
    if !rules.layout {
        gate(page, ops)?;
    }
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
/// section containing `after`, or last. Errors as before this stage; a
/// container is refused (`layout.off`).
pub fn add_block(page: &Page, after: Option<&str>, block: &Block) -> Result<Page, FieldErrors> {
    if is_container(&block.type_) {
        // The alias predates containers: they come through `page.change`.
        return Err(one("/block/type", "layout.off", "use page.change"));
    }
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
/// `x-compositions` lists the latest version of each placeable piece, when
/// the site has one.
fn ops_schema(g: &mut SchemaGenerator) -> Schema {
    let mut s = g.subschema_for::<Vec<ChangeOp>>();
    karb_core::site::page::with_catalogue(&mut s);
    let pieces = karb_core::site::composition::latest_each().into_iter();
    let pieces: Vec<Value> = pieces
        .filter(|p| p.region == karb_core::site::composition::Region::Page)
        .map(|p| {
            let variants: Vec<&str> = p.variants.iter().map(|v| v.id.as_str()).collect();
            if has_template(&p.type_) {
                // A twin: its schema is its block's, already in x-blocks (stage 5d).
                return json!({"type": p.type_, "version": p.version, "twin": true, "variants": variants});
            }
            json!({"type": p.type_, "version": p.version, "label": p.label,
                   "description": p.description, "schema": p.schema, "slots": p.slots,
                   "variants": variants})
        })
        .collect();
    if !pieces.is_empty() {
        s.insert("x-compositions".into(), json!(pieces));
    }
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
        use serde::de::Error;
        let raw = Value::deserialize(d)?;
        let Some(items) = raw.as_array() else {
            return Err(D::Error::custom("ops: expected a list of operations"));
        };
        // One by one, so the error says which operation is wrong.
        let list = items
            .iter()
            .enumerate()
            .map(|(i, op)| ChangeOp::deserialize(op).map_err(|e| format!("ops[{i}]: {e}")))
            .collect::<Result<Vec<_>, _>>()
            .map_err(D::Error::custom)?;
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
    #[schemars(with = "Block")]
    pub block: GivenBlock,
}

/// A block as a caller wrote it. Only a read of a stored page is lenient:
/// a style key this binary cannot read is kept here by name, and the add
/// is refused with the code `page.change` gives for it.
pub struct GivenBlock {
    pub block: Block,
    unread: Option<&'static str>,
}

impl<'de> Deserialize<'de> for GivenBlock {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let v = Value::deserialize(d)?;
        let unread = match node::unread_keys(&v["style"]).first() {
            Some((_, code)) => Some(*code),
            None if !node::is_style_shaped(&v["style"]) => Some("style.value"),
            None => None,
        };
        let block = Block::deserialize(v).map_err(serde::de::Error::custom)?;
        Ok(GivenBlock { block, unread })
    }
}

impl AddBlockInput {
    /// `add_block` of its block, refusing a style key that was not read.
    pub fn add(&self, page: &Page) -> Result<Page, FieldErrors> {
        if let Some(code) = self.block.unread {
            return Err(one(
                "/block/style",
                code,
                "a style key this version cannot read",
            ));
        }
        add_block(page, self.after.as_deref(), &self.block.block)
    }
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
    const DESCRIPTION: &'static str = "Edit one page with a list of operations (add, remove, move, set, style, variant, bind, on, unwrap, wrap, pin, detach), applied in order and checked once; optimistic lock by version.";
    const PERMISSION: &'static str = "page:write";
    const AUTONOMY: Autonomy = Autonomy::Ask;
    type Input = PageChangeInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, i: PageChangeInput) -> Result<Value, CommandError> {
        let (ops, fields) = (&i.ops, i.page.as_ref());
        let mut conn = self
            .0
            .store
            .pool()
            .acquire()
            .await
            .map_err(anyhow::Error::from)?;
        let layout = karb_core::settings::layout_on_in(&mut conn).await?;
        drop(conn);
        let rules = ApplyRules { layout };
        // The version keeps the ops as given (S7-3).
        self.0
            .run(ctx, &i.page_id, i.version, Some(ops.raw()), |p| {
                apply_with(p, ops, fields, rules)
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
        self.0
            .run(ctx, &i.page_id, i.version, None, |p| i.add(p))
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
