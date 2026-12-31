//! The list of coming and past bookings.
//!
//! Why SQL: an order and a limit by the moment, and names from three other
//! records, which `Find` can't say; about 200 ms with it, 70 so, at 20,000 bookings.
//!
//! A row that is not JSON: the database refuses to store such a booking,
//! service or provider (their indexes read into them). A place can be stored
//! broken: the list is an error when a booking it asks about names that place,
//! and does not notice it otherwise. A service, provider or place that is gone
//! leaves its part empty.

use karb_core::sdk::{CommandError, Read, anyhow, sqlx};

/// Still ahead at the second `?1`, soonest first.
const AHEAD: &str = "
SELECT b.id, b.updated_at,
       json_extract(b.data, '$.local_date'), json_extract(b.data, '$.start_at'),
       json_extract(b.data, '$.status'), json_extract(b.data, '$.tracking_code'),
       json_extract(b.data, '$.name'), json_extract(b.data, '$.mobile'),
       json_extract(s.data, '$.name'), json_extract(p.data, '$.name'),
       json_extract(l.data, '$.timezone')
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

/// Over at the second `?1`, newest first.
const PAST: &str = "
SELECT b.id, b.updated_at,
       json_extract(b.data, '$.local_date'), json_extract(b.data, '$.start_at'),
       json_extract(b.data, '$.status'), json_extract(b.data, '$.tracking_code'),
       json_extract(b.data, '$.name'), json_extract(b.data, '$.mobile'),
       json_extract(s.data, '$.name'), json_extract(p.data, '$.name'),
       json_extract(l.data, '$.timezone')
FROM appointments_booking b
LEFT JOIN appointments_service s ON s.id = json_extract(b.data, '$.service')
LEFT JOIN appointments_provider p ON p.id = json_extract(b.data, '$.provider')
LEFT JOIN appointments_location l ON l.id = json_extract(b.data, '$.location')
WHERE unixepoch(json_extract(b.data, '$.end_at')) < ?1
  AND json_extract(b.data, '$.status') <> 'held'
  AND (NOT ?2 OR json_extract(b.data, '$.status') IN
       ('booked', 'confirmed', 'pending_approval', 'pending_payment'))
ORDER BY unixepoch(json_extract(b.data, '$.start_at')) DESC, b.id
LIMIT ?3";

/// How many still ahead at the second `?1` wait for a confirmation.
const WAITING: &str = "
SELECT COUNT(*) FROM appointments_booking
WHERE unixepoch(json_extract(data, '$.end_at')) >= ?1
  AND json_extract(data, '$.status') = 'pending_approval'";

/// One booking of the list, as stored.
pub(crate) struct Listed {
    pub id: String,
    pub updated_at: String,
    pub local_date: String,
    pub start_at: String,
    pub status: String,
    pub tracking_code: String,
    pub name: String,
    pub mobile: String,
    pub service: String,
    pub provider: String,
    /// The place's zone; empty when it names none.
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
    #[rustfmt::skip]
    type Row = (String, String, Text, Text, Text, Text, Text, Text, Text, Text, Text);
    let rows: Vec<Row> = sqlx::query_as(if past { PAST } else { AHEAD })
        .bind(now)
        .bind(live)
        .bind(limit)
        .fetch_all(read.conn())
        .await
        .map_err(anyhow::Error::from)?;
    let listed = |r: Row| Listed {
        id: r.0,
        updated_at: r.1,
        local_date: r.2.unwrap_or_default(),
        start_at: r.3.unwrap_or_default(),
        status: r.4.unwrap_or_default(),
        tracking_code: r.5.unwrap_or_default(),
        name: r.6.unwrap_or_default(),
        mobile: r.7.unwrap_or_default(),
        service: r.8.unwrap_or_default(),
        provider: r.9.unwrap_or_default(),
        zone: r.10.unwrap_or_default(),
    };
    Ok(rows.into_iter().map(listed).collect())
}

/// How many bookings still ahead at `now` wait for a confirmation.
pub(crate) async fn waiting(read: &mut Read, now: i64) -> Result<i64, CommandError> {
    Ok(sqlx::query_scalar(WAITING)
        .bind(now)
        .fetch_one(read.conn())
        .await
        .map_err(anyhow::Error::from)?)
}
