# crates/modules: one crate per module
Only rules a test or script checks are written here; the check is named beside each.
- A module uses core only through `core::sdk`: `crates/core/tests/sdk_boundary.rs`.
- A module depends on another module crate only where listed: `crates/core/tests/architecture.rs` f22; the count of such edges: `crates/server/tests/boundary_ratchet.rs` L2.
- A module built on another's crate says what it reads in `module.toml`: `crates/core/tests/architecture.rs` (declares what it reads).
- A module's SQL names no other module's table: `crates/server/tests/boundary_ratchet.rs` L7. Its raw `sqlx` lines may only fall: L3 and `crates/core/tests/debt_guard.rs`.
- SQLite-only SQL, `SqliteConnection` and `SqlitePool` in a module, and language lists outside the kernel may only fall: `crates/core/tests/debt_guard.rs`.
- No new `core::sdk` name without need: the count of sdk names may only fall: `crates/core/tests/debt_guard.rs`.
- A module's tables carry its id as prefix, and no other crate takes it: `crates/server/tests/reserved_module_prefixes.rs`.
- Every module's commands, record types and permissions are listed: `crates/server/tests/names_list.rs`.
- Run the source-reading checks in seconds: `scripts/boundary-check`.
