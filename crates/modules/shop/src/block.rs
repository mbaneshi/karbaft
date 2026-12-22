//! The `shop_products` page section: a product grid an owner can place on
//! any page, read through the shop's public source `shop.products` (module
//! sections spec; UI primitives stage 4, Binding).

use crate::catalogue::{CatalogueInput, load_catalogue};
use karb_core::sdk::{
    BlockData, BlockDef, BlockRead, Layout, ModuleBlock, PageFuture, Read, Slot, SourceDecl,
    SourceQuery, Value, Variant, json,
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

/// The fields of a product a visitor sees, as `/products` shows them.
const FIELDS: &[&str] = &[
    "slug",
    "name",
    "code",
    "price_rial",
    "in_stock",
    "photo",
    "category",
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
            after: None,
        };
        let data = load_catalogue(read.conn(), &input).await?;
        Ok(data["products"].clone())
    })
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
            },
        },
        group_label: "فروشگاه",
        fixture: json!({"limit": 6}),
    }
}
