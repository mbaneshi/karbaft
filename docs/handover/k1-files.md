# The row Files, first part: the disk and the picture work leave the kernel

**Take `claude/files-step-files-b`, not `claude/files-step-files`:** the same tree as `9d6515b71`. The old branch holds a commit of the row Packs without its `Raises:` line, which would stop a train (`k1-packs.md` on `claude/files-step-packs-b`).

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

In pairs: the row 3,282 -> 1,886 lines, 27 -> 12 doors, 26 calls; the kernel 42,425 -> 41,030 lines (claimed); 1,484 in `karb-files` with its folder, with a row of its own. It writes the four old tables with its own SQL, as `F` ruled for shared programs (03:36 UTC, 4). `core/` had no caller of it.

**Not a pure move:** use lines; three places say `Actor::job(&[])` where they said `Actor::system()`: the same actor, by the way open to code outside the kernel (`debt_guard` asks for it).

**Checked on this head** (debug): `karb-files`, `s3`, `disk` and server `storage_api`, `studio_api`, `chat_documents`, `end_users`, `agent_api`, `boundary_ratchet`: 130 passed, none failed; all source guards; clippy on the workspace.

**Checked before, on `d5653edfd`:** `karb-files` 12, `s3` and `disk` 10, server `storage_api`, `studio_api`, `chat_documents`, `end_users`, `agent_api`, `restore_proof`, `pack_demo`, `boundary_ratchet` 133, core guards; clippy on the whole workspace. Not run: the 22 parts, a release build.

## On `train/3`

This branch holds `claude/files-step-packs-b` `784b835a6` (`train/3` `517e2ecf4` with the row Packs) and the files service on top. The first part (the disk and the pictures) is in `train/3` already.

**The guard for SQL that writes outside the kernel** (new in `train/3`) would have gone from 188 to 204. By `F`'s rule and 5's word the service's SQL now stands in one folder, `crates/files/src/store/`, all thirty texts, letter for letter the same: **188 stays, and 16 stand beside it with a guard of their own**, named one by one in `docs/architecture/files-writes.md`. Planted, each found: a seventeenth, another table, one without a reason, SQL beside the folder.

**`F`'s conditions (`47b09a839`):** the guard knows the four tables by name; no sentence and no transaction border changed; the kernel's question in `end_user.rs` stays and is counted by name, with the server's three reads (`api/storage.rs`, `end_users.rs`, `storage.rs`), which become functions of `karb-files` with the addresses. A new reader, or a write by one of the four, is red. Planted again on this head: a fifth table, a write outside `store/`, a new reader.

F2's two wishes are done: `sdk_boundary` refuses `karb_files` and `karb_packs` in a module; `LEAVES.md` says beside the row that `core/end_user.rs` asks `storage_object` itself.

**By FD-95** this row's move is free once a second session ran it and every answer is the same: `steward worker 2`, with `scripts/by-use`.

**Still in this row:** `server/storage.rs` and `server/api/storage.rs`, the addresses. They wait for the doors: an answer that names a stored file, a limit from the config, the customer beside a person, a stalled body cut off.

## The addresses' piece, step 1 (`claude/files-step-addresses-b`, on `claude/files-step-files-b`)

The server's three reads of `storage_object` are functions of `karb-files`: `bytes_held`, `count_of`, `ids_of`. Same sentences, same pool. The guard's list of who else asks the four tables holds the kernel's question alone now. The row Files 1,886 -> 1,870 lines, Members and plans 3,297 -> 3,291. 120 tests passed, none failed (`karb-files`; server `storage_api`, `studio_api`, `chat_documents`, `end_users`, `agent_api`, `boundary_ratchet`); clippy on both, all source guards.

**What stops the next step:** the addresses themselves (`server/storage.rs`, `server/api/storage.rs`, 1,298 lines) need doors the kernel does not have: an answer from a stored file, a size limit read from the config, a customer beside a person at one address, and a body that stalls being cut off. `F` has named the first for later. Not started.

## The addresses' piece, step 2 (on batch 4, `claude/batch-4` `6d53c27a1`)

What the addresses decide without the web stands in `karb-files` now. **The row Files 1,860 -> 1,636 lines, 13 -> 11 doors; Members and plans 3,367 -> 3,354.**

| Now in | What |
|---|---|
| `karb-files`, `caller.rs` | who sees which file; the subject of a new one; a page of the list; a member's small file, with the number of files and an account erased meanwhile |
| `karb-files`, `upload.rs` | the site's room, a member's one turn, reading a body that stalls or drags on |
| `karb-provider-disk`, `key.rs` | the key that signs the disk's addresses |

The server keeps the addresses, the rights, the words of a refusal and the headers. No answer, status or order of the checks is meant to change; no test was changed.

**Checked** (debug): `karb-files`, `disk`, `s3`; server `storage_api`, `studio_api`, `chat_documents`, `end_users`, `agent_api`, `restore_proof`: all passed; clippy on the workspace; the source guards. Not run: the 22 parts, and two programs side by side.

**For 13, a red of batch 4 itself:** `boundary_ratchet`, `l4_module_id_literals_in_server`, is red at `6d53c27a1`: the number fell to 31 and the list was not lowered (`api/commands.rs` 1 -> 0, `api/mod.rs` 7 -> 6). Those files and the list are the same here as there; I did not touch them.

**Next:** the rest needs doors: an answer from a stored file, `db.files()`, a customer beside a person at one address, and the upload's own limits.

**`F2`'s wish on this step (`3bb521ea2`, part C):** what a dashboard user sees is a struct with two named fields now, `Sees { site_only, every_chat }`, so that a swap can't compile unseen. `storage_api`, `end_users`, `chat_documents` again: 70 passed.
