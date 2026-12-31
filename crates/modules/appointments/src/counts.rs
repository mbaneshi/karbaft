//! Counts and one-row lookups the server's owner brief, task rules and booking
//! pages ask of the booking records. Direct calls from the server, like [`crate::first_missing_step`]
//! (a hook the module declares would replace them): read only, the same
//! answer whether the module is on or off, and only asked while it is on.
//! A stored row that is not JSON is an error, never left out. The counts of a
//! day are in `sql::counts`.

use crate::own::{data_of, parts, text};
use karb_core::sdk::{CommandError, Find, Records, Value};

/// One booking's `data`, if the row exists.
pub async fn booking_data(
    records: &mut Records<'_>,
    id: &str,
) -> Result<Option<Value>, CommandError> {
    data_of(records, "booking", id).await
}

/// A booking's mobile number and local date (`YYYY-MM-DD`).
pub type BookingContact = (Option<String>, Option<String>);

/// One booking's [`BookingContact`], if the row exists.
pub async fn booking_contact(
    records: &mut Records<'_>,
    id: Option<&str>,
) -> Result<Option<BookingContact>, CommandError> {
    let Some(id) = id else {
        return Ok(None);
    };
    let Some(b) = data_of(records, "booking", id).await? else {
        return Ok(None);
    };
    Ok(Some((text(&b, "mobile")?, text(&b, "local_date")?)))
}

/// A booking waiting for approval: its id and its `data`.
pub type PendingBooking = (String, Value);

/// The bookings on `day` that wait for approval, in start order, then by id.
pub async fn pending_approvals(
    records: &mut Records<'_>,
    day: &str,
) -> Result<Vec<PendingBooking>, CommandError> {
    let waiting = Find::all()
        .eq("status", "pending_approval")
        .eq("local_date", day)
        .order_by("start_at");
    let rows = records.find("booking", &waiting).await?;
    rows.into_iter().map(parts).collect()
}

/// A provider's weekly hours rule as stored: weekday, start and end text.
pub type HoursRow = (String, String, String);

/// The weekly hours written for providers that are still valid, oldest first.
/// A text the rule does not have is empty.
pub async fn provider_hours(records: &mut Records<'_>) -> Result<Vec<HoursRow>, CommandError> {
    let rows = records.find("availability_rule", &Find::all()).await?;
    let mut out = Vec::new();
    for row in rows {
        let (_, rule) = parts(row)?;
        if rule["provider"].is_null() || !rule["valid_until"].is_null() {
            continue;
        }
        let of = |field: &str| text(&rule, field).map(Option::unwrap_or_default);
        out.push((of("weekday")?, of("start")?, of("end")?));
    }
    Ok(out)
}

/// Whether the site has any booking hours at all.
pub async fn has_any_hours(records: &mut Records<'_>) -> Result<bool, CommandError> {
    let n = records.count("availability_rule", &Find::all()).await?;
    Ok(n > 0)
}
