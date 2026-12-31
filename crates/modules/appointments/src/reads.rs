//! What another module may read of the bookings, by name (the task rules make
//! one task for a day's unconfirmed ones). A number: no booking, no person.

use karb_core::sdk::{CommandError, ModuleBuilder, NamedRead, Read, Value, json};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("appointments.unconfirmed")
            .value("day")
            .gives(&["bookings"])
            .narrow_by(&["day"])
            .load(|read, asked| Box::pin(unconfirmed(read, asked))),
    );
}

/// How many bookings of `day` (a local date) wait for a confirmation.
/// Not the brief's count of a day's bookings (`counts::day_screen_bookings`,
/// other status list): do not join them.
async fn unconfirmed(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let day = asked["day"].as_str().unwrap_or_default();
    let bookings = crate::counts::unconfirmed_bookings(&mut read.records(), day).await?;
    Ok(json!({"day": {"bookings": bookings}}))
}
