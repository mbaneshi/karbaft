# crates/core: the kernel
Only rules a test or script checks are written here; the check is named beside each. Run the ones that read the source in seconds: `scripts/boundary-check`.
- Core has no line limit: `tests/architecture.rs` f20 prints the count and stops nothing, and no claim file is written any more.
- No industry term in core code: `tests/architecture.rs` f21.
- Modules reach core only through `core::sdk`: `tests/sdk_boundary.rs`.
- Module crates depend on each other only where listed: `tests/architecture.rs` f22.
- Outside `site/`, `theme/` and `view.rs`, the page builder is named only where listed: `tests/architecture.rs` (page builder rule).
- Areas that need each other in a circle may only shrink: `tests/architecture.rs` (kernel circle).
- A table has one writing unit unless listed: `tests/table_writers.rs`. Every write begins in the write queue: `tests/write_rule.rs`.
- The kernel's tables stand in one file, open until the lock: `tests/one_file_of_tables.rs`. From the lock on it never changes: `tests/frozen_migrations.rs` (the kernel's half stands aside). No unsafe code: `unsafe_code = "forbid"` in `Cargo.toml`.
- The event log's hash recipe, and rows waiting since v0.18.35, keep reading: `tests/eventlog_golden.rs`, `tests/pending_from_v0_18_35.rs`.
- Raw queries, SQLite types, sdk names, languages, currencies, `ModuleBuilder` ways: counted, may only fall: `tests/debt_guard.rs`.
- Stored command, record, permission and setting names keep resolving: `crates/server/tests/names_list.rs` and `names.txt`.
- A raised guard number carries `Raises: NAME old -> new: why` in its commit: `scripts/boundary-rises` lists them and fails on one without.
