//! The rules that make tasks (#807). Two, each off until the owner switches it
//! on: a new request becomes "call them", and tomorrow's bookings become one
//! "confirm them" task. It asks the other modules by name, as the module `work`
//! (`asks` in its manifest): one that is off or not in this build answers
//! `None`, and its rule rests. Lives in the server until a module can hold its
//! own settings. It writes only through `work.ensure` and `work.close`, so it is
//! safe to run again.

use async_trait::async_trait;
use chrono::{Duration, NaiveDate};
use chrono_tz::Tz;
use karb_core::clock::to_db;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::jalali::persian_digits;
use karb_core::jobs::{JobDecl, Lane};
use karb_core::module::ModuleRegistry;
use karb_core::settings::{SettingsGroup, SettingsStore};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock, Weak};

const NEW_REQUEST: &str = "new_request";
const CONFIRM_BOOKINGS: &str = "confirm_bookings";
/// A request older than this gets no task, so switching the rule on does not
/// bring up every request ever left unanswered.
const RECENT_DAYS: i64 = 7;
const CALL: &str = "تماس با درخواست تازه";
const DRAFT_WAITS: &str = "تماس با درخواست تازه — پیش‌نویس پیام در صندوق منتظر است";

pub const JOB: JobDecl = JobDecl {
    name: "work.rules",
    command: "work.rules",
    every: std::time::Duration::from_secs(600),
    perms: &["work:system"],
    lane: Lane::Default,
};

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

/// `work.rules`.
pub struct RunRules {
    pub pool: SqlitePool,
    pub settings: Arc<SettingsStore>,
    pub modules: ModuleRegistry,
    /// Bound after the registry is built, as the kernel does for proposals.
    pub commands: Arc<OnceLock<Weak<Commands>>>,
    pub tz: Tz,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRulesInput {}

fn other(e: impl Into<anyhow::Error>) -> CommandError {
    CommandError::Other(e.into())
}

impl RunRules {
    async fn run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<u64, CommandError> {
        let commands = self
            .commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| other(anyhow::anyhow!("work.rules: commands not bound")))?;
        let out = commands.run(ctx, name, input).await?;
        Ok(out["changed"].as_u64().unwrap_or(0))
    }

    /// What another module answers `work`; `None` when it is off or not here.
    async fn ask(&self, name: &str, narrow: Value) -> Result<Option<Value>, CommandError> {
        let mut read = self.modules.read("work", &self.pool).await?;
        read.ask(name, narrow).await
    }

    async fn close(&self, ctx: &Ctx, key: &str, state: &str) -> Result<u64, CommandError> {
        self.run(ctx, "work.close", json!({"key": key, "state": state}))
            .await
    }

