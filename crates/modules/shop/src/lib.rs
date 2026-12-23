//! Shop: a store's catalogue. Categories carry an attribute set, so what
//! describes a phone or a shirt is data, not code (spec
//! `docs/superpowers/specs/2026-12-12-commerce-design.md`, §5.2 and §5.6).
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

mod attributes;
mod block;
mod catalogue;
mod category;
mod pages;
mod product;
mod request;

pub use attributes::{AttrValue, fold, validate_attributes};
pub use block::{products_section, products_source};
pub use catalogue::{
    Catalogue, CatalogueInput, CheckInput, CheckProduct, MAX_PAGE, MAX_RELATED, MAX_WORDS,
    ProductInput, ProductPage, Sort, load_catalogue, load_product,
};
pub use category::{AttrKind, AttributeDef, Category, Choice};
pub use pages::{addresses, catalogue_page, product_page};
pub use product::{Photo, Product};
pub use request::{Request, RequestStatus, owner_text};

use karb_core::sdk::{Module, ModuleBuilder};

/// Unique fields. The store reports a violation of an index named
/// `<table>_<field>_uq` as `<field>.taken` on that field.
const SETUP: &str = "
    CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_category_slug_uq
        ON shop_shop_category (json_extract(data, '$.slug'));
    CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_product_slug_uq
        ON shop_shop_product (json_extract(data, '$.slug'));
    CREATE UNIQUE INDEX IF NOT EXISTS shop_shop_product_code_uq
        ON shop_shop_product (json_extract(data, '$.code'));";

pub struct Shop;

impl Module for Shop {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Category>();
        m.entity::<Product>();
        m.entity::<Request>();
        m.setup(SETUP);
        m.command_with(|db| Catalogue { db });
        m.command_with(|db| ProductPage { db });
        m.command_with(|db| CheckProduct { db });
        pages::register(m);
    }
}
