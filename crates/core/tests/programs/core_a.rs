//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../agent_in_role.rs"]
mod agent_in_role;
#[path = "../ai_gate.rs"]
mod ai_gate;
#[path = "../command.rs"]
mod command;
#[path = "../db.rs"]
mod db;
#[path = "../entity.rs"]
mod entity;
#[path = "../entity_ref.rs"]
mod entity_ref;
#[path = "../event_privacy.rs"]
mod event_privacy;
#[path = "../inbound.rs"]
mod inbound;
#[path = "../jobs.rs"]
mod jobs;
#[path = "../module_blocks.rs"]
mod module_blocks;
#[path = "../notify.rs"]
mod notify;
#[path = "../policy.rs"]
mod policy;
#[path = "../proposal_submit.rs"]
mod proposal_submit;
#[path = "../public_rows.rs"]
mod public_rows;
#[path = "../settings_form.rs"]
mod settings_form;
#[path = "../storage.rs"]
mod storage;
#[path = "../table_writers.rs"]
mod table_writers;
#[path = "../upgrade_fixture.rs"]
mod upgrade_fixture;
#[path = "../write_rule.rs"]
mod write_rule;
