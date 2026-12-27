//! Counts and one-row lookups the server's owner brief, task rules and booking
//! pages ask of the booking tables. Direct calls from the server, like [`crate::first_missing_step`]
//! (a hook the module declares would replace them): read only, the same
//! answer whether the module is on or off, and only asked while it is on.

use karb_core::sdk::{SqliteConnection, sqlx};

/// The bookings the day screen shows for `day` (a local date, `YYYY-MM-DD`):
/// its statuses, and only those of a provider it has a column for.
pub async fn day_screen_bookings(conn: &mut SqliteConnection, day: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments_booking
         WHERE json_extract(data, '$.local_date') = ?
           AND json_extract(data, '$.status') IN
               ('booked','confirmed','attended','no_show','pending_approval','pending_payment')
           AND json_extract(data, '$.provider') IN (SELECT id FROM appointments_provider)",
    )
    .bind(day)
    .fetch_one(&mut *conn)
    .await
}

/// The bookings on `day` that still wait for the staff to confirm them
/// (booked, or pending approval), of a provider that exists.
pub async fn unconfirmed_bookings(conn: &mut SqliteConnection, day: &str) -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "SELECT COUNT(*) FROM appointments_booking
         WHERE json_extract(data, '$.local_date') = ?
           AND json_extract(data, '$.status') IN ('booked', 'pending_approval')
           AND json_extract(data, '$.provider') IN (SELECT id FROM appointments_provider)",
    )
    .bind(day)
    .fetch_one(&mut *conn)
    .await
}

/// One booking's `data` as stored (JSON text), if the row exists.
pub async fn booking_data(conn: &mut SqliteConnection, id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT data FROM appointments_booking WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *conn)
        .await
}

/// A booking's mobile number and local date (`YYYY-MM-DD`).
pub type BookingContact = (Option<String>, Option<String>);

/// One booking's [`BookingContact`], if the row exists.
pub async fn booking_contact(
    conn: &mut SqliteConnection,
    id: Option<&str>,
) -> sqlx::Result<Option<BookingContact>> {
    sqlx::query_as(
        "SELECT json_extract(data, '$.mobile'), json_extract(data, '$.local_date')
         FROM appointments_booking WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(&mut *conn)
    .await
}

/// A booking waiting for approval: its id and its `data` as stored (JSON text).
pub type PendingBooking = (String, String);

/// The bookings on `day` that wait for approval, in start order.
pub async fn pending_approvals(
    conn: &mut SqliteConnection,
    day: &str,
) -> sqlx::Result<Vec<PendingBooking>> {
    sqlx::query_as(
        "SELECT id, data FROM appointments_booking
         WHERE json_extract(data, '$.status') = 'pending_approval'
           AND json_extract(data, '$.local_date') = ?
         ORDER BY json_extract(data, '$.start_at'), id",
    )
    .bind(day)
    .fetch_all(&mut *conn)
    .await
}

/// A provider's weekly hours rule as stored: weekday, start and end text.
pub type HoursRow = (String, String, String);

/// The weekly hours written for providers that are still valid.
pub async fn provider_hours(conn: &mut SqliteConnection) -> sqlx::Result<Vec<HoursRow>> {
    sqlx::query_as(
        "SELECT json_extract(data, '$.weekday'), json_extract(data, '$.start'),
                json_extract(data, '$.end')
         FROM appointments_availability_rule
         WHERE json_extract(data, '$.provider') IS NOT NULL
           AND json_extract(data, '$.valid_until') IS NULL",
    )
    .fetch_all(&mut *conn)
    .await
}

/// Whether the site has any booking hours at all.
pub async fn has_any_hours(conn: &mut SqliteConnection) -> sqlx::Result<bool> {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM appointments_availability_rule)")
        .fetch_one(&mut *conn)
        .await
}
