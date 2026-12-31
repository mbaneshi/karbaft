# The row Packs and samples goes into `crates/packs`

The founder's yes to all five steps: 31 December. The plan: `packs-the-cut.md` on `claude/files-step-closing-list`. `F` (03:36 UTC): a command line tool belongs to the host and may see `karb-core`.

| Step | What | State |
|---|---|---|
| 0 | `tools/packs-same/same.py`: two programs, the same 63 works (422 commands), everything printed, the database as text and the site's files compared | done |
| 1 | `opening.rs`, `sample_text.rs` | done, compared: the same |
| 2 | the pack as a document, details, `recipe.rs`, `demo.json` | next |
| 3 | `home.rs`, `home_links.rs` | |
| 4 | applying and taking away | |
| 5 | the tool's half of `sample_site.rs` | |

Base: `train/b2` `ecb8cdad3`. The row: 5,741 -> 5,459 lines, 39 -> 38 calls. The two files are moved as they are; `karb-server` hands their names on.

**Compared:** the program of `ecb8cdad3` against this one, debug: 63 works, the same. The first run named one difference, the file name of my copies in `--help`; the tool now leaves that name out. The old program against itself: the same. A fault planted in `opening.rs` (a space in a day's name): found.
**Tests:** `karb-packs` 3, core `architecture`, `debt_guard`, `leaves_map` 45, server `pack_vars`, `client_templates`, `onboarding` 48; clippy, fmt. Not run: the 22 parts, the image build with the new crate, a second session.
