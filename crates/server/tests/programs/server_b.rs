//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../analytics.rs"]
mod analytics;
#[path = "../api.rs"]
mod api;
#[path = "../document_boot.rs"]
mod document_boot;
#[path = "../english_names.rs"]
mod english_names;
#[path = "../faq_module.rs"]
mod faq_module;
#[path = "../footer_member_link.rs"]
mod footer_member_link;
#[path = "../inbox_api.rs"]
mod inbox_api;
#[path = "../language_public.rs"]
mod language_public;
#[path = "../live_reload.rs"]
mod live_reload;
#[path = "../maintenance.rs"]
mod maintenance;
#[path = "../module_pages.rs"]
mod module_pages;
#[path = "../morning_brief.rs"]
mod morning_brief;
#[path = "../node_style.rs"]
mod node_style;
#[path = "../offer.rs"]
mod offer;
#[path = "../place.rs"]
mod place;
#[path = "../recipe.rs"]
mod recipe;
#[path = "../sample_site.rs"]
mod sample_site;
#[path = "../scale_snapshots.rs"]
mod scale_snapshots;
#[path = "../site_info.rs"]
mod site_info;
#[path = "../sms_alarm.rs"]
mod sms_alarm;
#[path = "../stage_render.rs"]
mod stage_render;
#[path = "../steps_pack.rs"]
mod steps_pack;
#[path = "../supervision.rs"]
mod supervision;
#[path = "../views.rs"]
mod views;
