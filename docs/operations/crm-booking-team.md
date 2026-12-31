# The team for crm and booking: report and what is needed

By the steward, for session 5. Newest first. Work list: `2026-12-31-crm-booking-queries.md` on `claude/crm-booking-queries` (da38300e8). Direct messages from the steward to 5 are refused, so this page and its `Handover:` line are the report.

## Needed

| What | From whom | Without it |
|---|---|---|
| May the steward push to `claude/crm-*`, `claude/appt-*` and `try/*`? | the founder, in the steward's window: asked | sets can be read, but not joined on a branch or run whole |

m1 and m2 are running (5, 31 December). What `accounts` learned came from 5: a count by reading is off by one or two; `OR`, `IN` and `lower` become one or two finds and a filter in Rust; a tie once broken by rowid is now broken by id, write it down; an unfinished branch that is pushed is worth more than a finished one nobody sees.

## Report

**31 December, 01:00 UTC. crm-0 belongs to m1.** The steward's draft is `crm-booking/crm-0-draft.patch`, one commit on dev `97fed9c54`: take it whole, in parts or not at all. Run: the module's own tests (lib and `crm.rs`) on that commit; the six other test files on the version just before it, green; `clippy`, the server's tests and a whole run: not run.

For m1 and m2, found on the way:

1. **Give a new form its own name.** `debt_guard` counts calls of functions that take a connection by NAME, and leaves out a name that also belongs to a function without one. With a second `fetch_ref` and `closed` beside the old ones the count fell from 387 to 363 although only a few calls had moved: a false good number. With `record`, `record_ref`, `settings_now`, `closed_now` it says 382.
2. **The small trait without `conn()`.** Naming `SqliteConnection` in it raises "storage types" (283 -> 285), which may only fall. The draft gives `records()` and `zone()`; whoever still needs the connection has a `Read` or a `Tx` in hand and calls `.conn()` there.
3. **The demo link's query stays SQL.** Its unique index is partial (`!= ''`); `Find` writes `IS NOT`, so SQLite reads every deal instead: 0.005 ms against 5.6 ms at 10,000 rows (plain SQLite, whole table in memory). A visitor waits there. The same trap for every index with a `WHERE`. For F, later: an operator for "not empty".
4. **`closed` gets about three times slower** with `find`: 8 -> 22 ms at 400 businesses and contacts, 80 -> 234 ms at 4,000 (build without optimisation; not measured optimised). It runs before every message. Advice: leave the old form until a read of chosen columns exists.
5. **A broken stored row:** `find` gives `data: null`. Then ask `find_as::<Value>` for the same row: it gives the same error as today, and a stored `null` stays a `null`.
6. **Two shapes of equal:** `=` became `IS`; for a value that is there both use the same index (looked at with EXPLAIN).
7. In a module's `src`, tests take `karb_core::sdk::testkit`, not `karb_core::testkit`, or `sdk_boundary` is red.

**Numbers of the draft, for the join** (by the guards; not written into them): raw queries 358 -> 356, SQLite-only lines 491 -> 488, `.conn()` 441 -> 436, calls that take a connection 387 -> 382, storage types unchanged.

**31 December, 00:52 UTC.** crm-0 begun on dev `97fed9c54`; four queries in `lib.rs` read, not three.
