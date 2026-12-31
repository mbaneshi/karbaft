//! The one record: what was asked and what was answered. One row, so one erase
//! and one purge remove everything. It holds personal data: the event log
//! keeps the status only. Staff notes are not in it: they need a record of
//! their own, with its own right (`docs/architecture/tickets.md`).

use karb_core::sdk::Entity;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Days a ticket is kept, counted from the day it was opened.
pub const RETENTION_DAYS: u32 = 730;
/// The most replies one ticket holds.
pub const REPLIES_MAX: usize = 100;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["منتظر ما", "پاسخ دادیم", "منتظر مشتری", "حل شد"]))]
pub enum State {
    #[default]
    Open,
    Answered,
    Asked,
    Resolved,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["همکار", "مشتری"]))]
pub enum By {
    Staff,
    Customer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(inline)]
pub struct Reply {
    #[schemars(extend("x-label" = "زمان", "x-widget" = "datetime", "readOnly" = true))]
    pub at: String,
    #[schemars(extend("x-label" = "از", "readOnly" = true))]
    pub by: By,
    #[schemars(length(min = 1, max = 4000), extend("x-label" = "متن", "x-widget" = "textarea", "readOnly" = true))]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["status", "subject", "body", "picture", "assignee", "replies"],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "درخواست‌هایی که باید پاسخ بگیرند، با گفتگوی هر کدام."
))]
pub struct Ticket {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "موضوع", "x-widget" = "text"))]
    pub subject: String,
    #[schemars(length(min = 1, max = 4000), extend("x-label" = "شرح", "x-widget" = "textarea"))]
    pub body: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(extend("x-label" = "عکس", "x-widget" = "image"))]
    pub picture: Option<String>,
    #[serde(default)]
    // Read-only on the form: it moves by the commands, and the list shows it.
    #[schemars(extend("x-label" = "وضعیت", "readOnly" = true))]
    pub status: State,
    /// A name, as typed; empty when nobody in particular answers it.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "با چه کسی", "x-widget" = "text"))]
    pub assignee: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "پاسخ‌ها"))]
    pub replies: Vec<Reply>,
    /// The signed-in customer it belongs to (`end_user.id`), so their tickets
    /// can be found. Nothing fills it yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 64), extend("x-label" = "شناسهٔ مشتری", "x-hidden" = true))]
    pub subject_id: Option<String>,
}

impl Entity for Ticket {
    const TYPE: &'static str = "ticket";
    const LABEL: &'static str = "تیکت";
    const LABEL_PLURAL: &'static str = "تیکت‌ها";
    const TITLE_FIELD: &'static str = "subject";
    const RETENTION_DAYS: Option<u32> = Some(RETENTION_DAYS);
    const AUDIT_VALUES: &'static [&'static str] = &["status"];
}
