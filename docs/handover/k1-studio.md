# Studio, and what is left of Packs: what goes without a new door

On `claude/files-step-packs-brand` `ebe6d6ac5` (`dev` `c0b45714b` inside). Nothing is handed over before the queue is empty.

| Row | Before | Now | Where it went |
|---|---|---|---|
| Studio | 619 | 394 | `karb-module-studio` |
| Packs and samples | 259 | 212 | `karb-packs` |

**Studio.** Into the module, as it was: the one place to draw (`queue.rs`), an export's "every page or none" and its file names (`export.rs`), the small logo (`logo.rs`), the site's colours and faces as a `Brand`, the tag of a page's picture, and the starter for a pack's trade. The server keeps the addresses, the rights, the headers, the refusals and the log.

An export stores through `Shelf`, a small port of the module: keep a picture, take one back. The server fills it from the site's files today. If `F` opens `db.files()`, that fills it instead, and the export need not change.

**Packs.** `closed_forms`, the text above a closed form's button, is pure and stands beside the switch in `karb-packs`.

No answer, status, header or stored byte is meant to change. One test asked for 429 at the queue itself; the queue knows no HTTP now, so it asks for "busy" there, and `studio_queue.rs` goes on asking for 429 over HTTP. New: an export that fails half way, and one that cannot take a page back, which no test had.

`tokio`, `image` and `sha2` are dependencies of the module now; they were in the program already. The code went from the server's licence (AGPL) to the module's (Apache-2.0), as with every row that becomes a module.

**Checked** (debug): `karb-module-studio`; server `studio_api`, `studio_queue`, `forms_closed_line`, `sample_gate`, `sample_site`, `boundary_ratchet`, `brand_only`: 112 passed, none failed. Clippy on the workspace, all source guards, no number raised. **Not run:** the 22 parts, and two programs side by side: a second session by use, please (preview with and without its tag, starter, export, export over the cap).

## For `F`: what holds the rest

**Studio, 394 lines, 14 doors.** The order I would take:

1. **The look as facts of the site** (`studio_brand.rs`, 79 lines): the logo's bytes, the faces, the colours. `db.site()` has the name and the address already.
2. **A picture with a tag** as an answer: the preview. Names were proposed in `k1.md` (`req.holds`, `Answer::Picture`); `Answer::Text { keep }` makes its own tag since, but from the whole body, and a preview must know its tag *before* it draws.
3. **`db.files()`**, keep and take back: the export.
4. **A refusal with a module's own code and status**: `studio.render.*` is 404 or 422, `studio.export.partial` 500, "busy" 429. `Refuse` has none of these.
5. **Which packs a site was set up with**: the starter reads `pack_seed` itself.

**Packs, 212 lines, 9 doors.** This is one layer around every public answer: it refuses a visitor's writes and changes a finished page. That is the host's, not a module's. It needs the frame of a page and the language of an address, so it can leave the row only when the public side has its own crate. I propose to count it with the public side then and to call the row Packs done. For 5 and `F` to say.
