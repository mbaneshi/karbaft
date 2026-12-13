//! Runway arithmetic and the production cost model.

use async_trait::async_trait;
use chrono::{DateTime, Duration, TimeZone, Utc};
use karb_core::capability::{AiUsage, CapabilityError};
use karb_core::clock::Clock;
use karb_engine::credit::{
    Credit, CreditSource, CreditWatch, ExchangeRate, ProviderCost, runway_days,
};
use karb_engine::{Budgets, CostModel, FakeAlertSink, schema};
use sqlx::sqlite::SqlitePoolOptions;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[test]
fn runway_is_remaining_usd_over_daily_spend() {
    // 7 USD over 7 days = 1 USD a day; 500,000 toman at 100,000 toman/USD = 5 USD.
    assert_eq!(runway_days(7_000_000, 500_000, 100_000.0), 5.0);
    assert_eq!(runway_days(14_000_000, 500_000, 100_000.0), 2.5);
}

#[test]
fn no_spend_means_infinite_runway() {
    assert_eq!(runway_days(0, 500_000, 100_000.0), f64::INFINITY);
    assert_eq!(runway_days(0, 0, 100_000.0), f64::INFINITY);
}

#[test]
fn unusable_exchange_rate_gives_no_runway_number() {
    for rate in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(runway_days(7_000_000, 500_000, rate).is_nan(), "{rate}");
    }
}

fn usage(cost_rial: Option<i64>) -> AiUsage {
    AiUsage {
        prompt_tokens: 1,
        completion_tokens: 1,
        cost_rial,
        model: "m".into(),
        provider: "avalai".into(),
        ..Default::default()
    }
}

fn cost(rate: &ExchangeRate) -> ProviderCost {
    ProviderCost::new(&Budgets::default(), rate.clone()).unwrap()
}

#[test]
fn estimate_comes_from_budgets() {
    let rate = ExchangeRate::default();
    // default estimate_per_call_usd = 0.01
    assert_eq!(cost(&rate).estimate(), 10_000);
    let b = Budgets {
        estimate_per_call_usd: 0.05,
        ..Budgets::default()
    };
    assert_eq!(ProviderCost::new(&b, rate).unwrap().estimate(), 50_000);
}

#[test]
fn unknown_cost_is_charged_the_flat_estimate() {
    let rate = ExchangeRate::default();
    let c = cost(&rate);
    assert_eq!(c.charge(None), (10_000, None));
    assert_eq!(c.charge(Some(&usage(None))), (10_000, None));
    // A rial amount but no exchange rate seen yet: still the estimate.
    assert_eq!(c.charge(Some(&usage(Some(1_000)))), (10_000, None));
}

#[test]
fn reported_rial_is_converted_with_the_latest_rate() {
    let rate = ExchangeRate::default();
    let c = cost(&rate);
    rate.set(100_000.0);
    // 1,000 rial = 100 toman = 0.001 USD.
    assert_eq!(c.charge(Some(&usage(Some(1_000)))), (1_000, Some(1_000)));
    // Fractions of a micro-dollar round up.
    rate.set(115_250.0);
    assert_eq!(c.charge(Some(&usage(Some(1)))), (1, Some(1)));
}

#[test]
fn unusable_estimate_is_refused() {
    for usd in [f64::NAN, f64::INFINITY, -0.01] {
        let b = Budgets {
            estimate_per_call_usd: usd,
            ..Budgets::default()
        };
        assert!(
            ProviderCost::new(&b, ExchangeRate::default()).is_err(),
            "{usd}"
        );
    }
}

struct ManualClock(Mutex<DateTime<Utc>>);

impl ManualClock {
    fn advance(&self, d: Duration) {
        *self.0.lock().unwrap() += d;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// Fails while `down` is set; counts every call.
#[derive(Default)]
struct FlakyCredit {
    down: AtomicBool,
    calls: AtomicUsize,
}

impl FlakyCredit {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl CreditSource for FlakyCredit {
    async fn credit(&self) -> Result<Credit, CapabilityError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.down.load(Ordering::SeqCst) {
            return Err(CapabilityError::Unavailable("down".into()));
        }
        Ok(Credit {
            remaining_irt: 500_000,
            exchange_rate: 100_000.0,
        })
    }
}

#[tokio::test]
async fn failed_check_is_retried_after_an_hour_successful_one_after_a_day() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    karb_core::db::MIGRATOR.run(&pool).await.unwrap();
    schema::setup(&pool).await.unwrap();
    let clock = Arc::new(ManualClock(Mutex::new(
        Utc.with_ymd_and_hms(2026, 12, 13, 9, 0, 0).unwrap(),
    )));
    let source = Arc::new(FlakyCredit::default());
    let watch = CreditWatch::new(
        pool,
        clock.clone(),
        source.clone(),
        Arc::new(FakeAlertSink::default()),
        7.0,
        ExchangeRate::default(),
    );

    // A failing source is asked again after one hour, not before.
    source.down.store(true, Ordering::SeqCst);
    assert!(watch.check_due().await.is_err());
    assert_eq!(source.calls(), 1);
    clock.advance(Duration::minutes(59));
    watch.check_due().await.unwrap();
    assert_eq!(source.calls(), 1);
    clock.advance(Duration::minutes(1));
    assert!(watch.check_due().await.is_err());
    assert_eq!(source.calls(), 2);

    // Once it succeeds, the next check waits a full day.
    source.down.store(false, Ordering::SeqCst);
    clock.advance(Duration::hours(1));
    watch.check_due().await.unwrap();
    assert_eq!(source.calls(), 3);
    clock.advance(Duration::hours(23) + Duration::minutes(59));
    watch.check_due().await.unwrap();
    assert_eq!(source.calls(), 3);
    clock.advance(Duration::minutes(1));
    watch.check_due().await.unwrap();
    assert_eq!(source.calls(), 4);
}
