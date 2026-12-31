//! Tracking codes: what a patient reads out on the phone. `N-<Jalali year>-<5
//! digits>`, unique per site (index `appointments_booking_tracking`).

use karb_core::sdk::{CommandError, Find, Records, anyhow};
use rand::RngExt;

/// How many fresh codes to try before giving up.
const TRIES: usize = 5;

/// `N-{year}-{5 random digits}`, e.g. `N-1405-04217`.
pub fn new_tracking_code(jalali_year: i32) -> String {
    let n = rand::rng().random_range(0..100_000u32);
    format!("N-{jalali_year}-{n:05}")
}

/// A code no booking holds yet, checked in the caller's transaction (so
/// the unique index never fires on the normal path).
pub(crate) async fn unused_tracking_code(
    records: &mut Records<'_>,
    jalali_year: i32,
) -> Result<String, CommandError> {
    for _ in 0..TRIES {
        let code = new_tracking_code(jalali_year);
        let same = Find::all().eq("tracking_code", code.as_str());
        if records.count("booking", &same).await? == 0 {
            return Ok(code);
        }
    }
    Err(CommandError::Other(anyhow::anyhow!(
        "no free tracking code after {TRIES} tries"
    )))
}
