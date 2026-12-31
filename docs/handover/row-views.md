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
