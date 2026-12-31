# The row Files, first part: the disk and the picture work leave the kernel

By k1, on `train/1` `756475cee`. Moves only. No stored file, address or table changes. Entering `dev` is the founder's choice (session 5).

| From | To | Lines |
|---|---|---|
| `core/storage/local.rs` | `crates/providers/disk` (`karb-provider-disk`), beside `s3` | 483 -> 487, before the new test |
| `core/storage/media.rs` | `crates/media` (`karb-media`), a library under the kernel | 465 -> 467 |

In pairs: the row 4,233 -> 3,282 lines, 29 -> 27 doors, 26 calls; the kernel 43,375 -> 42,425 lines (claimed); 487 and 467 beside it. `media` has a row in `leaves_map`; the disk adapter has none, as `s3` has none.

**Not a pure move:** `use` lines; the adapter has its own small `hex` as `s3` has, because the kernel's is private; `IMAGE_TYPES` stands in `karb-media`, and the kernel hands it on from the old place. `hmac` and `image` are needed by the kernel's tests only now.

**One new test,** `addresses_and_places_are_what_they_were`: the signed address of a download and of an upload part, worked out apart from this code, and the place of a file on the disk. So a link from an older version still opens.

**Checked** (debug): the two crates 12, core `storage` 12, `architecture`, `debt_guard`, `leaves_map`, `sdk_boundary` 47; server `storage_api`, `studio_api`, `chat_documents`, `restore_proof`, `stored_time_form` 64; clippy. Not run: the 22 parts, a release build, an upgrade with real files.

# Second part: the service leaves the kernel

Branch `claude/files-step-files`, on the first part with `dev` `87636e632` inside. F2 said yes to the first part (batch 3).

`core/storage/mod.rs` is `crates/files` (`karb-files`), its 12 tests with it. In the kernel stays the door: `blob.rs` (what a store of bytes must do), `content.rs` (safe names and types, which the kernel's own answers use) and the config.

In pairs: the row 3,282 -> 1,886 lines, 27 -> 12 doors, 26 calls; the kernel 42,425 -> 41,030 lines (claimed); 1,403 in `karb-files`, with a row of its own. It writes the four old tables with its own SQL, as `F` ruled for shared programs (03:36 UTC, 4). `core/` had no caller of it.

**Not a pure move:** use lines; three places say `Actor::job(&[])` where they said `Actor::system()`: the same actor, by the way open to code outside the kernel (`debt_guard` asks for it).

**Checked** (debug, `1e7e7560c` and this commit): `karb-files` 12, `s3` and `disk` 10, server `storage_api`, `studio_api`, `chat_documents`, `end_users`, `agent_api`, `restore_proof`, `pack_demo`, `boundary_ratchet` 133, core guards; clippy on the whole workspace. Not run: the 22 parts, a release build.

## On `train/3`: NOT READY TO JOIN, one guard asks `F` and 5

This branch holds `claude/files-step-packs` `0053dc994` (`train/3` `517e2ecf4` with the row Packs) and the files service on top. The first part (the disk and the pictures) is in `train/3` already.

**`debt_guard`, `sql_that_writes_outside_the_kernel_may_only_fall`, is red: 204, 188 listed.** The guard is new in `train/3`. The 16 writes of the service are the same as yesterday; they stood in the kernel, where the guard does not look. No write is new. I have not touched the number. Three ways:

1. The number goes to 204 with its `Raises:` line. Truthful, but a rise.
2. As the engine: `F` ruled (03:36 UTC, point 4) that a shared program writes only its named old tables with its own SQL, "in one folder, counted". Then the SQL of `karb-files` goes into `crates/files/src/store/` and has a number of its own: 188 stays, and 16 stands beside it, to fall. I would build this one.
3. The service waits in the kernel until its tables are records.

F2's two wishes are done: `sdk_boundary` refuses `karb_files` and `karb_packs` in a module; `LEAVES.md` says beside the row that `core/end_user.rs` asks `storage_object` itself.

**By FD-95** this row's move is free once a second session ran it and every answer is the same: `steward worker 2`, with `scripts/by-use`, after the question above.

**Still in this row:** `server/storage.rs` and `server/api/storage.rs`, the addresses. They wait for the doors: an answer that names a stored file, a limit from the config, the customer beside a person, a stalled body cut off.
