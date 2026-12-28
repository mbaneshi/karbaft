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

## The repair on `claude/line-a-look-2` (commit `01ed37cf2` on `2e45b8764`)

Taken over from line A's owner, who was waiting for a permission. Two reds, each with one cause. Nothing of `claude/line-a-look` itself was pushed to.

### 1. `names_list` (built with `mcp`, `charges`, `content` and `channels`)

Group "a list of known names grows". `crates/server/tests/names.txt`, 17 lines, exactly the ones the test named:

- `block badge`; `variant badge default`, `variant badge number`, `variant badge sticker`; `blockstyle badge size`, `blockstyle badge surface`
- `style shadow`, `style sequence`, `style connector`, `style text_fill`
- `blockstyle box shadow`, `blockstyle box sequence`; `blockstyle grid connector`, `blockstyle grid sequence`; `blockstyle stack connector`, `blockstyle stack sequence`; `blockstyle heading text_fill`

`crates/server/tests/shapes_allowed.txt`, eight `+` lines (read here, written by nothing here): `block badge*`, `page style.connector*`, `page style.sequence*`, `page style.shadow*`, `page style.text_fill*`, and `page style.hover = "bar"`, `= "grow"`, `= "underline"`.

### 2. The served block list named a block nobody may store

`/v1/modules` listed `badge` in `x-blocks` with the mark `kept`, and storing it is refused (`style.not_yet`), so `looks.spec.ts:66` and `scales.spec.ts:90` could not make their page. Now a block type that is only kept stands apart, in `x-blocks-kept` on the page's `doc` (as `x-style-kept` does for keys). The editor reads both lists: a stored badge is kept, edited and removed, never added. The schema of the page operations, which the assistant and connected tools read, holds the offered list only. The two browser tests are untouched.

The test that was red and is green: `every_offered_block_can_be_stored` in `server/tests/only_read.rs` (writing off) and `every_offered_block_can_be_stored_once_the_look_is_written` in `server/tests/blocks_catalogue.rs` (writing on). The first, put on `2e45b8764` as it was, fails with "a block nobody may store is offered".

Changed expectations, each because the badge left the offered list:

| File | Group | What changed |
|---|---|---|
| `core/tests/site.rs` `page_schema_enumerates_blocks_for_the_editor` | expects less | the offered list is every built-in block but the kept ones; the kept list is asserted beside it, and both together are still every block |
| `core/tests/page_change.rs` `page_change_schema_lists_the_kinds_and_the_catalogue` | expects less | a block that is only read is not in the page operations' list; every other block still must be |
| `server/tests/only_read.rs` `the_editor_forms_offer_no_look` | fits neither | its last line asked for the mark `kept: true` in the answer; it asks for the list `x-blocks-kept` |
| `core/tests/definition.rs` | a count grows | keywords 27 to 28: `x-blocks-kept` |
| `core/tests/fixtures/schemas.json` | an example changes | the badge's entry moves from `x-blocks` to `x-blocks-kept` and loses `kept: true`; three lines |
| `core/tests/architecture.rs` | fits neither | `LINES_IN_A_CIRCLE` 17,935 to 17,942, with its `Raises:` line. That is equal to `dev`'s 17,942, not under it: the commit's `Raises:` line says "under", which is wrong |
| `core/line-budget/look-read-before-write.txt` | fits neither | 133 to 141, with its `Raises:` line: the same eight kernel lines |

### Run on `01ed37cf2`, CI's `CARGO_PROFILE_*`, Node 26.15.1, a fresh build

- `scripts/ci-test --workspace --locked --features mcp,karb-server/charges,karb-server/content,karb-server/channels`: 4,871 passed, 0 failed, 12 ignored.
- `cargo fmt --all --check` clean; `scripts/boundary-check` and `scripts/boundary-rises` exit 0.
- Dashboard: `pnpm check` 0 errors, `pnpm test` 1,953 of 1,953.
- Kernel lines in a circle: 17,942.
- NOT run here: both browser suites (they go to CI throughput, with pictures), clippy, the other feature sets.

### The dashboard's half, added after the second run (session 15)

15 planted two faults and all 186 tests of the widgets and the editor page stayed green: the picker offering a kept block, and the editor not reading the kept list. `web/dashboard/src/lib/widgets/Blocks.test.ts` now has `a block type that is only kept is edited where it is stored, and the picker does not offer it`. With either fault planted in `Blocks.svelte` it is red (the first: the picker's button for the badge is found; the second: the stored badge has no form), and green as the code stands. Dashboard unit tests whole: 1,954 of 1,954, `pnpm check` 0 errors. A small check only: no Rust file changed in that commit.

### Waits for the founder's look

Eight new reference pictures come with line A: the badge and the surface, light and dark, at 360 and 1280. A new reference picture enters a version only after the founder's yes.

## Counted with the leaves guard of v0.18.43 (`docs/architecture/LEAVES.md`, `a57308b07`)

In a throwaway join of `a57308b07` with each head; nothing of it is on a branch. Line A adds the file `crates/core/src/style_labels.rs`, which stands in no row of the page, and the guard stops there before it counts: for the count it was put into the row "Page builder and look". Where it belongs is part of the question below. `UPDATE_LEAVES=1 cargo test -p karb-core --test leaves_map`, then the row was read.

| Row "Page builder and look" | lines | doors |
|---|---|---|
| `a57308b07` (the page's starting numbers) | 18,840 | 87 |
| + line A `2e45b8764` | 19,616 | 96 |
| + the repair `01ed37cf2` | 19,623 | 96 |
| + the form fields (`claude/form-fields-on-line-a`) | 19,640 | 97 |

So line A with its repair: +783 lines, +9 doors; the form fields on top: +17 lines, +1 door. Other rows moved in the same join, all three pieces together: "Agent and brief" 7,321 to 7,322, "Stays: server" 7,920 to 7,964, "Stays: kernel" 21,373 to 21,521. No `Raises:` line is written for any of this and nothing was made smaller for it: it is one question to the founder for all interface pieces together.
