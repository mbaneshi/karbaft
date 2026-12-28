# Line A, the look, read only: what was run

Branch `claude/line-a-look`, joined with `dev` 67052936f.

## Full run

- `cargo test -p karb-core -p karb-server -p karb-engine -p karb-module-blocks`: no failure (310 result lines).
- Dashboard: build, unit tests 1,953 of 1,953, `pnpm check` 0 errors (145 warnings, not compared with `dev`).
- `cargo clippy --workspace --all-targets -- -D warnings`: clean.
- After that run only `crates/server/tests/only_read.rs` changed; it was run again, 10 of 10.
- The browser tests: see below. The before and after pictures are not made yet.

## Waits for the founder's yes: every changed test and golden file

Taken from `git diff 67052936f` over the test and golden files that `dev` already has. New test files are not listed.

### Expects less (one)

- `core/tests/layout.rs`, `a_leaf_may_declare_only_look_keys`: a leaf declaring `surface` is no longer refused.

### A list or count of known names grows, or an example changes because the old one is now a known name

| File | What changed |
|---|---|
| `core/tests/agent_turn.rs`, `engine/tests/assistant.rs` | the `hover` steps: 2 to 5; new sentences asserted (badge, shadow, underline and bar) |
| `core/tests/catalogue.rs` | page types 31 to 32 (`badge`), variants 60 to 63 |
| `core/tests/node.rs` | `hover` steps and labels 2 to 5; style keys 23 to 27; the keys of a leaf 1 to 3; `size` moved from place 19 to 22 |
| `core/tests/layout.rs` | the key lists of stack, grid, box, heading and badge grow (also the served `style` list and the form order of a heading); the unknown key tried is `blur`, was `shadow` |
| `core/tests/page_change.rs` | the unknown key tried is `blur`, was `shadow`, twice; a new connector test |
| `core/tests/place.rs` | the place keys are asserted as the last three keys, was "from place 20" |
| `core/tests/theme_palette.rs` | a new test only |
| `server/tests/cli.rs` | `unmotion` clears 3 blocks, was 2, three times: `sequence` and `connector` are motion keys now and the made-up page holds them |
| `server/tests/catalogue_install.rs`, `catalogue_snapshots.rs` | types 31 to 32, templates 64 to 67, layout entries 13 to 14 |
| `server/tests/layout_render.rs` | the list of templates and of keys grows (11 to 12) |
| `server/tests/node_style.rs`, `blocks_catalogue.rs` | additions only, besides the writing switch |
| `dashboard Blocks.test.ts`, `e2e-site/layout.spec.ts` | additions only |
| `schemas.json`, `layout_catalogue.json`, `page_ops.json`, `layout_block_errors.txt`, `modules/blocks/src/fixtures.json` | additions only: no old key, member or value is gone |

### Fits neither group

- The tests of the next section now call `write_look_in_tests()`: what they expect is as above, but they run with writing on, which no release does yet.
- `server/tests/only_read.rs`: it asks the renamed `refuse_unwritten` (was `refuse_place_writes`), which refuses all the old one did and the look besides; and it has new tests.
- `core/tests/architecture.rs`: `LINES_IN_A_CIRCLE` 17,942 to 17,935, which is stricter.

## Browser tests

`badge.spec.ts`, `surface.spec.ts` and the connector tests of `layout.spec.ts` made their pages through the API, which this release refuses. They now store them in the database (`makeStoredPage` in `e2e-site/db.mjs`). Run here: the three files, 25 of 25, without comparing pictures. The rest of `e2e-site` was not run here.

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
