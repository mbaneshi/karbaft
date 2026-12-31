# The raw reads still in booking

By session m2, 31 December 2026, on `claude/appt-count` joined with `claude/crm-booking-4` (`7a160be70`). Outside `src/sql` there were 25 raw statements: 19 reads and 6 writes (`occupancy` 3, `schedule` 3). The writes wait for F's step on hooks.

## Gone now, by `Find`: five reads, none slower where it can be felt

Release build, 20,000 invented bookings, the same row in both:

| Read | Who waits | SQL | `Find` | Plan |
|---|---|---|---|---|
| `approve.rs` the booking to approve, by id | staff | 0.04 ms | 0.08 ms | the key |
| `cancel.rs` the booking of a link | a visitor | 0.04 | 0.05 | the index on the token, by `ge` and `le`; with `eq` it would be a SCAN, 23 ms |
| `cancel.rs` the clinic's phone, by id | a visitor | 0.03 | 0.06 | the key |
| `hold.rs` the booking of a repeated key | a visitor | 0.04 | 0.05 | the index on the key, by `ge` and `le` |
| `hold.rs` the holds of a mobile | a visitor | 23.0 | 23.1 | a SCAN before and after: no index on the mobile |

Order: the holds of a mobile came in the table's order, now the oldest first; all of them expire either way, and there is one at most by the flow's own rule.

## Gone after that: four more, by commit

| Read | How | Time before -> now |
|---|---|---|
| `hours.rs` all records of a type; with it the settings by `stored_settings` | `Find` | the owner's page of hours 0.7 -> 1.05 ms |
| `messages.rs` a service's or provider's name | `Find` | a command that writes a message 0.46 -> 0.56 ms |
| `readiness.rs` the first missing step: five texts | `src/sql/readiness.rs`, two texts | the same reads, the steps in one go |
| `readiness.rs` hours as a pack wrote them | `src/sql/readiness.rs` | the same text |

Tried and taken back: the coming bookings outside new hours (`hours.rs`), 10.6 -> 19.3 ms at 2,000 bookings by `Find`.

## Left: ten reads

| Read | Way | Why, or what it waits for |
|---|---|---|
| `browse.rs` one record (`load`); records with a filter (`load_where`); the settings | see below: tried by `Find`, slower | **a visitor waits on this page** |
| `browse.rs` the taken cells | `src/sql` | `IN` over a changing number of calendars: a fixed form (`json_each`), which the guard refuses today; and `appointments_occupancy` is not declared |
| `messages.rs` a place's zone (`location_tz`) | `own::zone_of_place` exists | its last callers are `browse.rs` and the booking's hook in `schedule.rs`; the hook waits for F's step |
| `occupancy.rs` is it free | `rows()` of a side table | inside the write that books: it must see its own write. Waits for the table to be declared |
| `hold.rs` bookings of a provider on a day; coming bookings of a mobile | `Find` and a filter in Rust | inside the write; capacity and the limit for each mobile: measured, and with a second session's run |
| `hours.rs` coming bookings outside the hours | `src/sql` | first the reading has to move before the write, as in the hourly pass |
| `schedule.rs` the job of a key | waits | `appointments_job_at`, inside the booking's hook |

Seen beside it, not changed: `hours.rs` compares the start with `now` written as `...+00:00`, not in the kernel's form; that can be wrong only within the second in which a booking starts.

## The visitor's page of times: tried, slower, a question to F and G

`claude/appt-browse-try` reads everything but the taken cells by `Find`. The answers are the same (1,503 lines: free times, holds, staff bookings, missing fields). It is slower, so it is not in this branch:

| The median, release build | 3 doctors | 20 doctors | 80 doctors |
|---|---|---|---|
| the page with one day's times | 0.6 -> 1.0 ms | 0.8 -> 1.6 | 1.2 -> 3.7 |
| a booking made | 6.2 -> 6.1 | 4.2 -> 5.0 | 5.8 -> 9.9 |

Why: three reads ask for a list of ids (the doctors of a service, the rooms, their hours). `Find` has no list, and one `Find` for each id is forbidden by a test that is right (`slots_reads.rs`: the reads must not grow with the doctors). So every doctor and every rule of the site is read whole.

The ways I see:

1. **Leave it as it is.** Four raw queries stay, by name, with this page as the reason. Costs nothing.
2. **The visitor's read into `src/sql`** with `IN (SELECT value FROM json_each(?1))`, a fixed text, on its `Read`; and the check inside the write (`check_slot`) by `Find`, as tried. It keeps F's rule and the page's speed, a booking gets up to 1 ms slower for up to 20 doctors. The price: the same rows are read in two ways, side by side, and the guard has to let `json_each(` through (G: with the first real need; this is it).
3. A list in `Find`: decided against on 31 December.

My advice: 1 for now. The page is fast, the reads are the module's own, and way 2 buys no speed, only the form.
