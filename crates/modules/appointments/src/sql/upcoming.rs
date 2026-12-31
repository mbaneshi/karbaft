//! The list of coming and past bookings.
//!
//! Why SQL: an order and a limit by the moment, and names from three other
//! records, which `Find` can't say; about 200 ms with it, under 1 so, at 20,000 bookings.
//!
//! A row that is not JSON: the database refuses to store such a booking,
//! service or provider (their indexes read into them). A place can be stored
//! broken: the list is an error when a booking it asks about names that place,
//! and does not notice it otherwise. A service, provider or place that is gone
//! leaves its part empty.
//!
//! Both lists and the count use the indexes of `crate::upcoming::SETUP`.

use karb_core::sdk::{CommandError, Read, Value, anyhow, sqlx};

/// Still ahead at the second `?1`, soonest first.
const AHEAD: &str = "
SELECT b.id, b.data, b.updated_at, json_extract(s.data, '$.name'),
       json_extract(p.data, '$.name'), json_extract(l.data, '$.timezone')
FROM appointments_booking b
LEFT JOIN appointments_service s ON s.id = json_extract(b.data, '$.service')
LEFT JOIN appointments_provider p ON p.id = json_extract(b.data, '$.provider')
LEFT JOIN appointments_location l ON l.id = json_extract(b.data, '$.location')
WHERE unixepoch(json_extract(b.data, '$.end_at')) >= ?1
  AND json_extract(b.data, '$.status') <> 'held'
  AND (NOT ?2 OR json_extract(b.data, '$.status') IN
       ('booked', 'confirmed', 'pending_approval', 'pending_payment'))
ORDER BY unixepoch(json_extract(b.data, '$.start_at')), b.id
LIMIT ?3";

/// Over at the second `?1`, newest first. The `+` leaves the index by the end
/// out: nearly every booking is over, so the one by the start is walked. The
/// end comes last: the status is in that index, the end only in the booking.
const PAST: &str = "
SELECT b.id, b.data, b.updated_at, json_extract(s.data, '$.name'),
       json_extract(p.data, '$.name'), json_extract(l.data, '$.timezone')
FROM appointments_booking b
LEFT JOIN appointments_service s ON s.id = json_extract(b.data, '$.service')
LEFT JOIN appointments_provider p ON p.id = json_extract(b.data, '$.provider')
LEFT JOIN appointments_location l ON l.id = json_extract(b.data, '$.location')
WHERE json_extract(b.data, '$.status') <> 'held'
  AND (NOT ?2 OR json_extract(b.data, '$.status') IN
       ('booked', 'confirmed', 'pending_approval', 'pending_payment'))
  AND +unixepoch(json_extract(b.data, '$.end_at')) < ?1
ORDER BY unixepoch(json_extract(b.data, '$.start_at')) DESC, b.id
LIMIT ?3";

/// How many still ahead at the second `?1` wait for a confirmation.
const WAITING: &str = "
SELECT COUNT(*) FROM appointments_booking
WHERE unixepoch(json_extract(data, '$.end_at')) >= ?1
  AND json_extract(data, '$.status') = 'pending_approval'";

/// One booking of the list.
pub(crate) struct Listed {
    pub id: String,
    pub data: Value,
    pub updated_at: String,
    /// The names of its service and provider and its place's zone; empty when
    /// one is gone or has none.
    pub service: String,
    pub provider: String,
    pub zone: String,
}

/// At most `limit` bookings that are over at `now`, or still ahead; with
/// `live` without the cancelled, attended and missed ones.
pub(crate) async fn listed(
    read: &mut Read,
    now: i64,
    past: bool,
    live: bool,
    limit: u32,
) -> Result<Vec<Listed>, CommandError> {
    type Text = Option<String>;
    type Row = (String, String, String, Text, Text, Text);
    let list = if past {
        sqlx::query_as(PAST)
    } else {
        sqlx::query_as(AHEAD)
    };
    let list = list.bind(now).bind(live).bind(limit);
    let rows: Vec<Row> = list
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    let listed = |(id, data, updated_at, service, provider, zone): Row| {
        Ok(Listed {
            id,
            data: serde_json::from_str(&data).map_err(anyhow::Error::from)?,
            updated_at,
            service: service.unwrap_or_default(),
            provider: provider.unwrap_or_default(),
            zone: zone.unwrap_or_default(),
        })
    };
    rows.into_iter().map(listed).collect()
}

/// How many bookings still ahead at `now` wait for a confirmation.
pub(crate) async fn waiting(read: &mut Read, now: i64) -> Result<i64, CommandError> {
    Ok(sqlx::query_scalar(WAITING)
        .bind(now)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}
