//! What the booking pages still in the server ask of the booking module, in one
//! place: it goes with them. Everything else asks by name
//! ([`ModuleRegistry::ask`]).
//!
//! Two arms with the same function names and the same named types: `with`
//! calls the module, `without` (a build that leaves booking out) gives the
//! empty answer. All of them only read.

use karb_core::command::CommandError;
use karb_core::module::ModuleRegistry;
use serde_json::Value;
use sqlx::SqlitePool;

/// Where a question is asked: the site's modules and the pool to read on.
pub type Asked<'a> = (&'a ModuleRegistry, &'a SqlitePool);

/// A booking's day and time in words.
pub type When = (Option<String>, Option<String>);

/// What a booking's pages say about its service, place and provider; a field
/// is `None` when its row or the field is missing. The server's own copy of
/// the module's answer, so a build without booking can name it too.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BookingNames {
    pub service: Option<String>,
    pub timezone: Option<String>,
    pub place: Option<String>,
    pub address: Option<String>,
    pub provider: Option<String>,
    pub provider_title: Option<String>,
}

#[cfg(feature = "appointments")]
mod with {
    use super::*;

    // `ID` is what the site's modules know booking by.
    pub use karb_module_appointments::{ID, when};

    pub async fn booking_data(
        (modules, pool): Asked<'_>,
        id: &str,
    ) -> Result<Option<Value>, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::booking_data(&mut read.records(), id).await
    }

    /// The names for one booking: `location` is the booking's place, `None`
    /// the place its service is given at. A failed read is an error.
    pub async fn booking_names(
        (modules, pool): Asked<'_>,
        service: &str,
        location: Option<&str>,
        provider: &str,
    ) -> Result<BookingNames, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        let mut records = read.records();
        let n = karb_module_appointments::booking_names(&mut records, service, location, provider)
            .await?;
        Ok(BookingNames {
            service: n.service,
            timezone: n.timezone,
            place: n.place,
            address: n.address,
            provider: n.provider,
            provider_title: n.provider_title,
        })
    }
}

#[cfg(feature = "appointments")]
pub use with::*;

/// A build without booking: nothing to fill in, nothing booked, no hours.
#[cfg(not(feature = "appointments"))]
mod without {
    use super::*;
    use karb_core::text::Lang;

    pub fn when(_: Lang, _: &Value, _: chrono_tz::Tz) -> When {
        (None, None)
    }

    pub async fn booking_data(_: Asked<'_>, _: &str) -> Result<Option<Value>, CommandError> {
        Ok(None)
    }

    pub async fn booking_names(
        _: Asked<'_>,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> Result<BookingNames, CommandError> {
        Ok(BookingNames::default())
    }
}

#[cfg(not(feature = "appointments"))]
pub use without::*;
