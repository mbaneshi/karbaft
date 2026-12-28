# Second run: `claude/booking-fewer-reads` (free hours read once)

**Verdict: passes.** Nothing found that changes an answer. Head `a60b3b0b`, on v0.18.44's line (`8a78d4726`).

`a60b3b0b` differs from `d4ba79de` only in `debt_guard.rs` (304 to 302) and two sentences of the branch's note.

## What was run

| What | Head | Result |
|---|---|---|
| `cargo test -p karb-module-appointments` | `a60b3b0b` | 181 passed, 0 failed (second try, see "A test that fails by chance") |
| `cargo test -p karb-core --test debt_guard` | `a60b3b0b` | 17 passed |
| `cargo test -p karb-server --features mcp,charges,content,channels` | `d4ba79de` | 1,919 passed, 0 failed, 2 ignored (both ignored in the source, with their reason) |
| `slots_yardstick` against the old `src/` of `8a78d4726` | `d4ba79de` tests | passes, so the kept older reading agrees with the old program |

## Does the comparison with the old way cover it?

| Case | Covered by `slots_yardstick` |
|---|---|
| Several doctors | yes, 1 to 3. `slots_reads` uses up to 20 but only counts statements, it compares no answers |
| Several days | yes, pages of 14 days, days from 2 back to 400 ahead |
| A taken slot | yes |
| A held slot that has lapsed | yes, beside holds still running |
| A holiday | yes, absences of whole days or hours for the location, a doctor or a room. A weekly closed day is set only on a doctor, never on the service or the site |
| A break in the working hours | yes, two ranges in a day |
| Another time zone | yes for the location's zone (Tehran, Lisbon, Santiago). A location with no zone of its own, taking the site's, is not made; that code did not change |
| The day the clock changes | yes, Lisbon and Santiago, both directions |

Outside the comparison:

- `due.rs` (the low-slots alert) changed too. Only `messages.rs` `low_slots_alert_goes_out_once_a_day_when_switched_on` covers it.
- The holds it compares are a visitor's. Staff booking is covered by `staff.rs` only.

By reading: the taken cells are read up to the page's horizon, which is the largest horizon of the doctors asked about, so no bookable day falls outside what was read.

## Planted faults (in a copy, on `d4ba79de`, then removed)

| Fault | Red |
|---|---|
| A lapsed hold counted as taken (the `expires_at` condition made always true) | `slots_yardstick` only |
| The first doctor's hours used for every doctor | `slots_yardstick`; `find_slots` (3: `any_provider_lists_union_of_times`, `empty_note_when_nothing_bookable`, `provider_duration_override_changes_the_slots`); `staff` (3: `day_view_groups_by_provider_in_local_time`, `staff_book_still_refuses_overlap`, `upcoming_is_soonest_first_and_an_agent_sees_no_name`) |
| Extra: the low-slots count raised by 1000 | `messages` `low_slots_alert_goes_out_once_a_day_when_switched_on` |

## A test that fails by chance (not from this branch)

`find_slots` `held_and_booked_times_are_gone` asserts that the answer holds no `0912`. The answer holds random ids, and one can contain those four digits. It failed once in the runs on `a60b3b0b`, then 1 time in 600 repeats, the match being the end of a doctor's id (`...d90912`). The branch does not touch that file. It was not changed here: nothing is loosened in these hours. It belongs to whoever owns booking's tests.

## Not run

- Tests of the other crates, so not the whole workspace. The author's commit says the whole workspace passed on that tree; this run does not confirm it.
- clippy, fmt, `scripts/boundary-check`, the browser tests.
- The times in the branch's note (232 ms to 57 ms). The statement count is held by `slots_reads`, which passed.

## How it was built

Rust 1.100.1. The server tests were built without debug symbols and incremental files (the disk was too small with them). The dashboard built into the program used Node 22, not CI's 26.

Handover: docs/operations/2026-12-28-second-run-free-hours.md | for: 13 and 5 | run: cargo test -p karb-module-appointments
