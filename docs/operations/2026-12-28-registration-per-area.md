# Registration per area (`claude/kernel-module-registration`, on `train/v0.18.37` `a76d408cc`)

Each area's commands are registered by a function beside them; `build_parts` calls them from one block sorted
by path.

**Measured:** two invented areas (`bazaar`, `tickets`), each on its own branch: the old base conflicts in
`app.rs`; this branch merges cleanly and compiles. Core and server tests with `mcp`, `charges`, `content`,
`channels`, `cad` pass after the two ratchet numbers were lowered; `boundary-check` passes. No new way to
register, no new SDK name, same contract file.

**What it does not do:**

- The trial used invented areas inside the server, **not two new module crates**. Two new crates still collide
  on the one-line `default = [...]` list in `crates/server/Cargo.toml` and `crates/modules/all/Cargo.toml`, and
  on the appended push in `crates/modules/all/src/lib.rs`.
- Two new areas whose names sort next to each other still conflict.
- The fields of `AppState` are unchanged.
- Of the 34 outside files a new module touched on `dev`, none is claimed gone; not recounted.
- **Open stacked work that rewrites the `SendDue` line in `app.rs` (#972, #978, #987, #1006) will conflict once:**
  the line now lives in `crates/server/src/brief.rs`, `register_commands`.
