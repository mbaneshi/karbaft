//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../agent_read.rs"]
mod agent_read;
#[path = "../changeset_theme.rs"]
mod changeset_theme;
#[path = "../definition.rs"]
mod definition;
#[path = "../document.rs"]
mod document;
#[path = "../document_commands.rs"]
mod document_commands;
#[path = "../eventlog.rs"]
mod eventlog;
#[path = "../frozen_migrations.rs"]
mod frozen_migrations;
#[path = "../inbound_capability.rs"]
mod inbound_capability;
#[path = "../inbox.rs"]
mod inbox;
#[path = "../jalali.rs"]
mod jalali;
#[path = "../outbox.rs"]
mod outbox;
#[path = "../page_change.rs"]
mod page_change;
#[path = "../place.rs"]
mod place;
#[path = "../proposal.rs"]
mod proposal;
#[path = "../proposal_decide.rs"]
mod proposal_decide;
#[path = "../site.rs"]
mod site;
#[path = "../site_edit.rs"]
mod site_edit;
#[path = "../staff_upgrade.rs"]
mod staff_upgrade;
#[path = "../text.rs"]
mod text;
#[path = "../translation.rs"]
mod translation;
#[path = "../write_queue.rs"]
mod write_queue;
