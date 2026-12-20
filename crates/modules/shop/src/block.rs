//! The `shop_products` page section: a product grid an owner can place on
//! any page, from the shop's own catalogue read (module sections spec).

use crate::catalogue::{CatalogueInput, load_catalogue};
use karb_core::sdk::{
    BlockData, BlockDef, ModuleBlock, PageError, PageFuture, Read, Slot, Value, Variant, json,
};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Props {
    /// The slug of a published category; empty means every category.
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "دسته (نشانی انگلیسی)", "x-hint" = "خالی یعنی همهٔ دسته‌ها."))]
    category: Option<String>,
    /// How many products to show.
    #[serde(default)]
    #[schemars(range(min = 1, max = 24), extend("x-label" = "تعداد کالا"))]
    limit: Option<u32>,
    /// A heading above the grid.
    /// Read by the template, not by the loader.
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

/// The block's data: the published products of the chosen category, or of
/// all. Bad props or an unknown category show nothing (the page still renders).
pub fn products_block<'a>(read: &'a mut Read, props: &'a Value) -> PageFuture<'a> {
    Box::pin(async move {
        let p: Props = serde_json::from_value(props.clone()).map_err(|_| PageError::NotFound)?;
        let input = CatalogueInput {
            category: p.category.filter(|c| !c.is_empty()),
            limit: Some(p.limit.unwrap_or(6).clamp(1, 24)),
            after: None,
        };
        let data = load_catalogue(read.conn(), &input).await?;
        Ok(json!({"products": data["products"]}))
    })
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
            data: BlockData::NONE,
        },
        group_label: "فروشگاه",
        fixture: json!({"limit": 6}),
        load: Some(products_block),
    }
}
