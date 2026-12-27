//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../aliases.rs"]
mod aliases;
#[path = "../auto_menu.rs"]
mod auto_menu;
#[path = "../bazdid.rs"]
mod bazdid;
#[path = "../brand_zarinpal.rs"]
mod brand_zarinpal;
#[path = "../catalogue_install.rs"]
mod catalogue_install;
#[path = "../client_notice.rs"]
mod client_notice;
#[path = "../colleague_limits.rs"]
mod colleague_limits;
#[path = "../contract.rs"]
mod contract;
#[path = "../contract_matches.rs"]
mod contract_matches;
#[path = "../demo_link.rs"]
mod demo_link;
#[path = "../empty_section.rs"]
mod empty_section;
#[path = "../engine_boot.rs"]
mod engine_boot;
#[path = "../forms.rs"]
mod forms;
#[path = "../grid_reverse.rs"]
mod grid_reverse;
#[path = "../layout_render.rs"]
mod layout_render;
#[path = "../licenses_pages.rs"]
mod licenses_pages;
#[path = "../motion.rs"]
mod motion;
#[path = "../pack_targets.rs"]
mod pack_targets;
#[path = "../pack_vars.rs"]
mod pack_vars;
#[path = "../public_fallback.rs"]
mod public_fallback;
#[path = "../roles.rs"]
mod roles;
#[path = "../s1_exit.rs"]
mod s1_exit;
#[path = "../services_block.rs"]
mod services_block;
#[path = "../whats_new.rs"]
mod whats_new;
