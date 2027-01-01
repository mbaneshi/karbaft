//! Toolshed: tools lent to neighbours. A trial of what a plain business module can do
//! through `karb_core::sdk` alone.

mod give_back;
mod reads;

use karb_core::sdk::{
    Ctx, Entity, Lane, Module, ModuleBuilder, Once, PageFuture, PageInput, PublicPage, Read,
    RecordHook, Value, anyhow, json,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DAY: &[&str] = &["title"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["title", "note"], "x-section" = "audience", "x-icon" = "folder",
    "x-description" = "ابزارهایی که به همسایه‌ها امانت می‌دهیم."))]
pub struct Tool {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "ابزار", "x-widget" = "text"))]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "توضیح", "x-widget" = "textarea"))]
    pub note: String,
}

impl Entity for Tool {
    const TYPE: &'static str = "tool";
    const LABEL: &'static str = "ابزار";
    const LABEL_PLURAL: &'static str = "ابزارها";
    const TITLE_FIELD: &'static str = "title";
    const AUDIT_VALUES: &'static [&'static str] = DAY;
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["tool", "who", "phone", "from", "until", "returned_on"], "x-section" = "audience",
    "x-icon" = "folder", "x-description" = "چه ابزاری دست چه کسی است."))]
pub struct Loan {
    #[schemars(extend("x-label" = "ابزار", "x-ref" = "tool"))]
    pub tool: String,
    #[schemars(length(min = 1, max = 120), extend("x-label" = "گیرنده", "x-widget" = "text"))]
    pub who: String,
    #[schemars(extend("x-label" = "شماره", "x-type" = "phone"))]
    pub phone: Option<String>,
    #[schemars(extend("x-label" = "از", "x-widget" = "date"))]
    pub from: String,
    #[schemars(extend("x-label" = "تا", "x-widget" = "date"))]
    pub until: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "پس داده در", "x-widget" = "date"))]
    pub returned_on: String,
}

/// 09:00 UTC on the day the tool is due back.
fn due_at(until: &str) -> anyhow::Result<chrono::DateTime<chrono::Utc>> {
    let day = chrono::NaiveDate::parse_from_str(until, "%Y-%m-%d")?;
    let at = day
        .and_hms_opt(9, 0, 0)
        .ok_or_else(|| anyhow::anyhow!("no such time"))?;
    Ok(at.and_utc())
}

impl Entity for Loan {
    const TYPE: &'static str = "loan";
    const LABEL: &'static str = "امانت";
    const LABEL_PLURAL: &'static str = "امانت‌ها";
    const TITLE_FIELD: &'static str = "who";
    const RETENTION_DAYS: Option<u32> = Some(365);

    async fn created(
        hook: &mut RecordHook<'_>,
        _ctx: &Ctx,
        id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        let until = data["until"].as_str().unwrap_or_default();
        hook.at(Once {
            key: &format!("due:{id}"),
            command: "loan.remind",
            input: &json!({ "id": id }),
            perms: &["loan:system"],
            at: due_at(until)?,
            lane: Lane::Default,
            attempts: 3,
        })
        .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend("x-order" = ["name", "phone", "what"], "x-section" = "audience", "x-icon" = "folder",
    "x-description" = "درخواست‌هایی که بازدیدکنندگان می‌فرستند."))]
pub struct ToolRequest {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "نام", "x-widget" = "text"))]
    pub name: String,
    #[schemars(extend("x-label" = "شماره", "x-type" = "phone"))]
    pub phone: String,
    #[schemars(length(min = 1, max = 300), extend("x-label" = "چه ابزاری", "x-widget" = "textarea"))]
    pub what: String,
}

impl Entity for ToolRequest {
    const TYPE: &'static str = "tool_request";
    const LABEL: &'static str = "درخواست";
    const LABEL_PLURAL: &'static str = "درخواست‌های امانت";
    const TITLE_FIELD: &'static str = "name";
    const INTAKE_FIELDS: &'static [&'static str] = &["name", "phone", "what"];
    const RETENTION_DAYS: Option<u32> = Some(90);
}

fn form_page(read: &mut Read, _input: PageInput) -> PageFuture<'_> {
    Box::pin(async move {
        let _ = read;
        Ok(json!({}))
    })
}

pub struct Toolshed;

impl Module for Toolshed {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Tool>();
        m.entity::<Loan>();
        m.entity::<ToolRequest>();
        m.command_with(|db| give_back::GiveBack { db });
        m.command_with(|db| give_back::Remind { db });
        reads::register(m);
        m.address(PublicPage {
            path: "/toolshed",
            load: form_page,
            template: "toolshed/form.html",
            intake: Some("tool_request"),
        });
        m.templates(&[("toolshed/form.html", include_str!("../templates/form.html"))]);
    }
}
