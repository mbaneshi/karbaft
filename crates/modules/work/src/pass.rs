//! The rules that make tasks (#807). Two, each off until the owner switches it
//! on: a new request becomes "call them", and tomorrow's bookings become one
//! "confirm them" task. It asks the other modules by name (`asks` in the
//! manifest): one that is off or not in this build answers `None`, and its
//! rule rests. It writes only what `work.ensure` and `work.close` write, under
//! their names, so it is safe to run again.
//!
//! A request or a task that can't be read or written is left out, counted and
//! named by its id in the log, and the others go on. When not one row of a
//! rule could be used, the other rule is done and then the job has failed.
//! The database's own error stops the round.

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

/// How one round goes.
#[derive(Default)]
struct Round {
    /// Tasks made, renamed or closed.
    changed: u32,
    /// Of the rule at work: the rows that could be used, and those left out.
    went: u32,
    left: u32,
    /// Those left out by the rules before it, and the rules of which none went.
    skipped: u32,
    failed: Vec<&'static str>,
}

impl Round {
    /// Notes how one row went. `id`: the request's, or the day of the bookings.
    fn row(
        &mut self,
        rule: &'static str,
        id: &str,
        went: Result<u32, CommandError>,
    ) -> Result<(), CommandError> {
        match went {
            Ok(changed) => {
                self.changed += changed;
                self.went += 1;
            }
            Err(e) => {
                let Some(reason) = e.row_fault() else {
                    return Err(e);
                };
                tracing::warn!(rule, %id, %reason, "left out of the task rules");
                self.left += 1;
            }
        }
        Ok(())
    }

    fn rule_done(&mut self, rule: &'static str) {
        if self.left > 0 && self.went == 0 {
            self.failed.push(rule);
        }
        self.skipped += self.left;
        (self.went, self.left) = (0, 0);
    }
}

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
    async fn close(&self, ctx: &Ctx, task: &Value, state: State) -> Result<u32, CommandError> {
        let input = CloseInput {
            key: text(&task["data"]["key"]).to_owned(),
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
        round: &mut Round,
        today: NaiveDate,
    ) -> Result<(), CommandError> {
        for task in open(read, NEW_REQUEST).await? {
            let id = text(&task["data"]["about_id"]);
            let one = match read.ask("leads.one", json!({"id": id})).await {
                Ok(Some(one)) => one,
                Ok(None) => break,
                Err(e) => {
                    round.row(NEW_REQUEST, id, Err(e))?;
                    continue;
                }
            };
            let went = match &one["request"]["is_new"] {
                Value::Null => self.close(ctx, &task, State::Dropped).await,
                Value::Bool(false) => self.close(ctx, &task, State::Done).await,
                _ => Ok(0),
            };
            round.row(NEW_REQUEST, id, went)?;
        }
        let since = to_db(ctx.clock.now() - Duration::days(RECENT_DAYS));
        let Some(fresh) = read.ask("leads.new_since", json!({"since": since})).await? else {
            return Ok(());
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
            if request["unreadable"] == true {
                round.row(NEW_REQUEST, id, Err(anyhow!("request.unreadable").into()))?;
                continue;
            }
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
                round.row(NEW_REQUEST, id, Ok(0))?;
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
            round.row(NEW_REQUEST, id, ensure(&self.db, ctx, input).await)?;
        }
        Ok(())
    }

    /// One task a day for tomorrow's unconfirmed bookings; past days' tasks
    /// and a day with none left are closed.
    async fn bookings(
        &self,
        ctx: &Ctx,
        read: &mut Read,
        round: &mut Round,
        today: NaiveDate,
    ) -> Result<(), CommandError> {
        let tomorrow = today.succ_opt().unwrap_or(today).to_string();
        let asked = json!({"day": tomorrow});
        let Some(day) = read.ask("appointments.unconfirmed", asked).await? else {
            return Ok(());
        };
        let waiting = day["day"]["bookings"].as_i64().unwrap_or(0);
        for task in open(read, CONFIRM_BOOKINGS).await? {
            let day = text(&task["data"]["about_id"]);
            // A day that has come is past confirming.
            if day < tomorrow.as_str() || (day == tomorrow && waiting == 0) {
                let state = if day == tomorrow {
                    State::Done
                } else {
                    State::Dropped
                };
                round.row(CONFIRM_BOOKINGS, day, self.close(ctx, &task, state).await)?;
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
                about_id: tomorrow.clone(),
            };
            let went = ensure(&self.db, ctx, input).await;
            round.row(CONFIRM_BOOKINGS, &tomorrow, went)?;
        }
        Ok(())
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
        let mut round = Round::default();
        if rules.new_request || rules.confirm_bookings {
            let zone = read.site().await?.zone()?;
            let today = ctx.clock.now().with_timezone(&zone).date_naive();
            if rules.new_request {
                self.requests(ctx, &mut read, &mut round, today).await?;
                round.rule_done(NEW_REQUEST);
            }
            if rules.confirm_bookings {
                self.bookings(ctx, &mut read, &mut round, today).await?;
                round.rule_done(CONFIRM_BOOKINGS);
            }
        }
        if !round.failed.is_empty() {
            let (rules, all) = (round.failed.join(", "), round.skipped);
            return Err(anyhow!("not one row of {rules} could be used; left out: {all}").into());
        }
        let mut out = json!({ "changed": round.changed });
        if round.skipped > 0 {
            out["skipped"] = json!(round.skipped);
        }
        Ok(out)
    }
}
