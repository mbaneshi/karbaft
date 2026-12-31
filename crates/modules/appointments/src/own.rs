//! This module's own records on an open read or an open write: a function
//! that both call takes `&mut impl Own`, and needs no SQL for them.
//!
//! The forms here stand beside the older ones on a bare connection
//! (`browse::settings`, `messages::location_tz`) until their last caller has
//! moved.

use crate::switches::BookingSettings;
use chrono_tz::Tz;
use karb_core::sdk::{
    CommandError, Find, Read, Records, SqliteConnection, Tx, Value, anyhow, zone_in,
};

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
    db: &mut impl Own,
    type_: &str,
    id: &str,
) -> Result<Option<Value>, CommandError> {
    let row = db.records().get(type_, id).await?;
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

/// The site's booking settings; the defaults when none are stored.
pub(crate) async fn settings(db: &mut impl Own) -> Result<BookingSettings, CommandError> {
    let found = db
        .records()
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
    let place = data_of(db, "location", location).await.ok().flatten();
    let own = place.and_then(|p| p["timezone"].as_str()?.parse::<Tz>().ok());
    match own {
        Some(tz) => tz,
        None => zone_in(db.conn()).await.unwrap_or(chrono_tz::Asia::Tehran),
    }
}
