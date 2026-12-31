# Studio, and what is left of Packs: what goes without a new door

On `claude/files-step-packs-brand` `8841bafa3` (`dev` `73309119c` inside). Nothing is handed over before the queue is empty.

| Row | Before | Now | Where it went |
|---|---|---|---|
| Studio | 619 | 394 | `karb-module-studio` |
| Packs and samples | 259 | 0 | 47 lines to `karb-packs`, 212 counted elsewhere (row Public side) |

**Studio.** Into the module, as it was: the one place to draw (`queue.rs`), an export's "every page or none" and its file names (`export.rs`), the small logo (`logo.rs`), the site's colours and faces as a `Brand`, the tag of a page's picture, and the starter for a pack's trade. The server keeps the addresses, the rights, the headers, the refusals and the log.

An export stores through `Shelf`, a small port of the module: keep a picture, take one back. The server fills it from the site's files today. If `F` opens `db.files()`, that fills it instead, and the export need not change.

**Packs.** `closed_forms`, the text above a closed form's button, is pure and stands beside the switch in `karb-packs`.

No answer, status, header or stored byte is meant to change. One test asked for 429 at the queue itself; the queue knows no HTTP now, so it asks for "busy" there, and `studio_queue.rs` goes on asking for 429 over HTTP. New: an export that fails half way, and one that cannot take a page back, which no test had.

`tokio`, `image` and `sha2` are dependencies of the module now; they were in the program already. The code went from the server's licence (AGPL) to the module's (Apache-2.0), as with every row that becomes a module.

**Checked** (debug): `karb-module-studio`; server `studio_api`, `studio_queue`, `forms_closed_line`, `sample_gate`, `sample_site`, `boundary_ratchet`, `brand_only`, `taken_slug`: 116 passed, none failed. Clippy on the workspace, all source guards, no number raised. **Not run:** the 22 parts, and two programs side by side: a second session by use, please (preview with and without its tag, starter, export, export over the cap).

## The rest of Studio, 394 lines (`F`, `5ade83984`: no new name in this commit, and the doors in this order)

After MCP and the theme's settings are in `dev`:

1. **Refusals:** `Refuse::Said`, which comes with MCP. **The look:** `ask("pages.look")`; name and address from `site()`.
2. **The starter:** `kernel.packs`, a named read of the kernel, ids only.
3. **The preview:** `Answer::Picture`, `req.holds`, `Answer::Held`; png, jpeg and webp, never svg.
4. **`db.files()`**, made on the files branch, and the export as a command: two rights, no write lock while drawing, one short transaction for the event at the end.

**Before the join:** two programs side by side: the preview with and without its tag, and an export above the site's cap. The steward is asked for a hand.

**Packs: the row is closed (`F`, `5ade83984`).** Its 212 lines are **counted elsewhere**, by name in the row Public side, not gone: they are one layer around every public answer.

