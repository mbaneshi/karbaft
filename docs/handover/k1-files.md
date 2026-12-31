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

**Next in this row,** by the closed list: `Answer::Stored`, uploads with a limit from the config, the customer beside a person on one address, the wallet's hold. Each waits for its door; none is begun.
