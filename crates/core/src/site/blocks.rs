//! The block contract (Rangnameh R2, block contract v2; FD-27 catalog
//! entries): each block type declares its Persian label, icon, purpose
//! group, an agent-readable description, the JSON Schema of its props (with
//! `x-` annotations for the editor), its variants and sample props
//! (fixtures). One table holds every block with its owner: the base
//! catalogue of page blocks (`crates/modules/blocks`, installed through
//! `sdk::catalogue::install`), the kernel's chrome blocks (header, footer:
//! they fill the site's slots and are configured by the `chrome` settings
//! group, [`super::chrome`]) and module blocks.
//!
//! **Shipped variants are immutable in look** (spec Part 2): a redesign is a
//! new variant; a released one changes only for bug, accessibility,
//! performance or security fixes. Variants are never removed while a page
//! may use one; `deprecated` hides one from the catalogue instead.

use super::action::BlockAct;
use super::source::BlockRead;
use crate::definition::{Definition, Kind, Translatable, VariantInfo, translatable};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Once, RwLock};

/// One layout of a block type. The first variant of a type is its default
/// (a block with no `variant`, as every v1 block, renders with it).
#[derive(Debug, Clone, Copy)]
pub struct Variant {
    pub id: &'static str,
    pub label: &'static str,
    /// One plain Persian line on what it looks like, for the editor.
    pub hint: &'static str,
    /// What it looks like and when to choose it (read by the agent).
    pub description: &'static str,
    /// Theme file that renders it. Variants of one type may share a file;
    /// the template branches on `block.variant`.
    pub template: &'static str,
    /// Hidden from the catalogue; still renders where used.
    pub deprecated: bool,
}

/// Where a block type may be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// A page section.
    Page,
    /// The site header slot (one per site).
    Header,
    /// The site footer slot (one per site).
    Footer,
}

pub struct BlockDef {
    pub type_: &'static str,
    pub label: &'static str,
    /// One plain Persian line on what the block is for, for the editor's picker.
    pub hint: &'static str,
    /// An icon name of the shared sprite (`design/icons/icons.json`).
    pub icon: &'static str,
    /// Purpose group for the catalogue sheet (see [`catalogue_groups`]).
    pub group: &'static str,
    /// What the block is for and when to use it (read by the agent).
    pub description: &'static str,
    /// JSON Schema of the block's `props`.
    pub schema: Value,
    /// At least one; the first is the default.
    pub variants: &'static [Variant],
    pub slot: Slot,
    /// The version of this type's Definition.
    pub version: u32,
    /// What the block reads beside its props.
    pub data: BlockData,
    /// What it holds and which style keys of its own it takes (stage 5b).
    pub layout: Layout,
}

/// Which children a block type holds (UI primitives stage 5b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accepts {
    /// A leaf: no children (every block before 5b).
    Nothing,
    /// Any page block: a base entry with `Slot::Page` or a module block.
    PageBlocks,
}

/// How a type takes part in the tree beside its props.
#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub accepts: Accepts,
    /// Style keys beyond `node::BLOCK_STYLE`, in form order (a container's own).
    pub style: &'static [&'static str],
}

impl Layout {
    pub const LEAF: Layout = Layout {
        accepts: Accepts::Nothing,
        style: &[],
    };
}

/// What a block reads and runs beside its props (map stage 4).
#[derive(Debug, Clone, Copy)]
pub struct BlockData {
    /// The source it reads and how its props make the default binding.
    pub reads: Option<BlockRead>,
    /// What it runs when a visitor submits it, and what its template posts.
    pub acts: Option<BlockAct>,
}

impl BlockData {
    pub const NONE: BlockData = BlockData {
        reads: None,
        acts: None,
    };
}

impl Slot {
    pub fn name(self) -> &'static str {
        match self {
            Slot::Page => "page",
            Slot::Header => "header",
            Slot::Footer => "footer",
        }
    }
}

