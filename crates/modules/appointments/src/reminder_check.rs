//! The last look at a queued reminder, right before it is sent: the booking
//! is still booked or confirmed, still ahead, and at the day and time the
//! text names. Otherwise the message is dropped, with a reason that holds no
//! name or number. A reminder queued before this check existed is not asked
//! about.

use crate::messages::location_tz;
use crate::schedule::REMINDED;
use chrono::{DateTime, Duration, NaiveDate, Utc};
use karb_core::sdk::outbox::{Delivery, DeliveryCheck};
use karb_core::sdk::{Db, Value, anyhow, async_trait, sqlx};

/// What each queued reminder was written for.
pub const SETUP: &str = "CREATE TABLE IF NOT EXISTS appointments_queued (outbox_id TEXT PRIMARY KEY, booking TEXT NOT NULL, start_at TEXT NOT NULL);";

const CHANGED: &str = "یادآوری فرستاده نشد: نوبت لغو شده است";
const MOVED: &str = "یادآوری فرستاده نشد: زمان نوبت عوض شده است";
const LATE: &str = "یادآوری فرستاده نشد: وقت آن گذشته است";

pub(crate) struct ReminderCheck {
    pub db: Db,
}

#[async_trait]
impl DeliveryCheck for ReminderCheck {
    async fn check(&self, id: &str, now: DateTime<Utc>) -> anyhow::Result<Delivery> {
        let mut read = self.db.read().await?;
        // Written in the transaction that queued the message: a missing row
        // is a fault, and the message waits.
        let (booking, start_at): (String, String) =
            sqlx::query_as("SELECT booking, start_at FROM appointments_queued WHERE outbox_id = ?")
                .bind(id)
                .fetch_one(read.conn())
                .await?;
        let data: Option<String> =
            sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
                .bind(&booking)
                .fetch_optional(read.conn())
                .await?;
        let drop = |why: &str| Ok(Delivery::Drop(why.to_owned()));
        let Some(data) = data else {
            return drop(CHANGED);
        };
        let data: Value = serde_json::from_str(&data)?;
        if !data["status"]
            .as_str()
            .is_some_and(|s| REMINDED.contains(&s))
        {
            return drop(CHANGED);
        }
        if data["start_at"].as_str() != Some(start_at.as_str()) {
            return drop(MOVED);
        }
        // The text says "tomorrow": it goes only on the day before.
        let tz = location_tz(read.conn(), data["location"].as_str().unwrap_or_default()).await;
        let tomorrow = now.with_timezone(&tz).date_naive() + Duration::days(1);
        let day = data["local_date"]
            .as_str()
            .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        if day != Some(tomorrow) {
            return drop(LATE);
        }
        Ok(Delivery::Send)
    }
}
