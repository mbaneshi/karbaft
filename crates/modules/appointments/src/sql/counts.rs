//! How many bookings a day has, for the owner's brief and the task rules.
//!
//! Why SQL: one of several statuses and a provider that exists, which `Find`
//! can't say; with it every booking of the day was read whole, 43 ms against 29 at 20,000.
//!
//! A row that is not JSON: the database refuses to store such a booking or
//! provider. A booking without a day, status or provider is not counted.

use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// What the day view shows of `?1`: `staff::SHOWN`.
const SHOWN: &str = "
SELECT COUNT(*) FROM appointments_booking
WHERE json_extract(data, '$.local_date') = ?1
  AND json_extract(data, '$.status') IN
      ('booked', 'confirmed', 'attended', 'no_show', 'pending_approval', 'pending_payment')
  AND json_extract(data, '$.provider') IN (SELECT id FROM appointments_provider)";

/// What still waits on `?1` for the staff to confirm it.
const UNCONFIRMED: &str = "
SELECT COUNT(*) FROM appointments_booking
WHERE json_extract(data, '$.local_date') = ?1
  AND json_extract(data, '$.status') IN ('booked', 'pending_approval')
  AND json_extract(data, '$.provider') IN (SELECT id FROM appointments_provider)";

/// The bookings the day screen shows for `day` (a local date, `YYYY-MM-DD`):
/// its statuses, and only those of a provider it has a column for.
/// Asked once by the brief on the dashboard's home and once by the day's sent
/// brief; no visitor waits for it.
pub async fn day_screen_bookings(read: &mut Read, day: &str) -> Result<i64, CommandError> {
    Ok(sqlx::query_scalar(SHOWN)
        .bind(day)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

/// The bookings on `day` that still wait for the staff to confirm them
/// (booked, or pending approval), of a provider that exists.
/// Asked every ten minutes by the task rules' job, where the owner switched
/// that rule on.
pub async fn unconfirmed_bookings(read: &mut Read, day: &str) -> Result<i64, CommandError> {
    Ok(sqlx::query_scalar(UNCONFIRMED)
        .bind(day)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

#[cfg(test)]
mod tests {
    /// The brief counts what the day view shows: one list, written twice.
    #[test]
    fn the_brief_counts_the_statuses_the_day_view_shows() {
        let list = super::SHOWN.split_once("'$.status') IN").unwrap().1;
        let list = &list[..list.find(')').unwrap()];
        let counted: Vec<&str> = list.split('\'').skip(1).step_by(2).collect();
        assert_eq!(counted, crate::staff::SHOWN);
    }
}
