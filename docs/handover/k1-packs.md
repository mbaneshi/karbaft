# The row Packs and samples goes into `crates/packs`

The founder's yes to all five steps: 31 December. The plan: `packs-the-cut.md` on `claude/files-step-closing-list`. `F` (03:36 UTC): a command line tool belongs to the host and may see `karb-core`.

**All five steps are done on this branch, on `dev` `f47975323`.** The row: 5,741 -> 258 lines in the server (what stands in front of visitors), 35 -> 10 doors, 39 -> 17 calls.

| Step | What |
|---|---|
| 0 | `tools/packs-same/same.py`: two programs, the same 63 works (422 commands); everything printed, the database as text and the site's files compared |
| 1 | `opening.rs`, `sample_text.rs` |
| 2 to 5 | `pack.rs`, `pack_demo.rs`, `pack_demo_remove.rs`, `recipe.rs`, `home.rs`, `home_links.rs` whole, and the tool's half of `sample_site.rs`. In one piece: cut in half, `pack.rs` would have made some twenty private names public for a day |

## What is not a pure move

- `&AppState` is `&Site`, twelve fields of an open site; the public functions take `&impl Host`, which `AppState` is (`app.rs`). Callers and tests are unchanged.
- **The brand's name** is handed in once (`karb_packs::install_brand_name`), as for the modules. A pack read before another brand is known is still an error.
- **`PhoneSettings`** (the group's shape, 70 lines) stands in `crates/packs/src/phone.rs`, because a pack may seed it. It belongs to the row Page builder and goes along with it. For `G`: is that right for now?
- The recipe's command went into `main.rs`.
- **Two guards look at `crates/packs` too** (`debt_guard.rs`, `boundary_ratchet.rs`): four ties to modules moved along with the files. Without this the number would have fallen though nothing was untied. It stays 105.

The 31 queries moved along, none is gone: a second job.

## Checked

- **Compared with the program of `f34ba46ea`** (the same tree as `dev`), debug: 63 works, 422 commands, none different. The old one against itself: the same. A planted fault (a space in a day's name) was found.
- Core `architecture`, `debt_guard`, `leaves_map`: green. Server and `karb-packs`: the 28 test files that touch packs and the unit tests are running; the result comes in the next commit.
- Not run: the 22 parts, a release build, the image build with the new crate, a second session.
