//! The one record: what was asked, what was answered and the staff's notes.
//! One row, so one erase and one purge remove everything. It holds personal
//! data: the event log keeps the state only.

use karb_core::sdk::Entity;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Days a ticket is kept, counted from the day it was opened.
pub const RETENTION_DAYS: u32 = 730;
/// The most replies, and the most notes, one ticket holds.
pub const LINES_MAX: usize = 100;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["باز", "پاسخ داده شد", "منتظر مشتری", "حل شد"]))]
pub enum State {
    #[default]
    Open,
    Answered,
    Waiting,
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
    #[schemars(extend("x-label" = "زمان", "x-widget" = "text"))]
    pub at: String,
    #[schemars(extend("x-label" = "از"))]
    pub by: By,
    #[schemars(length(min = 1, max = 4000), extend("x-label" = "متن", "x-widget" = "textarea"))]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(inline)]
pub struct Note {
    #[schemars(extend("x-label" = "زمان", "x-widget" = "text"))]
    pub at: String,
    #[schemars(length(min = 1, max = 4000), extend("x-label" = "متن", "x-widget" = "textarea"))]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["subject", "body", "picture", "state", "assignee", "replies", "notes"],
    "x-icon" = "envelope",
    "x-section" = "audience",
    "x-description" = "درخواست‌هایی که باید پاسخ بگیرند، با گفتگو و یادداشت همکاران."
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
    #[schemars(extend("x-label" = "وضعیت"))]
    pub state: State,
    /// A name, as typed; empty when nobody in particular answers it.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "با چه کسی", "x-widget" = "text"))]
    pub assignee: String,
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "پاسخ‌ها"))]
    pub replies: Vec<Reply>,
    /// Staff only. What a customer is shown is built by naming fields, and
    /// this one is never named.
    #[serde(default)]
    #[schemars(length(max = 100), extend("x-label" = "یادداشت همکاران"))]
    pub notes: Vec<Note>,
}

impl Entity for Ticket {
    const TYPE: &'static str = "ticket";
    const LABEL: &'static str = "تیکت";
    const LABEL_PLURAL: &'static str = "تیکت‌ها";
    const TITLE_FIELD: &'static str = "subject";
    const RETENTION_DAYS: Option<u32> = Some(RETENTION_DAYS);
    const AUDIT_VALUES: &'static [&'static str] = &["state"];
}
