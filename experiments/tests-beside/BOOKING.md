# Booking: its own tests against the five server files (2026-12-28)

Base 5e24f4c14. One machine, warm, debug off, incremental off. "Module" is `cargo test -p karb-module-appointments` (179 tests). "Server files" is `cargo test -p karb-server` with `booking_flow`, `booking_language`, `booking_logs`, `working_hours` and `services_block` only (54 tests). Neither is the merge check, which runs every server test program.

## 1. From a changed line in the module to the answer

One unused static added to the module's `lib.rs`, so the module and everything above it compiles again.

| | compile, s | tests, s | total, s (three runs) |
|---|---|---|---|
| module's tests | 13.3, 13.3, 13.7 | 37.3, 38.1, 37.1 | 50.6, 51.4, 50.8 |
| five server files | 46.9, 47.3, 45.4 | 44.5, 47.3, 50.3 | 91.4, 94.6, 95.7 |

The module's answer comes in about 51 s, the five files' in about 94 s. Most of the module's time is running, not compiling: each test builds its own site.

## 2. Ten planted faults, one at a time

| # | fault | module | five files |
|---|---|---|---|
| 1 | holds: one mobile keeps two live holds | red (1) | green |
| 2 | holds: a lapsed hold's code still books | red (1) | red (1) |
| 3 | limits: one booking over the per-mobile cap | red (1) | green |
| 4 | limits: a sixth try of the code | red (2) | red (1) |
| 5 | hours: a rule's last valid day is closed | red (1) | green |
| 6 | hours: the buffer after a visit is ignored | red (2) | green |
| 7 | cancelling: the cancellation window is ignored | red (1) | red (1) |
| 8 | reminders: sent at any hour | red (4) | green |
| 9 | rights: `appointment.book` asks only `booking:read` | **green** | **green** |
| 10 | rights: an agent approves a booking with no person | **green** | **green** |

The module's tests catch eight, the five files three (each also caught by the module). **Neither of these two sets: 9 and 10, both about rights.**

**The names list catches both.** `names_list` records every command's permission and autonomy, and turns red for 9 and for 10 (`listed but gone or changed: command appointment.book booking:write ask`). It takes about 55 s to compile after the change and 3 s to run. It compiles to nothing unless `mcp`, `channels`, `charges` and `content` are on: without them it runs 0 tests and says ok, which misled my first try. `kernel_invariants` and `roles` stay green for both.

So for these ten, booking's own tests with the names list beside them miss none.

## Limits

- Run twice; the second time with every file touched first, because the build folder was shared with other source trees. Fault for fault the results are the same; the times above are the second run's.
- Ten faults I chose after reading the rules; this is not a measure of coverage.
- A fault in the server's booking code (the public pages) was not planted: the module's tests cannot see that code at all.
