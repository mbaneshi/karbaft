use chrono::{DateTime, Utc};

pub fn now_utc() -> DateTime<Utc> {
    Utc::now()
}

/// Fixed-width UTC timestamp, so lexical order equals time order.
pub fn to_db(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

/// Whether `s` is a moment exactly as [`to_db`] writes it.
pub(crate) fn is_db_time(s: &str) -> bool {
    DateTime::parse_from_rfc3339(s).is_ok_and(|t| to_db(t.to_utc()) == s)
}

/// The only source of "now" for commands: reached through `Ctx`, never a global.
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        now_utc()
    }
}

/// A clock frozen at one instant, for tests.
pub struct FixedClock(pub DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}
