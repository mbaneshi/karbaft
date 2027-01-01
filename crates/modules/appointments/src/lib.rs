//! Appointments: slot booking for clinics and other businesses with
//! providers, services and shared resources. This crate holds the eleven
//! entity types and the runtime-switch resolution; the availability engine,
//! the occupancy grid and the booking commands build on top of them.
//!
//! A booking is personal data: kept for `RETENTION_DAYS` after its start and
//! never written to the event log (K6). Built only on `karb_core::sdk`.

mod approve;
mod block;
mod block_view;
mod booking_words;
pub mod browse;
mod cancel;
mod cancel_page;
mod code_page;
mod confirm;
pub mod counts;
mod due;
pub mod engine;
pub mod hold;
pub mod hours;
pub mod messages;
pub mod model;
mod notice;
pub mod occupancy;
mod own;
mod owner;
pub mod readiness;
mod reads;
mod release;
mod result_pages;
pub mod rows;
mod schedule;
mod sql;
mod staff;
pub mod switches;
pub mod tracking;
mod upcoming;

pub use approve::approval_text;
pub use block::{services_section, services_source};
pub use counts::{
    BookingContact, HoursRow, PendingBooking, booking_contact, booking_data, has_any_hours,
    pending_approvals, provider_hours,
};
use karb_core::sdk::{JobDecl, Lane, Module, ModuleBuilder};
use model::*;
pub use readiness::first_missing_step;
pub use rows::{BookingNames, booking_names};
pub use sql::counts::{day_screen_bookings, unconfirmed_bookings};
pub use sql::readiness::hours_as_seeded;
use std::time::Duration;

/// The id in the manifest: what the server reads this module's records by.
pub const ID: &str = "appointments";

pub struct Appointments;

impl Module for Appointments {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.wording(booking_words::BOOKING_WORDS);
        reads::register(m);
        m.waiting(|db| karb_core::sdk::Waits::counts(owner::Bookings { db }));
        m.readiness(|db| owner::Bookings { db });
        m.wording(owner::WORDS);
        m.entity::<Location>();
        m.entity::<Service>();
        m.entity::<Provider>();
        m.entity::<ProviderService>();
        m.entity::<ResourcePool>();
        m.entity::<ResourceUnit>();
        m.entity::<ServiceRequirement>();
        m.entity::<AvailabilityRule>();
        m.entity::<AvailabilityOverride>();
        m.entity::<Booking>();
        m.entity::<switches::BookingSettings>();
        m.command_with(|db| browse::FindSlots { db });
        m.command_with(|db| hold::Hold { db });
        m.command_with(|db| confirm::Confirm { db });
        m.command_with(|db| release::ReleaseHold { db });
        m.command_with(|db| approve::ApproveAndTell { db });
        m.command_with(|db| staff::Book { db });
        m.command_with(|db| staff::Reschedule { db });
        m.command_with(|db| staff::SetStatus { db });
        m.command_with(|db| staff::Day { db });
        m.command_with(|db| upcoming::Upcoming { db });
        m.command_with(|db| due::RunDue { db });
        m.command_with(|db| due::HoldExpire { db });
        m.command_with(|db| due::Remind { db });
        m.command_with(|db| due::LowSlots { db });
        m.command_with(|db| cancel::CancelByLink { db });
        m.command_with(|db| hours::Get { db });
        m.command_with(|db| hours::Set { db });
        // Each hold and reminder has its own run-once job (`schedule`); this
        // hourly pass catches any booking without one (made before them, or
        // whose job failed), so a failed or cut-short pass costs an hour.
        m.job(JobDecl {
            name: "appointments.due",
            command: "appointment.run_due",
            every: Duration::from_secs(3_600),
            perms: &["appointment:system"],
            lane: Lane::Default,
        });
        // The owner's low-slots alert keeps the five-minute pace it had
        // inside the old sweep (sent at most once a local day).
        m.job(JobDecl {
            name: "appointments.low_slots",
            command: "appointment.low_slots",
            every: Duration::from_secs(5 * 60),
            perms: &["appointment:system"],
            lane: Lane::Default,
        });
        m.setup(occupancy::SETUP);
        m.setup(occupancy::grid());
        m.setup(upcoming::SETUP);
        m.setup(hold::codes());
        m.setup(cancel::SETUP);
        m.setup(due::SETUP);
        m.setup(due::alerts());
        m.setup(schedule::SETUP);
        m.setup(schedule::jobs());
        block::register(m);
        m.templates(&[
            (notice::TEMPLATE, include_str!("../templates/notice.html")),
            (
                "appointments/sentence.html",
                include_str!("../templates/sentence.html"),
            ),
        ]);
        cancel_page::register(m);
        result_pages::register(m);
        code_page::register(m);
    }
}
