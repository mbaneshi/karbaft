//! What another module may read of the bookings, by name (the task rules make
//! one task for a day's unconfirmed ones: a number, no booking, no person), and
//! what a dashboard page may, with the right its command asks. A page's filters
//! come as text; it is asked by a signed-in person only, and gets what the page
//! shows: a name, and no mobile.

use crate::model::BookingStatus;
use crate::upcoming::{UpcomingInput, answer};
use karb_core::sdk::{CommandError, FieldErrors, ModuleBuilder, NamedRead, Read, Value, json};
use schemars::JsonSchema;
use serde::Serialize;

/// How many still ahead wait for a confirmation.
#[derive(Serialize, JsonSchema)]
struct Ahead {
    #[schemars(extend("x-label" = "منتظر تأیید"))]
    waiting: u32,
}

/// One booking of the list.
#[derive(Serialize, JsonSchema)]
struct Booking {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "تاریخ", "x-widget" = "date"))]
    date: String,
    #[schemars(extend("x-label" = "روز"))]
    day_label: String,
    #[schemars(extend("x-label" = "ساعت"))]
    start_label: String,
    #[schemars(extend("x-label" = "خدمت"))]
    service: String,
    #[schemars(extend("x-label" = "با"))]
    provider: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(with = "BookingStatus", extend("x-label" = "وضعیت"))]
    status: String,
    #[schemars(extend("x-label" = "کد پیگیری"))]
    tracking_code: String,
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("appointments.unconfirmed")
            .value("day")
            .gives(&["bookings"])
            .narrow_by(&["day"])
            .load(|read, asked| Box::pin(unconfirmed(read, asked))),
    );
    m.named_read(
        NamedRead::new("appointments.upcoming")
            .value("ahead")
            .of::<Ahead>()
            .rows("bookings")
            .of::<Booking>()
            .narrow_by(&["past", "live", "limit"])
            .screen("نوبت‌های پیش رو یا گذشته", "booking:read")
            .load(|read, asked| Box::pin(upcoming(read, asked))),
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

/// A filter, absent or what `T` reads: text from an address, a yes/no or a
/// number as itself from another module.
fn filter<T: std::str::FromStr + Default>(asked: &Value, name: &str) -> Result<T, CommandError> {
    let text = match &asked[name] {
        Value::Null => return Ok(T::default()),
        Value::String(text) => text.clone(),
        other => other.to_string(),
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
    let shown = |b: crate::upcoming::UpcomingBooking| Booking {
        id: b.id,
        date: b.date,
        day_label: b.day_label,
        start_label: b.start_label,
        service: b.service,
        provider: b.provider,
        name: b.name,
        status: b.status,
        tracking_code: b.tracking_code,
    };
    let bookings: Vec<Booking> = out.bookings.into_iter().map(shown).collect();
    let ahead = Ahead {
        waiting: out.waiting,
    };
    let answer = json!({"ahead": ahead, "bookings": bookings});
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filter_is_read_as_text_and_as_itself_and_never_passed_over() {
        for past in [json!("true"), json!(true)] {
            assert!(filter::<bool>(&json!({"past": past}), "past").unwrap());
        }
        for limit in [json!("7"), json!(7)] {
            assert_eq!(filter::<u32>(&json!({"limit": limit}), "limit").unwrap(), 7);
        }
        assert!(!filter::<bool>(&json!({}), "past").unwrap());
        for bad in [json!("yes"), json!(1), json!([true])] {
            assert!(filter::<bool>(&json!({"past": bad}), "past").is_err());
        }
    }
}
