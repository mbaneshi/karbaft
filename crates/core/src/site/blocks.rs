//! The block catalogue (Rangnameh R2, block contract v2; FD-27 catalog
//! entries): each built-in block type declares its Persian label, icon,
//! purpose group, an agent-readable description, the JSON Schema of its
//! props (with `x-` annotations for the editor), its variants and sample
//! props (fixtures). Page blocks go in page sections; chrome blocks (header,
//! footer) fill the site's slots and are configured by the `chrome` settings
//! group ([`super::chrome`]).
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
    /// Purpose group for the catalogue sheet (see [`GROUPS`]).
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
            schema: self.schema.clone(),
            variants: variants
                .map(|v| VariantInfo {
                    id: v.id.to_owned(),
                    label: v.label.to_owned(),
                    hint: v.hint.to_owned(),
                    description: v.description.to_owned(),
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
const KERNEL_TYPES: [&str; 4] = ["header", "footer", "page", "section"];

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
        install_into(&mut t, kernel_page_catalogue(&fixtures)).expect("the page catalogue");
    });
}

fn describe_entry(def: &BlockDef, fixture: &Value) -> Value {
    def.definition(fixture).to_json()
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
pub fn install(c: Catalogue) -> anyhow::Result<()> {
    install_into(&mut table_mut(), c)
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

/// Purpose groups of the catalogue, in catalogue order: `(id, label)`.
pub const GROUPS: &[(&str, &str)] = &[
    ("intro", "معرفی"),
    ("content", "محتوا"),
    ("media", "تصویر"),
    ("trust", "اعتماد"),
    ("contact", "تماس و اقدام"),
    ("chrome", "سربرگ و پانویس"),
];

/// Links a visitor can follow: in-page, site-relative, web, e-mail, phone, SMS.
const HREF: &str = "^(#|/|https?://|mailto:|tel:|sms:)";
/// Images: from this site (`/…`) or an HTTPS address (the media library
/// serves uploads from this site).
const IMG: &str = "^(/|https://)";
/// The eNamad trust seal's id (digits) and code, as eNamad issues them.
pub(crate) const ENAMAD_ID: &str = "^[0-9]{1,12}$";
pub(crate) const ENAMAD_CODE: &str = "^[A-Za-z0-9]{16,64}$";

// --- props ---------------------------------------------------------------
// Flat fields only (no nested objects): the generic editor shows one widget
// per field and one list editor per array. An image is a `*_src` field with
// a matching `*_alt` (alt text is required whenever the image is set, see
// [`block_errors`]).

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "subtitle", "cta_label", "cta_href", "image_src", "image_alt"]))]
struct HeroProps {
    #[schemars(length(min = 1, max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "زیرعنوان"))]
    subtitle: Option<String>,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    cta_label: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمه", "x-widget" = "link"))]
    cta_href: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: Option<String>,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TextProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "متن", "x-widget" = "markdown"))]
    markdown: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "body", "href", "image_src", "image_alt", "marker"]))]
struct CardItem {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "توضیح", "x-widget" = "textarea"))]
    body: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند کارت", "x-widget" = "link"))]
    href: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر", "x-widget" = "image"))]
    image_src: Option<String>,
    #[schemars(length(max = 200), extend("x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: Option<String>,
    #[schemars(length(max = 8), extend("x-label" = "نشانگر (مثلاً ۰۱)"))]
    marker: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
struct CardsProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "کارت‌ها"))]
    items: Vec<CardItem>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "target", "submit_label"]))]
struct FormProps {
    #[schemars(extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    /// The intake entity type the form submits to.
    #[schemars(extend("x-label" = "مقصد"))]
    target: String,
    #[serde(default = "default_submit")]
    #[schemars(default = "default_submit", extend("x-translatable" = true, "x-label" = "متن دکمه ارسال"))]
    submit_label: String,
}

fn default_submit() -> String {
    "ارسال".to_owned()
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "service", "submit_label"]))]
struct BookingProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    /// A service id: fixes the service, so the visitor skips step one.
    #[schemars(extend("x-label" = "خدمت ثابت", "x-hint" = "خالی: بازدیدکننده خدمت را خودش انتخاب می‌کند."))]
    service: Option<String>,
    #[serde(default = "default_booking_submit")]
    #[schemars(default = "default_booking_submit", extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    submit_label: String,
}

