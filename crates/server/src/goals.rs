//! The goals job and the progress read (the first goal demonstration,
//! 2026-12-27). Every 15 minutes, for each goal that is on: read its number
//! for the period and keep the day's reading; then, unless the agents are
//! stopped, ask its catalogue entry which cases are at risk and start the
//! entry's one step for each.
//!
//! It lives in the server because a goal's number comes from another
//! module's read, run through the command registry (ADR 0022: a module reads
//! only its own tables). What it may run is fixed by the catalogue in code
//! (`karb_module_goals::catalogue`); the goal record holds only an entry's
//! name and numbers. The job holds exactly the catalogue's rights.
//!
//! Proposal, approval, action and outcome stay apart: the step the goal
//! starts only asks for work; whatever it would send waits for a person in
//! the inbox; and the number counts only what the measure confirms.

use crate::app::AppState;
use async_trait::async_trait;
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use karb_core::auth::Actor;
use karb_core::command::{Autonomy, Command, CommandError, Commands};
use karb_core::ctx::Ctx;
use karb_core::jalali::{from_jalali, to_jalali};
use karb_core::jobs::{JobDecl, Lane};
use karb_core::module::ModuleRegistry;
use karb_engine::config::RiskTier;
use karb_engine::{Control, ControlDecision};
use karb_module_goals::catalogue::{self, Entry};
use karb_module_goals::{Direction, Goal, Period};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use std::sync::{Arc, OnceLock, Weak};

pub const JOB: JobDecl = JobDecl {
    name: "goals.tick",
    command: "goals.tick",
    every: std::time::Duration::from_secs(900),
    perms: &["goals:system"],
    lane: Lane::Default,
};

/// The engine role the stop switches name for goals: "stop all agents", or
/// this role paused, stops every step a goal would start. Counting goes on.
pub const ROLE: &str = "goals";

/// A goal's period: `[from, to)` in UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
}

fn local_midnight(tz: Tz, day: NaiveDate) -> DateTime<Utc> {
    let midnight = day.and_hms_opt(0, 0, 0).expect("midnight exists");
    tz.from_local_datetime(&midnight)
        .earliest()
        .unwrap_or_else(|| Utc.from_utc_datetime(&midnight).with_timezone(&tz))
        .with_timezone(&Utc)
}

/// The period around `now` in the site's zone: a Jalali month, or a week
/// from Saturday.
pub fn window(period: Period, tz: Tz, now: DateTime<Utc>) -> Window {
    let today = now.with_timezone(&tz).date_naive();
    let (start, end) = match period {
        Period::Month => {
            let (jy, jm, _) = to_jalali(today.year(), today.month(), today.day());
            let (ny, nm) = if jm == 12 { (jy + 1, 1) } else { (jy, jm + 1) };
            let start = from_jalali(jy, jm, 1).unwrap_or(today);
            let end = from_jalali(ny, nm, 1).unwrap_or(today + Duration::days(31));
            (start, end)
        }
        Period::Week => {
            // Saturday is day 0 of the Persian week.
            let back = (today.weekday().num_days_from_monday() + 2) % 7;
            let start = today - Duration::days(i64::from(back));
            (start, start + Duration::days(7))
        }
    };
    Window {
        from: local_midnight(tz, start),
        to: local_midnight(tz, end),
    }
}

/// Where a goal stands. `met` and `missed` only once its period is settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// Nothing decided yet (no case answered or past its deadline): not on
    /// track and not behind. Also after the period, when it decided nothing.
    NoData,
    OnTrack,
    Behind,
    Met,
    Missed,
}

/// One goal after one pass.
#[derive(Debug, Clone)]
pub struct GoalReport {
    pub id: String,
    pub measure: &'static str,
    pub target: u32,
    /// The start of the period this report is about.
    pub period_from: DateTime<Utc>,
    /// The period has ended and its last case is decided (or its grace is
    /// over): this is its final reading, and only now met or missed.
    pub settled: bool,
    pub hit: i64,
    pub miss: i64,
    pub open: i64,
    /// `hit / (hit + miss)` in percent; `None` while nothing is decided.
    pub value: Option<f64>,
    pub standing: Standing,
    pub detail: Value,
    /// Cases the entry found at risk in this pass (counted also while the
    /// agents are stopped).
    pub at_risk: usize,
    /// Steps that took a case up in this pass (asked again for a case they
    /// already hold, they start nothing new).
    pub started: usize,
    /// Cases the step skipped: it cannot help them.
    pub skipped: usize,
    /// The stop switches held the steps back in this pass.
    pub stopped: bool,
}

