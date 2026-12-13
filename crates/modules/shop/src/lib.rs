//! Shop: a store's catalogue. Categories carry an attribute set, so what
//! describes a phone or a shirt is data, not code (spec
//! `docs/superpowers/specs/2026-12-12-commerce-design.md`, §5.2 and §5.6).
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

mod attributes;
mod category;

pub use attributes::{AttrValue, fold, validate_attributes};
pub use category::{AttrKind, AttributeDef, Category};

use karb_core::sdk::{Module, ModuleBuilder};

/// Unique fields. The store reports a violation of an index named
/// `<table>_<field>_uq` as `<field>.taken` on that field.
const SETUP: &str = "
    CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_category_slug_uq
        ON shop_shop_category (json_extract(data, '$.slug'));";

pub struct Shop;

impl Module for Shop {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Category>();
        m.setup(SETUP);
    }
}
