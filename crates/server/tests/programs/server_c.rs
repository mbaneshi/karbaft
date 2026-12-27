//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../agent_tools.rs"]
mod agent_tools;
#[path = "../appointments_retention.rs"]
mod appointments_retention;
#[path = "../blocks_catalogue.rs"]
mod blocks_catalogue;
#[path = "../brand_partner.rs"]
mod brand_partner;
#[path = "../catalogue_snapshots.rs"]
mod catalogue_snapshots;
#[path = "../end_users.rs"]
mod end_users;
#[path = "../linked_cards.rs"]
mod linked_cards;
#[path = "../outbox_failures.rs"]
mod outbox_failures;
#[path = "../outbox_worker.rs"]
mod outbox_worker;
#[path = "../page_catalogue.rs"]
mod page_catalogue;
#[path = "../palette_render.rs"]
mod palette_render;
#[path = "../phone_signin_api.rs"]
mod phone_signin_api;
#[path = "../plans.rs"]
mod plans;
#[path = "../portuguese.rs"]
mod portuguese;
#[path = "../public_site.rs"]
mod public_site;
#[path = "../redirects.rs"]
mod redirects;
#[path = "../restore_proof.rs"]
mod restore_proof;
#[path = "../rss_feed.rs"]
mod rss_feed;
#[path = "../screens.rs"]
mod screens;
#[path = "../showcases.rs"]
mod showcases;
#[path = "../stage_choose_pack.rs"]
mod stage_choose_pack;
#[path = "../stage_pack.rs"]
mod stage_pack;
#[path = "../status.rs"]
mod status;
#[path = "../work_rules.rs"]
mod work_rules;
#[path = "../working_hours.rs"]
mod working_hours;
