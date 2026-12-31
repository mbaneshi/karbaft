# A column is no stricter than its source: the test

By the steward, 31 December 2026, 10:36 UTC. F's first law (`claude/f-answers` 993c36a65). Branch `claude/column-sources-1` 988e337f5, on `claude/batch-5-2` 6ab5ff9c2; the test is `crates/modules/all/tests/column_sources.rs`, 1.5 seconds. No code of the program changes.

Every column of every declared side table has a line saying where its values come from. Today 13 tables, 39 columns:

| Source | Columns | What the test does |
|---|---|---|
| `kernel` or `program` | 34 | takes our word for it; a reader has to look |
| `field TYPE.FIELD` | 2 | holds the field's schema against the column: bytes (a letter counts four), spaces, the list of words, may it be empty |
| `door FILE "CODE"` | 3 | the code that refuses by hand still stands there |

**None of the 39 is stricter than its source.** Red when: a new column has no line, a line has no column, a field lets in more, a door's code changed.

**Planted and seen,** on this branch joined with booking's hook: booking's room as an id (the fault m1 found in e76ff61ac), the room at 400 bytes, a deal's stage at 10, a new column, a door's number changed, a column taken away.

**What it doesn't see:** a row written three years ago under another schema (F's second law is for that; m2 makes it), and tables made by hand-written SQL that no `SideTable` declares.

## For whoever joins `claude/appt-hook-1`

These eight lines go into `SOURCES`, above `appointments_slot_alert.day`. Tried on the join: green.

```text
appointments_job_at.key: kernel
appointments_job_at.run_at: program
appointments_job_at.job_id: kernel
appointments_occupancy.calendar_id: field booking.provider? + field booking.unit_ids
appointments_occupancy.cell_start: program
appointments_occupancy.booking_id: kernel
appointments_occupancy.kind: program
appointments_occupancy.expires_at: program
```

That join conflicts in `debt_guard.rs`, `leaves_map.rs` and `LEAVES.md` (numbers and the map only).

## For whoever joins `claude/charges-reminder-append`

Four lines, above `content_plan.id`. Tried on 5924e6200: green. The number the database counts (`counted("id")`) needs none.

```text
charges_reminder.tenant_id: kernel
charges_reminder.lease_id: kernel
charges_reminder.by_user: kernel
charges_reminder.at: kernel
```
