# Row "Dashboard shell": the view descriptions leave

31 December 2026. Read at `train/b2` `f34ba46ea`; nothing built or run.

**Goes** (into a crate of its own): `crates/server/src/views/` (18 JSON files, 3,079 lines), `views.rs` (192) and `views_assistant.json` (15), which `views.rs` embeds. The closing list's 3,271 is right for the first two; with the third it is 3,286.

**Stays:** `api/views.rs` (103: `GET /v1/views`, `GET /v1/sources/{name}`), the call `views::install()` in `app.rs`, all of `web/dashboard`. `admin.rs` and `daftar.rs` stay with the server (closed list, section 5).

**Reaches back:** into the kernel, `karb_core::view` only: `register`, `register_read`, `offer` and the types `ViewDecl`, `ReadDecl`, `Shape`, `Offer`, until door 15 (`m.view`). The nine reads in `views.rs` also name rights and routes of other rows (bazdid, daftar, inbox, fleet, wallet) as text; they travel with the crate until each row declares its own. Not checked: what the guards ask of a new crate that uses `core::view` (`views.rs` has a count in `boundary_ratchet.json`, L4).

**Who else is in these files**
- `claude/dashboard-widths-visits-on-b2` `df1dda6cd` (in the queue): `views.rs` (three reads more, rights of two), `views/view-grid.json`, `views_assistant.json`, `core/view.rs`. `claude/dashboard-visits-pages` carries the same three commits on an older base.
- `claude/dashboard-sales-numbers` `39c318c38` (in the queue): `api/views.rs` (`GET /v1/reads/{name}`), not `views.rs`; `.screen(..)` itself is in the kernel. A trial merge with the branch above has no conflict.
- "The five writing pieces" (`cell-design`, state "names" in `NOW.md`): **I found no branch or file for them** on origin, nor the `writing-blocks.md` that `F` waits for. So I cannot say which files they touch.

**Order:** first the two queued branches, then this move (row Tasks is ahead of it for the same maker, `contract-file`). Both change what is moved or what is checked against it, and a move done after them is plain renames. It should not wait for the writing pieces, which are still names; what they later add to the views is written in the new crate (my judgement).

**Proof that pages draw the same.** A page is drawn by `web/dashboard` from the served list and its screen documents. So: no file under `web/` changes, the JSON files are 100% renames, and these pass:
- `server/tests/views.rs`: `the_dashboard_copy_of_the_views_is_current` (served `{views, reads}` equals `web/dashboard/e2e/fixtures/views.json`, byte for byte), the lists of views and reads, each read names a real route, two boots at once. Its `views_dir()` moves with the files.
- `server/tests/screens.rs` (screen documents pass `check_view`) and `answers.rs` (the assistant's offers against one proof answer).
- Dashboard: `screens.test.ts`, `ViewTree.test.ts`, the screenshot tests in `web/dashboard/e2e/` (they draw from that fixture, not from a running server).

**Missing:** (1) a frozen copy of the assistant's offers (`view::offers()`): they are not in the served list; write it before the move. (2) `server/tests/views.rs` needs the features `leads` and `shop`, so it does not compare the list on a `leads`-only build. (3) The screenshots were not matched against all 68 routes (unsure how many have none); that matters only if a file under `web/` changes.

## The move, as it can be run again

`docs/handover/row-views-move.py` does the whole move in a clean tree and stages it (about ten seconds once built). `--check` runs only its guards. Name: `crates/views`, package `karb-views`; the server keeps the name `karb_server::views`. Of the kernel the crate uses `karb_core::view` only. The one function that asks the module registry (`install_module_reads`, with `MODULE_READ`), where the head has it, goes to `server/src/module_reads.rs`, word for word.

**What it edits:** `git mv` of `views.rs` to `crates/views/src/lib.rs`, the view files and `views_assistant.json` beside it; in `lib.rs` two paths in error texts; a new `crates/views/Cargo.toml`; the workspace members and `server/Cargo.toml`; `pub mod views` in `server/src/lib.rs`; `views_dir()` in `server/tests/views.rs`; a path in a comment of `answers.rs`; CODEOWNERS; `CRATES` in `leaves_map.rs`; LEAVES.md (numbers from the counter); the `views.rs` line of `boundary_ratchet.json`; `SERVER_TO_MODULE_LINES` in `debt_guard.rs`.

**To run it on a later head:** new branch from that head, cherry-pick the step-0 and script commits, then:

1. `cargo test -p karb-server --test views_frozen --test views --test answers --test screens` (green before). If only the assistant's offers changed on that head: `UPDATE_OFFERS=1 cargo test -p karb-server --test views_frozen`, commit that alone.
2. `python3 docs/handover/row-views-move.py`
3. The same tests again; `cargo test -p karb-server --no-default-features --features leads --test views_frozen`; `scripts/boundary-check`; `cargo test -p karb-modules --test system_map`. Commit.

**New view files from a later dashboard batch**

- *The batch is in the head before the move* (the usual way): the script stops with `new view file, not in this script`. Add the name to `VIEWS` at its top and run it again. A new `use`, `include_str!` of another file, or a reach to `crate::` in `views.rs` also stops it: decide where that goes, then teach the script.
- *The batch was written against the old paths and comes after the move:* merge it; git carries edits of `views.rs` over to `crates/views/src/lib.rs`. A new JSON file left under `crates/server/src/views/`: `git mv` it to `crates/views/src/views/`. In `lib.rs` its line is `("NAME", include_str!("views/NAME.json")),` in `DEFINITIONS`, and the array's length goes up by one. `server/tests/views.rs` counts the views. Then `UPDATE_LEAVES=1 scripts/boundary-check`; the lines of the row "Dashboard views" rise, so the commit says `Raises: leaves:dashboard-views:lines OLD -> NEW: why`.

**LEAVES.md:** the crate has a row of its own with limits, not a "Stays" row as `karb-theme` has: it still asks the kernel through names no module may use (my judgement).