impl BlockDef {
    /// The variant `id` names, or the default one for `None`; `None` when
    /// the id is unknown.
    pub fn variant(&self, id: Option<&str>) -> Option<&Variant> {
        match id {
            None => self.variants.first(),
            Some(id) => self.variants.iter().find(|v| v.id == id),
        }
    }

    /// The block's sample props (valid against its schema).
    pub fn fixture(&self) -> &'static Value {
        static NULL: Value = Value::Null;
        let t = table();
        let e = t.entries.iter().find(|e| e.def.type_ == self.type_);
        e.map_or(&NULL, |e| e.fixture)
    }

    /// This type's Definition, with `fixture` as its one sample.
    pub fn definition(&self, fixture: &Value) -> Definition {
        let variants = self.variants.iter().filter(|v| !v.deprecated);
        Definition {
            kind: Kind::Block,
            type_: self.type_.to_owned(),
            version: self.version,
            label: self.label.to_owned(),
            hint: self.hint.to_owned(),
            description: self.description.to_owned(),
            icon: Some(self.icon.to_owned()),
            group: Some(self.group.to_owned()),
            region: Some(self.slot.name()),
            schema: crate::stored_shapes::served_props(self.type_, &self.schema),
            variants: variants
                .map(|v| VariantInfo {
                    id: v.id.to_owned(),
                    label: v.label.to_owned(),
                    hint: v.hint.to_owned(),
                    description: v.description.to_owned(),
                    body: None,
                })
                .collect(),
            slots: Vec::new(),
            fixtures: vec![fixture.clone()],
            reads: self.data.reads.map(|r| {
                json!({"source": r.source, "limit_prop": r.limit_prop,
                       "default_limit": r.default_limit, "where_props": r.where_props})
            }),
            acts: self.data.acts.map(|a| {
                json!({"target_prop": a.target_prop, "posts": a.posts,
                       "consent_variants": a.consent_variants})
            }),
            accepts: (self.layout.accepts == Accepts::PageBlocks).then(|| json!("page")),
            style: (!self.layout.style.is_empty()).then(|| json!(self.layout.style)),
        }
    }

    /// The catalogue entry as the dashboard and the agent read it.
    pub fn describe(&self) -> Value {
        self.definition(self.fixture()).to_json()
    }
}

/// A page section a module offers (see `docs/superpowers/specs/2026-12-17-module-sections-design.md`),
/// or one entry of the base catalogue ([`Catalogue`]). A module's `def.type_`
/// starts with `<module id>_` and its `def.group` is the module id.
pub struct ModuleBlock {
    pub def: BlockDef,
    /// The Persian name of the module's group in the block picker (unused
    /// in the base catalogue, whose groups are [`Catalogue::groups`]).
    pub group_label: &'static str,
    /// Sample props, valid against the schema.
    pub fixture: Value,
}

/// Who declared a block. `Base`: the base catalogue ([`install`]); `Kernel`:
/// the chrome blocks the kernel's `ChromeSettings` reads; `Module(id)`:
/// `ModuleBuilder::block`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Owner {
    Base,
    Kernel,
    Module(String),
}

/// The page blocks every site has, as one declaration (`crates/modules/blocks`).
pub struct Catalogue {
    /// The picker's groups for these blocks, in catalogue order: (id, Persian label).
    pub groups: Vec<(&'static str, &'static str)>,
    /// In catalogue order. `group_label` is not used: the group's label comes from `groups`.
    pub blocks: Vec<ModuleBlock>,
    /// Version 2 or later of some blocks as pieces (UI primitives stage 5d):
    /// `{"type", "version", "variants": [{"id", "body"}], "fixtures": [..]}`.
    pub twins: Vec<Value>,
}

struct Entry {
    owner: Owner,
    def: &'static BlockDef,
    group_label: &'static str,
    fixture: &'static Value,
    validator: jsonschema::Validator,
    translatable: Translatable,
    /// What the catalogue shows, for telling a re-declaration from a clash.
    signature: String,
}

struct Table {
    base_groups: Vec<(&'static str, &'static str)>,
    entries: Vec<Entry>,
}

