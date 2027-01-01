//! What another module may read of the bookings, by name (the task rules make
//! one task for a day's unconfirmed ones: a number, no booking, no person), and
//! what a dashboard page may, with the right its command asks. A page's filters
//! come as text; it is asked by a signed-in person only, and gets what the page
//! shows: a mobile only on the board of a day. An answer with lists in lists is
//! laid flat, each inner row with the id of the outer one.

use crate::approve::approval_text;
use crate::browse::{FindSlots, FindSlotsInput};
use crate::counts::{booking_contact, pending_approvals, provider_hours};
use crate::hours::{Get, load, today};
use crate::model::{
    AvailabilityOverride, BookingStatus, OverrideKind, Provider, ResourceUnit, Weekday,
};
use crate::staff::{Day, DayInput};
use crate::upcoming::{UpcomingInput, answer};
use chrono::{DateTime, Utc};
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
    #[schemars(extend("x-label" = "آخرین تغییر", "x-widget" = "datetime"))]
    updated_at: String,
}

/// One day of the schedule.
#[derive(Serialize, JsonSchema)]
struct DayHead {
    #[schemars(extend("x-label" = "روز"))]
    date_label: String,
    #[schemars(extend("x-label" = "نام این سایت برای «با چه کسی»"))]
    provider_label: String,
}

/// Whoever has a booking that day or could have one.
#[derive(Serialize, JsonSchema)]
struct DayProvider {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
}

/// One booking of the day. The board calls the patient, so the mobile is given.
#[derive(Serialize, JsonSchema)]
struct DayBooking {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "شناسهٔ «با»"))]
    provider: String,
    #[schemars(extend("x-label" = "از ساعت"))]
    start_label: String,
    #[schemars(extend("x-label" = "تا ساعت"))]
    end_label: String,
    #[schemars(extend("x-label" = "خدمت"))]
    service: String,
    #[schemars(extend("x-label" = "شناسهٔ خدمت"))]
    service_id: String,
    #[schemars(with = "BookingStatus", extend("x-label" = "وضعیت"))]
    status: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(extend("x-label" = "موبایل", "x-type" = "phone"))]
    mobile: String,
    #[schemars(extend("x-label" = "کد پیگیری"))]
    tracking_code: String,
    #[schemars(extend("x-label" = "جابه‌جا می‌شود"))]
    movable: bool,
    #[schemars(extend("x-label" = "نوبتِ یادآوری‌اش رسیده"))]
    reminded: bool,
    #[schemars(extend("x-label" = "پیام یادآوری کجاست"))]
    reminder_stage: Option<String>,
    #[schemars(extend("x-label" = "چرا نرسید"))]
    reminder_why: Option<String>,
    #[schemars(extend("x-label" = "چرا پیامی نرفت"))]
    reminder_reason: Option<String>,
}

/// A status a booking may go to: one row for each.
#[derive(Serialize, JsonSchema)]
struct Move {
    #[schemars(extend("x-label" = "شناسهٔ نوبت"))]
    booking: String,
    #[schemars(with = "BookingStatus", extend("x-label" = "وضعیت"))]
    status: String,
}

/// What holds for the weekly hours of all.
#[derive(Serialize, JsonSchema)]
struct Week {
    #[schemars(extend("x-label" = "ساعت همه یکی است"))]
    same: bool,
    #[schemars(extend("x-label" = "بازشدن‌های جدا از برنامهٔ هفتگی"))]
    extra_openings: usize,
    #[schemars(extend("x-label" = "غیرفعال‌هایی که هنوز ساعت دارند"))]
    inactive_with_hours: usize,
}

/// Whoever is active, with the rules that have a date.
#[derive(Serialize, JsonSchema)]
struct WeekProvider {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(extend("x-label" = "قاعده‌های تاریخ‌دار"))]
    dated_rules: usize,
}

/// One open range of one weekday; a closed day has none.
#[derive(Serialize, JsonSchema)]
struct OpenRange {
    #[schemars(extend("x-label" = "شناسهٔ «با»"))]
    provider: String,
    #[schemars(extend("x-label" = "روز هفته"))]
    weekday: Weekday,
    #[schemars(extend("x-label" = "از ساعت"))]
    start: String,
    #[schemars(extend("x-label" = "تا ساعت"))]
    end: String,
}

