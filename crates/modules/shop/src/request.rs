//! Purchase requests: a visitor asks to buy through a public form. Intake
//! entity (the visitor may set only name, phone, message, page and
//! product); the owner is told inside the create transaction.
//!
//! A request is personal data: kept until the owner removes it, or for the
//! period the shop's settings give (`blank_after_days`), its name, phone and
//! message never logged, and none of them in the owner's alert beyond the
//! name.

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

/// The actor `karb pack apply --demo` creates sample rows as. The same text
/// as `DEMO_ACTOR` in `crates/server/src/pack_demo.rs` and in
/// `crates/modules/leads/src/lib.rs`; change all three together.
const DEMO_ACTOR: &str = "system:pack-demo";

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
    /// The shortest period the shop's settings take: the condition below
    /// holds the period itself.
    const RETENTION_DAYS: Option<u32> = Some(30);
    /// Older than the shop's `blank_after_days`; with none set the whole
    /// condition is NULL and the sweep takes no request. `?1` is the sweep's
    /// cutoff, thirty days before now.
    const RETENTION_WHERE: Option<&'static str> = Some(
        "t.created_at < strftime('%Y-%m-%dT%H:%M:%fZ', ?1, '+30 days', '-' || (
            SELECT json_extract(data, '$.blank_after_days') FROM shop_shop_settings
            WHERE json_extract(data, '$.key') = 'site') || ' days')",
    );
    /// Name, phone and message are personal: masked (K6).
    const AUDIT_VALUES: &'static [&'static str] = &["status", "product", "page"];

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        // Sample rows from a pack's demo file raise no owner notice.
        if ctx.actor.sub == DEMO_ACTOR {
            return Ok(());
        }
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

#[cfg(test)]
mod tests {
    use crate::Shop;
    use karb_core::sdk::testkit::TestSite;
    use karb_core::sdk::{Actor, json};

    /// `karb pack apply --demo` creates its sample rows as this actor: the
    /// row is made, the owner is not told. The same create by a plain system
    /// actor does tell the owner.
    #[tokio::test]
    async fn a_sample_request_from_a_demo_file_raises_no_owner_notice() {
        let s = TestSite::new(vec![Box::new(Shop)]).await;
        s.link_owner_chat("chat-1").await;
        let input = json!({"data": {"name": "لیلا نمونه", "phone": "09700000163"}});
        let system = Actor::job(&["shop_request:write"]);
        let demo = Actor {
            sub: "system:pack-demo".to_owned(),
            ..system.clone()
        };
        let out = s
            .run_as(&demo, "shop_request.create", input.clone())
            .await
            .unwrap();
        let id = out["id"].as_str().unwrap();
        assert!(s.get("shop_request", id).await.is_some());
        assert!(s.outbox().await.is_empty(), "a sample row told the owner");

        s.run_as(&system, "shop_request.create", input)
            .await
            .unwrap();
        assert_eq!(s.outbox().await.len(), 1);
    }
}
