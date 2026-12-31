//! What the owner still has to fill in before booking opens to visitors: the
//! first missing step, as the dashboard screen it is filled on.
//!
//! This is a **direct call from the server** (`karb-server`'s `readiness.rs`
//! calls it when the `appointments` feature is built), not a command: the
//! question is asked while the module is switched off too, and a command is
//! refused while its module is off. A hook the module declares and the
//! registry answers for any module (so the server need not name booking at
//! all) would replace this call; until then this is the one place the booking
//! records are read for readiness. It reads only this module's records and
//! changes nothing.

use crate::sql::readiness::{bookable, steps};
use karb_core::sdk::{CommandError, Read};

/// The dashboard screen of the first missing step, or `None` when a visitor
/// can already find a time. When every step holds but nothing is bookable,
/// the answer is the booking settings screen. Answers the same whether the
/// module is on or off.
pub async fn first_missing_step(read: &mut Read) -> Result<Option<&'static str>, CommandError> {
    if bookable(read).await? {
        return Ok(None);
    }
    let (place, service, provider, link) = steps(read).await?;
    let done = [
        (place, "/e/location"),
        (service, "/e/service"),
        (provider, "/e/provider"),
        (link, "/e/provider_service"),
    ];
    let missing = done.iter().find(|(done, _)| !done);
    Ok(Some(missing.map_or("/appointments/settings", |m| m.1)))
}