fn standing(goal: &Goal, value: Option<f64>, ended: bool) -> Standing {
    let Some(v) = value else {
        return Standing::NoData;
    };
    let ok = match goal.direction {
        Direction::AtLeast => v >= f64::from(goal.target),
        Direction::AtMost => v <= f64::from(goal.target),
    };
    match (ended, ok) {
        (false, true) => Standing::OnTrack,
        (false, false) => Standing::Behind,
        (true, true) => Standing::Met,
        (true, false) => Standing::Missed,
    }
}

/// What a pass needs.
pub struct Goals {
    pub pool: SqlitePool,
    pub modules: ModuleRegistry,
    pub tz: Tz,
}

impl Goals {
    pub fn of(state: &AppState) -> Goals {
        Goals {
            pool: state.pool.clone(),
            modules: (*state.modules).clone(),
            tz: state.config.tz(),
        }
    }

    async fn goals(&self) -> anyhow::Result<Vec<(String, Goal)>> {
        let rows: Vec<(String, String)> =
            sqlx::query_as("SELECT id, data FROM goals_goal ORDER BY created_at, id")
                .fetch_all(&self.pool)
                .await?;
        rows.into_iter()
            .map(|(id, data)| Ok((id, serde_json::from_str(&data)?)))
            .collect()
    }

