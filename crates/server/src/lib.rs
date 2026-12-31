pub mod action;
pub mod addresses;
pub mod admin;
pub mod api;
pub mod app;
pub mod app_mounts;
pub mod booking;
pub mod booking_facts;
pub mod brand;
pub use karb_engine::brief;
pub mod colleagues;
pub mod contract;
use karb_words::dates;
pub mod end_users;
mod engine;
mod faults;
mod flash;
pub mod fleet;
pub mod forms;
pub mod header_ui;
pub mod health;
pub mod hooks;
pub mod inbound_work;
pub mod language;
pub mod limiter;
pub mod live;
pub mod maintenance;
pub mod module_pages;
mod module_reads;
pub mod origin;
pub mod pages_cli;
pub mod pay;
pub mod phone_codes;
pub mod phone_ui;
pub mod plans;
mod posts_source;
pub mod proactive;
pub mod problem;
pub mod program;
pub mod public;
pub mod readiness;
pub mod render;
pub mod sample_site;
pub mod send_once;
pub mod sms_alarm;
pub mod status;
pub mod storage;
#[cfg(feature = "studio")]
pub mod studio_brand;
pub use karb_sheet::{style, tokens};
pub mod supervise;
pub mod to_the_end;
pub mod translations_import;
pub mod translations_view;
pub mod views {
    pub use crate::module_reads::*;
    pub use karb_views::*;
}
pub mod whats_new;

/// The packs crate, under the names it had here.
pub use karb_packs::{home, opening, pack, pack_demo, pack_demo_remove, recipe, sample_text};

/// The library's words, with the modules' own from the kernel.
pub mod wording {
    pub use karb_words::wording::lang_of;

    pub fn t(lang: karb_core::text::Lang, key: &str) -> &'static str {
        karb_words::wording::t(lang, key, karb_core::wording::text)
    }
}