fn default_booking_submit() -> String {
    "گرفتن نوبت".to_owned()
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "markdown", "image_src", "image_alt", "cta_label", "cta_href"]))]
struct ImageTextProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن", "x-widget" = "markdown"))]
    markdown: String,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    cta_label: Option<String>,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند دکمه", "x-widget" = "link"))]
    cta_href: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["image_src", "image_alt", "caption"]))]
struct ImageProps {
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["image_src", "image_alt", "caption"]))]
struct GalleryItem {
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی تصویر", "x-widget" = "image"))]
    image_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر برای نابینایان"))]
    image_alt: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
struct GalleryProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 24), extend("x-label" = "تصویرها"))]
    items: Vec<GalleryItem>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "description", "price"]))]
struct ServiceItem {
    #[schemars(length(min = 1, max = 120), extend("x-translatable" = true, "x-label" = "نام خدمت"))]
    name: String,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "توضیح"))]
    description: Option<String>,
    /// Free text, so "از ۲ میلیون تومان" or "تماس بگیرید" fit.
    #[schemars(length(max = 60), extend("x-translatable" = true, "x-label" = "قیمت"))]
    price: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "intro", "items", "note"]))]
struct ServicesProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "مقدمه"))]
    intro: Option<String>,
    #[schemars(length(min = 1, max = 30), extend("x-label" = "خدمات"))]
    items: Vec<ServiceItem>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت پایانی"))]
    note: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["name", "role", "photo_src", "photo_alt", "bio"]))]
struct TeamMember {
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "نام"))]
    name: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "سمت یا تخصص"))]
    role: Option<String>,
    #[schemars(regex(pattern = IMG), extend("x-label" = "نشانی عکس", "x-widget" = "image"))]
    photo_src: Option<String>,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح عکس برای نابینایان"))]
    photo_alt: Option<String>,
    #[schemars(length(max = 400), extend("x-translatable" = true, "x-label" = "معرفی کوتاه"))]
    bio: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
struct TeamProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 24), extend("x-label" = "افراد"))]
    items: Vec<TeamMember>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["quote", "name", "detail"]))]
struct Testimonial {
    #[schemars(length(min = 1, max = 600), extend("x-translatable" = true, "x-label" = "متن نظر"))]
    quote: String,
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "نام"))]
    name: String,
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "توضیح (مثلاً نوع خدمت)"))]
    detail: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
struct TestimonialsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "نظرها"))]
    items: Vec<Testimonial>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["question", "answer"]))]
struct FaqEntry {
    #[schemars(length(min = 1, max = 300), extend("x-translatable" = true, "x-label" = "پرسش", "x-widget" = "text"))]
    question: String,
    #[schemars(length(min = 1, max = 4000), extend("x-translatable" = true, "x-label" = "پاسخ", "x-widget" = "markdown"))]
    answer: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "items"]))]
struct FaqProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 30), extend("x-label" = "پرسش‌ها"))]
    items: Vec<FaqEntry>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HoursRow {
    #[schemars(length(min = 1, max = 60), extend("x-translatable" = true, "x-label" = "روزها"))]
    days: String,
    /// Free text: "۹ تا ۱۳ و ۱۶ تا ۲۰", "تعطیل".
    #[schemars(length(min = 1, max = 80), extend("x-translatable" = true, "x-label" = "ساعت‌ها"))]
    hours: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "rows", "note"]))]
struct HoursProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 14), extend("x-label" = "ردیف‌ها"))]
    rows: Vec<HoursRow>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت (مثلاً تعطیلات رسمی)"))]
    note: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = [
    "title", "address", "phone", "mobile", "email", "bale", "map_href", "note"
]))]
struct ContactProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "نشانی"))]
    address: Option<String>,
    #[schemars(regex(pattern = "^[0-9+\\- ]{4,20}$"), extend("x-label" = "تلفن ثابت"))]
    phone: Option<String>,
    #[schemars(regex(pattern = "^[0-9+\\- ]{4,20}$"), extend("x-label" = "تلفن همراه"))]
    mobile: Option<String>,
    #[schemars(regex(pattern = "^[^@\\s]+@[^@\\s]+$"), extend("x-label" = "ایمیل"))]
    email: Option<String>,
    /// A Bale address (`https://ble.ir/…`).
    #[schemars(regex(pattern = "^https://ble\\.ir/"), extend("x-label" = "پیوند بله"))]
    bale: Option<String>,
    /// Link out to a map service; no map tiles are embedded.
    #[schemars(regex(pattern = "^https://"), extend("x-label" = "پیوند نقشه (نشان، بلد و …)"))]
    map_href: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "یادداشت"))]
    note: Option<String>,
}