    /// The entry of a goal, if it is in the catalogue and its module is
    /// built in and switched on.
    fn entry(&self, goal: &Goal) -> Option<&'static Entry> {
        catalogue::find(&goal.measure).filter(|e| self.modules.is_enabled(e.module))
    }

    /// One goal's number for `win`, read as `ctx`'s actor.
    async fn measure(
        commands: &Commands,
        ctx: &Ctx,
        entry: &Entry,
        goal: &Goal,
        win: Window,
    ) -> Result<(i64, i64, i64, Value), CommandError> {
        let input = json!({"from": win.from.to_rfc3339(), "to": win.to.to_rfc3339(),
                           "param": goal.param});
        let out = commands.run(ctx, entry.measure, input).await?;
        let n = |k: &str| out.get(k).and_then(Value::as_i64).unwrap_or(0);
        Ok((
            n("hit"),
            n("miss"),
            n("open"),
            out.get("detail").cloned().unwrap_or(Value::Null),
        ))
    }

    /// One pass over every goal that is on: its period, and the period before
    /// it until that one is settled (its last case decided, or its end plus
    /// the entry's grace). With `over`, that span only (a demonstration's own).
    /// A goal whose reads fail is logged and the next goal goes on.
    pub async fn pass(
        &self,
        commands: &Commands,
        ctx: &Ctx,
        over: Option<Window>,
    ) -> anyhow::Result<Vec<GoalReport>> {
        let now = ctx.clock.now();
        let control = Control::new(self.pool.clone(), ctx.clock.clone());
        let stopped = matches!(
            control.check(ROLE, RiskTier::R0).await?,
            ControlDecision::Stop { .. }
        );
        let mut out = Vec::new();
        for (id, goal) in self.goals().await? {
            let Some(entry) = self.entry(&goal).filter(|_| goal.on) else {
                continue;
            };
            let windows = match over {
                Some(win) => vec![win],
                None => {
                    let current = window(goal.period, self.tz, now);
                    let before = window(goal.period, self.tz, current.from - Duration::seconds(1));
                    let mut w = Vec::with_capacity(2);
                    if !self.settled(&id, before).await? {
                        w.push(before);
                    }
                    w.push(current);
                    w
                }
            };
            for win in windows {
                match self
                    .one(commands, ctx, &id, &goal, entry, win, stopped)
                    .await
                {
                    Ok(report) => out.push(report),
                    Err(e) => tracing::warn!(goal = %id, error = %e, "a goal's pass failed"),
                }
            }
        }
        Ok(out)
    }

    /// Whether a period of a goal has its final reading.
    async fn settled(&self, goal: &str, win: Window) -> anyhow::Result<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM goals_reading
                            WHERE goal = ? AND period = ? AND day = 'final')",
        )
        .bind(goal)
        .bind(win.from.to_rfc3339())
        .fetch_one(&self.pool)
        .await?)
    }

    /// One goal over one period: count the cases at risk, act on them unless
    /// stopped, read the number, keep the reading (the final one once the
    /// period is settled).
    #[allow(clippy::too_many_arguments)]
    async fn one(
        &self,
        commands: &Commands,
        ctx: &Ctx,
        id: &str,
        goal: &Goal,
        entry: &'static Entry,
        win: Window,
        stopped: bool,
    ) -> anyhow::Result<GoalReport> {
        let now = ctx.clock.now();
        // Act first, so the number read after it is the pass's own.
        let (mut at_risk, mut started, mut skipped) = (0, 0, 0);
        if let (Some(read), Some(act)) = (entry.at_risk, entry.act) {
            let input = json!({"from": win.from.to_rfc3339(), "to": win.to.to_rfc3339(),
                               "param": goal.param, "before": goal.act_before});
            let found = commands.run(ctx, read, input).await?;
            let acts = found
                .get("acts")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            // Reading is allowed while stopped; acting is not.
            at_risk = acts.len();
            for input in acts.into_iter().filter(|_| !stopped) {
                match commands.run(ctx, act, input).await {
                    Ok(out) if out.get("asked") == Some(&Value::Bool(true)) => started += 1,
                    Ok(_) => skipped += 1,
                    Err(e) => {
                        tracing::warn!(code = e.code(), goal = %id, "a goal's step failed")
                    }
                }
            }
        }
        let (hit, miss, open, detail) = Self::measure(commands, ctx, entry, goal, win).await?;
        let grace = if entry.settles_after_param_hours {
            Duration::hours(i64::from(goal.param))
        } else {
            Duration::zero()
        };
        let settled = now >= win.to && (open == 0 || now >= win.to + grace);
        let day = if settled {
            "final".to_owned()
        } else {
            now.with_timezone(&self.tz).format("%Y-%m-%d").to_string()
        };
        sqlx::query(
            "INSERT INTO goals_reading (goal, period, day, hit, miss, open)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT (goal, period, day) DO UPDATE SET
               hit = excluded.hit, miss = excluded.miss, open = excluded.open",
        )
        .bind(id)
        .bind(win.from.to_rfc3339())
        .bind(&day)
        .bind(hit)
        .bind(miss)
        .bind(open)
        .execute(&self.pool)
        .await?;
        let value = (hit + miss > 0).then(|| 100.0 * hit as f64 / (hit + miss) as f64);
        Ok(GoalReport {
            id: id.to_owned(),
            measure: entry.name,
            target: goal.target,
            period_from: win.from,
            settled,
            hit,
            miss,
            open,
            value,
            standing: standing(goal, value, settled),
            detail,
            at_risk,
            started,
            skipped,
            stopped: stopped && entry.act.is_some(),
        })
    }

    /// The job's actor: exactly the catalogue's rights.
    pub fn job_ctx(state: &AppState) -> Ctx {
        Ctx {
            lang: None,
            actor: Actor::job(catalogue::PERMS),
            clock: state.clock.clone(),
            ids: state.ids.clone(),
            cause: None,
        }
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TickInput {}

/// The job: one pass with the catalogue's rights.
pub struct Tick {
    pub goals: Goals,
    /// Bound once the registry exists.
    pub commands: Arc<OnceLock<Weak<Commands>>>,
}

#[async_trait]
impl Command for Tick {
    const NAME: &'static str = "goals.tick";
    const DESCRIPTION: &'static str = "System only: reads the number of every goal that is on and, unless the agents are stopped, starts its catalogue step for the cases at risk. Sends nothing itself.";
    const PERMISSION: &'static str = "goals:system";
    const AUTONOMY: Autonomy = Autonomy::Never;
    type Input = TickInput;
    type Output = Value;

    async fn execute(&self, ctx: &Ctx, _: TickInput) -> Result<Value, CommandError> {
        let commands = self
            .commands
            .get()
            .and_then(Weak::upgrade)
            .ok_or_else(|| anyhow::anyhow!("the goals job has no command registry"))?;
        // Run with the catalogue's rights, whatever the job row was given.
        let job = Ctx {
            actor: Actor::job(catalogue::PERMS),
            ..ctx.clone()
        };
        let reports = self.goals.pass(&commands, &job, None).await?;
        Ok(json!({ "goals": reports.len() }))
    }
}
