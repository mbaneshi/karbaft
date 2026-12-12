//! Appointments: slot booking for clinics and other businesses with
//! providers, services and shared resources. This crate holds the eleven
//! entity types and the runtime-switch resolution; the availability engine,
//! the occupancy grid and the booking commands build on top of them.
//!
//! A booking is personal data: kept for `RETENTION_DAYS` after its start and
//! never written to the event log (K6). Built only on `karb_core::sdk`.

pub mod browse;
pub mod engine;
pub mod model;
pub mod occupancy;
pub mod switches;

use karb_core::sdk::{Module, ModuleBuilder};
use model::*;

pub struct Appointments;

impl Module for Appointments {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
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
        m.setup(occupancy::SETUP);
    }
}
