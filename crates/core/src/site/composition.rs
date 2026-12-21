//! Pieces (compositions, UI primitives stage 5c, ADR 0039): a piece is a
//! Definition version whose variants carry a body, a node tree with paths
//! into the piece's props, named slots and repeats. A version is stored once
//! and never edited; a page places it linked to a version or detaches it.
//! A piece is never a way around a rule: it is checked by expansion with the
//! page's own checks.

use super::node::Node;
use crate::definition::{Definition, Kind, SlotDecl, VariantInfo};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::sync::{Arc, RwLock};

/// The longest list prop a piece may declare.
pub const MAX_LIST: u64 = 48;
/// The prefix of a site's or a pack's piece types.
pub const LIB_PREFIX: &str = "lib_";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceVariant {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub description: String,
    /// One node: a page block for region `page`, the `page` root for `page_template`.
    pub body: Node,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Page,
    PageTemplate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PieceDef {
    /// A site's or a pack's: `lib_<name>`.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub type_: String,
    /// 1.., never edited once saved.
    pub version: u32,
    pub label: String,
    #[serde(default)]
    pub hint: String,
    /// What it is and when to use it (read by the assistant).
    #[serde(default)]
    pub description: String,
    pub region: Region,
    /// The props' JSON Schema: an object of text, link, image, number,
    /// boolean, choice and list fields.
    pub schema: Value,
    /// At least one; the first is the default.
    pub variants: Vec<PieceVariant>,
    #[serde(default)]
    pub slots: Vec<SlotDecl>,
    /// At least one, each valid against `schema`.
    pub fixtures: Vec<Value>,
}

impl PieceDef {
    pub fn definition(&self) -> Definition {
        let region = match self.region {
            Region::Page => "page",
            Region::PageTemplate => "page_template",
        };
        let variants = self.variants.iter().map(|v| VariantInfo {
            id: v.id.clone(),
            label: v.label.clone(),
            hint: v.hint.clone(),
            description: v.description.clone(),
            body: Some(serde_json::to_value(&v.body).expect("a node serializes")),
        });
        Definition {
            kind: Kind::Composition,
            type_: self.type_.clone(),
            version: self.version,
            label: self.label.clone(),
            hint: self.hint.clone(),
            description: self.description.clone(),
            icon: None,
            group: None,
            region: Some(region),
            schema: self.schema.clone(),
            variants: variants.collect(),
            slots: self.slots.clone(),
            fixtures: self.fixtures.clone(),
            reads: None,
            acts: None,
            accepts: None,
            style: None,
        }
    }

    /// The variant `id` names, or the first for `None`.
    pub fn variant(&self, id: Option<&str>) -> Option<&PieceVariant> {
        match id {
            None => self.variants.first(),
            Some(id) => self.variants.iter().find(|v| v.id == id),
        }
    }
}

/// Who installed a piece: the site's library (its rows), or later (5d) a
/// module or the base catalogue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PieceOwner {
    Library,
    Module(String),
    Base,
}

/// Process-wide like the block table: page validation is a static function
/// of the entity and cannot reach a registry.
static PIECES: RwLock<Vec<(PieceOwner, Arc<PieceDef>)>> = RwLock::new(Vec::new());

thread_local! {
    static DRAFTS: RefCell<Vec<Arc<PieceDef>>> = const { RefCell::new(Vec::new()) };
}

/// Adds a piece version. The same (type, version) again is a no-op when it
/// is equal and refused when it is not.
pub fn install(owner: PieceOwner, p: PieceDef) -> anyhow::Result<()> {
    let mut t = PIECES.write().expect("piece lock");
    let same = |(_, e): &&(PieceOwner, Arc<PieceDef>)| e.type_ == p.type_ && e.version == p.version;
    if let Some((_, old)) = t.iter().find(same) {
        anyhow::ensure!(
            **old == p,
            "piece {}@{} is declared differently from before",
            p.type_,
            p.version
        );
        return Ok(());
    }
    t.push((owner, Arc::new(p)));
    Ok(())
}

/// Takes one version out; whether it was there.
pub fn remove(type_: &str, version: u32) -> bool {
    let mut t = PIECES.write().expect("piece lock");
    let before = t.len();
    t.retain(|(_, p)| !(p.type_ == type_ && p.version == version));
    before != t.len()
}

/// The library's entries become exactly `all` (`library::sync`).
pub fn replace_library(all: Vec<PieceDef>) {
    let mut t = PIECES.write().expect("piece lock");
    t.retain(|(o, _)| *o != PieceOwner::Library);
    t.extend(all.into_iter().map(|p| (PieceOwner::Library, Arc::new(p))));
}

/// Every known version of every type: the overlay first, then the registry.
fn all() -> Vec<Arc<PieceDef>> {
    let mut out = DRAFTS.with(|d| d.borrow().clone());
    let t = PIECES.read().expect("piece lock");
    out.extend(t.iter().map(|(_, p)| p.clone()));
    out
}

pub fn piece(type_: &str, version: u32) -> Option<Arc<PieceDef>> {
    all()
        .into_iter()
        .find(|p| p.type_ == type_ && p.version == version)
}

pub fn latest(type_: &str) -> Option<Arc<PieceDef>> {
    all()
        .into_iter()
        .filter(|p| p.type_ == type_)
        .max_by_key(|p| p.version)
}

pub fn versions(type_: &str) -> Vec<u32> {
    let mut v: Vec<u32> = all()
        .iter()
        .filter(|p| p.type_ == type_)
        .map(|p| p.version)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// Whether any version of `type_` is known.
pub fn is_piece(type_: &str) -> bool {
    all().iter().any(|p| p.type_ == type_)
}

/// Runs `f` with `drafts` visible to every lookup above; the list before is
/// restored after, also on panic.
pub fn with_drafts<R>(drafts: &[PieceDef], f: impl FnOnce() -> R) -> R {
    struct Restore(Vec<Arc<PieceDef>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            DRAFTS.with(|d| *d.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let old = DRAFTS.with(|d| d.borrow().clone());
    let mut new: Vec<Arc<PieceDef>> = drafts.iter().cloned().map(Arc::new).collect();
    new.extend(old.iter().cloned());
    DRAFTS.with(|d| *d.borrow_mut() = new);
    let _restore = Restore(old);
    f()
}
