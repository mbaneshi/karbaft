//! How often an address may try, kept in memory, and which address is
//! asking. Forms, booking, sign-in and the keyed doors count with these.

use crate::app::AppState;
use axum::{
    extract::{ConnectInfo, FromRequestParts},
    http::request::Parts,
};
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;

/// Per-key sliding-window limit, kept in memory. Memory is bounded: expired
/// keys are pruned periodically and whenever the map is full; when it is
/// still full a new key is refused (fail closed) rather than evicting a
/// live one, which would let a flood of addresses reset everyone's count.
pub struct RateLimiter {
    limit: usize,
    window: Duration,
    max_keys: usize,
    inner: Mutex<Hits>,
}

#[derive(Default)]
struct Hits {
    by_key: HashMap<String, VecDeque<DateTime<Utc>>>,
    calls: u32,
}

const PRUNE_EVERY: u32 = 256;

impl RateLimiter {
    pub fn new(limit: usize, window: Duration, max_keys: usize) -> RateLimiter {
        RateLimiter {
            limit,
            window,
            max_keys,
            inner: Mutex::new(Hits::default()),
        }
    }

    /// Form intake: 5 submissions per 10 minutes per address, 10 000 addresses.
    pub fn intake() -> RateLimiter {
        RateLimiter::new(5, Duration::minutes(10), 10_000)
    }

    /// Booking holds and code confirms: 30 per 10 minutes per address,
    /// generous because one visitor may retry a typo or a code, and many
    /// users share one IPv4 behind carrier NAT (spec §5.5).
    pub fn booking() -> RateLimiter {
        RateLimiter::new(30, Duration::minutes(10), 10_000)
    }

    /// Failed sign-ins: 10 per 15 minutes per client address (#53).
    pub fn login_by_ip() -> RateLimiter {
        RateLimiter::new(10, Duration::minutes(15), 10_000)
    }

    /// Failed sign-ins: 20 per 15 minutes per username, from any address.
    pub fn login_by_user() -> RateLimiter {
        RateLimiter::new(20, Duration::minutes(15), 10_000)
    }

