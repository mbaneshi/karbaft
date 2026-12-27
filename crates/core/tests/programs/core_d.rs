//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../ai_observability.rs"]
mod ai_observability;
#[path = "../architecture.rs"]
mod architecture;
#[path = "../auth.rs"]
mod auth;
#[path = "../currency.rs"]
mod currency;
#[path = "../document_pages.rs"]
mod document_pages;
#[path = "../end_user.rs"]
mod end_user;
#[path = "../eventlog_pages.rs"]
mod eventlog_pages;
#[path = "../module_db.rs"]
mod module_db;
#[path = "../money_format.rs"]
mod money_format;
#[path = "../outbox_delivery.rs"]
mod outbox_delivery;
#[path = "../payment.rs"]
mod payment;
#[path = "../plans.rs"]
mod plans;
#[path = "../reserved_tables.rs"]
mod reserved_tables;
#[path = "../settings.rs"]
mod settings;
#[path = "../site_theme_karbaft.rs"]
mod site_theme_karbaft;
#[path = "../subscription.rs"]
mod subscription;
#[path = "../theme_look.rs"]
mod theme_look;
