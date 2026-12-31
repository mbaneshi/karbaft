# Studio: nothing of it is left in the server. NOT READY: one invariant asks `F`

`claude/files-step-studio-last`, on `claude/files-step-door-d` `fbcc541f4` (`train/settings` `08dc24a71` with the files branch). The row Studio 393 -> 0 lines, 10 -> 0 doors.

| Was in the server | Now |
|---|---|
| the preview | an address of the module; `Answer::Picture`, `Answer::Held`, `req.holds(tag)`; png, jpeg and webp only |
| the starter | an address; asks `kernel.packs` (ids only) and no longer reads `pack_seed` |
| the look | `pages.look`, `site()`, and the logo by `req.picture(id, max)` |
| the export | the command `studio_composition.export`, with `db.files()`; its address runs it |
| the refusals | `Refuse::Said`, with the codes and statuses as before |

`Shelf` is two functions now and no trait: so nobody names the kernel's type, and `core::sdk` stays at 117 names.

## For `F`: the one red, and the names

**`kernel_invariants`, `k1_f3_every_command_is_completely_and_atomically_audited`, part 5:** "`studio_composition.export` with a failure at event_log insert #1 left changes in `storage_object`". The export keeps files one by one, each in its own transaction with its own event, and takes them back when something fails. A file that is taken back leaves its row as a mark (`deleted`), which the sweep removes later. So a command that keeps files can't leave the database as it was, whatever it does. I have not touched the invariant. Two ways:

1. **For a command that uses `db.files()`, K1 asks another thing:** after a failure no file is `ready` that was not before, and nothing else has changed. A list by name, one line today. I would build this.
2. The export stays an address and is no command; then an address needs `db.files()`, and nobody holds it to K1 at all.

**New in the kernel, 52 lines, to be read:** `Answer::Picture` and `Held`, `Request::holds`, `Request::picture`, `kernel.packs`, and `Site::logo`, which you did not name: the look needs the logo's id, and the settings group `site` is the kernel's.

## What answers otherwise

- A look that cannot be read gives the default colours, as on the public pages; before, an error.
- A logo that is no public picture (`media`) is refused with `studio.render.logo`; before, any file was read.
- The starter's `?story=` takes `true`; anything else is the post. Before, a word that is no yes or no was 400.
- **Better than before:** an export whose event cannot be written is taken back. Its files stayed, unseen by the log.

## Checked (debug)

`studio_api` and `studio_queue` as they were, not a line changed: green. `addresses` (a new test for the picture), `named_read` (a new one for the packs), `site_files`, `storage_api`, `roles`, `role_reads`, `bot_api`, `h0_safety`, `command_list`, `names_list`, `boundary_ratchet`, `registration`, `only_read` and the rest of `kernel_invariants`: green, but for the one above. Clippy on the workspace, the source guards; three guarded numbers fell. **Not run:** the 22 parts, and two programs side by side (the preview with and without its tag, an export above the cap): that is still owed before the join.

`names.txt` has one new line, the command. In `roles.rs` and `bot_api.rs` the exception for `api/studio.rs` is gone with the file; `role_reads.rs` reads the module's addresses instead.
