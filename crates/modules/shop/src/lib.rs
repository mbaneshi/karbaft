//! Shop: a store's catalogue. Categories carry an attribute set, so what
//! describes a phone or a shirt is data, not code (spec
//! `docs/superpowers/specs/2026-12-12-commerce-design.md`, §5.2 and §5.6),
//! and the buyer's cart and order (step 2,
//! `docs/superpowers/specs/2026-12-22-shop-step2-cart-order-brief.md`).
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test
//! enforces it). Guide: docs/guides/new-karb.md.

mod address;
mod attributes;
mod block;
mod cart;
mod catalogue;
mod category;
mod facts;
mod order;
mod order_commands;
mod order_pages;
mod owner;
mod pages;
mod product;
mod reads;
mod request;

pub use attributes::{AttrValue, fold, validate_attributes};
pub use block::{products_section, products_source};
pub use catalogue::{
    Catalogue, CatalogueInput, CheckInput, CheckProduct, MAX_PAGE, MAX_RELATED, MAX_WORDS,
    ProductInput, ProductPage, Sort, load_catalogue, load_product,
};
pub use category::{AttrKind, AttributeDef, Category, Choice};
pub use facts::{delivery_and_payment, first_missing_step, has_own_product, new_requests};
pub use order::{
    DeliveryMethod, Order, OrderLine, OrderState, PaymentClaim, PaymentMethod, PaymentState,
    ShopSettings,
};
pub use pages::{addresses, catalogue_page, product_page};
pub use product::{Photo, Product};
pub use request::{Request, RequestStatus, owner_text};

use karb_core::sdk::{JobDecl, Lane, Module, ModuleBuilder, SubscriptionDecl, anyhow, sqlx};
use std::time::Duration;

/// For the site's chrome: whether a product is on sale and whether orders
/// are taken.
pub async fn front(pool: &sqlx::SqlitePool) -> anyhow::Result<(bool, bool)> {
    let mut conn = pool.acquire().await?;
    Ok((
        pages::on_sale(&mut conn).await?,
        cart::ordering(&mut conn).await?,
    ))
}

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
        m.waiting(|db| karb_core::sdk::Waits::counts(owner::Shop { db }));
        m.readiness(|db| owner::Shop { db });
        m.wording(owner::WORDS);
        m.entity::<Category>();
        m.entity::<Product>();
        m.entity::<Request>();
        m.entity::<Order>();
        m.entity::<DeliveryMethod>();
        m.entity::<ShopSettings>();
        m.entity::<PaymentClaim>();
        m.setup(SETUP);
        m.setup(order::SETUP);
        m.setup(order::claim_noted());
        m.command_with(|db| Catalogue { db });
        m.command_with(|db| ProductPage { db });
        m.command_with(|db| CheckProduct { db });
        m.command_with(|db| order_commands::ConfirmPayment { db });
        m.command_with(|db| order_commands::SetState { db });
        m.command_with(|db| order_commands::Cancel { db });
        m.command_with(|db| order_commands::GoBack { db });
        m.command_with(|db| order_commands::CloseMoney { db });
        m.command_with(|db| order_commands::Retention { db });
        m.job(JobDecl {
            name: "shop.order_retention",
            command: "shop_order.retention",
            every: Duration::from_secs(24 * 3_600),
            perms: &["shop_order:system"],
            lane: Lane::Default,
        });
        m.command_with(|db| order_commands::NoteClaim { db });
        m.command_with(|db| order_commands::Waiting { db });
        m.on(SubscriptionDecl {
            name: "shop.claim_note",
            event: "shop_payment_claim.created",
            command: "shop_order.note_claim",
            delay: Duration::ZERO,
            perms: &["shop_order:system"],
        });
        // What a buyer sends, per 10 minutes. Many phones share one address,
        // so what fills up is narrow and only what was stored counts, but for
        // `sends`: every order, request and payment note, stored or refused.
        // `subjects`: new records per caller and cart, product or order page.
        // `purchases`: new orders and requests, whatever the subject.
        let ten_minutes = std::time::Duration::from_secs(10 * 60);
        m.limit("sends", 60, ten_minutes);
        m.limit("subjects", 5, ten_minutes);
        m.limit("purchases", 20, ten_minutes);
        pages::register(m);
        order_pages::register(m);
        reads::register(m);
    }
}
