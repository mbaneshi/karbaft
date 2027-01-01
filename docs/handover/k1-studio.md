# Studio: nothing of it is left in the server

`claude/files-step-studio-last`, on `claude/files-step-door-d` `f375780a8` (`dev` `182c72021` inside). The row Studio 393 -> 0 lines, 10 -> 0 doors.

| Was in the server | Now |
|---|---|
| the preview | an address of the module; `Answer::Picture`, `Answer::Held`, `req.holds(tag)`; png, jpeg and webp only |
| the starter | an address; asks `kernel.packs` (ids only) and no longer reads `pack_seed` |
| the look | `pages.look`, `site()`, and the logo by `req.picture(id, max)` |
| the export | the command `studio_composition.export`, with `db.files()`; its address runs it |
| the refusals | `Refuse::Said`, with the codes and statuses as before |

`Shelf` is two functions now and no trait: so nobody names the kernel's type, and `core::sdk` stays at 117 names.

## `F`'s condition for K1 (`9df547279`, `bce74b156`), written and held

`KEEPS_FILES` in `kernel_invariants.rs`: a list by name with a reason, one line. After a failure of the export: no file that is not `deleted`, no file of before gone, no event that says it was done; for each file that went up exactly one entry in the money book, and no hold open; of other tables only `storage_object`, `ledger_entry`, `wallet_hold`, `job_once`.

It is asked twice: with the log broken from the n-th event on, as K1 does it for all (then nothing can be marked deleted, so each file left must be unfinished or named in the error), and with each of the export's six events failing alone, where the whole condition holds.

**It found two faults, both mended:** `put_small` left a half-made row that held its room until the sweep when "the file is there" could not be logged (`karb-files`, with a test, for `F2`); and an export whose own event failed did not name the files it could not remove.

**It showed a third thing, which I left:** when the metering of an upload can't be written (`job_once.cancelled`, `wallet.capture`), the files service lets the file stand, unpaid, and warns. So it was before, for every upload. The test names the two events and asks that the command then says it was done.

The names (`Answer::Picture`, `Held`, `Request::holds` and `picture`, `kernel.packs`, `Site::logo`): `F` says yes. `Request::picture` has the reading half of the files alone: the handle of an address is refused `db.files()` now.

## Two programs side by side: `f375780a8` against this one

Two sites, the same steps, 240 answers each, on an empty site and on one made from the pack `salon`: every preview fresh and with six forms of `If-None-Match`; with another theme, name and logo; the starter; the export of each kind, by an owner, by a role without the right and by nobody; an export above the site's cap; the module switched off. **Every picture, tag, export and refusal is the same, but for these:**

| What | Before | Now |
|---|---|---|
| the problem's `type` in the studio's own refusals | `/errors/studio...` | `about:blank`, as `Refuse::Said` gives it; code, status and text are the same |
| starter and export, 200 | no `cache-control` | `no-store`, as every address for a person |
| a page that is no number (`x`, `-1`) | 400 in plain text, before the right is asked | 404, and 403 without the right |
| `?story=` with another word | 400 in plain text | 400 with a code |
| a site's name with spaces around it | drawn with them | drawn without, as `site()` gives it |
| a logo that is no public picture | drawn | refused, `studio.render.logo` (`F`) |

By reading: a look that can't be read gives the default colours, as on the public pages; before, an error. And an export whose event can't be written is taken back; its files stayed, unseen by the log.

The comparison found one fault of mine: a tag without its quotes was taken as held. Mended, with a test.

## Checked (debug), on this head

Clippy on both builds, `join-current`, the source guards; `karb-files`, `karb-module-studio`; the whole of `kernel_invariants`; `studio_api` and `studio_queue` (not a line changed), `site_files`, `storage_api`, `addresses`, `roles`, `role_reads`, `bot_api`, `h0_safety`, `names_list`, `command_list`: all passed. **Not run:** the 22 parts.
