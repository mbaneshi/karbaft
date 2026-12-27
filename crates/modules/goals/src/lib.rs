//! Goals: what the owner wants, as data. A goal names one entry of the
//! catalogue (in code), a number the entry's measure is read with, a target
//! and a period. The number is read and kept by the server's goals job; the
//! job may also start the entry's one step for the cases at risk.
//!
//! A goal holds no personal data: an entry name, numbers and the owner's own
//! title. Built only on `karb_core::sdk`. Only a person creates or changes a
//! goal: the generated writes are `Ask`, and the record does not opt in to
//! assistant proposals.

pub mod catalogue;
pub mod reading;

/// The engine role the stop switches name for goals: "stop all agents", or
/// this role paused, stops every step a goal would start. Counting goes on.
pub const ROLE: &str = "goals";

use karb_core::sdk::{
    CommandError, Ctx, Entity, FieldErrors, Module, ModuleBuilder, SqliteConnection, Value, anyhow,
    sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["دست‌کم", "حداکثر"]))]
pub enum Direction {
    #[default]
    AtLeast,
    AtMost,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["ماه", "هفته"]))]
pub enum Period {
    /// A Jalali month in the site's time zone.
    #[default]
    Month,
    /// Saturday to Friday in the site's time zone.
    Week,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend(
    "x-order" = ["title", "measure", "param", "target", "direction", "period", "act_before", "on"],
    "x-icon" = "target",
    "x-description" = "آنچه می‌خواهید به آن برسید، با عددی که هر روز خوانده می‌شود."
))]
pub struct Goal {
    #[schemars(length(min = 1, max = 120), extend("x-label" = "عنوان", "x-widget" = "text"))]
    pub title: String,
    /// The catalogue entry, by name.
    #[schemars(length(min = 1, max = 64), extend("x-label" = "سنجه", "x-widget" = "text"))]
    pub measure: String,
    /// The one number the measure needs; what it means is the catalogue
    /// entry's own word (`Entry::param_word`).
    #[serde(default = "one")]
    #[schemars(range(min = 1, max = 720), extend("x-label" = "پارامتر"))]
    pub param: u32,
    /// In percent.
    #[schemars(range(min = 1, max = 100), extend("x-label" = "هدف (درصد)"))]
    pub target: u32,
    #[serde(default)]
    #[schemars(extend("x-label" = "جهت"))]
    pub direction: Direction,
    #[serde(default)]
    #[schemars(extend("x-label" = "دوره"))]
    pub period: Period,
    /// How many hours before a case's deadline the goal starts its step.
    #[serde(default = "one")]
    #[schemars(range(min = 1, max = 720), extend("x-label" = "ساعت پیش از مهلت"))]
    pub act_before: u32,
    /// Counted, and acting, only while on.
    #[serde(default)]
    #[schemars(extend("x-label" = "روشن"))]
    pub on: bool,
}

fn one() -> u32 {
    1
}

/// One reading a day per goal and period: the period's numbers as they
/// stood, and `day = 'final'` once the period is settled. No personal data.
pub const SETUP: &str = "
    CREATE TABLE IF NOT EXISTS goals_reading (
        goal TEXT NOT NULL,
        period TEXT NOT NULL,
        day TEXT NOT NULL,
        hit INTEGER NOT NULL,
        miss INTEGER NOT NULL,
        open INTEGER NOT NULL,
        PRIMARY KEY (goal, period, day)
    );";

/// A goal must name an entry of the catalogue.
fn check(data: &Value) -> anyhow::Result<()> {
    let measure = data.get("measure").and_then(Value::as_str).unwrap_or("");
    if catalogue::find(measure).is_none() {
        let mut errors = FieldErrors::default();
        errors.insert(
            "/data/measure".to_owned(),
            "unknown_measure".to_owned(),
            "این سنجه در فهرست سنجه‌ها نیست".to_owned(),
        );
        return Err(anyhow::Error::new(CommandError::Invalid(errors)));
    }
    Ok(())
}

impl Entity for Goal {
    const TYPE: &'static str = "goal";
    const LABEL: &'static str = "هدف";
    const LABEL_PLURAL: &'static str = "هدف‌ها";
    const TITLE_FIELD: &'static str = "title";

    async fn on_created(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        check(data)
    }

    async fn on_updated(
        _tx: &mut SqliteConnection,
        _ctx: &Ctx,
        _id: &str,
        data: &Value,
    ) -> anyhow::Result<()> {
        check(data)
    }

    /// Its readings go with it.
    async fn on_deleted(tx: &mut SqliteConnection, _ctx: &Ctx, id: &str) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM goals_reading WHERE goal = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        Ok(())
    }
}

pub struct Goals;

impl Module for Goals {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Goal>();
        m.setup(SETUP);
        m.command_with(|db| reading::Record { db });
        m.command_with(|db| reading::Settled { db });
    }
}
