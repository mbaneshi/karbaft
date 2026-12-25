//! `fleet_site_work`: how much work a site took. Each row is one sitting:
//! which site, which day, how many minutes, and whether the site went live
//! with it. The summary splits a site's minutes at its first live day: what
//! came before is the making, what came after is the care. A site nobody
//! wrote anything about is not in it, and an average of no sites is `null`,
//! never zero.

use crate::real_day;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Entity, Value, anyhow, async_trait, sqlx,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A day has no more minutes than this.
const MAX_MINUTES: u32 = 1440;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["راه‌اندازی", "متن‌ها", "ظاهر", "عکس‌ها", "رفع ایراد", "گفت‌وگو با مشتری", "کار دیگر"]))]
pub enum WorkKind {
    Setup,
    Texts,
    Look,
    Pictures,
    Fixes,
    Client,
    #[default]
    Other,
}

/// A person's hour costs what an assistant's does not, so they are counted
/// apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[schemars(inline, extend("x-labels" = ["آدم", "دستیار هوشمند"]))]
pub enum DoneBy {
    #[default]
    Person,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(extend(
    "x-order" = ["site", "day", "minutes", "kind", "done_by", "live", "note"],
    "x-icon" = "clock",
    "x-section" = "audience",
    "x-description" = "هر بار کار روی سایت یک مشتری: کدام سایت، چه روزی و چند دقیقه."
))]
pub struct SiteWork {
    #[schemars(
        regex(pattern = "^[a-z0-9][a-z0-9.-]{0,99}$"),
        extend("x-label" = "نام سایت", "x-widget" = "text", "x-hint" = "همان شناسهٔ karb-ctl، با حروف کوچک انگلیسی")
    )]
    pub site: String,
    #[schemars(
        regex(pattern = r"^\d{4}-\d{2}-\d{2}$"),
        extend("x-label" = "روز", "x-widget" = "date")
    )]
    pub day: String,
    #[schemars(range(min = 1, max = 1440), extend("x-label" = "دقیقه", "x-hint" = "زمان کار، نه زمان انتظار"))]
    pub minutes: u32,
    #[serde(default)]
    #[schemars(extend("x-label" = "نوع کار"))]
    pub kind: WorkKind,
    #[serde(default)]
    #[schemars(extend("x-label" = "با چه کسی"))]
    pub done_by: DoneBy,
    #[serde(default)]
    #[schemars(extend("x-label" = "سایت با این کار راه افتاد"))]
    pub live: bool,
    #[serde(default)]
    #[schemars(length(max = 500), extend("x-label" = "یادداشت", "x-widget" = "textarea", "x-hint" = "بدون نام و شمارهٔ کسی"))]
    pub note: String,
}

impl Entity for SiteWork {
    const TYPE: &'static str = "fleet_site_work";
    const LABEL: &'static str = "کار روی سایت";
    const LABEL_PLURAL: &'static str = "کارهای روی سایت‌ها";
    const TITLE_FIELD: &'static str = "site";
    /// Not the note: a person may still write a name there.
    const AUDIT_VALUES: &'static [&'static str] =
        &["site", "day", "minutes", "kind", "done_by", "live"];

    fn check(data: &Value) -> Vec<(String, String)> {
        match data["day"].as_str() {
            Some(day) if !real_day(day) => vec![("/day".to_owned(), "date".to_owned())],
            _ => Vec::new(),
        }
    }
}

/// One site's sums.
#[derive(Debug, Default, PartialEq, Serialize, JsonSchema)]
pub struct SiteEffort {
    pub site: String,
    pub first_day: String,
    /// The first day a row says the site went live; none = not yet.
    pub live_on: Option<String>,
    /// From the first day to the live day, both counted.
    pub days: Option<i64>,
    /// Minutes up to and on the live day.
    pub making_person: u32,
    pub making_assistant: u32,
    /// Minutes after it.
    pub care_person: u32,
    pub care_assistant: u32,
}

#[derive(Debug, PartialEq, Serialize, JsonSchema)]
pub struct WorkSummary {
    pub sites: Vec<SiteEffort>,
    /// How many of them are live: what the two middles stand on.
    pub live: usize,
    /// The middle live site's own minutes of a person, and its days.
    pub middle_person_minutes: Option<i64>,
    pub middle_days: Option<i64>,
}

/// The median; of an even count, halfway between the two in the middle.
fn middle(mut all: Vec<i64>) -> Option<i64> {
    all.sort_unstable();
    let low = all.get(all.len().checked_sub(1)? / 2)?;
    Some((low + all[all.len() / 2]) / 2)
}

fn days_between(first: &str, last: &str) -> Option<i64> {
    let day = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    Some((day(last)? - day(first)?).num_days() + 1)
}

fn summarise(rows: Vec<SiteWork>) -> WorkSummary {
    let mut by_site: BTreeMap<String, Vec<SiteWork>> = BTreeMap::new();
    for row in rows {
        by_site.entry(row.site.clone()).or_default().push(row);
    }
    let sites: Vec<SiteEffort> = by_site
        .into_iter()
        .map(|(site, rows)| {
            let first_day = rows.iter().map(|r| &r.day).min().cloned();
            let first_day = first_day.unwrap_or_default();
            let live_on = rows.iter().filter(|r| r.live).map(|r| &r.day).min();
            let live_on = live_on.cloned();
            let mut out = SiteEffort {
                site,
                days: live_on.as_deref().and_then(|l| days_between(&first_day, l)),
                ..SiteEffort::default()
            };
            for r in &rows {
                let care = live_on.as_deref().is_some_and(|l| r.day.as_str() > l);
                let sum = match (care, r.done_by) {
                    (false, DoneBy::Person) => &mut out.making_person,
                    (false, DoneBy::Assistant) => &mut out.making_assistant,
                    (true, DoneBy::Person) => &mut out.care_person,
                    (true, DoneBy::Assistant) => &mut out.care_assistant,
                };
                *sum = sum.saturating_add(r.minutes.min(MAX_MINUTES));
            }
            out.first_day = first_day;
            out.live_on = live_on;
            out
        })
        .collect();
    let live: Vec<&SiteEffort> = sites.iter().filter(|s| s.live_on.is_some()).collect();
    WorkSummary {
        live: live.len(),
        middle_person_minutes: middle(live.iter().map(|s| s.making_person.into()).collect()),
        middle_days: middle(live.iter().filter_map(|s| s.days).collect()),
        sites,
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SummaryInput {}

/// `fleet.site.work_summary`.
pub struct Summary {
    pub(crate) db: Db,
}

#[async_trait]
impl Command for Summary {
    const NAME: &'static str = "fleet.site.work_summary";
    const DESCRIPTION: &'static str = "How much work each site took: minutes of people and of assistants before and after it went live, the days from the first work to live, and the middle live site. Changes nothing.";
    const PERMISSION: &'static str = "fleet_site_work:read";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = SummaryInput;
    type Output = WorkSummary;

    async fn execute(&self, _: &Ctx, _: SummaryInput) -> Result<WorkSummary, CommandError> {
        let mut read = self.db.read().await?;
        let rows: Vec<(String,)> = sqlx::query_as("SELECT data FROM fleet_fleet_site_work")
            .fetch_all(read.conn())
            .await
            .map_err(anyhow::Error::from)?;
        let rows = rows
            .iter()
            .map(|(d,)| serde_json::from_str(d))
            .collect::<Result<Vec<SiteWork>, _>>()
            .map_err(anyhow::Error::from)?;
        Ok(summarise(rows))
    }
}
