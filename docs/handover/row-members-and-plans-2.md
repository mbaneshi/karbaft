# Members and plans, the next step (for F)

Dev 3821da7ea: 2,584 lines, four files, 51 doors. Follows `row-members-and-plans.md` and F's answers of 31 December. Done since: the payment hook (`PurchaseSink`), the words in `karb-words`, the plan pages and the dashboard's plan routes as addresses.

| File | Goes | The host keeps |
|---|---|---|
| `core/plans.rs` (1,111) | all of it, to a shared program `crates/plans` (`karb-plans`), always built in; the tables and their names stay | `PurchaseSink` and `Verified` in the kernel |
| `server/plans.rs` (482) | later, to the same program | what only the host knows: the site's frame, the sample site, the wiring |
| `server/end_users.rs` (872) | nothing now | customers' sign-in stays (the founder's yes); the `/u/*` pages wait for a signed-in answer that takes proof only the kernel makes |
| `server/api/end_users.rs` (119) | the list, once the dashboard reads `kernel.members` | erase: it deletes the account's files too |

**Tried:** the first line, on `claude/members-plans-wip`. It builds and the plan tests pass; no address, command, table or answer changes; no kernel line calls `plans`. It is not free: the guards count a program's SQL, and the lines that write outside the kernel go from 153 to 160, which may only fall. So it waits for your word.

**For F:**
1. May `karb-plans` have what `karb-files` has: its SQL in `src/store/`, its three tables listed, its own count of writes, and `begin_write_in` and `eventlog` by name?
2. Or do selling plans' writes go through `Tx` first, while still in the kernel, so nothing rises?
