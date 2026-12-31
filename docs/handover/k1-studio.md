# Studio: nothing of it is left in the server. NOT READY: one line of money asks `F`

`claude/files-step-studio-last`, on `claude/files-step-door-d` `81eec2d62` (`dev` `182c72021` inside). The row Studio 393 -> 0 lines, 10 -> 0 doors.

| Was in the server | Now |
|---|---|
| the preview | an address of the module; `Answer::Picture`, `Answer::Held`, `req.holds(tag)`; png, jpeg and webp only |
| the starter | an address; asks `kernel.packs` (ids only) and no longer reads `pack_seed` |
| the look | `pages.look`, `site()`, and the logo by `req.picture(id, max)` |
| the export | the command `studio_composition.export`, with `db.files()`; its address runs it |
| the refusals | `Refuse::Said`, with the codes and statuses as before |

`Shelf` is two functions now and no trait: so nobody names the kernel's type, and `core::sdk` stays at 117 names.

## `F`'s condition for K1 (`9df547279`), written and held: two of three

`KEEPS_FILES` in `kernel_invariants.rs` is a list by name with a reason, one line. After a failure: no file that is not `deleted`, no file of before gone, no event that says it was done, no other table. It is asked at each event of the export, and it found two things, both mended:

- **`put_small` left a half-made row** ("uploading") when "the file is there" could not be logged; it held its room until the sweep. Now it is taken back like any other failure. In `karb-files`, with a test. For `F2`.
- **An export whose own event failed** kept silent about files it could not remove. It names them now (`studio.export.partial`).

**The injection.** The fault of K1 breaks the log from the n-th event on, for good. Then nothing can be marked deleted either, by anybody. So a command of this list is asked twice: with a log that still takes "taken back", the whole condition; with a log that takes nothing, only that each file left is unfinished (the sweep takes it) or is named in the error.

**The red that is left, at the third event, the export's own:** `ledger_entry`, `wallet_hold` and `job_once` have changed. Every file that went up was metered in the wallet as it was kept, and taking it back returns nothing. It was so before, in every export that failed half way. Which?

1. **It stays:** the bytes did go up, and that is what is paid for. Then these three tables are allowed for this list, with that reason. The smaller change.
2. **An export that fails costs nothing:** the wallet needs a way to return a captured upload. That touches money: its own piece.

The names (`Answer::Picture`, `Held`, `Request::holds` and `picture`, `kernel.packs`, `Site::logo`): `F` says yes.

## What answers otherwise

- A look that cannot be read gives the default colours, as on the public pages; before, an error.
- A logo that is no public picture (`media`) is refused with `studio.render.logo`; before, any file was read.
- The starter's `?story=` takes `true`; anything else is the post. Before, a word that is no yes or no was 400.
- **Better than before:** an export whose event cannot be written is taken back. Its files stayed, unseen by the log.

## Checked (debug), on this head

Clippy on both builds, the source guards; `karb-files`, `karb-module-studio`, and sixteen test files of the server around it (`studio_api` and `studio_queue` among them, not a line of the two changed): all passed. `kernel_invariants`: part 5, where this command is: three of its four checks pass, the fourth is the red above; the other parts were run on `495df8df5`.

**Not run:** the 22 parts, and two programs side by side (the preview with and without its tag, an export above the cap): still owed before the join.
