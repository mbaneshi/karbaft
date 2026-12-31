# The booking's hook without a connection: what it needs

For F, accounts and steward. Read against `claude/hook-side` `318db8a5d`; booking as in `claude/crm-booking-6` `e9b875bdc`.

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

## Where each stands (07:30 UTC)

| # | F's word (`claude/f-answers` `47c82594f`) | Built |
|---|---|---|
| 1, 2 | yes; the job's command must be the module's own, else an error | `67d111f08`; I see no check of the command there |
| 3 | yes: the id alone, after `on_deleted`, on delete, erase and purge | not yet |
| 4 | yes, 01:32 UTC: `hook.records()` gives all types of the same module, read only | **not yet** |
| 5 | half: "the same two on `Tx` too; one function, two callers" | **not yet** |

On 5: `at` and `cancel_key` on `Tx` alone still leave two functions, because `Tx` and `RecordHook` are two types with the same names on them. `tx.hook(...)` gives F's one function (11 lines in the try) and then `Tx` needs neither. Open, beside `add_rows` below.

F's conditions for the change, taken over: a `false` of `add_row` ignored is the planted fault, beside the moved booking that keeps its old reminder; a running job is not cancelled and the new time waits, with a test; the time of a day-long booking is measured (8 and 24 hours are below).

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

**The question to F:** may `add_rows` come with this change? Without it a booking gets 5 to 13 in 100 slower.

## What stays SQL after it

`occupancy::is_free` (a read inside the write, lists of calendars and cells), the taken cells in `browse.rs` (settled: they stay), and the `CREATE` texts.

## Not done

The guards and clippy were not run on the try. Eight requests at once and the by-use scenarios were not run on it: they belong to the real change. `forget` is only planned.

**I wait for** 3 and 4 from accounts, and F's word on 5 and on `add_rows`. Then the change is in `occupancy.rs`, `schedule.rs`, `model.rs` and `due.rs`.
