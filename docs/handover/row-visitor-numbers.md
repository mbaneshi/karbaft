# Visitor numbers: out of the server

Branch `claude/row-visitor-numbers`, on `claude/row-public` (joined on train/3, `517e2ecf4`). For 5, 13, F2 and G.

**The row in `LEAVES.md`: 2,935 lines, 3 doors, 12 calls -> 0, 0, 0.** The crate is `crates/visits` (`karb-visits`), a shared program: always built in, and it names the kernel only through `core::sdk`.

| Commit | What |
|---|---|
| `c887078e1` | step 0: `visits_same_numbers`, every report, the beacon's answers, the rows of the nine tables, a page's links with a carried word. Not touched since |
| `77ea15387` | a change: how a write begins and which words a link may carry come from the server by value |
| `394b134e2` | the crate, `carried.rs`, the place table |
| `23715543f` | the counters, the beacon and the reports, whole |
| `9a0331308` | the 29 queries in one folder, `src/store/`, counted by `debt_guard` |

**What stays in the server** (`api/visits.rs`, `app.rs`, `main.rs`): it counts each page served, hands in the client's address key, the beacon's limit and the write queue, mounts the routes, flushes every minute and once at shutdown.

**The tables** keep their names and shape; the migrations are not touched. The kernel's `retention` still deletes sessions older than 30 days.

**Numbers that rise** are the same lines, seen by the modules' guards for the first time; each has its line in the commit.

**Run:** the crate's 26 tests, `visits_same_numbers`, `bazdid`, `analytics`, `private_address_numbers`, `addresses`, `booking_flow`, `kernel_invariants`, `boundary_ratchet`, `boundary-check`, clippy. Again on train/3, without `booking_flow` and `kernel_invariants`, and with `public_same_bytes`, `role_reads` and `views`. **Not run:** the 22 parts.
