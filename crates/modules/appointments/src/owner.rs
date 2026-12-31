//! What waits for the owner here (today's bookings, for the brief) and what
//! booking still lacks before its pages open.

use karb_core::sdk::{
    Db, Missing, OwnerStep, Readiness, WaitingCount, WaitingCounts, anyhow, async_trait,
};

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

    /// A pack's providers and hours take bookings from the first minute, so
    /// the owner is asked to check them. With providers and no hours the step
    /// is open until some are set. No step where there is neither.
    async fn owner_steps(&self) -> anyhow::Result<Vec<OwnerStep>> {
        let mut read = self.db.read().await?;
        let (hours, seeded, providers) = crate::readiness::hours_as_seeded(read.conn()).await?;
        let said = match (hours, seeded) {
            (false, _) if providers => OwnerStep::open,
            (false, _) => return Ok(Vec::new()),
            (true, true) => OwnerStep::seeded,
            (true, false) => OwnerStep::done,
        };
        Ok(vec![said("booking_hours", "/appointments/settings")])
    }
}

/// The brief's words for these lines, by key; the brief says them in Persian
/// today, English is here for when it speaks more.
pub(crate) const WORDS: &[(&str, &[(&str, &str)])] = &[
    ("fa", &[("appointments.owner.today", "نوبت امروز")]),
    ("en", &[("appointments.owner.today", "bookings today")]),
    ("pt", &[("appointments.owner.today", "marcações de hoje")]),
];
