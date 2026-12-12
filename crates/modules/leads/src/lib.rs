//! Leads: what a visitor sends through a public form. Intake entity (the
//! visitor may set only name, phone, message, page and the channel they
//! want to be reached on); the owner is told
//! through the platform Bale bot inside the create transaction.
//!
//! A lead is personal data: kept for `RETENTION_DAYS`, readable only with
//! `lead:read`, and never logged.

use karb_core::sdk::{Ctx, Entity, Module, ModuleBuilder, SqliteConnection, Value, anyhow, notify};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["جدید", "تماس گرفته شد", "موفق", "ناموفق"]))]
pub enum LeadStatus {
    #[default]
    New,
    Contacted,
    Won,
    Lost,
}

/// How the visitor wants to be reached. The site only records the choice;
/// the owner replies on that channel themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["تماس تلفنی", "پیامک", "بله", "واتس‌اپ", "تلگرام"]))]
pub enum ContactChannel {
    Call,
    Sms,
    Bale,
    Whatsapp,
    Telegram,
}

impl ContactChannel {
    pub fn label(self) -> &'static str {
        match self {
            ContactChannel::Call => "تماس تلفنی",
            ContactChannel::Sms => "پیامک",
            ContactChannel::Bale => "بله",
            ContactChannel::Whatsapp => "واتس‌اپ",
            ContactChannel::Telegram => "تلگرام",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "phone", "channel", "message", "page", "status"],
    "x-icon" = "address-book",
    "x-section" = "audience",
    "x-description" = "درخواست‌ها و پیام‌هایی که بازدیدکنندگان از فرم‌های سایت فرستاده‌اند."
))]
pub struct Lead {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "تلفن", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "راه تماس دلخواه"))]
    pub channel: Option<ContactChannel>,
    #[serde(default)]
    #[schemars(length(max = 2000), extend("x-label" = "پیام", "x-widget" = "textarea"))]
    pub message: String,
    /// The slug of the page the form was on; set by the server.
    #[schemars(extend("x-label" = "صفحه", "x-widget" = "text"))]
    pub page: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub status: LeadStatus,
}

/// The Bale message for the owner.
pub fn owner_text(data: &Value) -> String {
    let s = |k: &str| data[k].as_str().unwrap_or("").to_owned();
    let channel = ContactChannel::deserialize(&data["channel"])
        .map(|c| format!("راه تماس: {}\n", c.label()))
        .unwrap_or_default();
    format!(
        "سرنخ تازه از {}\nنام: {}\nتلفن: {}\n{}{}",
        s("page"),
        s("name"),
        s("phone"),
        channel,
        s("message")
    )
}

impl Entity for Lead {
    const TYPE: &'static str = "lead";
    const LABEL: &'static str = "سرنخ";
    const LABEL_PLURAL: &'static str = "سرنخ‌ها";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "channel", "message", "page"];
    const RETENTION_DAYS: Option<u32> = Some(730);
    // AUDIT_VALUES stays empty: every lead field is personal data (K6).

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        notify::owner(tx, ctx, &owner_text(data)).await?;
        Ok(())
    }
}

pub struct Leads;

impl Module for Leads {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Lead>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use karb_core::sdk::json;

    #[test]
    fn owner_text_layout() {
        let t = owner_text(
            &json!({"page": "home", "name": "مریم", "phone": "09123456789", "message": "سلام"}),
        );
        assert_eq!(t, "سرنخ تازه از home\nنام: مریم\nتلفن: 09123456789\nسلام");
        let t = owner_text(&json!({"page": "dandanpezeshki", "name": "مریم",
            "phone": "09123456789", "channel": "whatsapp", "message": "سلام"}));
        assert_eq!(
            t,
            "سرنخ تازه از dandanpezeshki\nنام: مریم\nتلفن: 09123456789\nراه تماس: واتس‌اپ\nسلام"
        );
    }

    #[test]
    fn status_schema_has_labels_and_default() {
        let schema = serde_json::to_value(schemars::schema_for!(Lead)).unwrap();
        let status = &schema["properties"]["status"];
        assert_eq!(status["enum"], json!(["new", "contacted", "won", "lost"]));
        assert_eq!(
            status["x-labels"],
            json!(["جدید", "تماس گرفته شد", "موفق", "ناموفق"])
        );
        let required = schema["required"].as_array().unwrap();
        assert!(!required.contains(&json!("status")));
        assert!(!required.contains(&json!("message")));
        let lead: Lead =
            serde_json::from_value(json!({"name": "a", "phone": "09123456789", "page": "home"}))
                .unwrap();
        assert_eq!(lead.status, LeadStatus::New);
    }
}