/// Every block, each with its owner. Process-wide because page validation
/// is a static function of the entity and cannot reach a registry; one
/// process serves one database (ADR 0020). [`install`], [`uninstall`] and
/// [`remove_module_blocks`] change it at run time (for a later loadable
/// module). Definitions and fixtures are leaked when entered so the views
/// return `&'static`; a removed entry's memory stays leaked.
static TABLE: RwLock<Table> = RwLock::new(Table {
    base_groups: Vec::new(),
    entries: Vec::new(),
});

/// Types the kernel keeps: its chrome blocks and the page tree's nodes.
const KERNEL_TYPES: [&str; 5] = ["header", "footer", "page", "section", "slot"];

fn entry(owner: Owner, b: ModuleBlock) -> Entry {
    let signature = describe_entry(&b.def, &b.fixture).to_string() + b.group_label;
    Entry {
        owner,
        validator: jsonschema::validator_for(&b.def.schema).expect("checked"),
        translatable: translatable(&b.def.schema),
        def: Box::leak(Box::new(b.def)),
        group_label: b.group_label,
        fixture: Box::leak(Box::new(b.fixture)),
        signature,
    }
}

/// The table, with the kernel's own entries in it.
fn table() -> std::sync::RwLockReadGuard<'static, Table> {
    kernel_entries();
    TABLE.read().expect("block lock")
}

fn table_mut() -> std::sync::RwLockWriteGuard<'static, Table> {
    kernel_entries();
    TABLE.write().expect("block lock")
}

/// Enters `header` and `footer` once, on first use of the table.
fn kernel_entries() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let fixtures: Value =
            serde_json::from_str(include_str!("fixtures.json")).expect("fixtures parse");
        let mut t = TABLE.write().expect("block lock");
        for def in chrome_blocks() {
            let fixture = fixtures[def.type_].clone();
            let b = ModuleBlock {
                def,
                group_label: "",
                fixture,
            };
            t.entries.push(entry(Owner::Kernel, b));
        }
    });
}

fn describe_entry(def: &BlockDef, fixture: &Value) -> Value {
    // The whole schema, not the served one: a declaration is the same one
    // whether or not this process writes everything it reads.
    let mut d = def.definition(fixture);
    d.schema = def.schema.clone();
    d.to_json()
}

/// The checks on one block of the base catalogue; the error names the block.
/// What it reads is checked when a page is saved (the server declares its
/// sources after the catalogue is in).
fn check_base_block(b: &ModuleBlock, groups: &[(&str, &str)]) -> anyhow::Result<()> {
    let t = b.def.type_;
    let ident = t
        .bytes()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
    anyhow::ensure!(
        ident && !t.is_empty(),
        "base block {t}: the type must use a-z, 0-9, _"
    );
    anyhow::ensure!(
        !KERNEL_TYPES.contains(&t),
        "base block {t} is a kernel type"
    );
    anyhow::ensure!(
        !["block", "motion"].contains(&t),
        "base block {t}: the name is a style kind"
    );
    anyhow::ensure!(
        b.def.slot == Slot::Page,
        "base block {t}: a base block is a page block"
    );
    anyhow::ensure!(
        groups.iter().any(|(g, _)| *g == b.def.group),
        "base block {t}: group {} is not in the catalogue's groups",
        b.def.group
    );
    anyhow::ensure!(
        !b.def.variants.is_empty(),
        "base block {t} needs at least one variant"
    );
    for v in b.def.variants {
        anyhow::ensure!(
            v.template.starts_with("blocks/"),
            "base block {t}: variant {}: the template {} is not under blocks/",
            v.id,
            v.template
        );
    }
    let own = b.def.layout.style;
    let leaf = b.def.layout.accepts == Accepts::Nothing;
    let fits = |k: &&str| {
        let look = super::node::LEAF_STYLE.contains(k);
        if leaf {
            look
        } else {
            !look || super::node::SHARED_STYLE.contains(k)
        }
    };
    anyhow::ensure!(
        own.iter().all(fits),
        "base block {t}: a leaf declares only look keys, a container none that is a leaf's alone"
    );
    for (i, k) in own.iter().enumerate() {
        let known = super::node::STYLE_KEYS.contains(k) && !["space_block", "width"].contains(k);
        let again = own[..i].contains(k)
            || super::node::BLOCK_STYLE.contains(k)
            || super::node::MOTION_STYLE.contains(k);
        anyhow::ensure!(
            known && !again,
            "base block {t}: style key {k} is unknown, a section's own or named twice"
        );
    }
    let v = jsonschema::validator_for(&b.def.schema)
        .map_err(|e| anyhow::anyhow!("base block {t}: the schema does not compile: {e}"))?;
    crate::definition::ensure_schema("base", t, &b.def.schema)?;
    let errors = crate::validate::schema_errors(&v, &b.fixture);
    anyhow::ensure!(
        errors.is_empty(),
        "base block {t}: the fixture is not valid against the schema: {errors:?}"
    );
    Ok(())
}

