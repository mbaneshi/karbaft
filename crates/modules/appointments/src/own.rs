//! What the module's functions share to read its own records without SQL. A
//! function that needs only records takes `&mut Records<'_>`, which a read and
//! a write both have; one that needs the connection too takes `&mut impl Own`,
//! until nothing does.
//!
//! The forms here stand beside the older ones on a bare connection
//! (`browse::settings`, `messages::location_tz`) until their last caller has
//! moved.

use crate::switches::BookingSettings;
use chrono_tz::Tz;
use karb_core::sdk::{
    CommandError, Find, Read, Records, SqliteConnection, Tx, Value, anyhow, zone_in,
};
use std::collections::HashMap;

/// A [`Read`] or a [`Tx`].
pub trait Own: Send {
    /// For what is not a record of this module.
    fn conn(&mut self) -> &mut SqliteConnection;
    fn records(&mut self) -> Records<'_>;
}

impl Own for Read {
    fn conn(&mut self) -> &mut SqliteConnection {
        Read::conn(self)
    }
    fn records(&mut self) -> Records<'_> {
        Read::records(self)
    }
}

impl Own for Tx {
    fn conn(&mut self) -> &mut SqliteConnection {
        Tx::conn(self)
    }
    fn records(&mut self) -> Records<'_> {
        Tx::records(self)
    }
}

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

/// The text in `field` of every record of `type_`, by id; one without it is an
/// error.
pub(crate) async fn texts(
    records: &mut Records<'_>,
    type_: &str,
    field: &str,
) -> Result<HashMap<String, String>, CommandError> {
    let rows = records.find(type_, &Find::all()).await?;
    let one = |row| {
        let (id, data) = parts(row)?;
        match text(&data, field)? {
            Some(t) => Ok((id, t)),
            None => Err(CommandError::Other(anyhow::anyhow!("{id}: no {field}"))),
        }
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
pub(crate) async fn settings(records: &mut Records<'_>) -> Result<BookingSettings, CommandError> {
    let found = records
        .find_as::<BookingSettings>("booking_settings", &Find::all().limit(1))
        .await?;
    match found.into_iter().next() {
        Some(stored) => stored.map_err(|e| CommandError::Other(e.into())),
        None => Ok(BookingSettings::default()),
    }
}

/// The booking's location timezone, else the site's; a place that cannot be
/// read counts as one without a timezone.
pub(crate) async fn location_tz(db: &mut impl Own, location: &str) -> Tz {
    let place = data_of(&mut db.records(), "location", location)
        .await
        .ok()
        .flatten();
    let own = place.and_then(|p| p["timezone"].as_str()?.parse::<Tz>().ok());
    match own {
        Some(tz) => tz,
        None => zone_in(db.conn()).await.unwrap_or(chrono_tz::Asia::Tehran),
    }
}