/// What the booking dialog says around the times.
#[derive(Serialize, JsonSchema)]
struct Free {
    #[schemars(extend("x-label" = "نام این سایت برای «با چه کسی»"))]
    provider_label: String,
    #[schemars(extend("x-label" = "هر کسی که آزاد باشد"))]
    any_provider: bool,
    #[schemars(extend("x-label" = "جایی خالی نیست"))]
    nothing_free: bool,
}

/// A service that can be booked.
#[derive(Serialize, JsonSchema)]
struct SlotService {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(extend("x-label" = "مدت (دقیقه)"))]
    duration_min: u32,
}

/// Whoever gives the chosen service.
#[derive(Serialize, JsonSchema)]
struct SlotProvider {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نام"))]
    name: String,
    #[schemars(extend("x-label" = "عنوان"))]
    title: String,
}

/// A free start on the chosen day.
#[derive(Serialize, JsonSchema)]
struct Slot {
    #[schemars(extend("x-label" = "آغاز", "x-widget" = "datetime"))]
    start: String,
    #[schemars(extend("x-label" = "ساعت"))]
    label: String,
}

/// Whose calendar an override is for. The record says it by which of its two
/// fields is empty; a page says it in words.
#[derive(Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline, extend("x-labels" = ["همه", "یک نفر", "یک منبع"]))]
enum Scope {
    Everybody,
    Provider,
    Unit,
}

/// A day, or a run of days, closed or specially open, that is not over.
#[derive(Serialize, JsonSchema)]
struct Closure {
    #[schemars(extend("x-label" = "شناسه"))]
    id: String,
    #[schemars(extend("x-label" = "نسخه"))]
    version: i64,
    #[schemars(extend("x-label" = "از تاریخ", "x-widget" = "date"))]
    from: String,
    #[schemars(extend("x-label" = "تا تاریخ", "x-widget" = "date"))]
    until: String,
    #[schemars(extend("x-label" = "برای"))]
    scope: Scope,
    /// The calendar's name; empty for everybody. Not `name`: a table calls a
    /// row by that, and the question before a removal says the day.
    #[schemars(extend("x-label" = "نام"))]
    calendar: String,
    #[schemars(with = "OverrideKind", extend("x-label" = "نوع"))]
    kind: OverrideKind,
    /// Free text: given to the holder of the override's own right only.
    #[schemars(extend("x-label" = "یادداشت"))]
    note: String,
}

async fn closures(read: &mut Read, now: DateTime<Utc>) -> Result<Value, CommandError> {
    let today = today(read, now).await?;
    let records = &mut read.records();
    let mut ahead = load::<AvailabilityOverride>(records).await?;
    ahead.retain(|(_, _, o)| o.until >= today);
    ahead.sort_by(|(a, _, x), (b, _, y)| (&x.from, a).cmp(&(&y.from, b)));
    let mut names: Vec<(String, String)> = load::<Provider>(records)
        .await?
        .into_iter()
        .map(|(id, _, p)| (id, p.name))
        .collect();
    let units = load::<ResourceUnit>(records).await?.into_iter();
    names.extend(units.map(|(id, _, u)| (id, u.label)));
    let name_of = |id: String| {
        let found = names.iter().find(|(known, _)| *known == id);
        found.map_or(id, |(_, name)| name.clone())
    };
    let rows: Vec<Closure> = ahead
        .into_iter()
        .map(|(id, version, o)| {
            let (scope, id_of) = match (o.provider, o.unit) {
                (Some(provider), _) => (Scope::Provider, Some(provider)),
                (None, Some(unit)) => (Scope::Unit, Some(unit)),
                (None, None) => (Scope::Everybody, None),
            };
            Closure {
                id,
                version,
                from: o.from,
                until: o.until,
                scope,
                calendar: id_of.map(name_of).unwrap_or_default(),
                kind: o.kind,
                note: o.note,
            }
        })
        .collect();
    Ok(json!({"closures": rows}))
}

