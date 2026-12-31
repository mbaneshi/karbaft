# The row Packs and samples goes into `crates/packs`

The founder's yes to all five steps: 31 December. The plan: `packs-the-cut.md` on `claude/files-step-closing-list`. `F` (03:36 UTC): a command line tool belongs to the host and may see `karb-core`.

**All five steps are done on this branch, on `train/2` `55924c08f`** (`dev` `87636e632` inside). `G` (`64f37758b`): yes. A second session by use, `provision-fixes` (`7323252b2` on `claude/packs-by-use`): 47 scenarios, no difference.

In pairs: **5,741 -> 258 lines in the server, and 5,604 in `crates/packs`**, which has a row of its own now. 34 -> 10 doors: the others left the count, not the code. 39 -> 17 calls.

What still ties the server's half, `sample_site.rs` (258 lines, what stands before visitors):

1. **Doors, the web layer (4):** `AppState`, `CurrentUser`, `Problem`, `server_error`: `gate` refuses a visitor's send before any handler.
2. **Doors, the page it draws (6):** `base_ctx_in`, `brand::current`, `language` (3), `wording::t`: the "nothing was kept" page and the closed form.
3. **Calls to the gate (6):** `app.rs` (4), `addresses.rs`, `onboarding.rs`: is it a sample, are its forms closed.
4. **Calls to the sentence and the header (10):** `wording*.rs` (4), `fleet/demos.rs` (6). They fall away with `karb-words`.
5. **One call of the command line:** `main.rs`, `apply_switch`. The row ends with Page builder: it is one layer around every public page.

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

## On `train/2`

The sample sentences are taken from `karb-words`, no second copy. `Brain` is the engine's now, so `karb-packs` depends on `karb-engine`. `OTHER_CRATES` (r1's public row) is not in yet: `packs` goes into it at that join. When `karb-brand` (`1f9089898`) is in, `fill_brand` asks it and reads no `brand.toml` of its own (`G`'s wish).

The row Page builder is 75 lines shorter here only because the phone group's shape stands in `packs`: not a gain.

## Checked

- **By program**, `train/1` `756475cee` against this head, debug: **66 works, 437 commands, none different.** Each of the 11 packs, six showcases and three sites: dry run, apply, the same again, over an owner's edit, with sample data, taken away twice, exported twice. New: a recipe with `--demo` and with `--public-sample`, a site with a brand of its own, one with half a brand, one with a broken file.
- **By test**, on `626ba5e57`: 492 passed, none failed (`karb-packs`, the server's unit tests, 28 test files that touch packs). On this head, `karb-packs` and the 17 closest test files: 268 passed, 0 failed.
- Core `architecture`, `debt_guard`, `leaves_map`: 45 passed.
- Not run: the 22 parts, a release build, the image build with the new crate, a second session (session 5 asks `provision-fixes`).
