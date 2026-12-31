//! Which bookings the hourly pass has to look at: ids only.
//!
//! Why SQL: one of several statuses, a field that is missing and an OR, which
//! `Find` can't say; with it every coming booking was read whole, 0.7 s against 0.5 with 6,000.
//!
//! An id is a candidate, not a finding: the pass opens its write after this
//! and checks each booking again. A booking that is not JSON can't be stored.

use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// Booked, not yet reminded, still ahead at `?1` and on a day from `?2` to `?3`.
const TO_REMIND: &str = "
SELECT id FROM appointments_booking
WHERE json_extract(data, '$.status') IN ('booked', 'confirmed')
  AND json_extract(data, '$.reminded_at') IS NULL
  AND json_extract(data, '$.start_at') > ?1
  AND json_extract(data, '$.local_date') BETWEEN ?2 AND ?3
ORDER BY id LIMIT ?4";

/// A hold that has not lapsed at `?1`, or a booking still to be reminded that
/// is ahead then: each wants a job. The nearest first.
const WANTS_A_JOB: &str = "
SELECT id FROM appointments_booking
WHERE (json_extract(data, '$.status') = 'held'
       AND json_extract(data, '$.hold_expires_at') > ?1)
   OR (json_extract(data, '$.status') IN ('booked', 'confirmed')
       AND json_extract(data, '$.reminded_at') IS NULL
       AND json_extract(data, '$.start_at') > ?1)
ORDER BY json_extract(data, '$.start_at'), id LIMIT ?2";

/// The key of each job record whose booking is gone or no longer wants the job
/// at `?1`: `schedule::keeps` says the same.
const TO_FORGET: &str = "
SELECT j.key FROM appointments_job_at j
LEFT JOIN appointments_booking b ON b.id = substr(j.key, instr(j.key, ':') + 1)
WHERE NOT coalesce(CASE WHEN j.key LIKE 'hold:%'
  THEN json_extract(b.data, '$.status') = 'held'
  ELSE json_extract(b.data, '$.status') IN ('booked', 'confirmed')
       AND json_extract(b.data, '$.reminded_at') IS NULL
       AND json_extract(b.data, '$.start_at') > ?1 END, 0)
ORDER BY j.key LIMIT ?2";

/// At most `limit` bookings that may be due for their reminder at `now`, with
/// a local date in `days`.
pub(crate) async fn to_remind(
    read: &mut Read,
    now: &str,
    days: [String; 2],
    limit: u32,
) -> Result<Vec<String>, CommandError> {
    let [first, last] = days;
    Ok(sqlx::query_scalar(TO_REMIND)
        .bind(now)
        .bind(first)
        .bind(last)
        .bind(limit)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

/// At most `limit` bookings that want a job of their own at `now`.
pub(crate) async fn wants_a_job(
    read: &mut Read,
    now: &str,
    limit: u32,
) -> Result<Vec<String>, CommandError> {
    Ok(sqlx::query_scalar(WANTS_A_JOB)
        .bind(now)
        .bind(limit)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}

/// At most `limit` keys of job records that no booking wants at `now`.
pub(crate) async fn to_forget(
    read: &mut Read,
    now: &str,
    limit: u32,
) -> Result<Vec<String>, CommandError> {
    Ok(sqlx::query_scalar(TO_FORGET)
        .bind(now)
        .bind(limit)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}