/// Adds the base catalogue, checked. The same declaration again is a no-op
/// (a process may boot several sites); a different one while one is
/// installed is refused; a type the kernel or a module holds is refused.
pub fn install(mut c: Catalogue) -> anyhow::Result<()> {
    let twins = std::mem::take(&mut c.twins);
    for b in &mut c.blocks {
        b.def.description = crate::stored_shapes::written_help(b.def.description);
    }
    install_into(&mut table_mut(), c)?;
    super::composition::install_twins(twins)
}

fn install_into(t: &mut Table, c: Catalogue) -> anyhow::Result<()> {
    for (i, (g, _)) in c.groups.iter().enumerate() {
        anyhow::ensure!(
            *g != "chrome",
            "the base catalogue may not declare the chrome group"
        );
        anyhow::ensure!(
            c.groups[..i].iter().all(|(h, _)| h != g),
            "the base catalogue declares group {g} twice"
        );
    }
    for (i, b) in c.blocks.iter().enumerate() {
        check_base_block(b, &c.groups)?;
        anyhow::ensure!(
            c.blocks[..i].iter().all(|x| x.def.type_ != b.def.type_),
            "the base catalogue declares block {} twice",
            b.def.type_
        );
    }
    let installed: Vec<&Entry> = t
        .entries
        .iter()
        .filter(|e| e.owner == Owner::Base)
        .collect();
    if !installed.is_empty() || !t.base_groups.is_empty() {
        let mut differs = (t.base_groups != c.groups).then_some("its groups");
        for b in &c.blocks {
            let sig = describe_entry(&b.def, &b.fixture).to_string() + b.group_label;
            let old = installed.iter().find(|e| e.def.type_ == b.def.type_);
            if old.is_none_or(|e| e.signature != sig) {
                differs = differs.or(Some(b.def.type_));
            }
        }
        if installed.len() != c.blocks.len() {
            differs = differs.or(Some("its block list"));
        }
        return match differs {
            None => Ok(()),
            Some(what) => Err(anyhow::anyhow!(
                "the base catalogue is installed and declared differently: {what}"
            )),
        };
    }
    for b in &c.blocks {
        if let Some(e) = t.entries.iter().find(|e| e.def.type_ == b.def.type_) {
            anyhow::bail!("base block {} is declared by {:?}", b.def.type_, e.owner);
        }
    }
    t.base_groups = c.groups;
    t.entries
        .extend(c.blocks.into_iter().map(|b| entry(Owner::Base, b)));
    Ok(())
}

/// Removes the base catalogue; returns how many types left. Module and
/// kernel entries stay.
pub fn uninstall() -> usize {
    let mut t = table_mut();
    let before = t.entries.len();
    t.entries.retain(|e| e.owner != Owner::Base);
    t.base_groups.clear();
    super::composition::remove_base();
    before - t.entries.len()
}

/// Removes one module's blocks; returns how many left.
pub fn remove_module_blocks(module: &str) -> usize {
    let mut t = table_mut();
    let before = t.entries.len();
    t.entries
        .retain(|e| e.owner != Owner::Module(module.to_owned()));
    before - t.entries.len()
}

