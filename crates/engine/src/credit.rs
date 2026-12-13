//! What model calls cost, in USD micro-dollars, and how long the provider's
//! prepaid balance will last at the recent rate of spend.
//!
//! Units: the provider reports its balance in toman (`remaining_irt`) and an
//! exchange rate in toman per 1 USD. One toman is 10 rials; per-call costs
//! (`AiUsage::cost_rial`) are in rials.

use crate::alert::{Alert, AlertSink};
use crate::config::Budgets;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use karb_core::capability::{AiUsage, CapabilityError};
use karb_core::clock::{Clock, to_db};
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};

/// Prices a model call. The runner asks for `estimate` before the call (for
/// the budget preflight) and `charge` after it (for the spend record and the
/// step's cost).
pub trait CostModel: Send + Sync {
    /// Pre-call estimate in USD micro-dollars. Not a guaranteed upper bound:
    /// a call can cost more than it.
    fn estimate(&self) -> i64;
    /// What a finished call cost: (usd_micros, rial when known).
    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>);
}

/// The provider's prepaid balance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Credit {
    /// Toman.
    pub remaining_irt: i64,
    /// Toman per 1 USD.
    pub exchange_rate: f64,
}

/// Where the balance comes from (in production, AvalAI's credit endpoint).
#[async_trait]
pub trait CreditSource: Send + Sync {
    async fn credit(&self) -> Result<Credit, CapabilityError>;
}

fn usable_rate(rate: f64) -> bool {
    rate.is_finite() && rate > 0.0
}

/// Days until the balance runs out at the last 7 days' average spend.
/// No spend is an infinite runway. An exchange rate that is not a positive
/// finite number gives NaN: the caller must refuse it, never divide by it.
pub fn runway_days(spend_last_7d_usd_micros: i64, remaining_irt: i64, exchange_rate: f64) -> f64 {
    if !usable_rate(exchange_rate) {
        return f64::NAN;
    }
    if spend_last_7d_usd_micros <= 0 {
        return f64::INFINITY;
    }
    let remaining_usd = remaining_irt as f64 / exchange_rate;
    let daily_usd = spend_last_7d_usd_micros as f64 / 1_000_000.0 / 7.0;
    remaining_usd / daily_usd
}

/// The latest exchange rate the watcher saw (toman per USD), shared with
/// the cost model. Empty until the first successful credit check.
#[derive(Clone, Default)]
pub struct ExchangeRate(Arc<Mutex<Option<f64>>>);

impl ExchangeRate {
    pub fn get(&self) -> Option<f64> {
        *self.0.lock().expect("exchange rate lock")
    }

    /// Stores `rate`; one that is not a positive finite number is ignored.
    pub fn set(&self, rate: f64) {
        if usable_rate(rate) {
            *self.0.lock().expect("exchange rate lock") = Some(rate);
        }
    }
}

/// Upper bound on `estimate_per_call_usd`, so a typo cannot overflow the
/// micro-dollar arithmetic.
const MAX_ESTIMATE_USD: f64 = 1_000_000.0;

/// Production cost model, provisional: the provider's reported rial cost,
/// converted with the latest exchange rate. Without a reported cost or a
/// rate, the call is booked at the flat `estimate_per_call_usd`. That
/// under-counts whenever a call costs more than the estimate: budgets are
/// only as safe as the estimate is high.
pub struct ProviderCost {
    estimate_usd_micros: i64,
    rate: ExchangeRate,
}

impl ProviderCost {
    /// Refuses an `estimate_per_call_usd` that is negative, not finite or
    /// above `MAX_ESTIMATE_USD`.
    pub fn new(budgets: &Budgets, rate: ExchangeRate) -> anyhow::Result<ProviderCost> {
        let usd = budgets.estimate_per_call_usd;
        anyhow::ensure!(
            (0.0..=MAX_ESTIMATE_USD).contains(&usd),
            "budgets.estimate_per_call_usd must be between 0 and {MAX_ESTIMATE_USD}"
        );
        Ok(ProviderCost {
            estimate_usd_micros: (usd * 1_000_000.0).round() as i64,
            rate,
        })
    }
}

impl CostModel for ProviderCost {
    fn estimate(&self) -> i64 {
        self.estimate_usd_micros
    }

    fn charge(&self, usage: Option<&AiUsage>) -> (i64, Option<i64>) {
        match (usage.and_then(|u| u.cost_rial), self.rate.get()) {
            (Some(rial), Some(rate)) => {
                let usd = rial as f64 / 10.0 / rate;
                // Round up: a fraction of a micro-dollar is still charged.
                ((usd * 1_000_000.0).ceil() as i64, Some(rial))
            }
            _ => (self.estimate_usd_micros, None),
        }
    }
}

/// Hours between successful balance checks.
const CHECK_EVERY_HOURS: i64 = 24;
/// Hours before a failed balance check is tried again.
const RETRY_AFTER_FAILURE_HOURS: i64 = 1;

/// Watches the provider balance and alerts the owner when the runway is
/// shorter than `alert_days`.
pub struct CreditWatch {
    pool: SqlitePool,
    clock: Arc<dyn Clock>,
    source: Arc<dyn CreditSource>,
    sink: Arc<dyn AlertSink>,
    alert_days: f64,
    rate: ExchangeRate,
    /// When `check_due` next runs a check; `None` before the first. Held
    /// across the check, so two callers never check at once.
    next_check: tokio::sync::Mutex<Option<DateTime<Utc>>>,
}

impl CreditWatch {
    pub fn new(
        pool: SqlitePool,
        clock: Arc<dyn Clock>,
        source: Arc<dyn CreditSource>,
        sink: Arc<dyn AlertSink>,
        alert_days: f64,
        rate: ExchangeRate,
    ) -> CreditWatch {
        CreditWatch {
            pool,
            clock,
            source,
            sink,
            alert_days,
            rate,
            next_check: tokio::sync::Mutex::new(None),
        }
    }

    /// Runs `check` on the first call and then when due, in clock time: 24
    /// hours after a successful check, 1 hour after a failed one (so a
    /// provider outage costs one error an hour, not one a minute).
    pub async fn check_due(&self) -> anyhow::Result<()> {
        let mut next = self.next_check.lock().await;
        let now = self.clock.now();
        if next.is_some_and(|at| now < at) {
            return Ok(());
        }
        let checked = self.check().await;
        let wait = if checked.is_ok() {
            CHECK_EVERY_HOURS
        } else {
            RETRY_AFTER_FAILURE_HOURS
        };
        *next = Some(now + Duration::hours(wait));
        checked
    }

    /// Reads the last 7 days of spend and the balance, remembers the
    /// exchange rate, and alerts when the runway is below the threshold.
    pub async fn check(&self) -> anyhow::Result<()> {
        let now = self.clock.now();
        let spent: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(usd_micros), 0) FROM engine_spend WHERE at >= ? AND at <= ?",
        )
        .bind(to_db(now - Duration::days(7)))
        .bind(to_db(now))
        .fetch_one(&self.pool)
        .await?;
        let credit = self.source.credit().await?;
        anyhow::ensure!(
            usable_rate(credit.exchange_rate),
            "provider credit: the exchange rate is not a positive number"
        );
        self.rate.set(credit.exchange_rate);
        let days = runway_days(spent, credit.remaining_irt, credit.exchange_rate);
        tracing::info!(days, "provider balance runway");
        if days < self.alert_days {
            self.sink.send(Alert::BalanceRunway { days }).await;
        }
        Ok(())
    }
}
