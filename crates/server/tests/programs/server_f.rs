//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../admin.rs"]
mod admin;
#[path = "../agent_api.rs"]
mod agent_api;
#[path = "../binding_action.rs"]
mod binding_action;
#[path = "../brand_cli.rs"]
mod brand_cli;
#[path = "../brief_api.rs"]
mod brief_api;
#[path = "../crm_direct_channels.rs"]
mod crm_direct_channels;
#[path = "../crm_module.rs"]
mod crm_module;
#[path = "../empty_shop.rs"]
mod empty_shop;
#[path = "../entities_api.rs"]
mod entities_api;
#[path = "../field_messages.rs"]
mod field_messages;
#[path = "../fleet_checkin.rs"]
mod fleet_checkin;
#[path = "../fleet_demos.rs"]
mod fleet_demos;
#[path = "../fleet_jobs.rs"]
mod fleet_jobs;
#[path = "../frame_pack.rs"]
mod frame_pack;
#[path = "../login_throttle.rs"]
mod login_throttle;
#[path = "../looks.rs"]
mod looks;
#[path = "../phone_ui.rs"]
mod phone_ui;
#[path = "../public.rs"]
mod public;
#[path = "../read_document.rs"]
mod read_document;
#[path = "../readyz.rs"]
mod readyz;
#[path = "../setup_link_api.rs"]
mod setup_link_api;
#[path = "../studio_queue.rs"]
mod studio_queue;
#[path = "../twins.rs"]
mod twins;
#[path = "../wallet_topup.rs"]
mod wallet_topup;
