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

use sqlx::SqlitePool;

/// A booking's mobile number and local date (`YYYY-MM-DD`).
pub type BookingContact = (Option<String>, Option<String>);
/// A booking waiting for approval: its id and its `data` as stored (JSON text).
pub type PendingBooking = (String, String);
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

    pub async fn first_missing_step(pool: &SqlitePool) -> sqlx::Result<Option<&'static str>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::first_missing_step(&mut conn).await
    }

    pub async fn hours_as_seeded(pool: &SqlitePool) -> sqlx::Result<HoursState> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::hours_as_seeded(&mut conn).await
    }

    /// The owner brief's day-screen count. Not the same query as
    /// [`unconfirmed_bookings`] (other status list): do not join them.
    pub async fn day_screen_bookings(pool: &SqlitePool, day: &str) -> sqlx::Result<i64> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::day_screen_bookings(&mut conn, day).await
    }

    /// The task rule's "waiting for confirmation" count. Not the same query as
    /// [`day_screen_bookings`] (other status list): do not join them.
    pub async fn unconfirmed_bookings(pool: &SqlitePool, day: &str) -> sqlx::Result<i64> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::unconfirmed_bookings(&mut conn, day).await
    }

    pub async fn booking_contact(
        pool: &SqlitePool,
        id: Option<&str>,
    ) -> sqlx::Result<Option<BookingContact>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::booking_contact(&mut conn, id).await
    }

    pub async fn booking_data(pool: &SqlitePool, id: &str) -> sqlx::Result<Option<String>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::booking_data(&mut conn, id).await
    }

    pub async fn pending_approvals(
        pool: &SqlitePool,
        day: &str,
    ) -> sqlx::Result<Vec<PendingBooking>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::pending_approvals(&mut conn, day).await
    }

    pub async fn provider_hours(pool: &SqlitePool) -> sqlx::Result<Vec<HoursRow>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::provider_hours(&mut conn).await
    }

    pub async fn has_any_hours(pool: &SqlitePool) -> sqlx::Result<bool> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::has_any_hours(&mut conn).await
    }

    /// The names for one booking: `location` is the booking's place, `None`
    /// the place its service is given at. A failed read is an error.
    pub async fn booking_names(
        pool: &SqlitePool,
        service: &str,
        location: Option<&str>,
        provider: &str,
    ) -> sqlx::Result<BookingNames> {
        let mut conn = pool.acquire().await?;
        let karb_module_appointments::BookingNames {
            service,
            timezone,
            place,
            address,
            provider,
            provider_title,
        } = karb_module_appointments::booking_names(&mut conn, service, location, provider).await?;
        Ok(BookingNames {
            service,
            timezone,
            place,
            address,
            provider,
            provider_title,
        })
    }

    pub async fn sample_rows(pool: &SqlitePool) -> sqlx::Result<Vec<(&'static str, String)>> {
        let mut conn = pool.acquire().await?;
        karb_module_appointments::sample_rows(&mut conn).await
    }
}

#[cfg(feature = "appointments")]
pub use with::*;

/// A build without booking: nothing to fill in, nothing booked, no hours.
#[cfg(not(feature = "appointments"))]
mod without {
    use super::*;

    pub async fn first_missing_step(_: &SqlitePool) -> sqlx::Result<Option<&'static str>> {
        Ok(None)
    }

    pub async fn hours_as_seeded(_: &SqlitePool) -> sqlx::Result<HoursState> {
        Ok((false, false, false))
    }

    pub async fn day_screen_bookings(_: &SqlitePool, _: &str) -> sqlx::Result<i64> {
        Ok(0)
    }

    pub async fn unconfirmed_bookings(_: &SqlitePool, _: &str) -> sqlx::Result<i64> {
        Ok(0)
    }

    pub async fn booking_contact(
        _: &SqlitePool,
        _: Option<&str>,
    ) -> sqlx::Result<Option<BookingContact>> {
        Ok(None)
    }

    pub async fn booking_data(_: &SqlitePool, _: &str) -> sqlx::Result<Option<String>> {
        Ok(None)
    }

    pub async fn pending_approvals(_: &SqlitePool, _: &str) -> sqlx::Result<Vec<PendingBooking>> {
        Ok(Vec::new())
    }

    pub async fn provider_hours(_: &SqlitePool) -> sqlx::Result<Vec<HoursRow>> {
        Ok(Vec::new())
    }

    pub async fn has_any_hours(_: &SqlitePool) -> sqlx::Result<bool> {
        Ok(false)
    }

    pub async fn booking_names(
        _: &SqlitePool,
        _: &str,
        _: Option<&str>,
        _: &str,
    ) -> sqlx::Result<BookingNames> {
        Ok(BookingNames::default())
    }

    pub async fn sample_rows(_: &SqlitePool) -> sqlx::Result<Vec<(&'static str, String)>> {
        Ok(Vec::new())
    }
}

#[cfg(not(feature = "appointments"))]
pub use without::*;

/// The build that leaves booking out answers every question with "nothing",
/// for every function above.
#[cfg(all(test, not(feature = "appointments")))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_build_without_booking_answers_nothing_to_every_question() {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        assert_eq!(first_missing_step(&pool).await.unwrap(), None);
        assert_eq!(hours_as_seeded(&pool).await.unwrap(), (false, false, false));
        assert_eq!(day_screen_bookings(&pool, "2026-12-27").await.unwrap(), 0);
        assert_eq!(unconfirmed_bookings(&pool, "2026-12-27").await.unwrap(), 0);
        assert_eq!(booking_contact(&pool, Some("x")).await.unwrap(), None);
        assert_eq!(booking_data(&pool, "x").await.unwrap(), None);
        assert!(
            pending_approvals(&pool, "2026-12-27")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(provider_hours(&pool).await.unwrap().is_empty());
        assert!(!has_any_hours(&pool).await.unwrap());
        assert_eq!(
            booking_names(&pool, "x", None, "y").await.unwrap(),
            BookingNames::default()
        );
        assert!(sample_rows(&pool).await.unwrap().is_empty());
    }
}
