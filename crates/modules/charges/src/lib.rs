//! Rent and the shared charge of one owner's building (#993).
//!
//! The records (building, unit, tenant, lease) are ordinary ones. Money is
//! kept in the module's own tables, which no generated command reaches and
//! which only grow: a correction is a new line that reverses an old one, and
//! a balance is always the sum of the lines.

mod book;
mod ledger;
mod owner;
mod reads;
mod records;
mod remind;
mod run;
mod setup;
mod views;

pub use records::{Building, Lease, Tenant, Unit};

use karb_core::sdk::{
    ActorKind, CommandError, Ctx, FieldErrors, Module, ModuleBuilder, jalali, sqlx,
};

/// The most one amount may be, in rials; sums of a building's lines stay far
/// from the limit of `i64`.
pub const MAX_RIAL: i64 = 1_000_000_000_000_000;

pub struct Charges;

impl Module for Charges {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.entity::<Building>();
        m.entity::<Unit>();
        m.entity::<Tenant>();
        m.entity::<Lease>();
        m.setup(ledger::SETUP);
        m.command_with(|db| run::Preview { db });
        m.command_with(|db| run::Post { db });
        m.command_with(|db| setup::Units { db });
        m.command_with(|db| setup::Leases { db });
        m.command_with(|db| ledger::Charge { db });
        m.command_with(|db| ledger::Pay { db });
        m.command_with(|db| ledger::Reverse { db });
        m.command_with(|db| ledger::AddExpense { db });
        m.command_with(|db| ledger::ReverseExpense { db });
        m.command_with(|db| remind::Remind { db });
        m.command_with(|db| records::EraseTenant { db });
        m.command_with(|db| records::Retention { db });
        reads::register(m);
        m.command_with(|db| views::MonthView { db });
        m.command_with(|db| views::Account { db });
        m.command_with(|db| views::Expenses { db });
        m.command_with(|db| views::LeasesEnding { db });
        m.setup(records::left_table());
        m.job(records::retention_job());
        m.waiting(|db| karb_core::sdk::Waits::counts(owner::LeftBehind { db }));
        m.wording(owner::WORDS);
    }
}

fn other(e: sqlx::Error) -> CommandError {
    CommandError::Other(e.into())
}

/// Money is written by a person only: never a visitor, the assistant or a job.
fn person(ctx: &Ctx) -> Result<(), CommandError> {
    match ctx.actor.kind {
        ActorKind::Human => Ok(()),
        _ => Err(CommandError::Forbidden {
            reason: "only a person may do this".to_owned(),
        }),
    }
}

/// A refusal on one field: `code` is what a screen words.
fn refused(field: &str, code: &str, message: &str) -> CommandError {
    let mut errors = FieldErrors::default();
    errors.insert(format!("/{field}"), code.to_owned(), message.to_owned());
    CommandError::Invalid(errors)
}

fn amount(field: &str, rial: i64) -> Result<i64, CommandError> {
    if (1..=MAX_RIAL).contains(&rial) {
        Ok(rial)
    } else {
        Err(refused(field, "amount", "a whole amount above zero"))
    }
}

/// A Jalali month written `1405-10`, in Latin or Persian digits.
fn month(field: &str, text: &str) -> Result<(i32, u32), CommandError> {
    let latin = jalali::latin_digits(text.trim());
    latin
        .split_once('-')
        .and_then(|(y, m)| Some((y.parse::<i32>().ok()?, m.parse::<u32>().ok()?)))
        .filter(|(y, m)| (1300..=1600).contains(y) && (1..=12).contains(m))
        .ok_or_else(|| refused(field, "month", "a month, as 1405-10"))
}

fn month_name((y, m): (i32, u32)) -> String {
    format!("{y:04}-{m:02}")
}

/// A day written in full, `YYYY-MM-DD`: what it parses to prints back as
/// typed, so days also sort as text.
fn real_day(text: &str) -> Option<chrono::NaiveDate> {
    let day: chrono::NaiveDate = text.parse().ok()?;
    (day.to_string() == text).then_some(day)
}

/// A `YYYY-MM-DD` day, not after tomorrow (any time zone's today).
fn past_day(ctx: &Ctx, field: &str, text: &str) -> Result<chrono::NaiveDate, CommandError> {
    let day = real_day(text).ok_or_else(|| refused(field, "date", "a day, as YYYY-MM-DD"))?;
    if day > (ctx.clock.now() + chrono::Duration::days(1)).date_naive() {
        return Err(refused(field, "future", "that day has not come"));
    }
    Ok(day)
}