/// The boot checks on one declared block; the error names module and block.
/// A block that reads names a source its own module declares (`sources`).
pub(crate) fn check_module_block(
    module: &str,
    b: &ModuleBlock,
    templates: &[(&str, &str)],
    sources: &[super::source::SourceDecl],
) -> anyhow::Result<()> {
    let t = b.def.type_;
    let ident = t
        .bytes()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_');
    anyhow::ensure!(
        ident && t.starts_with(&format!("{module}_")),
        "module {module}: block {t}: the type must start with {module}_ and use a-z, 0-9, _"
    );
    let held = table()
        .entries
        .iter()
        .any(|e| e.def.type_ == t && !matches!(e.owner, Owner::Module(_)));
    anyhow::ensure!(!held, "module {module}: block {t} is a built-in type");
    anyhow::ensure!(
        b.def.group == module,
        "module {module}: block {t}: group must be the module id {module}"
    );
    anyhow::ensure!(
        b.def.layout.accepts == Accepts::Nothing && b.def.layout.style.is_empty(),
        "module {module}: block {t}: a module block is a leaf"
    );
    anyhow::ensure!(
        !b.def.variants.is_empty(),
        "module {module}: block {t} needs at least one variant"
    );
    for v in b.def.variants {
        anyhow::ensure!(
            templates.iter().any(|(n, _)| *n == v.template),
            "module {module}: block {t}: variant {} has no template {} shipped by the module",
            v.id,
            v.template
        );
    }
    let v = jsonschema::validator_for(&b.def.schema).map_err(|e| {
        anyhow::anyhow!("module {module}: block {t}: the schema does not compile: {e}")
    })?;
    crate::definition::ensure_schema(module, t, &b.def.schema)?;
    if let Some(r) = b.def.data.reads {
        anyhow::ensure!(
            sources.iter().any(|s| s.name == r.source),
            "module {module}: block {t} reads {}, which module {module} does not declare",
            r.source
        );
    }
    let errors = crate::validate::schema_errors(&v, &b.fixture);
    anyhow::ensure!(
        errors.is_empty(),
        "module {module}: block {t}: the fixture is not valid against the schema: {errors:?}"
    );
    Ok(())
}

/// Adds a checked block. The same declaration again is a no-op (a process
/// may boot several sites); the same type declared differently is refused.
pub(crate) fn register_module_block(module: &str, b: ModuleBlock) -> anyhow::Result<()> {
    let signature = describe_entry(&b.def, &b.fixture).to_string() + b.group_label;
    let mut table = table_mut();
    if let Some(old) = table.entries.iter().find(|e| e.def.type_ == b.def.type_) {
        anyhow::ensure!(
            old.signature == signature,
            "module {module}: block {} is declared differently from before",
            b.def.type_
        );
        return Ok(());
    }
    table
        .entries
        .push(entry(Owner::Module(module.to_owned()), b));
    Ok(())
}

fn modules(t: &Table) -> impl Iterator<Item = &Entry> {
    t.entries
        .iter()
        .filter(|e| matches!(e.owner, Owner::Module(_)))
}

/// Every module block, as the catalogue and the agent read it.
pub fn module_block_catalogue() -> Vec<Value> {
    let t = table();
    modules(&t)
        .map(|e| describe_entry(e.def, e.fixture))
        .collect()
}

/// The groups modules add to the picker: `{id, label}`.
pub fn module_block_groups() -> Vec<Value> {
    let t = table();
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for e in modules(&t) {
        if !seen.contains(&e.def.group) {
            seen.push(e.def.group);
            out.push(json!({"id": e.def.group, "label": e.group_label}));
        }
    }
    out
}

/// A module block by type: its definition and the module it belongs to.
pub fn module_block(type_: &str) -> Option<(&'static BlockDef, String)> {
    table().entries.iter().find_map(|e| match &e.owner {
        Owner::Module(m) if e.def.type_ == type_ => Some((e.def, m.clone())),
        _ => None,
    })
}

