//! Counts and one-row lookups the server's owner brief, task rules and booking
//! pages ask of the booking records. Direct calls from the server, like [`crate::first_missing_step`]
//! (a hook the module declares would replace them): read only, the same
//! answer whether the module is on or off, and only asked while it is on.
//! A stored row that is not JSON is an error, never left out.

use crate::own::{Own, data_of, parts, text};
use karb_core::sdk::{CommandError, Find, Value};
use std::collections::HashSet;

/// The bookings on `day` in one of `statuses`, of a provider that exists.
async fn bookings_on(db: &mut impl Own, day: &str, statuses: &[&str]) -> Result<i64, CommandError> {
    let on_day = Find::all().eq("local_date", day);
    let bookings = db.records().find("booking", &on_day).await?;
    let providers = db.records().find("provider", &Find::all()).await?;
    let known: HashSet<&str> = providers.iter().filter_map(|p| p["id"].as_str()).collect();
    let counted = |b: &&Value| {
        let is = |field: &str, ok: &dyn Fn(&str) -> bool| b["data"][field].as_str().is_some_and(ok);
        is("status", &|s| statuses.contains(&s)) && is("provider", &|p| known.contains(p))
    };
    Ok(bookings.iter().filter(counted).count() as i64)
}

/// The bookings the day screen shows for `day` (a local date, `YYYY-MM-DD`):
/// its statuses, and only those of a provider it has a column for.
pub async fn day_screen_bookings(db: &mut impl Own, day: &str) -> Result<i64, CommandError> {
    let shown = [
        "booked",
        "confirmed",
        "attended",
        "no_show",
        "pending_approval",
        "pending_payment",
    ];
    bookings_on(db, day, &shown).await
}

/// The bookings on `day` that still wait for the staff to confirm them
/// (booked, or pending approval), of a provider that exists.
pub async fn unconfirmed_bookings(db: &mut impl Own, day: &str) -> Result<i64, CommandError> {
    bookings_on(db, day, &["booked", "pending_approval"]).await
}

/// One booking's `data`, if the row exists.
pub async fn booking_data(db: &mut impl Own, id: &str) -> Result<Option<Value>, CommandError> {
    data_of(db, "booking", id).await
}

/// A booking's mobile number and local date (`YYYY-MM-DD`).
pub type BookingContact = (Option<String>, Option<String>);

/// One booking's [`BookingContact`], if the row exists.
pub async fn booking_contact(
    db: &mut impl Own,
    id: Option<&str>,
) -> Result<Option<BookingContact>, CommandError> {
    let Some(id) = id else {
        return Ok(None);
    };
    let Some(b) = data_of(db, "booking", id).await? else {
        return Ok(None);
    };
    Ok(Some((text(&b, "mobile")?, text(&b, "local_date")?)))
}

/// A booking waiting for approval: its id and its `data`.
pub type PendingBooking = (String, Value);

/// The bookings on `day` that wait for approval, in start order, then by id.
pub async fn pending_approvals(
    db: &mut impl Own,
    day: &str,
) -> Result<Vec<PendingBooking>, CommandError> {
    let waiting = Find::all()
        .eq("status", "pending_approval")
        .eq("local_date", day)
        .order_by("start_at");
    let rows = db.records().find("booking", &waiting).await?;
    rows.into_iter().map(parts).collect()
}

/// A provider's weekly hours rule as stored: weekday, start and end text.
pub type HoursRow = (String, String, String);

/// The weekly hours written for providers that are still valid, oldest first.
pub async fn provider_hours(db: &mut impl Own) -> Result<Vec<HoursRow>, CommandError> {
    let rows = db.records().find("availability_rule", &Find::all()).await?;
    let mut out = Vec::new();
    for row in rows {
        let (id, rule) = parts(row)?;
        if rule["provider"].is_null() || !rule["valid_until"].is_null() {
            continue;
        }
        let must = |field: &str| {
            text(&rule, field)?.ok_or_else(|| {
                CommandError::Other(karb_core::sdk::anyhow::anyhow!("{id}: no {field}"))
            })
        };
        out.push((must("weekday")?, must("start")?, must("end")?));
    }
    Ok(out)
}

/// Whether the site has any booking hours at all.
pub async fn has_any_hours(db: &mut impl Own) -> Result<bool, CommandError> {
    let n = db
        .records()
        .count("availability_rule", &Find::all())
        .await?;
    Ok(n > 0)
}
