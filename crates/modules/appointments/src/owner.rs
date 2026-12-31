//! What waits for the owner here (today's bookings, for the brief) and what
//! booking still lacks before its pages open.

use karb_core::sdk::{Db, Missing, Readiness, WaitingCount, WaitingCounts, anyhow, async_trait};

pub(crate) struct Bookings {
    pub(crate) db: Db,
}

#[async_trait]
impl WaitingCounts for Bookings {
    fn rights(&self) -> &[&'static str] {
        &["booking:read"]
    }

    async fn counts(&self, day: &str) -> anyhow::Result<Vec<WaitingCount>> {
        let mut read = self.db.read().await?;
        let count = crate::counts::day_screen_bookings(&mut read.records(), day).await?;
        Ok(vec![WaitingCount {
            count,
            late: 0,
            oldest: None,
            noun: "appointments.owner.today",
            short: "appointments.owner.today",
            late_word: "",
            optional: false,
            href: "admin/appointments",
            read: "booking:read",
        }])
    }
}

#[async_trait]
impl Readiness for Bookings {
    async fn missing(&self) -> anyhow::Result<Missing> {
        let mut read = self.db.read().await?;
        Ok(crate::readiness::first_missing_step(read.conn())
            .await?
            .map_or(Missing::Nothing, Missing::Step))
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    ("fa", &[("appointments.owner.today", "نوبت امروز")]),
    ("en", &[("appointments.owner.today", "bookings today")]),
    ("pt", &[("appointments.owner.today", "marcações de hoje")]),
];
