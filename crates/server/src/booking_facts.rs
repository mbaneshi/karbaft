//! Every question the server asks of the booking module's own tables, in one
//! place. The module answers (its functions in `karb_module_appointments`);
//! this file is the only place the server names it for these questions.
//!
//! Two arms with the same function names and the same named types: `with`
//! calls the module, `without` (a build that leaves booking out) gives the
//! empty answer. A caller carries no `cfg` of its own for these. They are
//! direct calls, not commands, because a command is refused while its module
//! is off and these are asked then too; a hook the module declares (proposal
//! B) would replace this file. All of them only read.

use karb_core::command::CommandError;
use karb_core::module::ModuleRegistry;
use serde_json::Value;
use sqlx::SqlitePool;

/// Where a question is asked: the site's modules and the pool to read on.
pub type Asked<'a> = (&'a ModuleRegistry, &'a SqlitePool);
/// A booking's mobile number and local date (`YYYY-MM-DD`).
pub type BookingContact = (Option<String>, Option<String>);
/// A booking waiting for approval: its id and its `data`.
pub type PendingBooking = (String, Value);
/// A provider's weekly hours rule: weekday, start and end text.
pub type HoursRow = (String, String, String);
/// Whether the site has booking hours, whether any hours or provider is still
/// as a pack wrote it, and whether it has a provider.
pub type HoursState = (bool, bool, bool);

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

    /// What the site's modules know booking by.
    const ID: &str = karb_module_appointments::ID;

    pub async fn hours_as_seeded((modules, pool): Asked<'_>) -> Result<HoursState, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::hours_as_seeded(&mut read).await
    }

    /// The task rule's "waiting for confirmation" count. Not the same query as
    /// the brief's count of today's bookings (the appointments module's
    /// `sql::counts::day_screen_bookings`, other status list): do not join them.
    pub async fn unconfirmed_bookings(
        (modules, pool): Asked<'_>,
        day: &str,
    ) -> Result<i64, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::unconfirmed_bookings(&mut read, day).await
    }

    pub async fn booking_contact(
        (modules, pool): Asked<'_>,
        id: Option<&str>,
    ) -> Result<Option<BookingContact>, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::booking_contact(&mut read.records(), id).await
    }

    pub async fn booking_data(
        (modules, pool): Asked<'_>,
        id: &str,
    ) -> Result<Option<Value>, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::booking_data(&mut read.records(), id).await
    }

    pub async fn pending_approvals(
        (modules, pool): Asked<'_>,
        day: &str,
    ) -> Result<Vec<PendingBooking>, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::pending_approvals(&mut read.records(), day).await
    }

    pub async fn provider_hours((modules, pool): Asked<'_>) -> Result<Vec<HoursRow>, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::provider_hours(&mut read.records()).await
    }

    pub async fn has_any_hours((modules, pool): Asked<'_>) -> Result<bool, CommandError> {
        let mut read = modules.read(ID, pool).await?;
        karb_module_appointments::has_any_hours(&mut read.records()).await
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

    pub async fn hours_as_seeded(_: Asked<'_>) -> Result<HoursState, CommandError> {
        Ok((false, false, false))
    }

    pub async fn unconfirmed_bookings(_: Asked<'_>, _: &str) -> Result<i64, CommandError> {
        Ok(0)
    }

    pub async fn booking_contact(
        _: Asked<'_>,
        _: Option<&str>,
    ) -> Result<Option<BookingContact>, CommandError> {
        Ok(None)
    }

    pub async fn booking_data(_: Asked<'_>, _: &str) -> Result<Option<Value>, CommandError> {
        Ok(None)
    }

    pub async fn pending_approvals(
        _: Asked<'_>,
        _: &str,
    ) -> Result<Vec<PendingBooking>, CommandError> {
        Ok(Vec::new())
    }

    pub async fn provider_hours(_: Asked<'_>) -> Result<Vec<HoursRow>, CommandError> {
        Ok(Vec::new())
    }

    pub async fn has_any_hours(_: Asked<'_>) -> Result<bool, CommandError> {
        Ok(false)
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
