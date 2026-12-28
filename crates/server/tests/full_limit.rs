//! The wait a full limit gives is true: a moment before it is over the answer
//! is still no, and then it is yes.

use chrono::{DateTime, Duration, Utc};
use karb_server::forms::{BuyerLimits, RateLimiter};

fn t(secs: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + secs, 0).unwrap()
}

fn s(secs: i64) -> Duration {
    Duration::seconds(secs)
}

#[test]
fn a_key_at_its_limit_waits_for_its_oldest_hit() {
    let l = RateLimiter::new(2, s(600), 10);
    assert!(l.take("a", t(0)).is_ok());
    assert!(l.take("a", t(100)).is_ok());
    assert_eq!(l.take("a", t(200)), Err(s(400)));
    assert_eq!(l.take("a", t(599)), Err(s(1)));
    assert!(l.take("a", t(600)).is_ok());
}

/// Failures are counted after the fact, so calls at one moment can go past
/// the limit: enough of them must be gone, not only the first.
#[test]
fn a_key_past_its_limit_waits_until_there_is_room() {
    let l = RateLimiter::new(2, s(600), 10);
    for at in [0, 10, 20, 30] {
        l.record("a", t(at));
    }
    assert_eq!(l.retry_after("a", t(40)), Some(s(580)));
    assert_eq!(l.retry_after("a", t(619)), Some(s(1)));
    assert_eq!(l.retry_after("a", t(620)), None);
}

#[test]
fn a_new_key_without_room_waits_for_the_first_key_to_go() {
    let l = RateLimiter::new(5, s(600), 2);
    assert!(l.take("a", t(0)).is_ok());
    assert!(l.take("b", t(50)).is_ok());
    assert!(l.take("a", t(100)).is_ok());
    // `b` goes first: `a` was seen later.
    assert_eq!(l.take("c", t(200)), Err(s(450)));
    assert_eq!(l.take("c", t(649)), Err(s(1)));
    assert!(l.take("c", t(650)).is_ok());
}

#[test]
fn a_limit_of_nothing_tells_its_window() {
    let l = RateLimiter::new(0, s(600), 2);
    assert_eq!(l.take("a", t(0)), Err(s(600)));
}

#[test]
fn a_buyer_waits_for_the_bound_that_opens_last() {
    let l = BuyerLimits::new();
    let send = |subject: &str, at: i64| l.admit("ip", subject, true, t(at)).map(drop);
    for at in 0..5 {
        assert_eq!(send("cart", at), Ok(()));
    }
    assert_eq!(send("cart", 100), Err(s(500)), "this cart");
    for n in 0..15 {
        assert_eq!(send(&format!("other-{n}"), 200), Ok(()));
    }
    assert_eq!(send("new", 300), Err(s(300)), "20 new orders");

    // The sends are full until 600, this order's page until 900.
    let l = BuyerLimits::new();
    let note = |at: i64| l.admit("ip", "order", false, t(at)).map(drop);
    for at in [0, 300] {
        let sends = if at == 0 { 55 } else { 5 };
        for _ in 0..sends {
            let given = l.admit("ip", if at == 0 { "else" } else { "order" }, false, t(at));
            if at == 0 {
                l.release(given.ok().unwrap());
            }
        }
    }
    assert_eq!(note(500), Err(s(400)));
    assert_eq!(note(899), Err(s(1)));
    assert_eq!(note(900), Ok(()));
}
