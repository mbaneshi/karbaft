//! What a dashboard page may read by name, with the right its command asks. A
//! page's filters come as text. A read is asked by a signed-in person only,
//! and gives what the page shows: a name, and no mobile.

use crate::upcoming::{UpcomingInput, answer};
use karb_core::sdk::{
    CommandError, FieldErrors, ModuleBuilder, NamedRead, Read, Value, anyhow, json,
};

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("appointments.upcoming")
            .value("ahead")
            .gives(&["waiting"])
            .rows("bookings")
            .gives(&[
                "id",
                "date",
                "day_label",
                "start_label",
                "service",
                "provider",
                "name",
                "status",
                "tracking_code",
            ])
            .narrow_by(&["past", "live", "limit"])
            .screen("نوبت‌های پیش رو یا گذشته", "booking:read")
            .load(|read, asked| Box::pin(upcoming(read, asked))),
    );
}

/// A filter as text: absent, or what `T` reads.
fn filter<T: std::str::FromStr + Default>(asked: &Value, name: &str) -> Result<T, CommandError> {
    let Some(text) = asked[name].as_str() else {
        return Ok(T::default());
    };
    text.parse().map_err(|_| {
        let mut errors = FieldErrors::default();
        errors.insert(format!("/{name}"), "format".into(), "not understood".into());
        CommandError::Invalid(errors)
    })
}

async fn upcoming(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let input = UpcomingInput {
        past: filter(&asked, "past")?,
        live: filter(&asked, "live")?,
        limit: filter(&asked, "limit")?,
    };
    let out = answer(read, &input, chrono::Utc::now(), false).await?;
    let bookings = serde_json::to_value(out.bookings).map_err(anyhow::Error::from)?;
    Ok(json!({"ahead": {"waiting": out.waiting}, "bookings": bookings}))
}
