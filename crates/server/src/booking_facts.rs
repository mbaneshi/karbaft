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

    /// A read of the booking module's own records.
    async fn own(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
    ) -> Result<karb_core::module_db::Read, CommandError> {
        modules.read(karb_module_appointments::ID, pool).await
    }

    pub async fn hours_as_seeded(pool: &SqlitePool) -> sqlx::Result<HoursState> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::hours_as_seeded(&mut conn).await
    }

    /// The task rule's "waiting for confirmation" count. Not the same query as
    /// the brief's count of today's bookings (the appointments module's
    /// `counts::day_screen_bookings`, other status list): do not join them.
    pub async fn unconfirmed_bookings(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
        day: &str,
    ) -> Result<i64, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::unconfirmed_bookings(&mut read.records(), day).await
    }

    pub async fn booking_contact(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
        id: Option<&str>,
    ) -> Result<Option<BookingContact>, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::booking_contact(&mut read.records(), id).await
    }

    pub async fn booking_data(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
        id: &str,
    ) -> Result<Option<Value>, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::booking_data(&mut read.records(), id).await
    }

    pub async fn pending_approvals(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
        day: &str,
    ) -> Result<Vec<PendingBooking>, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::pending_approvals(&mut read.records(), day).await
    }

    pub async fn provider_hours(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
    ) -> Result<Vec<HoursRow>, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::provider_hours(&mut read.records()).await
    }

    pub async fn has_any_hours(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
    ) -> Result<bool, CommandError> {
        let mut read = own(modules, pool).await?;
        karb_module_appointments::has_any_hours(&mut read.records()).await
    }

    /// The names for one booking: `location` is the booking's place, `None`
    /// the place its service is given at. A failed read is an error.
    pub async fn booking_names(
        modules: &ModuleRegistry,
        pool: &SqlitePool,
        service: &str,
        location: Option<&str>,
        provider: &str,
    ) -> Result<BookingNames, CommandError> {
        let mut read = own(modules, pool).await?;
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

    pub async fn hours_as_seeded(_: &SqlitePool) -> sqlx::Result<HoursState> {
        Ok((false, false, false))
    }

    pub async fn unconfirmed_bookings(
        _: &ModuleRegistry,
        _: &SqlitePool,
        _: &str,
    ) -> Result<i64, CommandError> {
        Ok(0)
    }

    pub async fn booking_contact(
        _: &ModuleRegistry,
        _: &SqlitePool,
        _: Option<&str>,
    ) -> Result<Option<BookingContact>, CommandError> {
        Ok(None)
    }

    pub async fn booking_data(
        _: &ModuleRegistry,
        _: &SqlitePool,
        _: &str,
    ) -> Result<Option<Value>, CommandError> {
        Ok(None)
    }

    pub async fn pending_approvals(
        _: &ModuleRegistry,
        _: &SqlitePool,
        _: &str,
    ) -> Result<Vec<PendingBooking>, CommandError> {
        Ok(Vec::new())
    }

    pub async fn provider_hours(
        _: &ModuleRegistry,
        _: &SqlitePool,
    ) -> Result<Vec<HoursRow>, CommandError> {
        Ok(Vec::new())
    }

    pub async fn has_any_hours(_: &ModuleRegistry, _: &SqlitePool) -> Result<bool, CommandError> {
        Ok(false)
    }

    pub async fn booking_names(
        _: &ModuleRegistry,
        _: &SqlitePool,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> Result<BookingNames, CommandError> {
        Ok(BookingNames::default())
    }
}

#[cfg(not(feature = "appointments"))]
pub use without::*;

/// The build that leaves booking out answers every question with "nothing",
/// for every function above.
#[cfg(all(test, not(feature = "appointments")))]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[tokio::test]
    async fn a_build_without_booking_answers_nothing_to_every_question() {
        let dir = tempfile::tempdir().unwrap();
        let pool = karb_core::db::open(dir.path()).await.unwrap();
        let modules = ModuleRegistry::build(
            vec![],
            vec![],
            pool.clone(),
            &mut karb_core::settings::Registry::new(),
            &mut karb_core::command::Commands::new(Arc::new(karb_core::policy::RolePolicy)),
            &karb_core::capability::Capabilities::default(),
            Arc::new(karb_core::clock::SystemClock),
            Arc::new(karb_core::ids::UuidV7),
            karb_core::events::Bus::new(),
        )
        .await
        .unwrap();
        assert_eq!(hours_as_seeded(&pool).await.unwrap(), (false, false, false));
        assert_eq!(
            unconfirmed_bookings(&modules, &pool, "2026-12-27")
                .await
                .unwrap(),
            0
        );
        assert_eq!(
            booking_contact(&modules, &pool, Some("x")).await.unwrap(),
            None
        );
        assert_eq!(booking_data(&modules, &pool, "x").await.unwrap(), None);
        assert!(
            pending_approvals(&modules, &pool, "2026-12-27")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(provider_hours(&modules, &pool).await.unwrap().is_empty());
        assert!(!has_any_hours(&modules, &pool).await.unwrap());
        assert_eq!(
            booking_names(&modules, &pool, "x", None, "y")
                .await
                .unwrap(),
            BookingNames::default()
        );
    }
}
