# The row Packs and samples goes into `crates/packs`

**Take `claude/files-step-packs-b`, not `claude/files-step-packs`.** The same tree. In the old branch commit `7ccaedb03` raises a counted number without its `Raises:` line, and `scripts/boundary-rises` would stop a train that holds it. I had run that check with two arguments; it takes one, `BASE..HEAD`, so my earlier "ok" said nothing.

The founder's yes to all five steps: 31 December. The plan: `packs-the-cut.md` on `claude/files-step-closing-list`. `F` (03:36 UTC): a command line tool belongs to the host and may see `karb-core`.

**All five steps are done on this branch, on `train/3` `517e2ecf4`.** The disk and the pictures (`837f0d8a7`) are in `train/3` already. `G` (`64f37758b`): yes. A second session by use, `provision-fixes` (`7323252b2` on `claude/packs-by-use`): 47 scenarios, no difference.

In pairs: **5,741 -> 259 lines in the server, and 5,516 in `crates/packs`**, which has a row of its own now. 34 -> 9 doors: the others left the count, not the code. 39 -> 12 calls.

What still ties the server's half, `sample_site.rs` (259 lines, what stands before visitors): the web layer (`AppState`, `CurrentUser`, `Problem`, `server_error`), the page it draws (`base_ctx_in`, `brand`, `language`), and twelve calls: is it a sample, are its forms closed. It is one layer around every public page and ends with Page builder.

| Step | What |
|---|---|
| 0 | `tools/packs-same/same.py`: two programs, the same 63 works (422 commands); everything printed, the database as text and the site's files compared |
| 1 | `opening.rs`, `sample_text.rs` |
| 2 to 5 | `pack.rs`, `pack_demo.rs`, `pack_demo_remove.rs`, `recipe.rs`, `home.rs`, `home_links.rs` whole, and the tool's half of `sample_site.rs`. In one piece: cut in half, `pack.rs` would have made some twenty private names public for a day |

## What is not a pure move

- `&AppState` is `&Site`, twelve fields of an open site; the public functions take `&impl Host`, which `AppState` is (`app.rs`). Callers and tests are unchanged.
- **The brand's name** is handed in once (`karb_packs::install_brand_name`), as for the modules. See the next part for a pack read before it.
- **Two settings groups the packs may not name,** `brain` (the engine's) and `phone` (the page builder's): a pack holds them as data, and the host says what each is (`Host::shaped`), once, before anything is written. What is stored is the same to the byte. **One difference:** a pack whose `brain` or `phone` is malformed is refused with other words ("pack `x`: brain: unknown field ...", without line and column), and when the site is already open, not while the file is read; `pack directions`, which opens no site, no longer notices it. Nothing is written in either case.
- The recipe's command went into `main.rs`.
- **Two guards look at `crates/packs` too** (`debt_guard.rs`, `boundary_ratchet.rs`): four ties to modules moved along with the files. Without this the number would have fallen though nothing was untied. It stays 105.

The 31 queries moved along, none is gone: a second job.

## On `train/3`

The sample sentences are taken from `karb-words`, no second copy. `karb-packs` does not depend on the engine (13's find, 5's decision): see `Host::shaped`. `INTAKE_HEADER` is `karb-fleet-net`'s, `INTAKE_DISCARDED` the packs'. `sdk_boundary` refuses `karb_packs`, `karb_files` and `karb_base` in a module (F2's wish). `packs` goes into `OTHER_CRATES` with r1's row; `fill_brand` asks `karb-brand` (`1f9089898`) when it is in.

## A pack read before the brand is an error (one commit on `train/who-3` `e6dcb2807`, not for a batch yet)

Before, `fill_brand` put our own brand's name where none was installed. Now it refuses: "a pack was read before the site's brand". `karb-packs` reads no `brand.toml` any more.

**One path of the program did that: `karb pack directions`,** which opens no site. It now says so aloud (`brand::install_own`), and prints the same: every shipped pack, as text and as JSON, 26 of 26. `pack apply`, with a recipe too, `pack demo-remove` and everything that opens a site read the brand first (`load_site`, `build_state`, `install_for`). There is no `karb pack check`.

`pack::by_name` and `marked_pack` can fail now, so they give a `Result`. The packs' own tests install a made-up name. In the server 46 tests read a pack before any site was open and got the name unseen; they name the brand in their first line now, 30 places. **For who builds a test that reads a pack without a site:** `karb_server::brand::install_own().unwrap();`. It shows only when the test runs in a process of its own.

Checked: the 35 programs whose tests read packs, 517 tests, each in its own process, none failed; `karb-packs` 29; clippy on both; the source guards; `same.py` against `e6dcb2807`: 69 works, 449 commands, no difference. Not run: the 22 parts. `provision-fixes`: the 47 scenarios once more on this head, please.

`dev` `c0b45714b` is in, and the row for `crates/packs/src/lib.rs` in `brand_only.rs` is out (`G`, `ef5df401c`). On that head again: 37 programs, 520 tests, each in its own process, none failed; clippy; the source guards. Then `dev` `73309119c`, with a new test (`taken_slug.rs`) that read a pack the old way and would not have built after the join: 38 programs, 524 tests, none failed. For the batch after batch 4.

## Checked

- **By program,** `55924c08f` against `7ccaedb03`: 69 works, 449 commands. The same but for two made-up packs with a malformed `brain` and a malformed `phone`: the words above.
- **By test,** `7ccaedb03`: `karb-packs` and the 17 closest test files, 268 passed, none failed.
- **On `train/3`:** against `517e2ecf4`: 69 works, 449 commands, the same but for those two; 268 passed, none failed. Clippy and the source guards are green.
- Two tests build or read those groups and changed one line each, not what they ask: `pack_targets`, `s1_exit`.
- Core `architecture`, `debt_guard`, `leaves_map`: 45 passed.
- Not run: the 22 parts, a release build, the image build with the new crate, a second session (session 5 asks `provision-fixes`).