/// Any block by type, whoever declared it.
fn any_block(type_: &str) -> Option<&'static BlockDef> {
    let t = table();
    t.entries
        .iter()
        .find(|e| e.def.type_ == type_)
        .map(|e| e.def)
}

/// What a block type holds; `None` for an unknown type.
pub fn accepts_of(type_: &str) -> Option<Accepts> {
    Some(any_block(type_)?.layout.accepts)
}

/// A block type's own style keys; `None` for an unknown type.
pub fn style_of(type_: &str) -> Option<&'static [&'static str]> {
    Some(any_block(type_)?.layout.style)
}

/// Whether a block type holds children.
pub fn is_container(type_: &str) -> bool {
    accepts_of(type_).is_some_and(|a| a != Accepts::Nothing)
}

/// What a block type reads (built in or from a module); `None` for a type
/// that reads nothing and for an unknown type.
pub fn reads_of(type_: &str) -> Option<BlockRead> {
    any_block(type_)?.data.reads
}

/// What a block type runs (built in or from a module); `None` for a type
/// that runs nothing and for an unknown type.
pub fn acts_of(type_: &str) -> Option<BlockAct> {
    any_block(type_)?.data.acts
}

/// The translatable fields of a block type, built in or from a module;
/// `None` for an unknown type and for a type with no marked field.
pub fn block_translatable(type_: &str) -> Option<Translatable> {
    let t = table();
    let e = t.entries.iter().find(|e| e.def.type_ == type_)?;
    (e.translatable != Translatable::default()).then(|| e.translatable.clone())
}

/// The base groups, then the chrome group; module groups are
/// [`module_block_groups`].
pub fn catalogue_groups() -> Vec<(&'static str, &'static str)> {
    let mut out = table().base_groups.clone();
    out.push(("chrome", "سربرگ و پانویس"));
    out
}

/// Links a visitor can follow: in-page, site-relative, web, e-mail, phone, SMS.
pub(crate) const HREF: &str = "^(#|/|https?://|mailto:|tel:|sms:)";
/// The eNamad trust seal's id (digits) and code, as eNamad issues them.
pub(crate) const ENAMAD_ID: &str = "^[0-9]{1,12}$";
pub(crate) const ENAMAD_CODE: &str = "^[A-Za-z0-9]{16,64}$";

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct HeaderProps {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 40), extend("x-label" = "متن دکمهٔ سربرگ"))]
    pub(crate) cta_label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمهٔ سربرگ", "x-widget" = "link"))]
    pub(crate) cta_href: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FooterProps {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 300), extend("x-label" = "متن پانویس"))]
    pub(crate) note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        regex(pattern = ENAMAD_ID),
        extend("x-label" = "شناسهٔ نماد اعتماد (اینماد)")
    )]
    pub(crate) enamad_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = ENAMAD_CODE), extend("x-label" = "کد نماد اعتماد"))]
    pub(crate) enamad_code: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(extend("x-label" = "پنهان کردن نام طراح و توسعه‌دهنده"))]
    pub(crate) credit_hidden: bool,
}

fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).expect("schema serializes")
}

macro_rules! variants {
    ($($id:literal, $label:literal, $tpl:literal, $hint:literal, $desc:literal);+ $(;)?) => {
        &[$(Variant { id: $id, label: $label, template: $tpl, hint: $hint, description: $desc, deprecated: false }),+]
    };
}

