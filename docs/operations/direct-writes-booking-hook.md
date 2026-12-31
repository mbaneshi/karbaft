# The booking's hook without a connection: what it needs

For F, accounts and steward. Read against `claude/hook-side` `318db8a5d`; booking as in `claude/crm-booking-6` `e9b875bdc`.

## Done, in one commit on `claude/appt-hook-1`

`created`, `updated` and `deleted` of a booking write through the `RecordHook`: the grid of taken times and the records of its two jobs. The hourly pass runs the same rule through `tx.hook`. Base: the fourth piece `e9b875bdc` with `claude/hook-add-rows` (`8fc68a3b0` and `add_rows`). No stored shape changed.

**By use**, base `92e94a3be` against this commit, a target for each side, the programs differ:

| Scenario | Lines | Differ |
|---|---|---|
| `booking` | 12,710 | 0 |
| `booking-holds`, eight at once among them | 9,458 | 0 |
| `booking-hours-pass` | 118,927 | 0 |
| `booking-pass` | 7,813 | 0 |
| `booking-slots`, `-words`, `-lists`, `-hours` | 1,732, 890, 798, 135 | 0 |

**Planted:** `slot.taken` ignored: `booking` sees it, `booking-holds` does not. A moved booking that keeps its old reminder: `booking-hours-pass` sees it; `booking`, `booking-holds` and `booking-pass` do not. The module's own tests see both (6 and 3 go red), and a third: a deleted or erased booking that leaves its jobs (2 go red).

**New tests:** one taken cell among many leaves cells, jobs and bookings as they were, for a new booking and for a move; `booking.erase` frees the cells and cancels the job; so does the retention purge; the reminder follows the zone of the place, else of the site. There before: a running job is not cancelled and the new time waits.

**Times**, release build, six runs of each program in alternating order, the median of their medians, ms, before -> after:

| | 30 min, no room | 60 min, 15 around, a room | 8 h, 60 around, two rooms |
|---|---|---|---|
| booked by staff | 6.75 -> 6.34 | 11.1 -> 9.3 | 52.3 -> 30.1 |
| cancelled | 2.85 -> 2.88 | 3.00 -> 3.01 | 3.99 -> 4.04 |

An earlier table here said that a cancel takes 0.2 to 0.5 ms more and a half-hour booking 0.1 to 0.2. That was wrong: the old program always ran first. From that same run, so with that fault in it, usual / 8 hours: a move 10.8 -> 9.2 / 48.5 -> 29.4, a hold 6.7 -> 5.7 / 26.2 -> 16.3, a whole day written once 51.7 -> 18.0. The rows left are the same.

**Where a cancel's time goes** (G's question): the same 26 statements in both programs. One kind costs more: the read of a job's record, 12 -> 43 microseconds, twice in a cancel, 0.06 ms in all. The dropped cells 167 -> 148, the dropped record 13 -> 12, `cancel_key` 101 -> 98 and the booking's own write 70 -> 66 are even; a cancel reads no zone in the hook.

**Direct writes:** 188 -> 183 in all modules, the five of this hook. Raw queries 258 -> 252.

**Still SQL here:** `is_free`, the taken cells in `browse.rs`, the `CREATE` texts.

## The last one: `schedule::forget`, its own commit

The hourly pass dropped the records of jobs nobody wants with one `DELETE`. Now it reads their keys first (`src/sql/due.rs`, `TO_FORGET`), and drops them in writes of 100, each looked at again there. At most 5,000 a pass, the rest in the next. By use, against `e76ff61ac`: `booking`, `booking-holds`, `booking-hours-pass`, `booking-pass`, 148,908 lines, 0 differ. Planted: with the reading too wide, looking again keeps what is wanted; without looking again a wanted record is dropped. That fault mends itself, because the backfill makes the record again a moment later, and at first no test saw it. One does now, by the number of events.

The whole pass, release build, three runs each, ms, before -> after:

| | First pass | The median of 30 hours |
|---|---|---|
| 600 bookings | 198 to 205 -> 197 to 213 | 82 to 91 -> 82 to 94 |
| 6,000 bookings | 1,892 to 2,053 -> 1,908 to 2,079 | 802 to 863 -> 776 to 846 |

So no difference beyond the runs' own. With many records to forget at once it is slower: 20 of them 6 -> 8, 600 of them 6 to 10 -> 75, 5,000 of them 15 -> 590. They go in writes of about 12 ms, so nobody waits longer than before. An ordinary hour has as many as bookings that began in it.

## A site that exists

`by-use/booking-old-site.py` (on `claude/by-use-m2`): a site made and used by an old program, started by this one (`e76ff61ac`), used, and taken back by v0.18.57. Whole programs over HTTP: 7 bookings, a move, a cancel, a deletion, a time asked twice, a hold with a code; reminders on, time kept free around.

