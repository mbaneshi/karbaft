//! What the module's functions share to read its own records without SQL. They
//! take `&mut Records<'_>`, which a read and a write both have.
//!
//! The forms here stand beside the older ones on a bare connection
//! (`browse::settings`, `messages::location_tz`) until their last caller has
//! moved.

use crate::switches::BookingSettings;
use chrono_tz::Tz;
use karb_core::sdk::{CommandError, Find, Records, Tx, Value, anyhow, zone_in};
use std::collections::HashMap;

/// A found row's id and data. Data that is not JSON is an error, not `null`.
pub(crate) fn parts(mut row: Value) -> Result<(String, Value), CommandError> {
    let id = row["id"].as_str().unwrap_or_default().to_owned();
    match row["data"].take() {
        Value::Null => Err(CommandError::Other(anyhow::anyhow!(
            "{id}: its data is not JSON"
        ))),
        data => Ok((id, data)),
    }
}

/// A found row's id, data and version, for a write that follows.
pub(crate) fn versioned(row: Value) -> Result<(String, Value, i64), CommandError> {
    let version = row["version"].as_i64().unwrap_or_default();
    let (id, data) = parts(row)?;
    Ok((id, data, version))
}

/// The booking `id`'s data and version, if it exists.
pub(crate) async fn booking(
    records: &mut Records<'_>,
    id: &str,
) -> Result<Option<(Value, i64)>, CommandError> {
    let row = records
        .get("booking", id)
        .await?
        .map(versioned)
        .transpose()?;
    Ok(row.map(|(_, data, version)| (data, version)))
}

/// The data of the record `id`, if it exists.
pub(crate) async fn data_of(
    records: &mut Records<'_>,
    type_: &str,
    id: &str,
) -> Result<Option<Value>, CommandError> {
    let row = records.get(type_, id).await?;
    Ok(row.map(parts).transpose()?.map(|(_, data)| data))
}

/// The text in `field`; `None` when it is missing or null, an error when it
/// is something else.
pub(crate) fn text(data: &Value, field: &str) -> Result<Option<String>, CommandError> {
    match &data[field] {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s.clone())),
        _ => Err(CommandError::Other(anyhow::anyhow!("{field}: not a text"))),
    }
}

/// The booking an earlier call made with `key`, if any: its id and data. `ge`
/// and `le` in place of `eq`, which SQLite does not answer from the unique
/// index on the key (it holds only rows with one): that would read every
/// booking.
pub(crate) async fn booking_of_key(
    records: &mut Records<'_>,
    key: &str,
) -> Result<Option<(String, Value)>, CommandError> {
    let same = Find::all()
        .ge("idempotency_key", key)
        .le("idempotency_key", key);
    let found = records.find("booking", &same).await?;
    found.into_iter().next().map(parts).transpose()
}

/// The text in `field` of every record of `type_`, by id; empty where a record
/// has none.
pub(crate) async fn texts(
    records: &mut Records<'_>,
    type_: &str,
    field: &str,
) -> Result<HashMap<String, String>, CommandError> {
    let rows = records.find(type_, &Find::all()).await?;
    let one = |row| {
        let (id, data) = parts(row)?;
        Ok((id, text(&data, field)?.unwrap_or_default()))
    };
    rows.into_iter().map(one).collect()
}

/// The timezone of every place that names one, by the place's id.
pub(crate) async fn zones(records: &mut Records<'_>) -> Result<HashMap<String, Tz>, CommandError> {
    let named = texts(records, "location", "timezone").await?;
    let known = |(id, z): (String, String)| Some((id, z.parse::<Tz>().ok()?));
    Ok(named.into_iter().filter_map(known).collect())
}

/// The site's booking settings; the defaults when none are stored.
pub(crate) async fn stored_settings(
    records: &mut Records<'_>,
) -> Result<BookingSettings, CommandError> {
    let found = records
        .find_as::<BookingSettings>("booking_settings", &Find::all().limit(1))
        .await?;
    match found.into_iter().next() {
        Some(stored) => stored.map_err(|e| CommandError::Other(e.into())),
        None => Ok(BookingSettings::default()),
    }
}

/// The zone a place names; `None` when it names none, is gone or can't be read.
pub(crate) async fn place_zone(records: &mut Records<'_>, place: &str) -> Option<Tz> {
    let place = data_of(records, "location", place).await.ok().flatten()?;
    place["timezone"].as_str()?.parse().ok()
}

/// The booking's location timezone, else the site's.
pub(crate) async fn zone_of_place(tx: &mut Tx, location: &str) -> Tz {
    match place_zone(&mut tx.records(), location).await {
        Some(tz) => tz,
        None => zone_in(tx.conn()).await.unwrap_or(chrono_tz::Asia::Tehran),
    }
}
