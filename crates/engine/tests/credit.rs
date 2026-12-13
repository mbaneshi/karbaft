//! Runway arithmetic and the production cost model.

use karb_core::capability::AiUsage;
use karb_engine::credit::{ExchangeRate, ProviderCost, runway_days};
use karb_engine::{Budgets, CostModel};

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
