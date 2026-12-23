//! The `licenses_search` page section: the finder's search field for any
//! page, a plain GET form to `/licenses`, so it works without script. It
//! reads no data and so prints no number that could grow old.

use karb_core::sdk::{BlockData, BlockDef, Layout, ModuleBlock, Slot, Variant, json};
use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)] // read by the template
struct Props {
    /// The headline above the field.
    #[serde(default)]
    #[schemars(length(max = 120), extend("x-label" = "تیتر", "x-translatable" = true))]
    title: Option<String>,
    /// One line under the headline.
    #[serde(default)]
    #[schemars(length(max = 300), extend("x-label" = "توضیح زیر تیتر", "x-translatable" = true))]
    text: Option<String>,
    /// Ready searches, separated by «،».
    #[serde(default)]
    #[schemars(
        length(max = 300),
        extend("x-label" = "جست‌وجوهای آماده", "x-hint" = "با «،» از هم جدا کنید.", "x-translatable" = true)
    )]
    ready: Option<String>,
}

const VARIANTS: &[Variant] = &[Variant {
    id: "default",
    label: "معمولی",
    hint: "تیتر، کادر جست‌وجو و جست‌وجوهای آماده.",
    description: "A headline, the licence search field with its button, and optional ready searches.",
    template: "licenses/search_block.html",
    deprecated: false,
}];

pub fn search_section() -> ModuleBlock {
    ModuleBlock {
        def: BlockDef {
            type_: "licenses_search",
            label: "جست‌وجوی مجوزها",
            hint: "کادر جست‌وجوی مجوز، برای بالای صفحه.",
            icon: "article",
            group: "licenses",
            description: "The search field of the licence finder, with a headline and ready searches. Use at the top of the home page of a site with the licence catalogue.",
            schema: serde_json::to_value(schemars::schema_for!(Props)).expect("schema serializes"),
            variants: VARIANTS,
            slot: Slot::Page,
            version: 1,
            layout: Layout::LEAF,
            data: BlockData::NONE,
        },
        group_label: "مجوزها",
        fixture: json!({"title": "مجوز کسب‌وکارتان را پیدا کنید", "ready": "کافه، نانوایی"}),
    }
}
