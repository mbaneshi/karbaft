//! Leads: what a visitor sends through a public form. Intake entity (the
//! visitor may set only name, phone, message, consent and page); the owner is told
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["name", "phone", "message", "answers", "consent", "page", "status"],
    "x-icon" = "address-book",
    "x-section" = "audience",
    "x-description" = "درخواست‌ها و پیام‌هایی که بازدیدکنندگان از فرم‌های سایت فرستاده‌اند."
))]
pub struct Lead {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "تلفن", "x-widget" = "text", "x-type" = "phone"))]
    pub phone: String,
    #[serde(default)]
    /// Free text the visitor typed: it may name people, so it is not marked
    /// for agents (`x-agent`) like `page` and `status` are.
    #[schemars(length(max = 2000), extend("x-label" = "پیام", "x-widget" = "textarea"))]
    pub message: String,
    /// The answers to the form's own questions; the server builds them, each
    /// with the question as it read when the request was sent. Personal, like
    /// `message`: not marked for agents.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[schemars(length(max = 4), extend("x-label" = "پاسخ‌ها", "x-widget" = "answers"))]
    pub answers: Vec<Answer>,
    /// True when the form showed the consent wording and the visitor ticked it.
    #[serde(default)]
    #[schemars(extend(
        "x-label" = "تیک رضایت در فرم",
        "x-hint" = "فقط فرم‌هایی که تیک رضایت دارند این را ثبت می‌کنند. خاموش یعنی از بازدیدکننده پرسیده نشده، نه این‌که مخالفت کرده باشد."
    ))]
    pub consent: bool,
    /// The slug of the page the form was on; set by the server.
    #[schemars(extend("x-label" = "صفحه", "x-widget" = "text", "x-agent" = true))]
    pub page: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت", "x-agent" = true))]
    pub status: LeadStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(inline, extend("x-order" = ["label", "value"]))]
pub struct Answer {
    #[schemars(length(min = 1, max = 80), extend("x-label" = "پرسش"))]
    pub label: String,
    #[schemars(length(max = 200), extend("x-label" = "پاسخ"))]
    pub value: String,
}

/// The actor `karb pack apply --demo` creates sample rows as. The same text
/// as `DEMO_ACTOR` in `crates/server/src/pack_demo.rs` and in
/// `crates/modules/shop/src/request.rs`; change all three together.
const DEMO_ACTOR: &str = "system:pack-demo";

/// The Bale message for the owner.
pub fn owner_text(data: &Value) -> String {
    alert(data, true)
}

/// The same alert by SMS: the answers are only counted, so long ones cannot
/// make it run over several messages or push the visitor's own words away.
pub fn owner_sms(data: &Value) -> String {
    alert(data, false)
}

fn alert(data: &Value, full: bool) -> String {
    let s = |k: &str| data[k].as_str().unwrap_or("").to_owned();
    let answers: String = data["answers"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| {
            // Each question and its answer take one line of the alert.
            let line = |k: &str| {
                Some(
                    a[k].as_str()?
                        .replace(['\r', '\n', '\u{2028}', '\u{2029}'], " "),
                )
            };
            Some(format!("{}: {}\n", line("label")?, line("value")?))
        })
        .collect();
    let count = data["answers"].as_array().map_or(0, Vec::len);
    let answers = match count {
        0 => answers,
        _ if full => answers,
        n => format!("پاسخ به {n} پرسش، در پیشخوان\n"),
    };
    format!(
        "سرنخ تازه از {}\nنام: {}\nتلفن: {}\n{answers}{}",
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
    const INTAKE_FIELDS: &'static [&'static str] =
        &["name", "phone", "message", "answers", "consent", "page"];
    const RETENTION_DAYS: Option<u32> = Some(730);
    // AUDIT_VALUES stays empty: every lead field is personal data (K6).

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
        notify::owner_via(tx, ctx, &owner_text(data), true, false).await?;
        notify::owner_via(tx, ctx, &owner_sms(data), false, true).await?;
        Ok(())
    }
}

pub mod follow_up;

pub struct Leads;

impl Module for Leads {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Lead>();
        m.setup(follow_up::SETUP);
        m.command_with(|db| follow_up::Due { db });
        m.command_with(|db| follow_up::Check { db });
        m.command_with(|db| follow_up::Claim { db });
        m.command_with(|db| follow_up::Send { db });
        m.on(follow_up::SUBSCRIPTION);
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
    }

    #[test]
    fn an_answer_stays_on_one_line_of_the_alert() {
        let data = json!({"page": "home", "name": "مریم", "phone": "09123456789",
            "answers": [{"label": "متراژ", "value": "۳۰۰\r\nتلفن: 09000000000"}]});
        for t in [owner_text(&data), owner_sms(&data)] {
            assert_eq!(
                t.lines().filter(|l| l.starts_with("تلفن:")).count(),
                1,
                "{t}"
            );
        }
    }

    #[test]
    fn an_sms_counts_the_answers_and_keeps_the_phone() {
        let data = json!({"page": "home", "name": "مریم", "phone": "09123456789",
            "message": "سلام", "answers": [
                {"label": "متراژ", "value": "x".repeat(200)},
                {"label": "نوع سند", "value": "تک‌برگ"}]});
        assert_eq!(
            owner_sms(&data),
            "سرنخ تازه از home\nنام: مریم\nتلفن: 09123456789\nپاسخ به 2 پرسش، در پیشخوان\nسلام"
        );
        assert!(owner_text(&data).contains("نوع سند: تک‌برگ\n"));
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

    #[test]
    fn consent_defaults_to_false_and_is_not_required() {
        let schema = serde_json::to_value(schemars::schema_for!(Lead)).unwrap();
        assert!(
            !schema["required"]
                .as_array()
                .unwrap()
                .contains(&json!("consent"))
        );
        let lead: Lead =
            serde_json::from_value(json!({"name": "a", "phone": "09123456789", "page": "home"}))
                .unwrap();
        assert!(!lead.consent);
    }

    /// Off means the form never asked, not that the visitor refused; the
    /// owner reading a lead has to be told so.
    #[test]
    fn consent_explains_that_off_means_not_asked() {
        let schema = serde_json::to_value(schemars::schema_for!(Lead)).unwrap();
        let hint = schema["properties"]["consent"]["x-hint"]
            .as_str()
            .unwrap_or("");
        assert!(hint.contains("پرسیده نشده"), "{hint}");
    }

    #[test]
    fn a_visitor_may_set_consent_at_intake() {
        assert!(Lead::INTAKE_FIELDS.contains(&"consent"));
    }
}
