# The start of a booking: is it searched by an index, and is it compared rightly?

A finding for 5 and F, by session m2, 31 December 2026. Nothing was changed. Invented data: 20,000 bookings, 600 days back to 30 ahead, SQLite 3.55, warm, the median of seven.

**1. How a start is stored: with milliseconds.** `browse.rs:119` writes seconds only into the slot's token (and `:929` into the answer to a visitor). The hold and the receptionist's booking parse it and store `db_time(...)`, the kernel's `to_db`: `2026-12-31T12:00:00.000Z` (`hold.rs:449`, `staff.rs:182`). Only the generic `booking.create` and `booking.update` keep whatever RFC 3339 text they are given; the dashboard's form gives milliseconds too (`datetime.ts:33`), so what is left is the API and an import.

**2. There is no index on the start.** `appointments_booking` has indexes on its id, `updated_at`, the three references, the key against doubles, the tracking code and the cancel token. So every query below reads the whole table:

| Query (texts of `src/sql`) | Plan | ms | ms with a trial index on `start_at` |
|---|---|---|---|
| coming bookings | SCAN, sorted afterwards | 48 | 30, still SCAN (noise) |
| past bookings | the same | 48 | 48, still SCAN |
| how many wait | SCAN | 28 | 28, still SCAN |
| pass: to remind | SCAN in the order of ids | 29 | 29, still SCAN |
| pass: wants a job | SCAN, sorted afterwards | 32 | **52**, reads all through the index: slower |
| pass: lapsed holds (`Find`) | SCAN in the order of ids, stops at 500 | 6 | 6 |

A plain index on the text would not help: the lists compare `unixepoch(...)`, not the text, and the pass has an OR and asks for the order of ids. At this size none of it is worth an index.

**3. The edge of a second.**

| Stored start | Now | By text (`>`), the hourly pass and the jobs | By the moment, the lists |
|---|---|---|---|
| `12:00:00.000Z` | `12:00:00.000Z` | not ahead: right | its end decides, whole seconds: right |
| `12:00:00Z` | `12:00:00.000Z` | **still ahead: wrong, for less than a second** (`Z` sorts after `.`) | right |
| `12:00:00Z` | `12:00:01.000Z` | not ahead: right | right |
| `15:30:00+03:30`, the same moment | `12:00:00.000Z` | **still ahead: wrong, for three and a half hours** | right |

So for what the booking flow and the receptionist write, both ways are right. By text only a start that came through the generic commands, without milliseconds or with a zone's offset, is wrong at the edge. By reading, that sends no wrong reminder: a reminder also asks that the local date is tomorrow, and the hours only decide what has begun already. The same holds for `hold_expires_at`, which only `hold` and `book` write.

**Not looked at:** whether a real site has such a row, and the retention rule, which compares the start by text too (a difference of hours in 730 days).

**If somebody wants it closed:** the booking's `check` could refuse a start that isn't in the kernel's form, or the generic commands could rewrite it. Both touch what is stored: F's decision.
