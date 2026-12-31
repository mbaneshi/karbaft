# The row Packs and samples goes into `crates/packs`

The founder's yes to all five steps: 31 December. The plan: `packs-the-cut.md` on `claude/files-step-closing-list`. `F` (03:36 UTC): a command line tool belongs to the host and may see `karb-core`.

**All five steps are done on this branch, on `train/2` `55924c08f`** (`dev` `87636e632` inside). `G` (`64f37758b`): yes. A second session by use, `provision-fixes` (`7323252b2` on `claude/packs-by-use`): 47 scenarios, no difference.

In pairs: **5,741 -> 258 lines in the server, and 5,518 in `crates/packs`**, which has a row of its own now. 34 -> 10 doors: the others left the count, not the code. 39 -> 17 calls.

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
- **Two settings groups the packs may not name,** `brain` (the engine's) and `phone` (the page builder's): a pack holds them as data, and the host says what each is (`Host::shaped`), once, before anything is written. What is stored is the same to the byte. **One difference:** a pack whose `brain` or `phone` is malformed is refused with other words ("pack `x`: brain: unknown field ...", without line and column), and when the site is already open, not while the file is read; `pack directions`, which opens no site, no longer notices it. Nothing is written in either case.
- The recipe's command went into `main.rs`.
- **Two guards look at `crates/packs` too** (`debt_guard.rs`, `boundary_ratchet.rs`): four ties to modules moved along with the files. Without this the number would have fallen though nothing was untied. It stays 105.

The 31 queries moved along, none is gone: a second job.

## On `train/2`

The sample sentences are taken from `karb-words`, no second copy. `karb-packs` does not depend on the engine (13's find, 5's decision): see `Host::shaped`. `INTAKE_HEADER` goes to `karb-fleet-net` when that is in; `packs` goes into `OTHER_CRATES` with r1's row; `fill_brand` asks `karb-brand` (`1f9089898`) when it is in.

## Checked

- **By program and by test on this head:** running; the result comes in the next commit. On the head before, 66 works and 437 commands were the same, and 492 tests green.
- Two tests build or read those groups and changed one line each, not what they ask: `pack_targets`, `s1_exit`.
- Core `architecture`, `debt_guard`, `leaves_map`: 45 passed.
- Not run: the 22 parts, a release build, the image build with the new crate, a second session (session 5 asks `provision-fixes`).
