# Doors closed: "Visitor numbers" and one of "Notices and inbox"

The code is in the commits below, on top of dev `67052936f`. The files of `claude/steward-docs-1` do not carry it; its history does. Take a commit by its id.

| Commit | What | Doors | Lines of the row |
|---|---|---|---|
| `d3027775c4a59faad557a2f6a8e07b9765f5b24f` | language, stored time, one flush loop in place of two | 9 to 6 (the map prints 7) | 2,845 to 2,842 |
| `298042961e8719d79b1808c634d93b7c16196afb` | counting and the beacon take plain values | 7 to 5 as printed | 2,842 to 2,810 |
| `42afe80f08106aec913eba6d3a9d73043771eaaf` | the reports take `Numbers`, not the server's state | 5 to 1 | 2,810 to 2,757 |
| `b43d3733544e49b052300449fdc9b168b2bff9ac` | "Notices and inbox": the caller's `Ctx` in place of a clock | 21 to 19 | 747 to 744 |

## What it cost

- A new file `server/api/visits.rs` (99 lines) holds what only the server knows. So the row lost 88 lines, but the server as a whole grew by about 30, two new tests included.
- The row's calls rise from 8 to 20: the nine report routes are named one by one in `api/visits.rs`. They must be. Three sweeps (`tests/bot_api.rs`, `roles.rs`, `role_reads.rs`) read the source under `src/api` to prove who may open each `/v1` route. They caught two earlier versions that hid the routes; no sweep was changed.
- When `LEAVES.md` and its test go into dev, `server/api/visits.rs` needs a place there: "Stays: server".

## Checked

On the last commit: every test of `karb-core` and `karb-server` in the default build (283 groups green), clippy with warnings as errors, fmt and `scripts/boundary-check`. The one red test was the map itself, borrowed for measuring and not in dev: it complains of other rows that grew in dev, not of these two. The three commits before the last were compiled one by one, not tested in full. Not run: builds with other features, and the program in a browser. `core/notify.rs` is kernel code, so its commit needs a second session's run.

## For the owner of the map

A name taken from `karb_core::sdk` itself is counted as a door (`core/sdk.rs: Lang`); the same name from `karb_core::text` is not. Files that already do it right look worse. Nothing was changed in the test.

## Names needed (for F)

| Needed | Closes | Why nothing open fits |
|---|---|---|
| A write turn for counters without an event | `core::db::begin_write_in`, the last door of "Visitor numbers" | `sdk::Db` refuses to commit changed rows without an event, and page counts have none |
| The stored form of a time | `core::clock::to_db` | `bazdid/mod.rs` now writes it with chrono, held to the kernel's form by a test. Modules keep copies too; one open name removes them all |

In "Notices and inbox", five more doors look closable without a new name: `CurrentUser`, `AppState`, `Problem`, `Decision` and `supervise_on`. The way is the one used here: the server hands plain values over, and the routes stay listed in a file under `src/api`. A draft was started and dropped; nothing of it was built or tested.

For a crate of its own, "Visitor numbers" also needs a way to offer signed-in routes with a permission. The map does not count this, because `visits.rs` does it today.