/// The chrome blocks the kernel keeps: `ChromeSettings` reads them.
fn chrome_blocks() -> [BlockDef; 2] {
    [
        BlockDef {
            type_: "header",
            label: "سربرگ سایت",
            hint: "نام سایت و منو، بالای همهٔ صفحه‌ها.",
            icon: "menu",
            group: "chrome",
            description: "The site header on every page: the site name, the menu and an optional button.",
            schema: schema_of::<HeaderProps>(),
            variants: variants![
                "bar", "نوار", "blocks/header.html", "نام و منو در یک نوار.", "Name and menu in one bar that wraps on phones.";
                "centered", "وسط‌چین", "blocks/header.html", "نام وسط، منو زیر آن.", "Name centred above a centred menu.";
            ],
            slot: Slot::Header,
            version: 1,
            data: BlockData::NONE,
            layout: Layout::LEAF,
        },
        BlockDef {
            type_: "footer",
            label: "پانویس سایت",
            hint: "پایین همهٔ صفحه‌ها: یادداشت و پیوندها.",
            icon: "menu",
            group: "chrome",
            description: "The site footer on every page: optional note and links, then the privacy notice and the sign-in link, and the developer credit unless hidden.",
            schema: schema_of::<FooterProps>(),
            variants: variants![
                "simple", "ساده", "blocks/footer.html", "یک ردیف پیوند.", "One row of links.";
                "columns", "ستونی", "blocks/footer.html", "نام و یادداشت یک طرف، پیوندها طرف دیگر.", "The site name and note on one side, the links on the other.";
            ],
            slot: Slot::Footer,
            version: 1,
            data: BlockData::NONE,
            layout: Layout::LEAF,
        },
    ]
}

/// Every built-in block type: the base catalogue's page blocks first
/// (catalogue order), then the kernel's chrome blocks.
pub fn all_blocks() -> Vec<&'static BlockDef> {
    let t = table();
    let base = t.entries.iter().filter(|e| e.owner == Owner::Base);
    let kernel = t.entries.iter().filter(|e| e.owner == Owner::Kernel);
    base.chain(kernel).map(|e| e.def).collect()
}

/// The page catalogue: the block types a page section may hold.
pub fn builtin_blocks() -> Vec<&'static BlockDef> {
    let t = table();
    let base = t.entries.iter().filter(|e| e.owner == Owner::Base);
    base.map(|e| e.def).collect()
}

/// A block type by name, page or chrome.
pub fn block_def(type_: &str) -> Option<&'static BlockDef> {
    let t = table();
    t.entries
        .iter()
        .find(|e| e.def.type_ == type_ && !matches!(e.owner, Owner::Module(_)))
        .map(|e| e.def)
}

/// Every problem with `props` of block type `type_`, as `(pointer under
/// props, code)`: schema violations, plus the guarantees a schema cannot
/// state (an image needs its alt text). `None` for an unknown type.
pub fn block_errors(type_: &str, props: &Value) -> Option<Vec<(String, String)>> {
    let t = table();
    let e = t.entries.iter().find(|e| e.def.type_ == type_)?;
    let mut out: Vec<(String, String)> = crate::validate::schema_errors(&e.validator, props)
        .into_iter()
        .map(|(ptr, code, _)| (ptr, code))
        .collect();
    missing_alt(props, "", &mut out);
    check_questions(props, &mut out);
    check_fields(props, &mut out);
    Some(out)
}

/// What is asked of a form's questions when a page is saved, and not when it
/// is shown: a page saved before these limits existed still renders.
pub(crate) fn question_list_errors(props: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (i, q) in props["questions"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        if q["label"]
            .as_str()
            .is_some_and(|s| !s.is_empty() && s.trim().is_empty())
        {
            out.push((format!("/questions/{i}/label"), "required".to_owned()));
        }
        if q["kind"] != "choice" {
            continue;
        }
        let lines = q["options"].as_str().unwrap_or("").lines();
        let code = match lines.filter(|o| !o.trim().is_empty()).count() {
            0 | 1 => "form.choices_few",
            2..=8 => continue,
            _ => "form.choices_many",
        };
        out.push((format!("/questions/{i}/options"), code.to_owned()));
    }
    out
}

/// What a form may not ask a visitor, as it reads after [`plain`].
const REFUSED_QUESTIONS: [&str; 23] = [
    "کدملی",
    "شمارهیملی",
    "شمارهیکارت",
    "شمارهیحساب",
    "کارتبانکی",
    "گذرواژه",
    "تصویرسند",
    "تصویرکارت",
    "nationalid",
    "شمارهملی",
    "کارتملی",
    "شمارهکارت",
    "شمارهحساب",
    "شبا",
    "رمز",
    "مدرک",
    "مدارک",
    "شناسنامه",
    "گذرنامه",
    "nationalcode",
    "cardnumber",
    "password",
    "passport",
];

