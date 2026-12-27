//! One test program made of the files named here; each file stays where it is.
//! `scripts/ci-test` still gives every file a process of its own.
//! A new file in `tests/` needs a line in one of these programs: `scripts/test-programs` checks it.
#![allow(clippy::duplicate_mod)]

#[path = "../blog_memory.rs"]
mod blog_memory;
#[path = "../boundary_ratchet.rs"]
mod boundary_ratchet;
#[path = "../brand_foreign.rs"]
mod brand_foreign;
#[path = "../brand_golden.rs"]
mod brand_golden;
#[path = "../brand_only.rs"]
mod brand_only;
#[path = "../client_loop.rs"]
mod client_loop;
#[path = "../client_templates.rs"]
mod client_templates;
#[path = "../commands_api.rs"]
mod commands_api;
#[path = "../daftar.rs"]
mod daftar;
#[path = "../docker_embeds.rs"]
mod docker_embeds;
#[path = "../drawing_sources.rs"]
mod drawing_sources;
#[path = "../engine_approval.rs"]
mod engine_approval;
#[path = "../forms_closed_line.rs"]
mod forms_closed_line;
#[path = "../inbound_work.rs"]
mod inbound_work;
#[path = "../lead_follow_up.rs"]
mod lead_follow_up;
#[path = "../module_blocks.rs"]
mod module_blocks;
#[path = "../proactive.rs"]
mod proactive;
#[path = "../role_reads.rs"]
mod role_reads;
#[path = "../s2_exit.rs"]
mod s2_exit;
#[path = "../seo_head.rs"]
mod seo_head;
#[path = "../shop_order_path.rs"]
mod shop_order_path;
#[path = "../steps_render.rs"]
mod steps_render;
#[path = "../stop_kernel_chat.rs"]
mod stop_kernel_chat;
#[path = "../vocabulary.rs"]
mod vocabulary;
