# Booking's hooks through the RecordHook: many at once, and what breaks half-way

31 December 2026, by m1, the second session. New: `claude/appt-hook-1` `e76ff61ac`. Old: its base `92e94a3be`. A folder and a target for each;
the programs' SHA-256: old `547e2b5a1901`, new `116f47c6d1c6`.

**Verdict: the grid is sound, also with many at once. One thing must change before it goes in, one line: a room whose id is not a plain id
now stops a write that went through before, and with it the reminders of everybody that evening.**

## To repair: `calendar_id` as `Column::Id`

`unit_ids` of a booking is a free list of texts: it is no reference, nothing checks it, and the generic form shows it ("منابع اشغال‌شده").
`Column::Id` refuses an empty text, one with a space and one over 100 bytes.

| | Old | New |
|---|---|---|
| Making a booking with such a room | goes through | internal error |
| One stored so earlier: confirm it | goes through | internal error |
| **The hourly pass in the evening, three to remind, the middle one stored so** | **3 of 3 reminded** | **internal error, 0 of 3** |

The pass writes `reminded_at` on each booking in one transaction; the hook of the odd one fails, and the pass with it, every hour. (`due.rs` has a
comment about this very danger, for a booking without a number.) The reminders' own jobs were not run here; they do each booking by itself.

Our own commands only write the ids of rooms, so such a row needs a hand in the form or an old import. I don't know whether a site has one.

**Tried:** `.key("calendar_id", Column::Machine { max: 400, made_by: … })` in `grid()`. Then all of these answer as before and nothing else moves.
Better later: a check on `unit_ids` that tells the person which room is wrong. That is a new rule, not for this change.

## Read, against the old code

- `sync`, `release`, `put`, `drop_all`, `zone`: the same steps in the same order. The lapsed holds go calendar by calendar, by the same `<`.
- Fewer cells added than asked is an error, so the whole write goes back. `ON CONFLICT DO NOTHING` swallows only a taken key; no doctor and no room gives
  no rows, and that is no error, as before.
- The record of a job is now read, then added or set, where one statement did both. Inside a write nobody comes between.
- The zone falls back as before: the place's, else the site's, else Tehran. 30 stored forms tried, broken ones too: the same hour in all.

## Many at once

Four threads, all let go at the same moment. After every round a check works out, from the bookings alone and not with the module's code, which cells and jobs
there must be, and holds them against the tables: every cell one booking's, every booking all its cells with their kind and end, every
job its record and its booking. **All of the more than 250 checks: whole, in both.**

| Rounds | At once | Came out |
|---|---|---|
| 24 | eight for one time: visitors, staff, the generic form | one won |
| 24 | eight, five minutes apart, forty minutes long | one won |
| 8 | eight for three doctors who share one room | one won |
| 25 | a move onto a time three others take | one won |
| 25 | two bookings that swap | both refused |
| 25 | one booking moved to four times | one won |
| 25 | every booking deleted or erased | no cell, record or waiting job left |
| 16 | three moves, a confirmation and a hold, while the hourly pass runs twice and a third of the jobs is lost | the passes ran, every job there after the next one |
| 28 | a hold confirmed, expired, swept and taken by three, 1 ms before its end, at it, 1 ms and 1 s after | never two, no internal error |

## Breaking after the cells are in

A trigger breaks one later step at a time: the job, a job cancelled, its record added, moved or dropped, the last cell, a cell dropped, the message.
Nine writes each: booked, held, moved, edited, edited onto another's cells, a hold made longer, cancelled, deleted, erased. **Every one that
failed left nothing:** bookings, cells, records, jobs, codes, messages and events were the same before and after. Three of these 72 differ from the old code, and only because of
where my trigger sits: a record is now updated where it was inserted, and all cells go in one statement.

## Does the check see a fault?

- `slot.taken` ignored: 68 times "a booking's cell is another's".
- A deleted booking that leaves its jobs: over 200 records too many.

## Not tried

Over HTTP or with two programs on one file · the job runner itself · speed, which m2 measured · the kernel's `add_rows` alone (it has its tests) · m2's own
scenarios · the server's tests.

Again: `booking-grid.rs.txt` in `docs/operations/by-use/` on `claude/by-use-m1`, 55 seconds.