| | Made by v0.18.35 | Made by v0.18.57 |
|---|---|---|
| every start goes well, no error in a log | yes | yes |
| the start changes no row and no table: grid, job records, jobs, bookings, codes | yes | yes |
| the same steps give the answers, cells and jobs the old program gives | yes | yes |
| each booking has exactly its cells, each live job its record, after each program | yes | yes |
| back on v0.18.57: no row changed; it cancels and moves the new program's bookings, and refuses their times | yes | yes |

Not asked: a site older than v0.18.35, one whose tables were changed by hand, and the program with `forget` (it changes no table).

## Repaired after m1's second session: a room that is no id

m1 (`claude/by-use-booking-hook` `cee2b8f1a`) found the grid sound with many at once, and one fault of mine: `calendar_id` was `Column::Id`. A booking's `unit_ids` is free text in the generic form. An empty one, one with a space or over 100 bytes failed the write, and one such stored booking stopped the evening's reminders for everybody. Now it is text of any length: the schema sets no limit, so neither does the grid. Tests: seven odd rooms, among them 3,000 bytes and a zero byte, are stored and block the time for others; with an empty, a spaced and a 300-byte room among four bookings, all four are reminded. Both were red before.

The other columns, asked the same:

| Column | Written by | Can a value that passed before be refused? |
|---|---|---|
| `booking_id` | the kernel's own id of the record | no |
| `cell_start`, `expires_at`, `run_at` | `db_time`, from a parsed moment | only an end of a hold after the year 9999 |
| `key` of a job | `hold:` or `remind:` and the record's id; the kernel's jobs take only `a-z 0-9 _ . : -` in it, as before | no |
| `job_id` | the kernel | no |
| `kind` | our two words | no |

**One more of mine, repaired:** since `9dba630ff` the hourly pass stopped when a stored booking held `null` and had a record of a job. The old `DELETE` took such a record away; so does this again, with a test that was red.

What one odd booking does to the hourly pass is a change of its own, below: `claude/appt-pass-1`, on top of the hook's branch.

## One booking must not stop the hourly pass

**How it was,** in the program before the hooks moved (`92e94a3be`) and after it (`02b6ec598`), the same in both: five bookings to remind, one of them stored oddly by hand, an import or an old version.

| What the one holds | Before: reminders | Before: holds that lapse | Now |
|---|---|---|---|
| a room that is empty, spaced or 300 bytes | all go | all lapse | the same |
| switches that don't parse | the others go; it asks for none | all lapse | the same |
| a mobile stored as a number | the others go | **the pass stops** | the others go on |
| a mobile this site doesn't take, or one from abroad after the second language is off again | **the pass stops** | **stops** | the others go on |
| a start or an end that is no moment, an end before the start | **stops** | **stops** | the others go on |
| no name, or an empty one | **stops** | **stops** | the others go on |
| a buffer out of range | **stops** | **stops** | the others go on |
| a time that is another's | **stops** | all lapse | the others go on |
| data that is `null`, a number, a list | never looked at | the same | the same |
| data that is no JSON | the database refuses to store it | | |

"Stops" meant: nobody was reminded, every hour again, as long as the row was there.

**Now.** What is left out: that one booking, whole. Its message, its stamp, its cells, its jobs and its events go back together; the holds, the reminders, the records to forget and the jobs to make go the same way. The log names its id, the step and the reason: fields and codes, or the error's words with every quoted value and every long number cut out. The answer of `appointment.run_due` has a new field `skipped`, a number, only when it isn't zero. A booking just left out gets no new job from the same pass: that job would fail as well.

What still stops the pass, aloud: every error that isn't about what a row holds, the database's above all. Left out are only a refused record, words of our own (`slot.taken`) and a text that doesn't parse; anything unknown stops. My first form left out every error; `kernel_invariants` caught it, by a failing event log that was taken for an odd booking. The low-slots alert goes by the same rule, and has its own five-minute job.

**How,** by F's law of 31 December (10:08, 12:35, 12:48):

- A hold that lapses and a reminder: each booking in a write of its own.
- The records of jobs to forget and the jobs to make: 25 in one write, with one event `booking_jobs.synced`, because the log is never shortened. A group that breaks goes back whole and again one by one.
- An odd one takes nobody's place: for those left out the list is read again and as many more are looked at. Tried with 510 odd bookings and 110 odd holds, more than a pass has places for, all before the good ones.
- Counted for each step by itself: when of one step none went, the other steps are done and then the job has failed, with the step's name. So a site whose only due reminder is an odd one sees `appointments.due` fail every hour until somebody repairs the row.
- Whose error it is says `CommandError::row_fault()`, new in the kernel, with the reason in words that may stand in a log.

