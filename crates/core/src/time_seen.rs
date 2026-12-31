//! The latest time the site has seen, as its database tells it, and the time
//! the gate goes by.

use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Default)]
pub(crate) struct TimeSeen {
    floor: Mutex<Floor>,
    /// How far the event log has been read, and the latest time up to there.
    /// The log only grows, so each look reads what is new.
    log: Mutex<(i64, Option<String>)>,
}

impl TimeSeen {
    /// The time to go by when the clock says `wall`.
    pub(crate) fn now(&self, wall: DateTime<Utc>) -> DateTime<Utc> {
        let mut floor = self.floor.lock().expect("gate floor");
        floor.read(wall, Instant::now())
    }

    /// Raises the floor to the latest time the database tells of, which
    /// outlives a restart. Every look gives that time again.
    pub(crate) async fn look(&self, pool: &SqlitePool) -> anyhow::Result<()> {
        if let Some(last) = self.latest(pool).await? {
            self.now(DateTime::parse_from_rfc3339(&last)?.with_timezone(&Utc));
        }
        Ok(())
    }

    /// Of the latest event and the latest start of a period. A renewal's
    /// start is left out: it is the end of the period before it, and may be
    /// still to come.
    async fn latest(&self, pool: &SqlitePool) -> sqlx::Result<Option<String>> {
        let from = self.log.lock().expect("time seen").0;
        let (read, event): (Option<i64>, Option<String>) =
            sqlx::query_as("SELECT MAX(seq), MAX(at) FROM event_log WHERE seq > ?")
                .bind(from)
                .fetch_one(pool)
                .await?;
        let start: Option<String> = sqlx::query_scalar(
            "SELECT MAX(starts_at) FROM site_entitlement e
             WHERE NOT EXISTS (SELECT 1 FROM site_entitlement b
               WHERE b.feature = e.feature AND b.id < e.id AND b.expires_at = e.starts_at)",
        )
        .fetch_one(pool)
        .await?;
        let mut log = self.log.lock().expect("time seen");
        log.0 = log.0.max(read.unwrap_or(from));
        log.1 = log.1.take().max(event);
        Ok(log.1.clone().max(start))
    }
}

/// The latest time the gate has seen. A clock set back reads as that time
/// plus what has passed since it was seen, so access neither ends early nor
/// runs longer.
#[derive(Default)]
struct Floor(Option<(DateTime<Utc>, Instant)>);

impl Floor {
    fn read(&mut self, wall: DateTime<Utc>, tick: Instant) -> DateTime<Utc> {
        match self.0 {
            Some((at, since)) if wall < at => {
                at + Duration::from_std(tick - since).unwrap_or_default()
            }
            _ => {
                self.0 = Some((wall, tick));
                wall
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_set_back_reads_as_the_time_seen_plus_what_passed_since() {
        let wall: DateTime<Utc> = "2026-12-22T08:00:00Z".parse().expect("a time");
        let tick = Instant::now();
        let hour = std::time::Duration::from_secs(3600);
        let mut floor = Floor::default();
        assert_eq!(floor.read(wall, tick), wall);
        let back = wall - Duration::days(40);
        assert_eq!(floor.read(back, tick), wall, "it does not go back");
        let later = floor.read(back + Duration::hours(1), tick + hour);
        assert_eq!(later, wall + Duration::hours(1), "and it keeps going");
        let ahead = wall + Duration::days(1);
        assert_eq!(floor.read(ahead, tick + hour), ahead);
    }
}
