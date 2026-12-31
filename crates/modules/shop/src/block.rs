//! The `shop_products` page section: a product grid an owner can place on
//! any page, read through the shop's public source `shop.products` (module
//! sections spec; UI primitives stage 4, Binding).

use crate::catalogue::{CatalogueInput, load_catalogue};
use karb_core::sdk::{
    BlockData, BlockDef, BlockRead, Currency, Lang, Layout, ModuleBlock, Money, PageError,
    PageFuture, Read, Slot, SourceDecl, SourceQuery, Value, Variant, currency_in, display_money,
    json, toman,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Props {
    /// The slug of a published category; empty means every category.
    /// Read by the kernel's default binding (the filter `category`).
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "دسته (نشانی انگلیسی)", "x-hint" = "خالی یعنی همهٔ دسته‌ها."))]
    category: Option<String>,
    /// How many products to show (the binding's limit).
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(range(min = 1, max = 24), extend("x-label" = "تعداد کالا"))]
    limit: Option<u32>,
    /// A heading above the grid.
    /// Read by the template.
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "عنوان بالای فهرست"))]
    title: Option<String>,
    /// The label of a button under the grid to the full list (the block's
    /// category, when it has one). Drawn only when there is something to
    /// show. Read by the template.
    #[allow(dead_code)]
    #[serde(default)]
    #[schemars(length(max = 60), extend("x-label" = "دکمهٔ فهرست کامل", "x-hint" = "خالی یعنی بدون دکمه."))]
    more_label: Option<String>,
}

const VARIANTS: &[Variant] = &[
    Variant {
        id: "grid",
        label: "شبکه",
        hint: "کارت‌های کالا در شبکه.",
        description: "Product cards in a responsive grid; the default.",
        template: "shop/products_block.html",
        deprecated: false,
    },
    Variant {
        id: "strip",
        label: "ردیف افقی",
        hint: "یک ردیف که می‌شود کشید.",
        description: "One horizontal row of product cards that scrolls sideways; good for a few featured products.",
        template: "shop/products_block.html",
        deprecated: false,
    },
];

/// The fields of a product a visitor sees, as `/products` shows them, then
/// four made from them for a repeated card (UI primitives stage 5e, #670):
/// `href`, `image`, `price` and `stock_note` (see [`with_ready_fields`]).
const FIELDS: &[&str] = &[
    "slug",
    "name",
    "code",
    "price_rial",
    "in_stock",
    "photo",
    "category",
    "href",
    "image",
    "price",
    "stock_note",
];

/// Published products of published categories, newest first, optionally of
/// one category (a slug). An unknown category is `NotFound`: the block is
/// skipped and the page still renders.
fn products<'a>(read: &'a mut Read, q: &'a SourceQuery) -> PageFuture<'a> {
    Box::pin(async move {
        let input = CatalogueInput {
            category: q
                .filters
                .get("category")
                .and_then(Value::as_str)
                .map(str::to_owned),
            limit: Some(q.limit),
            ..CatalogueInput::default()
        };
        let data = load_catalogue(read.conn(), &input).await?;
        let currency = currency_in(read.conn()).await.map_err(PageError::Failed)?;
        let lang = q.lang.unwrap_or(Lang::Fa);
        let prefix = q.lang.map_or(String::new(), |l| format!("/{}", l.as_str()));
        let items = data["products"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|p| with_ready_fields(p.clone(), &prefix, (currency, lang)))
            .collect();
        Ok(Value::Array(items))
    })
}

/// A product with the values a repeated card shows as they are: `href`
/// (its page, under the language prefix), `image` (its first photo at card
/// width; absent without one), `price` (the price as text: Toman on a rial
/// site; absent when the price is 0) and `stock_note` («ناموجود»; absent when in stock). An absent
/// field leaves the node that shows it out of the card.
fn with_ready_fields(mut p: Value, prefix: &str, (currency, lang): (Currency, Lang)) -> Value {
    let slug = p["slug"].as_str().unwrap_or_default().to_owned();
    p["href"] = json!(format!("{prefix}/products/{slug}"));
    if let Some(photo) = p["photo"].as_str().filter(|s| !s.is_empty()) {
        p["image"] = json!(format!("/media/{photo}?w=640"));
    }
    let rial = p["price_rial"].as_i64().unwrap_or(0);
    if rial > 0 {
        // A rial site keeps its Toman text as it always was; any other
        // currency is written in the page's language.
        p["price"] = match currency {
            Currency::IRR => json!(toman(rial)),
            other => json!(display_money(Money::new(rial, other), lang)),
        };
    }
    if p["in_stock"] == json!(false) {
        p["stock_note"] = json!("ناموجود");
    }
    p
}

/// `shop.products`: the public read the product section shows.
pub fn products_source() -> SourceDecl {
    SourceDecl {
        name: "shop.products",
        record: "shop_product",
        label: "کالاهای فروشگاه",
        key: "products",
        fields: FIELDS,
        filters: &["category"],
        max_limit: 24,
        read: products,
    }
}

pub fn products_section() -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_: "shop_products",
            label: "کالاهای فروشگاه",
            hint: "چند کالای فروشگاه، با عکس و قیمت.",
            icon: "package",
            group: "shop",
            description: "A grid or row of the shop's published products, optionally from one category. Use on a home or landing page to show what is for sale.",
            schema: serde_json::to_value(schemars::schema_for!(Props)).expect("schema serializes"),
            variants: VARIANTS,
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData {
                reads: Some(BlockRead {
                    source: "shop.products",
                    limit_prop: Some("limit"),
                    default_limit: 6,
                    where_props: &[("category", "category")],
                }),
                acts: None,
                asks: None,
            },
        },
        group_label: "فروشگاه",
        fixture: json!({"limit": 6}),
    }
}

#[cfg(test)]
mod ready_field_tests {
    use super::*;

    /// The same strings the server's `plans::toman` gives for these values
    /// (its own test `numbers_and_money`).
    #[test]
    fn toman_reads_like_the_server() {
        assert_eq!(toman(1_500_000), "۱۵۰٬۰۰۰ تومان");
        assert_eq!(toman(120), "۱۲ تومان");
        assert_eq!(toman(10_000_000_000), "۱٬۰۰۰٬۰۰۰٬۰۰۰ تومان");
    }

    #[test]
    fn absent_values_stay_absent() {
        let p = with_ready_fields(
            json!({"slug": "a", "price_rial": 0, "in_stock": true, "photo": null}),
            "",
            (Currency::IRR, Lang::Fa),
        );
        assert_eq!(p["href"], "/products/a");
        for k in ["image", "price", "stock_note"] {
            assert!(p.get(k).is_none(), "{k}");
        }
    }
}