/// Arabic letter forms as Persian ones; no spaces, joiners or marks.
fn plain(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            'ي' | 'ى' => Some('ی'),
            'ك' => Some('ک'),
            'ۀ' => Some('ه'),
            'ـ' => None,
            c if c.is_alphabetic() && !('\u{064b}'..='\u{065f}').contains(&c) => {
                Some(c.to_ascii_lowercase())
            }
            _ => None,
        })
        .collect()
}

/// A form's own `fields`: the name and the phone are in the list, and nothing
/// is listed twice.
fn check_fields(props: &Value, out: &mut Vec<(String, String)>) {
    let Some(list) = props["fields"].as_array().filter(|l| !l.is_empty()) else {
        return;
    };
    let listed: Vec<_> = list.iter().filter_map(|f| f["field"].as_str()).collect();
    if !["name", "phone"].iter().all(|f| listed.contains(f)) {
        out.push(("/fields".to_owned(), "form.fields_missing".to_owned()));
    }
    for (i, f) in listed.iter().enumerate() {
        if listed[..i].contains(f) {
            let at = format!("/fields/{i}/field");
            out.push((at, "form.fields_twice".to_owned()));
        }
    }
}

/// A form's own `questions`: none asks for an identity number, a bank number,
/// a password or a document (`form.sensitive`), and only a record that takes
/// `answers` in may have any (`form.questions_target`).
fn check_questions(props: &Value, out: &mut Vec<(String, String)>) {
    let Some(questions) = props["questions"].as_array().filter(|q| !q.is_empty()) else {
        return;
    };
    if let Some(target) = props["target"].as_str()
        && let Some((_, fields)) = super::action::intake(target)
        && !fields.iter().any(|f| f == "answers")
    {
        out.push(("/questions".to_owned(), "form.questions_target".to_owned()));
    }
    for (i, q) in questions.iter().enumerate() {
        let texts = [&q["label"], &q["options"]];
        if texts.into_iter().filter_map(Value::as_str).any(|t| {
            let t = plain(t);
            REFUSED_QUESTIONS.iter().any(|w| t.contains(w))
        }) {
            out.push((format!("/questions/{i}/label"), "form.sensitive".to_owned()));
        }
    }
}

/// `*_src` set and non-empty → `*_alt` must be non-blank (WCAG 1.1.1).
pub(crate) fn missing_alt(v: &Value, at: &str, out: &mut Vec<(String, String)>) {
    match v {
        Value::Object(o) => {
            for (k, val) in o {
                if let Some(stem) = k.strip_suffix("_src")
                    && val.as_str().is_some_and(|s| !s.is_empty())
                {
                    let alt = format!("{stem}_alt");
                    let blank = o
                        .get(&alt)
                        .and_then(Value::as_str)
                        .is_none_or(|s| s.trim().is_empty());
                    let ptr = format!("{at}/{alt}");
                    if blank && !out.iter().any(|(p, _)| *p == ptr) {
                        out.push((ptr, "required".to_owned()));
                    }
                }
                missing_alt(val, &format!("{at}/{k}"), out);
            }
        }
        Value::Array(a) => {
            for (i, val) in a.iter().enumerate() {
                missing_alt(val, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// Whether `props` satisfy block type `type_` ([`block_errors`] is empty);
/// `None` for an unknown type. The public renderer re-checks this at render
/// time, since a stored page can predate a schema change.
pub fn props_valid(type_: &str, props: &Value) -> Option<bool> {
    block_errors(type_, props).map(|e| e.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_catalogue_excludes_chrome() {
        assert_eq!(block_def("header").unwrap().slot, Slot::Header);
        assert_eq!(block_def("footer").unwrap().slot, Slot::Footer);
    }
}
