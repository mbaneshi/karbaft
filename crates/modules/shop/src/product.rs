//! Products: what the store sells, each in one category, with a price in
//! whole rials, photos and the values of its category's attributes.

use crate::attributes::AttrValue;
use karb_core::sdk::{Entity, PublicRule, Value};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// One photo of a product: the id of a stored media file and its text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["image", "alt"]))]
pub struct Photo {
    #[schemars(
        regex(pattern = "^[0-9A-Za-z-]{1,64}$"),
        extend("x-label" = "عکس", "x-widget" = "image_file")
    )]
    pub image: String,
    #[schemars(
        length(max = 160),
        extend(
            "x-label" = "توضیح عکس",
            "x-widget" = "text",
            "x-hint" = "برای کسی که عکس را نمی‌بیند؛ مثلاً «نمای پشت گوشی»."
        )
    )]
    pub alt: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = [
        "name", "slug", "code", "category", "price_rial", "in_stock", "photos",
        "description", "attributes", "published"
    ],
    "x-icon" = "squares",
    "x-description" = "کالاهای فروشگاه با قیمت، عکس و ویژگی‌های هر کدام."
))]
pub struct Product {
    #[schemars(
        length(min = 1, max = 160),
        extend("x-label" = "نام کالا", "x-widget" = "text", "x-agent" = true)
    )]
    pub name: String,
    #[schemars(
        regex(pattern = "^[a-z0-9-]{1,60}$"),
        extend(
            "x-label" = "نشانی",
            "x-widget" = "text",
            "x-hint" = "حروف کوچک انگلیسی، رقم و خط تیره؛ مثلاً galaxy-a55"
        )
    )]
    pub slug: String,
    /// The shop's own product code.
    #[schemars(
        length(min = 1, max = 40),
        extend(
            "x-label" = "کد کالا",
            "x-widget" = "text",
            "x-hint" = "کدی که خود فروشگاه به این کالا داده است؛ مثلاً SM-A55-256",
            "x-agent" = true
        )
    )]
    pub code: String,
    #[schemars(extend("x-label" = "دسته", "x-ref" = "shop_category", "x-agent" = true))]
    pub category: String,
    /// Whole rials (K11); never toman, never a fraction.
    #[schemars(
        range(min = 0),
        extend(
            "x-label" = "قیمت", "x-money" = true,
            "x-hint" = "به ریال بنویسید، نه تومان: ده برابر قیمت تومانی.",
            "x-agent" = true
        )
    )]
    pub price_rial: i64,
    #[schemars(extend("x-label" = "موجود است", "x-labels" = {"true": "shop.in_stock", "false": "shop.out_of_stock"},
        "x-tones" = {"true": "good", "false": "attention"}, "x-agent" = true))]
    pub in_stock: bool,
    #[schemars(
        length(max = 12),
        extend(
            "x-label" = "عکس‌ها",
            "x-hint" = "عکس اول، عکس اصلی کالاست و روی کارت و فهرست‌ها می‌آید. ترتیب را با کشیدن یا دکمه‌های بالا و پایین عوض کنید. تا ۱۲ عکس."
        )
    )]
    pub photos: Vec<Photo>,
    /// Defaulted: the dashboard form leaves an empty text out of what it sends.
    #[serde(default)]
    #[schemars(
        length(max = 5000),
        extend("x-label" = "توضیح", "x-widget" = "textarea", "x-agent" = true)
    )]
    pub description: String,
    /// Checked against the category's set by `shop.product.check`, not on
    /// save: a save sees one row only.
    #[schemars(length(max = 30), extend("x-label" = "ویژگی‌ها"))]
    pub attributes: Vec<AttrValue>,
    #[schemars(extend("x-label" = "منتشر شود", "x-labels" = {"true": "shop.published", "false": "shop.draft"},
        "x-tones" = {"true": "good"}, "x-agent" = true))]
    pub published: bool,
}

impl Entity for Product {
    const TYPE: &'static str = "shop_product";
    const LABEL: &'static str = "کالا";
    const LABEL_PLURAL: &'static str = "کالاها";
    const TITLE_FIELD: &'static str = "name";
    const PUBLIC: Option<PublicRule> = Some(PublicRule {
        flag: Some("published"),
        through: &["category"],
        fields: &[
            "category",
            "code",
            "description",
            "in_stock",
            "name",
            "price_rial",
        ],
    });
    /// The assistant may propose a new or changed product; the owner decides.
    const AGENT_PROPOSES: bool = true;
    /// Not personal data, so values may be logged (K6).
    const AUDIT_VALUES: &'static [&'static str] = &[
        "name",
        "slug",
        "code",
        "category",
        "price_rial",
        "in_stock",
        "photos",
        "description",
        "attributes",
        "published",
    ];

    /// An attribute is given once.
    fn check(data: &Value) -> Vec<(String, String)> {
        let mut errors = vec![];
        let mut seen: Vec<&str> = vec![];
        let attributes = data["attributes"].as_array().into_iter().flatten();
        for (i, a) in attributes.enumerate() {
            let key = a["key"].as_str().unwrap_or("");
            if seen.contains(&key) {
                errors.push((format!("/attributes/{i}/key"), "pattern".to_owned()));
            }
            seen.push(key);
        }
        errors
    }
}
