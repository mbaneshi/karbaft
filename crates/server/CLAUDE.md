# crates/server: the `karb` binary
Only rules a test or script checks are written here; the check is named beside each.
- The server names modules, writes and begins transactions only as counted (L1 to L7): `tests/boundary_ratchet.rs` and `boundary_ratchet.json`.
- Server lines that know a module (its table, its crate, its id) may only fall: `crates/core/tests/debt_guard.rs`.
- Every file the server embeds is copied into the release image: `tests/docker_embeds.rs`, `crates/core/tests/architecture.rs` (release image).
- A command's input a key may call does not change without `API_VERSION` moving: `tests/api_contract.rs` and `api_contract.json`.
- Every command writes its own event rows; the reviewed visitor and agent lists: `tests/kernel_invariants.rs`, `tests/h0_safety.rs`.
- Command, record, permission, setting, job and block names keep resolving: `tests/names_list.rs` and `names.txt`.
- A proposal waiting under v0.18.35 is still read and decided: `tests/pending_proposal_v0_18_35.rs`.
- Our name appears only under `brand/`: `tests/brand_only.rs`, `tests/brand_foreign.rs`.
- No module uses a reserved table prefix: `tests/reserved_module_prefixes.rs`. Every feature's tests run in some CI leg: `scripts/test-ci-features`.
- The checks that read only the source: `scripts/boundary-check`; the ones listed here need the server built.
