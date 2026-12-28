# Line A, the look, read only: what was run

Branch `claude/line-a-look`, joined with `dev` 67052936f.

## Full run

- `cargo test -p karb-core -p karb-server -p karb-engine -p karb-module-blocks`: no failure (310 result lines).
- Dashboard: build, unit tests 1,953 of 1,953, `pnpm check` 0 errors (145 warnings, not compared with `dev`).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- After that run only `crates/server/tests/only_read.rs` changed; it was run again, 10 of 10.
- Not run: the browser tests (`e2e-site`); the pictures are not made yet.

## Waits for the founder's yes

Existing tests that now expect something else:

- `crates/core/tests/layout.rs`, `a_leaf_may_declare_only_look_keys`: a leaf declaring `surface` is no longer refused. This expects less.
- Same file, `a_layout_style_key_must_be_known`: the unknown key tried is `blur`, because `shadow` is now known.
- `crates/server/tests/cli.rs`, unmotion: 3 blocks cleared where it said 2, because `sequence` and `connector` are motion keys.
- `crates/core/tests/place.rs`: the place keys are the last three of the list, where they were "from index 20".

## Tests that switch writing on, and where the shipped state is covered

The switch holds for the thread of the one test that calls it.

| File | Writing off covered by |
|---|---|
| `core/tests/agent_turn.rs` | `only_read.rs`: the assistant's instructions and tool offer no look (both turns) |
| `engine/tests/assistant.rs` | same, the durable run |
| `core/tests/layout.rs`, `core/tests/node.rs` | `only_read.rs` `the_editor_forms_offer_no_look` |
| `server/tests/badge.rs`, `node_style.rs`, `surface_steps.rs`, `text_fill.rs` | `only_read.rs` `no_command_adds_the_look_and_a_stored_one_stays`: a stored row of each is drawn and saved again |
| `server/tests/blocks_catalogue.rs` | `only_read.rs`: the badge is refused when added, kept and not offered |
| `server/tests/cli.rs` | the `karb` program it starts runs with writing off; only the seeding in the test process writes |
