//! The rules that make tasks (#807). Two, each off until the owner switches it
//! on: a new request becomes "call them", and tomorrow's bookings become one
//! "confirm them" task. It asks the other modules by name (`asks` in the
//! manifest): one that is off or not in this build answers `None`, and its
//! rule rests. It writes only what `work.ensure` and `work.close` write, under
//! their names, so it is safe to run again.

use crate::rules::{CloseInput, EnsureInput, RULE_PERMISSION, close, ensure};
use crate::{About, Kind, State, TaskRules};
use chrono::{Duration, NaiveDate};
use karb_core::sdk::anyhow::anyhow;
use karb_core::sdk::jalali::persian_digits;
use karb_core::sdk::{
    Autonomy, Command, CommandError, Ctx, Db, Find, JobDecl, Lane, Read, SettingsGroup, Value,
    async_trait, json, to_db,
};
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::HashMap;

const NEW_REQUEST: &str = "new_request";
const CONFIRM_BOOKINGS: &str = "confirm_bookings";
/// A request older than this gets no task, so switching the rule on does not
/// bring up every request ever left unanswered.
const RECENT_DAYS: i64 = 7;
const CALL: &str = "تماس با درخواست تازه";
const DRAFT_WAITS: &str = "تماس با درخواست تازه — پیش‌نویس پیام در صندوق منتظر است";

pub(crate) const JOB: JobDecl = JobDecl {
    name: "work.rules",
    command: "work.rules",
    every: std::time::Duration::from_secs(600),
    perms: &[RULE_PERMISSION],
    lane: Lane::Default,
};

/// `work.rules`.
pub(crate) struct RunRules {
    pub(crate) db: Db,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunRulesInput {}

/// The tasks a rule made that are still open, the oldest first.
async fn open(read: &mut Read, rule: &str) -> Result<Vec<Value>, CommandError> {
    let found = Find::all().eq("rule", rule).eq("state", "open");
    read.records().find("work_task", &found).await
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_default()
}

impl RunRules {
    async fn close(&self, ctx: &Ctx, key: &str, state: State) -> Result<u32, CommandError> {
        let input = CloseInput {
            key: key.to_owned(),
            state,
        };
        close(&self.db, ctx, input).await
    }

    /// Requests that were answered or are gone close their task; new ones get
    /// one, and it says when a drafted message waits for approval.
    async fn requests(
        &self,
        ctx: &Ctx,
        read: &mut Read,
        today: NaiveDate,
    ) -> Result<u32, CommandError> {
        let mut changed = 0;
        for task in open(read, NEW_REQUEST).await? {
            let id = text(&task["data"]["about_id"]);
            let Some(one) = read.ask("leads.one", json!({"id": id})).await? else {
                break;
            };
            let state = match &one["request"]["is_new"] {
                Value::Null => State::Dropped,
                Value::Bool(false) => State::Done,
                _ => continue,
            };
            changed += self.close(ctx, text(&task["data"]["key"]), state).await?;
        }
        let since = to_db(ctx.clock.now() - Duration::days(RECENT_DAYS));
        let Some(fresh) = read.ask("leads.new_since", json!({"since": since})).await? else {
            return Ok(changed);
        };
        // Only the requests whose task is missing or reads differently. A rule
        // makes a task after its request came, so these are all of theirs; one
        // that is missed here is left as it is by `ensure`.
        let made = Find::all()
            .eq("rule", NEW_REQUEST)
            .ge("created_at", since.as_str());
        let made: HashMap<String, Value> = (read.records().find("work_task", &made).await?)
            .into_iter()
            .map(|mut t| (text(&t["data"]["key"]).to_owned(), t["data"].take()))
            .collect();
        for request in fresh["requests"].as_array().into_iter().flatten() {
            let id = text(&request["id"]);
            let key = format!("request:{id}");
            let title = if request["drafted"] == true {
                DRAFT_WAITS
            } else {
                CALL
            };
            if made
                .get(&key)
                .is_some_and(|t| t["state"] != "open" || t["title"] == title)
            {
                continue;
            }
            let input = EnsureInput {
                rule: NEW_REQUEST.to_owned(),
                key,
                title: title.to_owned(),
                kind: Kind::Call,
                due: today.to_string(),
                about: About::Request,
                about_id: id.to_owned(),
            };
            changed += ensure(&self.db, ctx, input).await?;
        }
        Ok(changed)
    }

    /// One task a day for tomorrow's unconfirmed bookings; past days' tasks
    /// and a day with none left are closed.
    async fn bookings(
        &self,
        ctx: &Ctx,
        read: &mut Read,
        today: NaiveDate,
    ) -> Result<u32, CommandError> {
        let tomorrow = today.succ_opt().unwrap_or(today).to_string();
        let asked = json!({"day": tomorrow});
        let Some(day) = read.ask("appointments.unconfirmed", asked).await? else {
            return Ok(0);
        };
        let waiting = day["day"]["bookings"].as_i64().unwrap_or(0);
        let mut changed = 0;
        for task in open(read, CONFIRM_BOOKINGS).await? {
            let day = text(&task["data"]["about_id"]);
            // A day that has come is past confirming.
            if day < tomorrow.as_str() || (day == tomorrow && waiting == 0) {
                let state = if day == tomorrow {
                    State::Done
                } else {
                    State::Dropped
                };
                changed += self.close(ctx, &format!("bookings:{day}"), state).await?;
            }
        }
        if waiting > 0 {
            let input = EnsureInput {
                rule: CONFIRM_BOOKINGS.to_owned(),
                key: format!("bookings:{tomorrow}"),
                title: format!("تأیید {} نوبت فردا", persian_digits(&waiting.to_string())),
                kind: Kind::Call,
                due: today.to_string(),
                about: About::Bookings,
                about_id: tomorrow,
            };
            changed += ensure(&self.db, ctx, input).await?;
        }
        Ok(changed)
    }
}

#[async_trait]
impl Command for RunRules {
    const NAME: &'static str = "work.rules";
    const DESCRIPTION: &'static str =
        "Makes and closes the tasks of the rules the owner has switched on.";
    const PERMISSION: &'static str = RULE_PERMISSION;
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RunRulesInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: RunRulesInput) -> Result<Value, CommandError> {
        // One snapshot for the whole pass; each task is written on its own.
        let mut read = self.db.read().await?;
        // A stored value that does not read fails the run: it is not "off".
        let rules: TaskRules = read.settings().await.map_err(|e| {
            CommandError::Other(anyhow!("settings group {}: {e}", TaskRules::GROUP))
        })?;
        let mut changed = 0;
        if rules.new_request || rules.confirm_bookings {
            let zone = read.site().await?.zone()?;
            let today = ctx.clock.now().with_timezone(&zone).date_naive();
            if rules.new_request {
                changed += self.requests(ctx, &mut read, today).await?;
            }
            if rules.confirm_bookings {
                changed += self.bookings(ctx, &mut read, today).await?;
            }
        }
        Ok(json!({ "changed": changed }))
    }
}
