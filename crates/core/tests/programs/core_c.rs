//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../action.rs"]
mod action;
#[path = "../backup.rs"]
mod backup;
#[path = "../bot_link.rs"]
mod bot_link;
#[path = "../config.rs"]
mod config;
#[path = "../dry_run.rs"]
mod dry_run;
#[path = "../entitlement.rs"]
mod entitlement;
#[path = "../entity_intake.rs"]
mod entity_intake;
#[path = "../events.rs"]
mod events;
#[path = "../layout.rs"]
mod layout;
#[path = "../money_reads.rs"]
mod money_reads;
#[path = "../node.rs"]
mod node;
#[path = "../payment_permission.rs"]
mod payment_permission;
#[path = "../phone_signin.rs"]
mod phone_signin;
#[path = "../public_pages.rs"]
mod public_pages;
#[path = "../retention.rs"]
mod retention;
#[path = "../sdk_boundary.rs"]
mod sdk_boundary;
#[path = "../setup_link.rs"]
mod setup_link;
#[path = "../source.rs"]
mod source;
#[path = "../theme_palette.rs"]
mod theme_palette;
#[path = "../translatable.rs"]
mod translatable;
#[path = "../wallet.rs"]
mod wallet;
