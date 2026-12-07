//! The built-in block types: a JSON Schema for the props, and the theme
//! template that renders them.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

pub struct BlockDef {
    pub type_: &'static str,
    pub label: &'static str,
    /// JSON Schema of the block's `props`.
    pub schema: Value,
    /// Theme file name that renders the block.
    pub template: &'static str,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HeroProps {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-label" = "زیرعنوان"))]
    subtitle: Option<String>,
    #[schemars(extend("x-label" = "متن دکمه"))]
    cta_label: Option<String>,
    #[schemars(
        regex(pattern = "^(#|/|https?://|mailto:|tel:)"),
        extend("x-label" = "پیوند دکمه")
    )]
    cta_href: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct TextProps {
    #[schemars(extend("x-label" = "متن", "x-widget" = "markdown"))]
    markdown: String,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CardItem {
    #[schemars(extend("x-label" = "عنوان"))]
    title: String,
    #[schemars(extend("x-label" = "توضیح"))]
    body: Option<String>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CardsProps {
    #[schemars(extend("x-label" = "عنوان"))]
    title: Option<String>,
    #[schemars(length(min = 1, max = 12), extend("x-label" = "کارت‌ها"))]
    items: Vec<CardItem>,
}

#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FormProps {
    #[schemars(extend("x-label" = "عنوان"))]
    title: Option<String>,
    /// The intake entity type the form submits to.
    #[schemars(extend("x-label" = "مقصد"))]
    target: String,
    #[serde(default = "default_submit")]
    #[schemars(default = "default_submit", extend("x-label" = "متن دکمه ارسال"))]
    submit_label: String,
}

fn default_submit() -> String {
    "ارسال".to_owned()
}

fn schema_of<T: JsonSchema>() -> Value {
    serde_json::to_value(schemars::schema_for!(T)).expect("schema serializes")
}

pub fn builtin_blocks() -> &'static [BlockDef] {
    static BLOCKS: OnceLock<Vec<BlockDef>> = OnceLock::new();
    BLOCKS.get_or_init(|| {
        vec![
            BlockDef {
                type_: "hero",
                label: "سربرگ",
                schema: schema_of::<HeroProps>(),
                template: "blocks/hero.html",
            },
            BlockDef {
                type_: "text",
                label: "متن",
                schema: schema_of::<TextProps>(),
                template: "blocks/text.html",
            },
            BlockDef {
                type_: "cards",
                label: "کارت‌ها",
                schema: schema_of::<CardsProps>(),
                template: "blocks/cards.html",
            },
            BlockDef {
                type_: "form",
                label: "فرم",
                schema: schema_of::<FormProps>(),
                template: "blocks/form.html",
            },
        ]
    })
}

/// Compiled props validators, parallel to [`builtin_blocks`].
pub(crate) fn validators() -> &'static [jsonschema::Validator] {
    static V: OnceLock<Vec<jsonschema::Validator>> = OnceLock::new();
    V.get_or_init(|| {
        builtin_blocks()
            .iter()
            .map(|b| jsonschema::validator_for(&b.schema).expect("block schema is valid"))
            .collect()
    })
}

/// Whether `props` satisfy the schema of block type `type_`; `None` for an
/// unknown type. The public renderer re-checks this at render time, since a
/// stored page can predate a schema change.
pub fn props_valid(type_: &str, props: &Value) -> Option<bool> {
    let k = builtin_blocks().iter().position(|b| b.type_ == type_)?;
    Some(validators()[k].is_valid(props))
}
