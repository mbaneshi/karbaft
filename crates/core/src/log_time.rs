//! The latest time in the event log, without reading the whole log each time.

use sqlx::SqlitePool;
use std::sync::atomic::{AtomicI64, Ordering};

/// How far the log has been read. It is only ever added to.
#[derive(Default)]
pub(crate) struct LogTime(AtomicI64);

impl LogTime {
    /// The latest time among the events not seen yet; `None` without one. The
    /// last event alone would not do: written with the clock set back, it is
    /// not the latest.
    pub async fn newer(&self, pool: &SqlitePool) -> sqlx::Result<Option<String>> {
        let seen = self.0.load(Ordering::Relaxed);
        let (at, end): (Option<String>, Option<i64>) =
            sqlx::query_as("SELECT MAX(at), MAX(seq) FROM event_log WHERE seq > ?")
                .bind(seen)
                .fetch_one(pool)
                .await?;
        self.0.fetch_max(end.unwrap_or(0), Ordering::Relaxed);
        Ok(at)
    }
}
