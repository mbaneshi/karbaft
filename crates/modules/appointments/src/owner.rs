//! What waits for the owner here (today's bookings, for the brief) and what
//! booking still lacks before its pages open.

use karb_core::sdk::{Db, OwnerWork, Waiting, anyhow, async_trait};

pub(crate) struct Bookings {
    pub(crate) db: Db,
}

#[async_trait]
impl OwnerWork for Bookings {
    async fn waiting(&self, day: &str) -> anyhow::Result<Vec<Waiting>> {
        let mut read = self.db.read().await?;
        let count = crate::counts::day_screen_bookings(read.conn(), day).await?;
        Ok(vec![Waiting {
            count,
            late: 0,
            oldest: None,
            noun: "نوبت امروز",
            short: "نوبت امروز",
            late_word: "",
            optional: false,
            href: "admin/appointments",
            read: "booking:read",
        }])
    }

    async fn first_missing(&self) -> anyhow::Result<Option<Option<&'static str>>> {
        let mut read = self.db.read().await?;
        Ok(crate::readiness::first_missing_step(read.conn())
            .await?
            .map(Some))
    }
}