**What it costs,** 6,000 bookings, release build, ms. Old is `b02a928ad`; the three sizes of a group were run in turn, three rounds:

| | Old | 100 | **25** | 10 | each by itself |
|---|---|---|---|---|---|
| the longest wait of another command | 73 to 81 | 32 to 37 | **9 to 11** | 3 to 12 | 3 |
| the median pass of 30 hours | 750 to 810 | 1,040 to 1,100 | **1,080 to 1,130** | 1,120 to 1,190 | 1,410 to 1,680 |
| the first pass | 1,890 to 2,050 | 2,550 | **2,810 to 2,950** | 3,310 to 3,510 | 4,800 to 5,000 |
| events `booking_jobs.synced` in 30 hours, nearly all in the first pass | 50 | 50 | **182** | 427 | one for each booking |

With 600 bookings the pass takes 83 to 89 ms before and 127 with groups of 100; not measured with 25. All other events of the log are the same in number.

By use against `b02a928ad`: `booking`, `booking-holds`, `booking-pass`, `booking-grid` (m1's): 30,641 lines, 0 differ. `booking-hours-pass` differs, and only where the pass runs at the same time as 120 changes: a reminder now and then goes out one pass earlier, because a change now gets its turn in the middle of the pass. All in all the same 4,986 messages to the same numbers, the same 915 reminders and 469 lapsed holds.

Tests: `tests/pass_goes_on.rs`, fourteen odd bookings, each among four good ones, as reminders and as holds: everybody else once, also after the next pass, and nothing half of the odd one. A failing event log, outbox, grid and job table each stop the pass and leave nothing.

What follows is the page as it stood before the code: what was missing, and why.

**Answer: `at` and `cancel_key` are not all. Three more are needed:** a `deleted` that gets the `RecordHook`, the place's record, and one way to run the same code from the hourly pass. The booking settings are not needed: the switches in force are stored in the booking.

Tried, not only read: `claude/appt-hook-try` `b33c1bc85` (NOT for joining) adds these five to the kernel in the shortest form and moves the whole hook. All 195 tests of booking pass, and 50 of the server's (the retention purge, the booking flow, the languages).

## What the hook lacks

| # | Needed on `RecordHook` | Why | Today at `318db8a5d` |
|---|---|---|---|
| 1 | `at(once)`, returns the id of the job, also of one that is already live | the two jobs; `put` compares the id with the recorded one | asked for |
| 2 | `cancel_key(key)`, returns whether one was pending | the same | asked for |
| 3 | `deleted(hook, ctx, id)` | a deleted booking cancels its two jobs. It must run in `.delete`, `.erase` and the retention purge, as `on_deleted` does | missing: only `on_deleted` with the connection |
| 4 | `records()` that reads the module's **other** types too | the reminder's hour is in the zone of the booking's place (`location`) | reads the hook's own type alone |
| 5 | the same handle inside a `Tx`, e.g. `tx.hook(ctx, "booking")` | the hourly pass gives a booking its missing job with the same `schedule::sync` | missing |

- **1 and 2:** the hook should know its module by itself. Then no module can name another's job.
- **4, if F wants it closed:** the site's zone comes from `hook.site()`, which is there. Only the place's own zone needs the read. Without it the zone would have to be stored in the booking, a change of a stored shape.
- **5, without it:** the rule of `put` (about 40 lines: keep, move or cancel a job) stands twice, once for the hook and once for `Tx`. A write through this handle is no event, so `commit` still asks for one. The pass logs `booking_jobs.synced` already.

## Line by line

| Today | With the calls | Kernel |
|---|---|---|
| **created, updated: `occupancy::sync`** | | |
| `DELETE … WHERE booking_id = ?` | `drop_rows(grid, eq booking_id)` | there |
| `DELETE … WHERE calendar_id IN (json_each) AND expires_at < now` | one `drop_rows(grid, eq calendar_id, lt expires_at)` for each calendar: the provider and its rooms. A cell without an end stays, as now | there |
| `INSERT` for each cell; a unique violation is `slot.taken` | `add_row(grid, calendar, cell)`; `false` is `slot.taken`. The key is the table's only uniqueness, so `false` can mean nothing else | there |
| **created, updated: `schedule::sync`** | | |
| the place's zone, else the site's, else Tehran | `records().get("location", …)`, `site()` | **4** |
| `SELECT run_at, job_id` | `row(jobs, key)` | there |
| `cancel_key` | the same | **2** |
| `at` | the same | **1** |
| `INSERT … ON CONFLICT DO UPDATE` | `add_row` when `row` found none, else `set_row`; anything but `true` is an error | there |
| `DELETE … WHERE key = ?` | `drop_rows(jobs, eq key)`; anything but 1 is an error | there |
| **deleted** | | |
| `occupancy::release` | `drop_rows` | **3** |
| `schedule::drop_all` | `put` with nothing wanted, for both keys | **3**, 1, 2 |
| **the hourly pass** | | |
| `schedule::sync(tx.conn(), …)` | `schedule::sync(&mut tx.hook(…)?, …)` | **5** |
| `schedule::forget`: one `DELETE` with a `NOT EXISTS` | read the keys first (`src/sql/due.rs`), then in the write look at each again and `drop_rows` | there; not tried yet |

## The two declarations

`appointments_occupancy`: key `calendar_id` Id, `cell_start` Moment; `booking_id` Id; `kind` Word (work, buffer); `expires_at` Moment, may be empty. `appointments_job_at`: key `key` Id (`hold:<id>`); `run_at` Moment; `job_id` Id. Both agree with the tables a site has: no stored shape changes.

- **The old `CREATE` text stays** for the grid. A declaration can't say an index that isn't unique, and `appointments_occupancy_booking` is what makes dropping a booking's cells quick.
- **How long the rows stay can't be said truly.** `goes_with` takes one key column that is the record's id. Here the grid's booking is a plain column, and the job's key has a prefix. What is left is `kept_for_ever`, with a reason that says the opposite of its name. Wanted, not needed: `goes_with(type)` by a named column. The kernel already keeps a pair of table and column for it. For the grid it would then also do the work of `deleted`.

## Times

Program: `by-use/booking-hook-times.rs.txt`. Release build, a target for each side, 150 of each on one site, three runs in turn; the middle one of the three medians, in ms. The rows left behind (cells, job records, jobs, events; 103,554 lines) are the same.

| | 30 min, no room | 60 min, 15 around, a room | 8 h, 60 around, two rooms |
|---|---|---|---|
| booked by staff | 5.5 -> 6.0 | 9.5 -> 10.7 | 48.4 -> 52.4 |
| moved | 6.2 -> 6.9 | 10.1 -> 11.4 | 50.0 -> 53.5 |
| held by a visitor | 4.0 -> 4.4 | 6.4 -> 7.0 | 27.2 -> 29.4 |
| cancelled | 2.2 -> 2.4 | 2.3 -> 2.6 | 3.4 -> 3.6 |

So 5 to 13 in 100 slower; for a usual booking 0.3 to 1.3 ms. The runs themselves differ by about as much. Both sides are built on `318db8a5d`: measured again with the real change. The time goes with the number of cells, one statement each, today as well.

## One statement for all cells: a booking gets faster than today

Tried on `claude/appt-hook-try` `9fc6a6279`: `add_rows(table, rows)` on the side table and the hook. The rows have the same columns and each brings its key; the kernel checks every value as `add_row` does and answers how many were added. Fewer than asked is `slot.taken`, an error, so nothing of it stays. All 195 tests of booking pass and the rows left are the same (95,634 lines, all four forms).

The middle of three medians, in ms, release build, the four in turn on one machine:

| | Today | A call for each cell | One statement, `VALUES (…), (…)` | **One statement, `json_each`** |
|---|---|---|---|---|
| 30 min, no room: booked | 4.8 | 5.2 | 5.1 | **4.8** |
| moved | 5.7 | 6.0 | 5.7 | **5.7** |
| held | 3.6 | 3.7 | 3.7 | **3.5** |
| 60 min, 15 around, a room: booked | 8.8 | 8.7 | 7.0 | **6.6** |
| moved | 9.6 | 10.3 | 7.9 | **8.0** |
| held | 5.9 | 6.1 | 5.0 | **5.0** |
| 8 h, 60 around, two rooms: booked | 44.3 | 48.0 | 23.8 | **23.8** |
| moved | 45.5 | 49.8 | 24.8 | **25.0** |
| held | 24.5 | 26.8 | 14.6 | **14.3** |
| 24 h, 240 around, two rooms: written once | 49.6 | 53.6 | 15.6 | **15.3** |

The write lock is held for that long, so everybody else who books waits less too. The `json_each` form is better for one reason: its text is the same for any number of rows, so it is prepared once, while `VALUES` has another text for each length and costs a short booking a little. It stands inside the kernel, in one place; the guard on the modules' SQL stays closed.

About 45 lines in `side_table.rs` and 9 on the hook. `add_row` could become a call of it with one row; not tried.

F said yes at 07:57 UTC.

## What stays SQL after it

`occupancy::is_free` (a read inside the write, lists of calendars and cells), the taken cells in `browse.rs` (settled: they stay), and the `CREATE` texts.

## Not done in the try

The guards and clippy were not run on the try. Eight requests at once and the by-use scenarios were not run on it: they belong to the real change. `forget` is only planned.