pub(crate) fn register(m: &mut ModuleBuilder) {
    for_the_program(m);
    m.named_read(
        NamedRead::new("appointments.closures")
            .rows("closures")
            .of::<Closure>()
            .screen("روزهای بسته و بازِ پیشِ رو", "availability_override:read")
            .load(|read, _| Box::pin(closures(read, Utc::now()))),
    );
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
    m.named_read(
        NamedRead::new("appointments.day")
            .value("day")
            .of::<DayHead>()
            .rows("providers")
            .of::<DayProvider>()
            .rows("bookings")
            .of::<DayBooking>()
            .rows("moves")
            .of::<Move>()
            .narrow_by(&["date", "location"])
            .screen("نوبت‌های یک روز", "booking:read")
            .load(|read, asked| Box::pin(day(read, asked))),
    );
    m.named_read(
        NamedRead::new("appointments.hours")
            .value("week")
            .of::<Week>()
            .rows("providers")
            .of::<WeekProvider>()
            .rows("ranges")
            .of::<OpenRange>()
            .screen("ساعت‌های کاری هفته", "availability_rule:read")
            .load(|read, _| Box::pin(hours(read))),
    );
    // Free times as the staff see them, past the online rules: for whoever may
    // book for a patient.
    m.named_read(
        NamedRead::new("appointments.slots")
            .value("free")
            .of::<Free>()
            .rows("services")
            .of::<SlotService>()
            .rows("providers")
            .of::<SlotProvider>()
            .rows("slots")
            .of::<Slot>()
            .narrow_by(&["service", "provider", "day"])
            .screen("وقت‌های خالی", "booking:write")
            .load(|read, asked| Box::pin(slots(read, asked))),
    );
}

/// What the program itself asks, for its owner's brief, its cards, the first
/// steps and `karb pack`: no module does, and no screen.
fn for_the_program(m: &mut ModuleBuilder) {
    m.named_read(
        NamedRead::new("appointments.seeded")
            .value("hours")
            .gives(&["any", "as_seeded", "providers"])
            .load(|read, _| Box::pin(seeded(read))),
    );
    m.named_read(crate::block_view::declared());
    m.named_read(
        NamedRead::new("appointments.written_hours")
            .rows("ranges")
            .gives(&["weekday", "start", "end"])
            .load(|read, _| Box::pin(written_hours(read))),
    );
    m.named_read(
        NamedRead::new("appointments.addressee")
            .value("to")
            .gives(&["mobile", "at"])
            .narrow_by(&["id"])
            .for_the_program()
            .load(|read, asked| Box::pin(addressee(read, asked))),
    );
    m.named_read(
        NamedRead::new("appointments.to_approve")
            .rows("bookings")
            .gives(&["id", "start_at", "mobile", "body"])
            .for_the_program()
            .narrow_by(&["day"])
            .load(|read, asked| Box::pin(to_approve(read, asked))),
    );
}

async fn seeded(read: &mut Read) -> Result<Value, CommandError> {
    let (any, as_seeded, providers) = crate::hours_as_seeded(read).await?;
    Ok(json!({"hours": {"any": any, "as_seeded": as_seeded, "providers": providers}}))
}

async fn written_hours(read: &mut Read) -> Result<Value, CommandError> {
    let rows = provider_hours(&mut read.records()).await?;
    let row = |(weekday, start, end)| json!({"weekday": weekday, "start": start, "end": end});
    Ok(json!({"ranges": rows.into_iter().map(row).collect::<Vec<_>>()}))
}

/// The mobile of one booking and its local day; `null` when it is gone.
async fn addressee(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let found = booking_contact(&mut read.records(), asked["id"].as_str()).await?;
    let to = found.map(|(mobile, date)| json!({"mobile": mobile, "at": date}));
    Ok(json!({ "to": to }))
}

/// The bookings of `day` that wait for approval, each with the message its
/// patient would get. One whose message can't be made has an empty `body`: the
/// asker leaves it out and counts it, and has the others.
async fn to_approve(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let day = asked["day"].as_str().unwrap_or_default();
    let mut bookings = Vec::new();
    for (id, b) in pending_approvals(&mut read.records(), day).await? {
        let body = match approval_text(read, &b).await {
            Ok(body) => body,
            Err(e) if e.row_fault().is_some() => String::new(),
            Err(e) => return Err(e),
        };
        // Texts, whatever the row holds: a read gives plain fields only.
        let text = |field: &str| b[field].as_str().unwrap_or_default().to_owned();
        let row =
            json!({"id": id, "start_at": text("start_at"), "mobile": text("mobile"), "body": body});
        bookings.push(row);
    }
    Ok(json!({"bookings": bookings}))
}