/// What a button does; picks its icon and how assistive tech names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["تماس تلفنی", "پیامک", "بله", "ایمیل", "پیوند"]))]
enum ActionKind {
    Call,
    Sms,
    Bale,
    Email,
    Link,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["label", "kind", "href"]))]
struct ActionButton {
    #[schemars(length(min = 1, max = 40), extend("x-translatable" = true, "x-label" = "متن دکمه"))]
    label: String,
    #[schemars(extend("x-label" = "نوع"))]
    kind: ActionKind,
    #[schemars(regex(pattern = HREF), extend("x-label" = "پیوند (tel:، sms:، ble.ir و …)", "x-widget" = "link"))]
    href: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["title", "text", "buttons"]))]
struct ActionsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(max = 300), extend("x-translatable" = true, "x-label" = "متن"))]
    text: Option<String>,
    #[schemars(length(min = 1, max = 4), extend("x-label" = "دکمه‌ها"))]
    buttons: Vec<ActionButton>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("x-order" = ["before_src", "before_alt", "after_src", "after_alt", "caption"]))]
struct BeforeAfterPair {
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر قبل", "x-widget" = "image"))]
    before_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر قبل"))]
    before_alt: String,
    #[schemars(regex(pattern = IMG), extend("x-label" = "تصویر بعد", "x-widget" = "image"))]
    after_src: String,
    #[schemars(length(max = 200), extend("x-translatable" = true, "x-label" = "توضیح تصویر بعد"))]
    after_alt: String,
    #[schemars(length(max = 160), extend("x-translatable" = true, "x-label" = "زیرنویس"))]
    caption: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct BeforeAfterProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "نمونه‌ها"))]
    items: Vec<BeforeAfterPair>,
}