    /// Records a hit for `key` at `now`; false when over the limit (the
    /// refused hit is not recorded).
    pub fn allow(&self, key: &str, now: DateTime<Utc>) -> bool {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let cutoff = now - self.window;
        h.calls = h.calls.wrapping_add(1);
        let full = h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key);
        if full || h.calls.is_multiple_of(PRUNE_EVERY) {
            h.by_key.retain(|_, q| {
                while q.front().is_some_and(|t| *t <= cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
            if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
                return false;
            }
        }
        let q = h.by_key.entry(key.to_owned()).or_default();
        while q.front().is_some_and(|t| *t <= cutoff) {
            q.pop_front();
        }
        if q.len() >= self.limit {
            if q.is_empty() {
                // A zero limit: leave no empty entry behind.
                h.by_key.remove(key);
            }
            return false;
        }
        q.push_back(now);
        true
    }

    /// How long until `key` may try again, when it is at its limit now.
    /// Records nothing: pair with [`RateLimiter::record`] to count only
    /// some outcomes (e.g. failed logins).
    pub fn retry_after(&self, key: &str, now: DateTime<Utc>) -> Option<Duration> {
        if self.limit == 0 {
            // A zero limit refuses everything: there is never a free slot.
            return Some(self.window);
        }
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let cutoff = now - self.window;
        let q = h.by_key.get_mut(key)?;
        while q.front().is_some_and(|t| *t <= cutoff) {
            q.pop_front();
        }
        if q.len() < self.limit {
            return None;
        }
        q.front().map(|oldest| *oldest + self.window - now)
    }

    /// Counts one event for `key`. When the map is full of live keys the
    /// event is dropped rather than evicting another key.
    pub fn record(&self, key: &str, now: DateTime<Utc>) {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        let cutoff = now - self.window;
        if h.by_key.len() >= self.max_keys && !h.by_key.contains_key(key) {
            h.by_key.retain(|_, q| {
                while q.front().is_some_and(|t| *t <= cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
            if h.by_key.len() >= self.max_keys {
                return;
            }
        }
        h.by_key.entry(key.to_owned()).or_default().push_back(now);
    }

    /// Takes back the most recent hit for `key` (a reservation by
    /// [`RateLimiter::allow`] that was not used). No-op when there is none.
    pub fn refund(&self, key: &str) {
        let mut h = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(q) = h.by_key.get_mut(key) {
            q.pop_back();
            if q.is_empty() {
                h.by_key.remove(key);
            }
        }
    }

    /// Number of keys held (for tests and metrics).
    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .by_key
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The rate-limit key: the TCP peer, or with `trust_proxy` the last
/// `X-Forwarded-For` entry (the address our own proxy saw; earlier entries
/// are client-supplied). IPv6 is keyed by its /64, which one client
/// typically controls. Without connection info (in-process tests) the key is
/// `unknown`.
pub struct ClientKey(pub String);

impl FromRequestParts<AppState> for ClientKey {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Infallible> {
        let forwarded = state
            .config
            .trust_proxy
            .then(|| forwarded_for(parts))
            .flatten();
        let peer = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|c| c.0.ip());
        Ok(ClientKey(
            forwarded
                .or(peer)
                .map(ip_key)
                .unwrap_or_else(|| "unknown".to_owned()),
        ))
    }
}

fn forwarded_for(parts: &Parts) -> Option<IpAddr> {
    let last = parts
        .headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()?;
    last.to_str().ok()?.rsplit(',').next()?.trim().parse().ok()
}

fn ip_key(ip: IpAddr) -> String {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let s = v6.segments();
            format!("{:x}:{:x}:{:x}:{:x}::/64", s[0], s[1], s[2], s[3])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(secs: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000 + secs, 0).unwrap()
    }

    #[test]
    fn five_per_window_then_refused_until_it_slides() {
        let l = RateLimiter::intake();
        for i in 0..5 {
            assert!(l.allow("a", t(i)), "hit {i}");
        }
        assert!(!l.allow("a", t(10)));
        assert!(l.allow("b", t(10)), "other keys are independent");
        // The first hit (t=0) leaves the window at t=600.
        assert!(!l.allow("a", t(599)));
        assert!(l.allow("a", t(600)));
        assert!(!l.allow("a", t(600)), "window full again");
    }

    #[test]
    fn refund_takes_back_the_latest_hit() {
        let l = RateLimiter::new(2, Duration::minutes(10), 10);
        l.refund("a"); // nothing to take back
        assert!(l.is_empty());
        assert!(l.allow("a", t(0)));
        assert!(l.allow("a", t(5)));
        assert!(!l.allow("a", t(6)));
        l.refund("a");
        assert!(l.allow("a", t(7)), "the refunded slot is free again");
        assert!(!l.allow("a", t(8)));
        // The oldest hit stays: the window still slides from t=0.
        l.refund("a");
        assert!(l.retry_after("a", t(8)).is_none());
        l.refund("a");
        l.refund("a");
        assert!(l.is_empty(), "an emptied key is dropped");
    }

    #[test]
    fn zero_limit_refuses_always() {
        let l = RateLimiter::new(0, Duration::hours(1), 10);
        assert!(!l.allow("site", t(0)));
        assert!(!l.allow("site", t(1)));
        assert_eq!(l.retry_after("site", t(2)), Some(Duration::hours(1)));
        assert_eq!(l.retry_after("never-seen", t(2)), Some(Duration::hours(1)));
        assert!(l.is_empty());
    }

    #[test]
    fn memory_is_bounded() {
        let l = RateLimiter::new(5, Duration::minutes(10), 3);
        for k in ["a", "b", "c"] {
            assert!(l.allow(k, t(0)));
        }
        // Full of live keys: a new key is refused, known keys still work.
        assert!(!l.allow("d", t(1)));
        assert!(l.allow("a", t(1)));
        assert_eq!(l.len(), 3);
        // Once they expire, a new key prunes them.
        assert!(l.allow("d", t(1000)));
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn periodic_prune_drops_expired_keys() {
        let l = RateLimiter::new(5, Duration::minutes(10), 100_000);
        for i in 0..(PRUNE_EVERY - 1) {
            assert!(l.allow(&format!("k{i}"), t(0)));
        }
        assert_eq!(l.len(), PRUNE_EVERY as usize - 1);
        assert!(l.allow("late", t(1000)));
        assert_eq!(l.len(), 1);
    }

    #[test]
    fn ipv6_keyed_by_slash_64() {
        let a: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
        let b: IpAddr = "2001:db8:1:2:bbbb::2".parse().unwrap();
        assert_eq!(ip_key(a), ip_key(b));
        let mapped: IpAddr = "::ffff:203.0.113.7".parse().unwrap();
        assert_eq!(ip_key(mapped), "203.0.113.7");
    }

    #[test]
    fn record_counts_only_what_it_is_told_and_stays_bounded() {
        let now = Utc::now();
        let l = RateLimiter::new(2, Duration::minutes(15), 2);
        assert!(l.retry_after("a", now).is_none());
        l.record("a", now);
        assert!(l.retry_after("a", now).is_none());
        l.record("a", now);
        let wait = l.retry_after("a", now).expect("at the limit");
        assert_eq!(wait, Duration::minutes(15));
        // Full of live keys: a new key is not tracked, nothing is evicted.
        l.record("b", now);
        l.record("c", now);
        assert_eq!(l.len(), 2);
        assert!(l.retry_after("a", now).is_some());
        // After the window everything clears.
        assert!(l.retry_after("a", now + Duration::minutes(16)).is_none());
    }
}
