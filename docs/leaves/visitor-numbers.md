# Doors closed in "Visitor numbers" and "Notices and inbox"

The code is in the commits below, on top of dev `67052936f`. The files of `claude/steward-docs-1` do not carry it; its history does. Take a commit by its id.

| Commit | What | Doors | Lines of the row |
|---|---|---|---|
| `d3027775c4a59faad557a2f6a8e07b9765f5b24f` | language, stored time, one flush loop in place of two | 9 to 6 (the map prints 7) | 2,845 to 2,842 |
| `298042961e8719d79b1808c634d93b7c16196afb` | counting and the beacon take plain values | 7 to 5 as printed | 2,842 to 2,810 |
| `42afe80f08106aec913eba6d3a9d73043771eaaf` | the reports take `Numbers`, not the server's state | 5 to 1 | 2,810 to 2,757 |
| `b43d3733544e49b052300449fdc9b168b2bff9ac` | "Notices and inbox": the caller's `Ctx` in place of a clock | 21 to 19 | 747 to 744 |
| `f432b508fdc362d0259622968c0d3ccec8933900` | "Visitor numbers": the calls are back at dev's number | 1, unchanged | 2,757 to 2,767 |
| `26355b7b8b1ddec6f92d6936b71163accc32a860` | "Notices and inbox": the SMS alarm no longer knows the server's state | 19 to 18 | 744 to 729 |

Take all six together: the third commit alone would raise the calls of "Visitor numbers" to 20, the fifth brings them back to 8.

| Row, dev `67052936f` to the last commit | Doors | Lines | Calls |
|---|---|---|---|
| Visitor numbers | 9 to 1 | 2,845 to 2,767 | 8 to 8 |
| Notices and inbox | 21 to 18 | 747 to 729 | 37 to 37 |

## What it cost

- A new file `server/api/visits.rs` (101 lines) holds what only the server knows. So the row lost 78 lines, but the server as a whole grew by about 30, two new tests included.
- The calls are at 8 because the reports are methods of `Numbers`, and the map counts names, not methods. The nine reports are still nine.
- The report routes stay listed in plain words in `api/visits.rs`. Three sweeps (`tests/bot_api.rs`, `roles.rs`, `role_reads.rs`) read the source under `src/api` to prove who may open each `/v1` route. They caught two earlier versions that hid the routes; no sweep was changed.
- `LEAVES.md` and its test are in v0.18.44 already. Who joins this with it must add `server/api/visits.rs` to the files of "Stays: server", or the test is red.

## Checked

On `26355b7b8` (the last): every test of `karb-server` in the default build (190 groups, none failed), clippy with warnings as errors, and `scripts/boundary-check`. On `b43d37335`: the same for `karb-core` too; the last two commits change nothing in `karb-core`. The first three were compiled one by one, not tested in full. Not run: `scripts/mac-check`, builds with other features, a browser. `core/notify.rs` is kernel code, so a second session's run is needed.

## For the owner of the map

A name taken from `karb_core::sdk` itself is counted as a door (`core/sdk.rs: Lang`); the same name from `karb_core::text` is not. Files that already do it right look worse. Nothing was changed in the test.

## Names needed (for F)

| Needed | Closes | Why nothing open fits |
|---|---|---|
| A write turn for counters without an event | `core::db::begin_write_in`, the last door of "Visitor numbers" | `sdk::Db` refuses to commit changed rows without an event, and page counts have none |
| The stored form of a time | `core::clock::to_db` | `bazdid/mod.rs` now writes it with chrono, held to the kernel's form by a test. Modules keep copies too; one open name removes them all |

In "Notices and inbox", `CurrentUser`, `AppState`, `Problem` and `Decision` stay. They stand only in `api/inbox.rs` and `api/outbox.rs`, which are the server's own HTTP glue: moving them to another file would lower the number and change nothing.

For a crate of its own, "Visitor numbers" also needs a way to offer signed-in routes with a permission. The map does not count this, because `visits.rs` does it today.