fn default_count() -> u32 {
    3
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PostsProps {
    #[schemars(length(max = 120), extend("x-translatable" = true, "x-label" = "عنوان"))]
    title: Option<String>,
    #[serde(default = "default_count")]
    #[schemars(default = "default_count", range(min = 1, max = 12), extend("x-label" = "تعداد"))]
    count: u32,
}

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
    #[schemars(extend("x-label" = "پنهان کردن نام طراح و توسعه‌دهنده (mbaneshi.ir)"))]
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

/// The page blocks the kernel declares until they move to a crate.
fn kernel_page_catalogue(fixtures: &Value) -> Catalogue {
    let defs = vec![
        BlockDef {
            type_: "hero",
            label: "بنر بالای صفحه",
            hint: "عنوان بزرگ و دکمهٔ اصلی، در آغاز صفحه.",
            icon: "megaphone",
            group: "intro",
            description: "The opening of a page: one big heading (the page's h1), a short subtitle and an optional call-to-action button. Use once, first on the page.",
            schema: schema_of::<HeroProps>(),
            variants: variants![
                "centered", "وسط‌چین", "blocks/hero.html", "عنوان و دکمه وسط، روی کادر.", "Heading and button centred on a raised panel; the classic opening.";
                "split", "با تصویر", "blocks/hero.html", "متن یک طرف، تصویر طرف دیگر.", "Text on the start side, an image on the end side (stacked on phones). Needs an image.";
                "plain", "ساده", "blocks/hero.html", "متن ساده از راست، بدون کادر.", "Start-aligned text with no panel, for quiet, text-led sites.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "text",
            label: "متن",
            hint: "چند بند نوشته، با تیتر و فهرست.",
            icon: "article",
            group: "content",
            description: "Free text in Markdown: paragraphs, subheadings, lists, links and tables.",
            schema: schema_of::<TextProps>(),
            variants: variants![
                "default", "معمولی", "blocks/text.html", "اندازهٔ معمولی متن.", "Body text at the normal size.";
                "lead", "درشت", "blocks/text.html", "متن درشت‌تر، برای مقدمه یا جملهٔ مهم.", "Larger, narrower text for an introduction or a key statement.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "cards",
            label: "کارت‌ها",
            hint: "چند کارت کوتاه، مثل ویژگی‌ها یا مراحل کار.",
            icon: "squares",
            group: "content",
            description: "A set of short items, each a title and a sentence: features, reasons to choose you, steps.",
            schema: schema_of::<CardsProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/cards.html", "کارت‌ها کنار هم در چند ستون.", "Cards in a responsive grid.";
                "list", "فهرست", "blocks/cards.html", "هر کارت در یک ردیف، شماره‌دار.", "One card per row, numbered; suits steps in order.";
                "strip", "نوار", "blocks/cards.html", "یک ردیف باریک از چند نکتهٔ کوتاه.", "A slim single row of short points, a few words each; for reassurance under an opening.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "image_text",
            label: "تصویر و متن",
            hint: "یک تصویر کنار یک متن.",
            icon: "image",
            group: "content",
            description: "An image beside a block of text with an optional button: introduce the practice, a service or the space.",
            schema: schema_of::<ImageTextProps>(),
            variants: variants![
                "image-start", "تصویر در آغاز", "blocks/image_text.html", "تصویر سمت راست، متن سمت چپ.", "Image on the start (right) side, text on the end side.";
                "image-end", "تصویر در پایان", "blocks/image_text.html", "متن سمت راست، تصویر سمت چپ.", "Text on the start side, image on the end (left) side.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "image",
            label: "تصویر",
            hint: "یک تصویر تنها، با زیرنویس.",
            icon: "image",
            group: "media",
            description: "One image with an optional caption.",
            schema: schema_of::<ImageProps>(),
            variants: variants![
                "contained", "در کادر", "blocks/image.html", "در عرض متن، با گوشه‌های گرد.", "Within the text column, rounded.";
                "wide", "پهن", "blocks/image.html", "تمام‌عرض، برای عکسی چشمگیر.", "Full width of the content area, for a striking photo.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "gallery",
            label: "گالری",
            hint: "چند تصویر کنار هم.",
            icon: "images",
            group: "media",
            description: "Several images: the clinic, the work, the team at work.",
            schema: schema_of::<GalleryProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/gallery.html", "همهٔ تصویرها در چند ستون.", "All images in a grid.";
                "scroll", "نوار لغزان", "blocks/gallery.html", "یک ردیف که با کشیدن جابه‌جا می‌شود.", "One row the visitor swipes or scrolls through (CSS scroll snapping, no script).";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "services",
            label: "خدمات و تعرفه‌ها",
            hint: "فهرست خدمات با توضیح و قیمت.",
            icon: "list-checks",
            group: "content",
            description: "The services offered, each with an optional short description and price (free text). Use for a price list or a menu of treatments.",
            schema: schema_of::<ServicesProps>(),
            variants: variants![
                "list", "فهرست قیمت", "blocks/services.html", "نام و توضیح در راست، قیمت در چپ.", "A price list: name and description on the start side, price on the end side.";
                "cards", "کارت‌ها", "blocks/services.html", "هر خدمت در یک کارت، قیمت پایین آن.", "One card per service with the price at the bottom.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "team",
            label: "کارکنان",
            hint: "معرفی افراد با عکس و سمت.",
            icon: "users",
            group: "trust",
            description: "The people: name, role or speciality, an optional photo and a short bio.",
            schema: schema_of::<TeamProps>(),
            variants: variants![
                "grid", "شبکه", "blocks/team.html", "کارت‌های عکس‌دار در چند ستون.", "Portrait cards in a grid.";
                "list", "فهرست", "blocks/team.html", "هر نفر در یک ردیف، معرفی کنار عکس.", "One person per row with the bio beside the photo.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "testimonials",
            label: "نظر مراجعان",
            hint: "جمله‌هایی از مشتریان راضی.",
            icon: "quotes",
            group: "trust",
            description: "Quotes from clients or patients with their name. Only publish real quotes with permission.",
            schema: schema_of::<TestimonialsProps>(),
            variants: variants![
                "cards", "کارت‌ها", "blocks/testimonials.html", "نظرها در کارت‌های کنار هم.", "Quotes in a grid of cards.";
                "quote", "نقل‌قول بزرگ", "blocks/testimonials.html", "نقل‌قول‌های بزرگ زیر هم؛ برای یک تا سه نظر.", "Large quotes stacked, for one to three strong ones.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "faq",
            label: "پرسش‌های متداول",
            hint: "پرسش‌ها و پاسخ‌هایشان.",
            icon: "question",
            group: "content",
            description: "Questions and answers (answers in Markdown). Works without script.",
            schema: schema_of::<FaqProps>(),
            variants: variants![
                "accordion", "بازشونده", "blocks/faq.html", "پاسخ با زدن روی پرسش باز می‌شود.", "Each answer opens under its question.";
                "open", "همه باز", "blocks/faq.html", "همهٔ پاسخ‌ها پیدا؛ برای فهرست کوتاه.", "Every answer shown; for a short list.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "hours",
            label: "ساعت کاری",
            hint: "روزها و ساعت‌های کاری.",
            icon: "clock",
            group: "contact",
            description: "Opening hours as rows of days and hours (free text), with an optional note on holidays.",
            schema: schema_of::<HoursProps>(),
            variants: variants![
                "table", "جدول", "blocks/hours.html", "جدول دوستونه روی کارت.", "A two-column table on a card.";
                "compact", "فشرده", "blocks/hours.html", "ردیف‌های ساده، برای برنامهٔ کوتاه.", "Plain rows, for a sidebar-like spot or a short schedule.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "contact",
            label: "نشانی و تماس",
            hint: "نشانی، تلفن و راه‌های تماس.",
            icon: "map-pin",
            group: "contact",
            description: "Address, phone numbers, e-mail, Bale and a link out to a map service (no embedded map). Phone numbers are tap-to-call.",
            schema: schema_of::<ContactProps>(),
            variants: variants![
                "card", "کارت", "blocks/contact.html", "همه‌چیز روی یک کارت.", "Everything on one card.";
                "split", "دو ستون", "blocks/contact.html", "نشانی در راست، راه‌های تماس در چپ.", "Address and map link on the start side, ways to reach you on the end side.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "actions",
            label: "دکمه‌های اقدام",
            hint: "چند دکمه برای تماس، پیامک یا بله.",
            icon: "phone",
            group: "contact",
            description: "A short prompt and one to four buttons: call, SMS, Bale, e-mail or a link. Use to end a page with a clear next step.",
            schema: schema_of::<ActionsProps>(),
            variants: variants![
                "band", "نوار برجسته", "blocks/actions.html", "دکمه‌ها وسط، روی نوار برجسته.", "Centred on a raised panel; a call-to-action band.";
                "inline", "در متن", "blocks/actions.html", "دکمه‌ها از راست، بدون کادر.", "Start-aligned buttons without a panel.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "before_after",
            label: "قبل و بعد",
            hint: "دو تصویر قبل و بعد از کار شما.",
            icon: "columns",
            group: "media",
            description: "Pairs of images showing a result, each labelled before and after. Only with the client's consent.",
            schema: schema_of::<BeforeAfterProps>(),
            variants: variants![
                "side-by-side", "کنار هم", "blocks/before_after.html", "قبل و بعد کنار هم.", "Before and after side by side (stacked on narrow phones).";
                "stacked", "زیر هم", "blocks/before_after.html", "قبل بالا، بعد پایین، تمام‌عرض.", "Before above after, full width.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
        BlockDef {
            type_: "posts",
            label: "آخرین نوشته‌ها",
            hint: "آخرین نوشته‌های وبلاگ سایت.",
            icon: "article",
            group: "content",
            description: "The newest published blog posts with links, newest first.",
            schema: schema_of::<PostsProps>(),
            variants: variants![
                "list", "فهرست", "blocks/posts.html", "عنوان نوشته‌ها با تاریخ.", "Titles with their dates.";
                "cards", "کارت‌ها", "blocks/posts.html", "هر نوشته در یک کارت.", "One card per post.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData {
                reads: Some(BlockRead {
                    source: "site.posts",
                    limit_prop: Some("count"),
                    default_limit: 3,
                    where_props: &[],
                }),
                acts: None,
            },
        },
        BlockDef {
            type_: "form",
            label: "فرم",
            hint: "فرمی که بازدیدکننده پر می‌کند و برای شما فرستاده می‌شود.",
            icon: "file",
            group: "contact",
            description: "The contact form: name, phone and message, saved as a lead. Needs the leads module.",
            schema: schema_of::<FormProps>(),
            variants: variants![
                "default", "معمولی", "blocks/form.html", "خانه‌های فرم زیر هم، روی کادر.", "Fields stacked on a raised panel.";
                "compact", "فشرده", "blocks/form.html", "نام و موبایل در یک ردیف، با تیک رضایت؛ برای ثبت‌نام سریع.", "Name and mobile on one row with a required consent tick and no message field; a quick sign-up under a hero.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData {
                reads: None,
                acts: Some(BlockAct {
                    target_prop: "target",
                    posts: &["name", "phone", "message", "consent"],
                    consent_variants: &["compact"],
                }),
            },
        },
        BlockDef {
            type_: "booking",
            label: "نوبت آنلاین",
            hint: "بازدیدکننده خدمت، فرد، روز و ساعت را برمی‌گزیند و نوبت می‌گیرد.",
            icon: "calendar",
            group: "contact",
            description: "Online booking: service, provider, day and time, then name and mobile. Needs the appointments module.",
            schema: schema_of::<BookingProps>(),
            variants: variants![
                "default", "معمولی", "blocks/booking.html", "گام‌ها زیر هم، روی کادر.", "Steps one under another on a raised panel; every choice is a button.";
            ],
            slot: Slot::Page,
            version: 1,
            data: BlockData::NONE,
        },
    ];
    Catalogue {
        groups: GROUPS[..5].to_vec(),
        blocks: defs
            .into_iter()
            .map(|def| ModuleBlock {
                fixture: fixtures[def.type_].clone(),
                def,
                group_label: "",
            })
            .collect(),
    }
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
    Some(out)
}

/// `*_src` set and non-empty → `*_alt` must be non-blank (WCAG 1.1.1).
fn missing_alt(v: &Value, at: &str, out: &mut Vec<(String, String)>) {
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
    fn every_block_has_variants_fixture_and_a_known_group() {
        for b in all_blocks() {
            assert!(!b.variants.is_empty(), "{}", b.type_);
            assert!(GROUPS.iter().any(|(g, _)| *g == b.group), "{}", b.type_);
            assert_eq!(
                block_errors(b.type_, b.fixture()),
                Some(vec![]),
                "fixture of {}",
                b.type_
            );
            let mut ids: Vec<_> = b.variants.iter().map(|v| v.id).collect();
            ids.dedup();
            assert_eq!(
                ids.len(),
                b.variants.len(),
                "{}: duplicate variant",
                b.type_
            );
        }
        let fixtures: Value = serde_json::from_str(include_str!("fixtures.json")).unwrap();
        assert_eq!(
            fixtures.as_object().unwrap().len(),
            all_blocks().len(),
            "one fixture per block type"
        );
    }

    #[test]
    fn every_block_and_layout_has_a_persian_hint() {
        let persian = |h: &str| !h.is_empty() && !h.chars().any(|c| c.is_ascii_alphabetic());
        for b in all_blocks() {
            assert!(persian(b.hint), "{}: hint", b.type_);
            for v in b.variants {
                assert!(persian(v.hint), "{}/{}: hint", b.type_, v.id);
            }
        }
    }

    #[test]
    fn page_catalogue_excludes_chrome() {
        assert!(builtin_blocks().iter().all(|b| b.slot == Slot::Page));
        assert_eq!(block_def("header").unwrap().slot, Slot::Header);
        assert_eq!(block_def("footer").unwrap().slot, Slot::Footer);
    }

    #[test]
    fn image_needs_alt_text() {
        let e = block_errors(
            "gallery",
            &json!({"items": [{"image_src": "/a.png", "image_alt": " "}]}),
        )
        .unwrap();
        assert_eq!(
            e,
            [("/items/0/image_alt".to_owned(), "required".to_owned())]
        );
        let e = block_errors("hero", &json!({"title": "x", "image_src": "/a.png"})).unwrap();
        assert_eq!(e, [("/image_alt".to_owned(), "required".to_owned())]);
        assert_eq!(
            block_errors("hero", &json!({"title": "x"})).unwrap(),
            Vec::<(String, String)>::new()
        );
    }

    #[test]
    fn variant_lookup() {
        let hero = block_def("hero").unwrap();
        assert_eq!(hero.variant(None).unwrap().id, "centered");
        assert_eq!(hero.variant(Some("split")).unwrap().id, "split");
        assert!(hero.variant(Some("nope")).is_none());
    }
}
