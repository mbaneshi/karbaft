//! What the booking pages still in the server ask of the booking module, in one
//! place: it goes with them. Everything else asks by name
//! ([`ModuleRegistry::ask`]).

use chrono::{DateTime, Utc};
use karb_core::command::CommandError;
use karb_core::limits::{Refused, opaque};
use karb_core::module::ModuleRegistry;
use sqlx::SqlitePool;

/// Where a question is asked: the site's modules and the pool to read on.
pub type Asked<'a> = (&'a ModuleRegistry, &'a SqlitePool);

/// The time zone of the place `service` is given at, as stored. A failed read
/// is an error; a build without booking has none.
#[cfg(feature = "appointments")]
pub async fn zone(
    (modules, pool): Asked<'_>,
    service: &str,
) -> Result<Option<String>, CommandError> {
    use karb_module_appointments::{ID, booking_names};
    let mut read = modules.read(ID, pool).await?;
    let names = booking_names(&mut read.records(), service, None, "").await?;
    Ok(names.timezone)
}

#[cfg(not(feature = "appointments"))]
pub async fn zone(_: Asked<'_>, _: &str) -> Result<Option<String>, CommandError> {
    Ok(None)
}

/// Takes one of what `client` may send in ten minutes: the module's own count,
/// which confirming a code takes from too. `None`: there is no room.
pub fn one_more_send(
    modules: &ModuleRegistry,
    client: &str,
    now: DateTime<Utc>,
) -> Result<(), Option<String>> {
    let addresses = modules.addresses();
    let ours = addresses.iter().find(|(m, _)| *m == crate::booking::MODULE);
    let Some((_, address)) = ours else {
        // No count found is no permission.
        return Err(Some("the module has no address to count at".to_owned()));
    };
    match address.limits().take(&[("sends", &opaque(client))], now) {
        Ok(_) => Ok(()),
        Err(Refused::Full(_)) => Err(None),
        Err(Refused::Unknown(name) | Refused::NoKey(name)) => Err(Some(name.to_owned())),
    }
}
