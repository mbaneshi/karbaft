//! Hard spending caps (per run, per role-day, global day, global month) and
//! the alerts that warn before a cap is hit. Days and months are bounded at
//! Tehran local midnight. All money is `i64` micro-dollars.

use crate::alert::{Alert, AlertSink};
use crate::config::Budgets;
use crate::run::{RunId, RunRow};
use anyhow::Context as _;
use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Tehran;
use karb_core::auth::ActorKind;
use karb_core::clock::{Clock, to_db};
use karb_core::command::CommandError;
use karb_core::ctx::Ctx;
use karb_core::eventlog::{self, NewEvent};
use serde_json::json;
use sqlx::SqlitePool;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetScope {
    Run,
    RoleDay,
    GlobalDay,
    GlobalMonth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetDecision {
    Allow,
    Deny { scope: BudgetScope },
}

/// Scope key meaning the global day cap in `raise_today`.
const GLOBAL: &str = "global";

fn micros(usd: f64) -> i64 {
    (usd * 1_000_000.0).round() as i64
}

/// Tehran local midnight of `date`, as a UTC instant.
fn midnight(date: NaiveDate) -> anyhow::Result<DateTime<Utc>> {
    let local = date.and_hms_opt(0, 0, 0).context("midnight")?;
    Ok(Tehran
        .from_local_datetime(&local)
        .earliest()
        .with_context(|| format!("no Tehran midnight on {date}"))?
        .with_timezone(&Utc))
}

/// One budget window: its label, its UTC bounds, and the cap that applies.
struct Window {
    scope: BudgetScope,
    label: String,
    from: String,
    to: String,
}

struct Windows {
    day: Window,
    month: Window,
}

fn windows(now: DateTime<Utc>) -> anyhow::Result<Windows> {
    let today = now.with_timezone(&Tehran).date_naive();
    let first = today.with_day(1).context("first of month")?;
    let next_month = if first.month() == 12 {
        NaiveDate::from_ymd_opt(first.year() + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(first.year(), first.month() + 1, 1)
    }
    .context("next month")?;
    Ok(Windows {
        day: Window {
            scope: BudgetScope::GlobalDay,
            label: today.format("%Y-%m-%d").to_string(),
            from: to_db(midnight(today)?),
            to: to_db(midnight(today.succ_opt().context("next day")?)?),
        },
        month: Window {
            scope: BudgetScope::GlobalMonth,
            label: first.format("%Y-%m").to_string(),
            from: to_db(midnight(first)?),
            to: to_db(midnight(next_month)?),
        },
    })
}

#[derive(Clone)]
pub struct BudgetGuard {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    budgets: Budgets,
    sink: Arc<dyn AlertSink>,
    /// Shared by every clone; see [`BudgetGuard::spend_lock`].
    spend: Arc<Mutex<()>>,
}

impl BudgetGuard {
    pub fn new(
        pool: SqlitePool,
        clock: Arc<dyn Clock>,
        budgets: Budgets,
        sink: Arc<dyn AlertSink>,
    ) -> BudgetGuard {
        BudgetGuard {
            pool,
            clock,
            budgets,
            sink,
            spend: Arc::new(Mutex::new(())),
        }
    }

    /// Makes caps exact under concurrency: hold the returned guard from
    /// `preflight`, across the model call, to `record`, so no other spend
    /// lands between the check and the charge.
    pub async fn spend_lock(&self) -> OwnedMutexGuard<()> {
        self.spend.clone().lock_owned().await
    }

    async fn spent(&self, w: &Window, role: Option<&str>) -> anyhow::Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(usd_micros), 0) FROM engine_spend
             WHERE at >= ? AND at < ? AND (? IS NULL OR role = ?)",
        )
        .bind(&w.from)
        .bind(&w.to)
        .bind(role)
        .bind(role)
        .fetch_one(&self.pool)
        .await?)
    }

    async fn raised(&self, key: &str, day: &str) -> anyhow::Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(SUM(usd_micros), 0) FROM engine_cap_raise
             WHERE role_or_global = ? AND day = ?",
        )
        .bind(key)
        .bind(day)
        .fetch_one(&self.pool)
        .await?)
    }

    /// Denies with the first scope (run, role-day, global day, global month)
    /// where spend plus the estimate would exceed its cap.
    pub async fn preflight(
        &self,
        run: &RunRow,
        role: &str,
        estimate_usd_micros: i64,
    ) -> anyhow::Result<BudgetDecision> {
        if run.spent_usd_micros + estimate_usd_micros > run.budget_usd_micros {
            return Ok(BudgetDecision::Deny {
                scope: BudgetScope::Run,
            });
        }
        let w = windows(self.clock.now())?;
        let checks = [
            (
                BudgetScope::RoleDay,
                self.spent(&w.day, Some(role)).await?,
                micros(self.budgets.per_role_day_usd) + self.raised(role, &w.day.label).await?,
            ),
            (
                BudgetScope::GlobalDay,
                self.spent(&w.day, None).await?,
                micros(self.budgets.global_day_usd) + self.raised(GLOBAL, &w.day.label).await?,
            ),
            (
                BudgetScope::GlobalMonth,
                self.spent(&w.month, None).await?,
                micros(self.budgets.global_month_usd),
            ),
        ];
        for (scope, spent, cap) in checks {
            if spent + estimate_usd_micros > cap {
                return Ok(BudgetDecision::Deny { scope });
            }
        }
        Ok(BudgetDecision::Allow)
    }

    /// Stores the spend, adds it to the run's total, then sends any alert
    /// whose threshold this spend newly crossed.
    pub async fn record(
        &self,
        run: &RunId,
        role: &str,
        usd_micros: i64,
        rial: Option<i64>,
    ) -> anyhow::Result<()> {
        let now = self.clock.now();
        let mut tx = self.pool.begin_with("BEGIN IMMEDIATE").await?;
        sqlx::query(
            "INSERT INTO engine_spend (run_id, role, usd_micros, rial, at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&run.0)
        .bind(role)
        .bind(usd_micros)
        .bind(rial)
        .bind(to_db(now))
        .execute(&mut *tx)
        .await?;
        let updated = sqlx::query(
            "UPDATE engine_run SET spent_usd_micros = spent_usd_micros + ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(usd_micros)
        .bind(to_db(now))
        .bind(&run.0)
        .execute(&mut *tx)
        .await?
        .rows_affected();
        anyhow::ensure!(updated == 1, "unknown run {}", run.0);
        tx.commit().await?;
        self.alert_crossings(role, now).await
    }

    async fn alert_crossings(&self, role: &str, now: DateTime<Utc>) -> anyhow::Result<()> {
        let w = windows(now)?;
        let day = &w.day.label;
        let role_kind = format!("role_day:{role}");
        let scopes = [
            (
                BudgetScope::RoleDay,
                day,
                role_kind.as_str(),
                self.spent(&w.day, Some(role)).await?,
                micros(self.budgets.per_role_day_usd) + self.raised(role, day).await?,
            ),
            (
                w.day.scope,
                day,
                "global_day",
                self.spent(&w.day, None).await?,
                micros(self.budgets.global_day_usd) + self.raised(GLOBAL, day).await?,
            ),
            (
                w.month.scope,
                &w.month.label,
                "global_month",
                self.spent(&w.month, None).await?,
                micros(self.budgets.global_month_usd),
            ),
        ];
        let mut thresholds = self.budgets.alert_percents.clone();
        thresholds.sort_unstable();
        thresholds.dedup();
        for (scope, window, kind, spent, cap) in scopes {
            if cap <= 0 {
                continue;
            }
            for &pct in &thresholds {
                if i128::from(spent) * 100 < i128::from(pct) * i128::from(cap) {
                    break;
                }
                let fresh = sqlx::query(
                    "INSERT OR IGNORE INTO engine_alert_sent (\"window\", kind, threshold)
                     VALUES (?, ?, ?)",
                )
                .bind(window)
                .bind(kind)
                .bind(i64::from(pct))
                .execute(&self.pool)
                .await?
                .rows_affected()
                    == 1;
                if fresh
                    && !self
                        .sink
                        .send(Alert::Budget {
                            scope,
                            percent: pct,
                        })
                        .await
                {
                    // Nobody was told: clear the mark so the next check tries
                    // again (say, once the owner has linked a channel).
                    sqlx::query(
                        "DELETE FROM engine_alert_sent WHERE \"window\" = ? AND kind = ? AND threshold = ?",
                    )
                    .bind(window)
                    .bind(kind)
                    .bind(i64::from(pct))
                    .execute(&self.pool)
                    .await?;
                }
            }
        }
        Ok(())
    }

    /// Human actors only. Adds `usd_micros` to today's (Tehran) cap for the
    /// global day (`scope_key = "global"`) or for one role. Never touches the
    /// month cap, and the raise stops counting when the day ends.
    pub async fn raise_today(
        &self,
        ctx: &Ctx,
        scope_key: &str,
        usd_micros: i64,
    ) -> Result<(), CommandError> {
        if ctx.actor.kind != ActorKind::Human {
            return Err(CommandError::Forbidden {
                reason: "only a human may raise a budget cap".into(),
            });
        }
        if usd_micros <= 0 {
            return Err(CommandError::Other(anyhow::anyhow!(
                "a cap raise must be positive"
            )));
        }
        let day = windows(self.clock.now())?.day.label;
        let mut tx = self
            .pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(anyhow::Error::from)?;
        sqlx::query(
            "INSERT INTO engine_cap_raise (role_or_global, day, usd_micros, by)
             VALUES (?, ?, ?, ?)",
        )
        .bind(scope_key)
        .bind(&day)
        .bind(usd_micros)
        .bind(&ctx.actor.sub)
        .execute(&mut *tx)
        .await
        .map_err(anyhow::Error::from)?;
        eventlog::append(
            &mut tx,
            ctx,
            None,
            NewEvent {
                entity_type: "engine_budget",
                entity_id: scope_key,
                event: "engine_budget.raised",
                before: None,
                after: Some(json!({
                    "scope_key": scope_key, "day": day,
                    "usd_micros": usd_micros, "by": ctx.actor.sub,
                })),
                changed: None,
            },
        )
        .await?;
        tx.commit().await.map_err(anyhow::Error::from)?;
        Ok(())
    }
}