/// How many bookings of `day` (a local date) wait for a confirmation.
/// Not the brief's count of a day's bookings (`sql::counts::day_screen_bookings`,
/// other status list): do not join them.
async fn unconfirmed(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let day = asked["day"].as_str().unwrap_or_default();
    let bookings = crate::sql::counts::unconfirmed_bookings(read, day).await?;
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
        updated_at: b.updated_at,
    };
    let bookings: Vec<Booking> = out.bookings.into_iter().map(shown).collect();
    let ahead = Ahead {
        waiting: out.waiting,
    };
    let answer = json!({"ahead": ahead, "bookings": bookings});
    Ok(answer)
}

/// A text filter; an empty one is none.
fn text(asked: &Value, name: &str) -> Option<String> {
    let given = asked[name].as_str().map(str::trim);
    given.filter(|t| !t.is_empty()).map(str::to_owned)
}

async fn day(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let input = DayInput {
        date: text(&asked, "date").unwrap_or_default(),
        location: text(&asked, "location"),
    };
    let out = Day::answer(read, &input, false).await?;
    let head = DayHead {
        date_label: out.date_label,
        provider_label: out.provider_label,
    };
    let (mut providers, mut bookings, mut moves) = (vec![], vec![], vec![]);
    for p in out.providers {
        for b in p.bookings {
            moves.extend(b.allowed.into_iter().map(|status| Move {
                booking: b.id.clone(),
                status,
            }));
            let reminded = b.reminder.is_some();
            let (message, reason) = b.reminder.map_or((None, None), |r| (r.message, r.reason));
            let stage = message.as_ref().map(|m| json!(m.stage));
            bookings.push(DayBooking {
                id: b.id,
                provider: p.id.clone(),
                start_label: b.start_label,
                end_label: b.end_label,
                service: b.service,
                service_id: b.service_id,
                status: b.status,
                name: b.name,
                mobile: b.mobile,
                tracking_code: b.tracking_code,
                movable: b.movable,
                reminded,
                reminder_stage: stage.and_then(|s| s.as_str().map(str::to_owned)),
                reminder_why: message.and_then(|m| m.why),
                reminder_reason: reason,
            });
        }
        providers.push(DayProvider {
            id: p.id,
            name: p.name,
        });
    }
    let answer = json!({"day": head, "providers": providers, "bookings": bookings, "moves": moves});
    Ok(answer)
}

async fn hours(read: &mut Read) -> Result<Value, CommandError> {
    let out = Get::answer(read, chrono::Utc::now()).await?;
    let week = Week {
        same: out.same,
        extra_openings: out.extra_openings,
        inactive_with_hours: out.inactive_with_hours,
    };
    let (mut providers, mut ranges) = (vec![], vec![]);
    for p in out.providers {
        for d in p.days {
            let of_day = |r: crate::hours::Range| OpenRange {
                provider: p.id.clone(),
                weekday: d.weekday,
                start: r.start,
                end: r.end,
            };
            ranges.extend(d.ranges.into_iter().map(of_day));
        }
        providers.push(WeekProvider {
            id: p.id,
            name: p.name,
            dated_rules: p.dated_rules,
        });
    }
    Ok(json!({"week": week, "providers": providers, "ranges": ranges}))
}

async fn slots(read: &mut Read, asked: Value) -> Result<Value, CommandError> {
    let input = FindSlotsInput {
        service: text(&asked, "service"),
        provider: text(&asked, "provider"),
        day: text(&asked, "day"),
        page: None,
        staff: true,
    };
    let out = FindSlots::answer(read, &input, chrono::Utc::now(), true).await?;
    let free = Free {
        provider_label: out.provider_label,
        any_provider: out.any_provider,
        nothing_free: out.empty_note,
    };
    let services = out.services.into_iter().map(|s| SlotService {
        id: s.id,
        name: s.name,
        duration_min: s.duration_min,
    });
    let providers = out.providers.into_iter().map(|p| SlotProvider {
        id: p.id,
        name: p.name,
        title: p.title,
    });
    let slots = out.slots.into_iter().map(|s| Slot {
        start: s.start,
        label: s.label,
    });
    let (services, providers): (Vec<_>, Vec<_>) = (services.collect(), providers.collect());
    let slots: Vec<_> = slots.collect();
    let answer =
        json!({"free": free, "services": services, "providers": providers, "slots": slots});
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
