//! Journeys: data-driven guided paths from a starting point to a goal (spec
//! `docs/superpowers/specs/2026-12-17-journeys-design.md`, plan
//! `docs/superpowers/plans/2026-12-18-journeys-implementation.md`).
//!
//! The roadmap builder is a pure function over plain structs; sources (the
//! licences catalogue first) are thin adapters. Nothing is dropped, reworded
//! or hidden: an item for another applicant is only marked.
//!
//! Uses the engine only through `karb_core::sdk` (the boundary test enforces
//! it).

mod definitions;
mod engine;
mod model;
mod owner;
mod pages;
mod source_licenses;

pub use definitions::LICENSES;
pub use engine::build;
pub use model::{AudienceRule, Definition, Facts, Item, MarkedItem, Roadmap, Stage, StageDef};
pub use pages::{APPLICANTS, assessment_page, roadmap_page};
pub use source_licenses::{LicenseHeader, from_license};

use karb_core::sdk::{Module, ModuleBuilder};

pub struct Journeys;

impl Module for Journeys {
    fn manifest(&self) -> &'static str {
        include_str!("../module.toml")
    }
    fn register(&self, m: &mut ModuleBuilder) {
        m.waiting(|db| karb_core::sdk::Waits::counts(owner::Journeys { db }));
        m.wording(owner::WORDS);
        pages::register(m);
    }
}
