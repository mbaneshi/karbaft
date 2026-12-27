//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
//! These are the files CI also runs by name with the optional features on (ci.yml, `cad`):
//! together, so that this step builds nothing else.
#![allow(clippy::duplicate_mod)]

#[path = "../api_contract.rs"]
mod api_contract;
#[path = "../api_keyed.rs"]
mod api_keyed;
#[path = "../bot_api.rs"]
mod bot_api;
#[path = "../channels_proposal.rs"]
mod channels_proposal;
#[path = "../channels_retention.rs"]
mod channels_retention;
#[path = "../charges.rs"]
mod charges;
#[path = "../content_delivery.rs"]
mod content_delivery;
#[path = "../content_job_only.rs"]
mod content_job_only;
#[path = "../content_plan.rs"]
mod content_plan;
#[path = "../content_publish.rs"]
mod content_publish;
#[path = "../home_export.rs"]
mod home_export;
#[path = "../mcp_door.rs"]
mod mcp_door;
#[path = "../reserved_module_prefixes.rs"]
mod reserved_module_prefixes;
#[path = "../staff.rs"]
mod staff;
