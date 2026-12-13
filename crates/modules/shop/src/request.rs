//! Purchase requests: a visitor asks to buy through a public form. Intake
//! entity (the visitor may set only name, phone, message, page and
//! product); the owner is told inside the create transaction.
//!
//! A request is personal data: kept for `RETENTION_DAYS`, its name, phone
//! and message never logged, and none of them in the owner's alert beyond
//! the name.

use karb_core::sdk::{Ctx, Entity, SqliteConnection, Value, anyhow, notify, sqlx};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["تازه", "تماس گرفته شد", "انجام شد"]))]
pub enum RequestStatus {
    #[default]
    New,
    Contacted,
    Done,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "phone", "message", "product", "page", "status"],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "درخواست‌های خریدی که بازدیدکنندگان از فرم‌های سایت فرستاده‌اند."
))]
pub struct Request {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "تلفن", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: String,
    #[serde(default)]
    #[schemars(length(max = 2000), extend("x-label" = "پیام", "x-widget" = "textarea"))]
    pub message: String,
    /// The slug of the page the form was on; the public form handler sends it.
    #[serde(default)]
    #[schemars(length(max = 200), extend("x-label" = "صفحه", "x-widget" = "text"))]
    pub page: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "کالا", "x-ref" = "shop_product"))]
    pub product: Option<String>,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub status: RequestStatus,
}

/// The message for the owner: who asked and for what. No phone number and
/// no message text.
pub fn owner_text(name: &str, product: Option<&str>) -> String {
    match product {
        Some(product) => format!("درخواست خرید تازه از {name} برای «{product}»"),
        None => format!("درخواست خرید تازه از {name}"),
    }
}

impl Entity for Request {
    const TYPE: &'static str = "shop_request";
    const LABEL: &'static str = "درخواست خرید";
    const LABEL_PLURAL: &'static str = "درخواست‌های خرید";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "message", "page", "product"];
    /// The same as a lead.
    const RETENTION_DAYS: Option<u32> = Some(730);
    /// Name, phone and message are personal: masked (K6).
    const AUDIT_VALUES: &'static [&'static str] = &["status", "product", "page"];

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let product: Option<String> = match data["product"].as_str() {
            Some(id) => sqlx::query_scalar::<_, Option<String>>(
                "SELECT json_extract(data, '$.name') FROM shop_shop_product WHERE id = ?",
            )
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .flatten(),
            None => None,
        };
        let name = data["name"].as_str().unwrap_or("");
        notify::owner(tx, ctx, &owner_text(name, product.as_deref())).await?;
        Ok(())
    }
}
