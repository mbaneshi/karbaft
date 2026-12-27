//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../binding_snapshots.rs"]
mod binding_snapshots;
#[path = "../booking_language.rs"]
mod booking_language;
#[path = "../changesets_api.rs"]
mod changesets_api;
#[path = "../dial_links.rs"]
mod dial_links;
#[path = "../drawings.rs"]
mod drawings;
#[path = "../entitlement.rs"]
mod entitlement;
#[path = "../facts_line.rs"]
mod facts_line;
#[path = "../fleet.rs"]
mod fleet;
#[path = "../header_chrome.rs"]
mod header_chrome;
#[path = "../header_ui.rs"]
mod header_ui;
#[path = "../hooks.rs"]
mod hooks;
#[path = "../intake_lane.rs"]
mod intake_lane;
#[path = "../jobs.rs"]
mod jobs;
#[path = "../journeys_pages.rs"]
mod journeys_pages;
#[path = "../module_form_errors.rs"]
mod module_form_errors;
#[path = "../overview.rs"]
mod overview;
#[path = "../payment_blocks.rs"]
mod payment_blocks;
#[path = "../privacy_links.rs"]
mod privacy_links;
#[path = "../sample_gate.rs"]
mod sample_gate;
#[path = "../slider_pack.rs"]
mod slider_pack;
#[path = "../slider_render.rs"]
mod slider_render;
#[path = "../theme_preview.rs"]
mod theme_preview;
#[path = "../toy_module.rs"]
mod toy_module;
#[path = "../wallet_api.rs"]
mod wallet_api;
