# The seventeen writes of the files service

They stood in the kernel until 31 December, where no guard counted them; with `karb-files` outside they are seen. **None was new, none had changed.** (Since then: `TAKE` is new, and `READY` writes only over an open upload.) They are exceptions by `F`'s rule for shared programs (31 December, 03:36 UTC, point 4): own old tables, own SQL, one folder, counted. The folder is `crates/files/src/store/`; `debt_guard` holds the number at 16, asks for a reason at each, and refuses any table but these four and any SQL beside the folder. When `module-writes.md` (branch `claude/tables-list`) is in, this list goes into its exceptions.

| Table | Write | What it does | Event with it |
|---|---|---|---|
| `storage_object` | `START` | an upload begins; its room is taken | none |
| | `TAKE` | the sweep takes an old upload before it touches the bytes, or gives it back | none: its end has one |
| | `UPLOAD_IS` | ties the row to the store's upload and the wallet's hold | none |
| | `FORGET` | a start that failed leaves no row | none |
| | `PUT` | the same as `START` for a small file | none |
| | `READY` | the file is there | `storage.uploaded` |
| | `DELETED` | the file is gone, the row stays as a mark | the caller's: deleted, aborted, expired .. |
| | `SWEEP` | old marks go | none |
| `storage_share` | `CREATE` | a link is made, by the hash of its secret | `storage.shared` |
| | `CLOSE` | a link is closed | `storage.unshared` |
| | `CLOSE_ALL` | a deleted file's links close | the file's |
| | `SPEND` | one download is counted, never past the limit | none; the wallet's entry |
| | `GIVE_BACK` | a download that could not be paid for is not spent | none |
| | `SWEEP` | links gone for long go | none |
| `storage_quota` | `SET` | a limit set by hand | `storage.quota_set` |
| `storage_variant` | `KEEP` | a size made of a picture | none |
| | `REMOVE` | its sizes go with a picture | the file's |

**Why none goes through the kernel today.** A file's row holds a file name, a person's own words, so it can't be a side table; as a record it would be a change of stored shape. `SPEND` tests and counts in one statement. The two `SWEEP`s and `CLOSE_ALL` change many rows by a rule. What could go first: `storage_quota` and `storage_variant`, as side tables, once a side table can insert or replace.

**Seen on the way, as it was before:** five of the seventeen (`UPLOAD_IS`, `FORGET`, `REMOVE`, `GIVE_BACK`, `KEEP`) write on a connection of their own and not through `begin_write_in`, the queue for writes. For `F`: worth a line of its own, not in a move.