    /// Requests that were answered or are gone close their task; new ones get
    /// one, and it says when a drafted message waits for approval.
    async fn requests(&self, ctx: &Ctx, today: NaiveDate) -> Result<u64, CommandError> {
        let mut changed = 0;
        let open: Vec<(String, String)> = sqlx::query_as(
            "SELECT json_extract(data, '$.key'), COALESCE(json_extract(data, '$.about_id'), '')
             FROM work_work_task
             WHERE json_extract(data, '$.rule') = ?1
               AND json_extract(data, '$.state') = 'open'",
        )
        .bind(NEW_REQUEST)
        .fetch_all(&self.pool)
        .await
        .map_err(other)?;
        for (key, id) in open {
            let Some(one) = self.ask("leads.one", json!({"id": id})).await? else {
                break;
            };
            let state = match &one["request"]["is_new"] {
                Value::Null => "dropped",
                Value::Bool(false) => "done",
                _ => continue,
            };
            changed += self.close(ctx, &key, state).await?;
        }
        let since = json!({"since": to_db(ctx.clock.now() - Duration::days(RECENT_DAYS))});
        let Some(fresh) = self.ask("leads.new_since", since).await? else {
            return Ok(changed);
        };
        // Only the requests whose task is missing or reads differently.
        let due: Vec<(String, bool)> = sqlx::query_as(
            "WITH fresh AS (
                SELECT json_extract(r.value, '$.id') AS id, EXISTS (
                    SELECT 1 FROM proposal p
                    WHERE p.status = 'pending' AND p.command = 'lead.followup.send'
                      AND json_extract(p.input, '$.id') = json_extract(r.value, '$.id')) AS drafted
                FROM json_each(?1) r)
             SELECT f.id, f.drafted FROM fresh f
             LEFT JOIN work_work_task t
               ON json_extract(t.data, '$.key') = 'request:' || f.id
             WHERE t.id IS NULL
                OR (json_extract(t.data, '$.state') = 'open'
                    AND json_extract(t.data, '$.title') != CASE f.drafted WHEN 1 THEN ?3 ELSE ?2 END)",
        )
        .bind(fresh["requests"].to_string())
        .bind(CALL)
        .bind(DRAFT_WAITS)
        .fetch_all(&self.pool)
        .await
        .map_err(other)?;
        for (id, drafted) in due {
            let input = json!({
                "rule": NEW_REQUEST,
                "key": format!("request:{id}"),
                "title": if drafted { DRAFT_WAITS } else { CALL },
                "kind": "call",
                "due": today.to_string(),
                "about": "request",
                "about_id": id,
            });
            changed += self.run(ctx, "work.ensure", input).await?;
        }
        Ok(changed)
    }

    /// One task a day for tomorrow's unconfirmed bookings; past days' tasks
    /// and a day with none left are closed.
    async fn bookings(&self, ctx: &Ctx, today: NaiveDate) -> Result<u64, CommandError> {
        let tomorrow = today.succ_opt().unwrap_or(today).to_string();
        let asked = json!({"day": tomorrow});
        let Some(day) = self.ask("appointments.unconfirmed", asked).await? else {
            return Ok(0);
        };
        let waiting = day["day"]["bookings"].as_i64().unwrap_or(0);
        let mut changed = 0;
        let open: Vec<String> = sqlx::query_scalar(
            "SELECT json_extract(data, '$.about_id') FROM work_work_task
             WHERE json_extract(data, '$.rule') = ?
               AND json_extract(data, '$.state') = 'open'",
        )
        .bind(CONFIRM_BOOKINGS)
        .fetch_all(&self.pool)
        .await
        .map_err(other)?;
        for day in open {
            // A day that has come is past confirming.
            if day < tomorrow || (day == tomorrow && waiting == 0) {
                let state = if day == tomorrow { "done" } else { "dropped" };
                changed += self.close(ctx, &format!("bookings:{day}"), state).await?;
            }
        }
        if waiting > 0 {
            let input = json!({
                "rule": CONFIRM_BOOKINGS,
                "key": format!("bookings:{tomorrow}"),
                "title": format!("تأیید {} نوبت فردا", persian_digits(&waiting.to_string())),
                "kind": "call",
                "due": today.to_string(),
                "about": "bookings",
                "about_id": tomorrow,
            });
            changed += self.run(ctx, "work.ensure", input).await?;
        }
        Ok(changed)
    }
}

#[async_trait]
impl Command for RunRules {
    const NAME: &'static str = "work.rules";
    const DESCRIPTION: &'static str =
        "Makes and closes the tasks of the rules the owner has switched on.";
    const PERMISSION: &'static str = "work:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = RunRulesInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: RunRulesInput) -> Result<Value, CommandError> {
        let mut changed = 0;
        if self.modules.is_enabled("work") {
            let rules: TaskRules = self.settings.get_typed().await?;
            let today = ctx.clock.now().with_timezone(&self.tz).date_naive();
            if rules.new_request {
                changed += self.requests(ctx, today).await?;
            }
            if rules.confirm_bookings {
                changed += self.bookings(ctx, today).await?;
            }
        }
        Ok(json!({ "changed": changed }))
    }
}

/// The owner's task rules. The returned cell is filled with the finished
/// registry.
pub(crate) fn register_commands(
    commands: &mut Commands,
    config: &karb_core::config::Config,
    pool: &SqlitePool,
    settings: &std::sync::Arc<SettingsStore>,
    modules: &ModuleRegistry,
) -> std::sync::Arc<std::sync::OnceLock<std::sync::Weak<Commands>>> {
    let task_commands = std::sync::Arc::new(std::sync::OnceLock::new());
    commands.register(RunRules {
        pool: pool.clone(),
        settings: settings.clone(),
        modules: modules.clone(),
        commands: task_commands.clone(),
        tz: config.tz(),
    });
    task_commands
}
