# The free hours are read once per kind, not once per doctor and day

Branch `claude/booking-fewer-reads`, from `8a78d4726` (v0.18.44's head). Only
`appointments` changes (and one line of `Cargo.lock` for its test).

## Where the reads came from

For every day and every doctor: the doctor's rules, the location's absences and
the taken cells; for every required room, the units, then each unit's rules,
absences and cells. Doctors were also read one by one. Now each is read once:
rules, absences, units and doctors, then the taken cells of all calendars for
the whole range.

## Held by

- `tests/slots_yardstick.rs`: 2400 views of 60 made-up clinics (fixed seed; one
  to three doctors, shared rooms, absences, extra openings, buffers, clocks
  changing in Lisbon and Santiago, lapsed holds, the horizon's end) and 112
  holds, against the older reading kept word for word in the test. The same
  test passes on the program as it was. A fault planted in the range of cells
  is caught. It takes about two and a half minutes unoptimised.
- `tests/slots_reads.rs`: one view is 13 statements (14 when nothing is free)
  with 1, 5 or 20 doctors, over 14 or 90 days.

## Time of one view (`appointment.find_slots`, optimised build, median of 41)

A third of each doctor's hours taken, two shared rooms, 14 days shown.

| Doctors | Before | After |
|---|---|---|
| 1 | 11.1 ms (days and hours 12.6) | 3.8 ms (3.8) |
| 5 | 56.2 ms (62.2) | 15.0 ms (14.5) |
| 20 | 232 ms (253) | 56.8 ms (56.2) |

The time still grows with doctors: what is left is working out the starts, not
reading. No index or table change.

## To know

- `debt_guard`'s `MODULE_SQLITE_TYPES` falls from 304 to 302, so its test fails
  until the number in `crates/core/tests/debt_guard.rs` is lowered. That file is
  outside this change. Raw queries and SQLite-only lines are unchanged.
- The reading inside takes any range of days; `find_slots` has no `from`/`to`
  input and gives the hours of one day, as before.
