//! The names a booking's public pages show, in one answer, for the server's
//! public booking pages. **Direct calls from the server**
//! (`karb-server`'s `booking_facts.rs`), not commands: they are asked while
//! the module is switched off too. They read only this module's tables.

use karb_core::sdk::{SqliteConnection, sqlx};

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

/// The names for one booking, read in one query. `location` is the booking's
/// place; `None` means the place the service is given at. A failed read is an
/// error, never an empty answer.
pub async fn booking_names(
    conn: &mut SqliteConnection,
    service: &str,
    location: Option<&str>,
    provider: &str,
) -> sqlx::Result<BookingNames> {
    type Names = (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let (service, timezone, place, address, provider, provider_title): Names = sqlx::query_as(
        "WITH loc AS (SELECT COALESCE(?2, \
           (SELECT json_extract(data, '$.location') FROM appointments_service WHERE id = ?1)) AS id), \
         place AS (SELECT l.data FROM appointments_location l, loc WHERE l.id = loc.id) \
         SELECT \
           (SELECT json_extract(data, '$.name') FROM appointments_service WHERE id = ?1), \
           (SELECT json_extract(data, '$.timezone') FROM place), \
           (SELECT json_extract(data, '$.name') FROM place), \
           (SELECT json_extract(data, '$.address') FROM place), \
           (SELECT json_extract(data, '$.name') FROM appointments_provider WHERE id = ?3), \
           (SELECT json_extract(data, '$.title') FROM appointments_provider WHERE id = ?3)",
    )
    .bind(service)
    .bind(location)
    .bind(provider)
    .fetch_one(conn)
    .await?;
    Ok(BookingNames {
        service,
        timezone,
        place,
        address,
        provider,
        provider_title,
    })
}
