//! The names a booking's public pages show, in one answer, for the server's
//! public booking pages. **Direct calls from the server**
//! (`karb-server`'s `booking_facts.rs`), not commands: they are asked while
//! the module is switched off too. They read only this module's records.

use crate::own::{Own, data_of, text};
use karb_core::sdk::{CommandError, Value};

/// What a booking's pages say about its service, place and provider. A field
/// is `None` when its row or the field is missing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookingNames {
    /// The service's name.
    pub service: Option<String>,
    /// The place's time zone (an IANA name).
    pub timezone: Option<String>,
    /// The place's name.
    pub place: Option<String>,
    /// The place's address.
    pub address: Option<String>,
    /// The provider's name.
    pub provider: Option<String>,
    /// The provider's title.
    pub provider_title: Option<String>,
}

/// The names for one booking. `location` is the booking's place; `None` means
/// the place the service is given at. A failed read is an error, never an
/// empty answer.
pub async fn booking_names(
    db: &mut impl Own,
    service: &str,
    location: Option<&str>,
    provider: &str,
) -> Result<BookingNames, CommandError> {
    let service = data_of(db, "service", service).await?.unwrap_or_default();
    let location = match location {
        Some(id) => Some(id.to_owned()),
        None => text(&service, "location")?,
    };
    let place = match location {
        Some(id) => data_of(db, "location", &id).await?.unwrap_or_default(),
        None => Value::Null,
    };
    let provider = data_of(db, "provider", provider).await?.unwrap_or_default();
    Ok(BookingNames {
        service: text(&service, "name")?,
        timezone: text(&place, "timezone")?,
        place: text(&place, "name")?,
        address: text(&place, "address")?,
        provider: text(&provider, "name")?,
        provider_title: text(&provider, "title")?,
    })
}
