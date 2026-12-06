//! Leads: what a visitor sends through a public form. Intake entity (the
//! visitor may set only name, phone, message and page); the owner is told
//! through the platform Bale bot inside the create transaction.
//!
//! A lead is personal data: kept for `RETENTION_DAYS`, readable only with
//! `lead:read`, and never logged.

use ground_core::ctx::Ctx;
use ground_core::entity::Entity;
use ground_core::module::{Module, ModuleBuilder};
use ground_core::notify;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::SqliteConnection;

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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Lead {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "تلفن", "x-widget" = "text"))]
    pub phone: String,
    #[serde(default)]
    #[schemars(length(max = 2000), extend("x-label" = "پیام", "x-widget" = "text"))]
    pub message: String,
    /// The slug of the page the form was on; set by the server.
    #[schemars(extend("x-label" = "صفحه", "x-widget" = "text"))]
    pub page: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub status: LeadStatus,
}

/// `^09\d{9}$`: the form normalises the phone before intake.
fn is_normal_mobile(s: &str) -> bool {
    s.len() == 11 && s.starts_with("09") && s.bytes().all(|b| b.is_ascii_digit())
}

/// The Bale message for the owner.
pub fn owner_text(data: &Value) -> String {
    let s = |k: &str| data[k].as_str().unwrap_or("").to_owned();
    format!(
        "سرنخ تازه از {}\nنام: {}\nتلفن: {}\n{}",
        s("page"),
        s("name"),
        s("phone"),
        s("message")
    )
}

impl Entity for Lead {
    const TYPE: &'static str = "lead";
    const LABEL: &'static str = "سرنخ";
    const LABEL_PLURAL: &'static str = "سرنخ‌ها";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "message", "page"];
    const RETENTION_DAYS: Option<u32> = Some(730);

    async fn on_created(
        tx: &mut SqliteConnection,
        ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        notify::owner(tx, ctx, &owner_text(data)).await?;
        Ok(())
    }

    fn check(data: &Value) -> Vec<(String, String)> {
        if is_normal_mobile(data["phone"].as_str().unwrap_or("")) {
            vec![]
        } else {
            vec![("/phone".to_owned(), "phone".to_owned())]
        }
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
    use serde_json::json;

    #[test]
    fn phone_must_be_normalised() {
        for ok in ["09123456789", "09000000000"] {
            assert!(Lead::check(&json!({"phone": ok})).is_empty(), "{ok}");
        }
        for bad in [
            "9123456789",
            "+989123456789",
            "0912345678",
            "091234567890",
            "۰۹۱۲۳۴۵۶۷۸۹",
            "",
        ] {
            assert_eq!(
                Lead::check(&json!({"phone": bad})),
                vec![("/phone".to_owned(), "phone".to_owned())],
                "{bad}"
            );
        }
    }

    #[test]
    fn owner_text_layout() {
        let t = owner_text(
            &json!({"page": "home", "name": "مریم", "phone": "09123456789", "message": "سلام"}),
        );
        assert_eq!(t, "سرنخ تازه از home\nنام: مریم\nتلفن: 09123456789\nسلام");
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
