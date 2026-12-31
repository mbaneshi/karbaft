//! Tasks for a business: what to do, by when, who does it, and the one thing
//! it is about (a request, a booking). A task is made by hand (the record's own
//! `work_task.*` commands) or by a rule (`pass.rs`, the job `work.rules`); what
//! a rule needs of another module it asks by name.
//!
//! A task's text may name a person, so it is personal data: it is never written
//! to the event log, and it is kept for [`RETENTION_DAYS`].

mod owner;
mod pass;
mod rules;

use karb_core::sdk::{Entity, Module, ModuleBuilder, SettingsGroup};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub use rules::{Close, Ensure, RULE_PERMISSION};

/// As long as a lead: a task never outlives the request it is about by much.
const RETENTION_DAYS: u32 = 730;

/// Settings group `task_rules`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[schemars(extend("x-order" = ["new_request", "confirm_bookings"]))]
pub struct TaskRules {
    #[schemars(extend(
        "x-label" = "برای هر درخواست تازه، کار «تماس»",
        "x-widget" = "boolean",
        "x-hint" = "کار تا همان روز است و با پاسخ دادن به درخواست، خودش بسته می‌شود. درخواست‌های قدیمی‌تر از یک هفته کار نمی‌سازند."
    ))]
    pub new_request: bool,
    #[schemars(extend(
        "x-label" = "هر روز یک کار «تأیید نوبت‌های فردا»",
        "x-widget" = "boolean",
        "x-hint" = "یک کار برای همهٔ نوبت‌های فردا که هنوز تأیید نشده‌اند. روزی که چنین نوبتی نباشد، کاری ساخته نمی‌شود."
    ))]
    pub confirm_bookings: bool,
}

impl SettingsGroup for TaskRules {
    const GROUP: &'static str = "task_rules";
    const LABEL: &'static str = "قاعده‌های کار";
    const AUDIT_VALUES: &'static [&'static str] = &["new_request", "confirm_bookings"];
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["تماس", "آماده‌سازی", "ارسال", "مراجعه", "کار دیگر"]))]
pub enum Kind {
    Call,
    Prepare,
    Send,
    Visit,
    #[default]
    Other,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["باز", "انجام شد", "کنار گذاشته شد"]))]
pub enum State {
    #[default]
    Open,
    Done,
    Dropped,
}

/// What a task is about. A type and an id, never a copy of a name or a number.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["هیچ", "درخواست", "نوبت‌ها"]))]
pub enum About {
    #[default]
    Nothing,
    Request,
    Bookings,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["title", "kind", "due", "assignee", "state", "about"],
    "x-icon" = "list-checks",
    "x-description" = "کارهای امروز و پیش رو: چه کاری، تا چه روزی و با چه کسی."
))]
pub struct WorkTask {
    #[schemars(
        length(min = 1, max = 200),
        extend("x-label" = "کار", "x-widget" = "text")
    )]
    pub title: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع"))]
    pub kind: Kind,
    /// The site's local day, `YYYY-MM-DD`.
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "تا روز", "x-widget" = "date")
    )]
    pub due: String,
    /// A name, as typed; empty when nobody in particular does it. Not an
    /// account: the list is not filtered by person yet.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "با چه کسی", "x-widget" = "text"))]
    pub assignee: String,
    #[serde(default)]
    #[schemars(extend("x-label" = "وضعیت"))]
    pub state: State,
    #[serde(default)]
    #[schemars(extend("x-label" = "دربارهٔ"))]
    pub about: About,
    /// The request's id, or the day whose bookings are meant.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "شناسه", "x-widget" = "text", "x-hidden" = true))]
    pub about_id: String,
    /// The rule that made it; empty for a task made by hand.
    #[serde(default)]
    #[schemars(length(max = 40), extend("x-label" = "قاعده", "x-widget" = "text", "x-hidden" = true))]
    pub rule: String,
    /// One task per rule per thing: unique when not empty.
    #[serde(default)]
    #[schemars(length(max = 80), extend("x-label" = "کلید", "x-widget" = "text", "x-hidden" = true))]
    pub key: String,
}

impl Entity for WorkTask {
    const TYPE: &'static str = "work_task";
    const LABEL: &'static str = "کار";
    const LABEL_PLURAL: &'static str = "کارها";
    const TITLE_FIELD: &'static str = "title";
    const RETENTION_DAYS: Option<u32> = Some(RETENTION_DAYS);
    /// No title and no person: those may name somebody.
    const AUDIT_VALUES: &'static [&'static str] = &["kind", "due", "state", "about", "rule"];
}

/// The name `<table>_<field>_uq` makes a second use of a key a refusal that
/// names the field; `work_task_key` is the name it had before.
const SETUP: &str = "
    DROP INDEX IF EXISTS work_task_key;
    CREATE UNIQUE INDEX IF NOT EXISTS work_work_task_key_uq
        ON work_work_task (json_extract(data, '$.key'))
        WHERE json_extract(data, '$.key') != '';";

pub struct Work;

impl Module for Work {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.settings::<TaskRules>();
        m.waiting(|db| karb_core::sdk::Waits::counts(owner::Tasks { db }));
        m.wording(owner::WORDS);
        m.entity::<WorkTask>();
        m.command_with(|db| Ensure { db });
        m.command_with(|db| Close { db });
        m.command_with(|db| pass::RunRules { db });
        m.job(pass::JOB);
        m.setup(SETUP);
    }
}
