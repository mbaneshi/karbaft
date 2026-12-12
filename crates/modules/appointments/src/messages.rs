//! Patient and owner messages. Task 12 fills these in (fixed Persian
//! templates through the outbox); until then they queue nothing.

use karb_core::sdk::{CommandError, Ctx, Tx, Value};

/// Queues the confirmation SMS (tracking code, cancel link) and the owner
/// alert, in the booking's own transaction. A stub until Task 12.
pub(crate) async fn queue_booked(
    _tx: &mut Tx,
    _ctx: &Ctx,
    _booking: &Value,
    _cancel_url: Option<&str>,
) -> Result<(), CommandError> {
    Ok(())
}
