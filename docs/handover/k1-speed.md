# Two slow reads (C3); the third is taken out

**The latest event is as in `dev` again (`entitlement.rs`; `log_time.rs` is gone).** Session 15 found it by use, no test did. Before, each look read the latest event anew and the gate's time stood at it. With my change it ran on from there, and that time is written nowhere: with the clock set back, a period bought after a while of running read as not begun after a restart, and the start switched the module off. It comes back alone, with 15's steps as a test (clock back, running, a purchase, a restart), and gives the latest time at every look.

`claude/files-step-fast-reads`, #1607, with `dev` `11272c829` inside. **No migration file.** `F`: yes, with v0.18.60 (`9df547279`, 16:39 UTC). On `1bd692776`, with the third part still in: `scripts/ci-test -p karb-server --locked --no-default-features`, 223 programs, all passed; clippy on the workspace; the source guards. The times below were measured before `dev` came in.

| | What | How |
|---|---|---|
| 1 | a record's list by its creation | an index `(created_at, id)` for every record's table, made at the start beside the one by `updated_at` |
| 3 | the bookings ahead and over | two indexes, by the moment of the end, and by the start with the status |

## Done otherwise than asked

- **(3) is not by the text of the end.** A booking may be stored in another zone's hours (`+06:00`; `tests/upcoming.rs` has two), and then the text is not the moment. The index holds the moment itself, `unixepoch(..)`; every answer stays.

## Before and after

**Records, 200,000 rows** (`tests/speed.rs`, release, `find_as`, median of five, ms):

| List | Before | After |
|---|---:|---:|
| the first 50 | 32 | 0.2 |
| the last 50 | 202 | 0.3 |
| all | 932 | 882 |
| created since, a few | 32 | 5 |
| created since, the last 50 | 198 | 0.2 |
| one field, nothing found (50 / last 50 / all) | 95 / 99 / 99 | 99 / 99 / 98 |
| one field, one in a thousand, the last 50 | 101 | 100 |
| one field, nearly every row, the last 50 | 287 | 291 |

**Where the index alone lost:** a search on one field that finds nothing walked the whole index. So `Find` and the agent's search go by the index only when nothing else has to hold; with another condition the order says `+created_at` and SQLite reads as before. The price: "nearly every row, the last 50" could be under 1 ms and stays at 287. The code cannot know beforehand which of the two a search will be.

**Bookings, 200,000 of them, 300 ahead** (the program itself over HTTP, debug build, ms):

| `appointment.upcoming` | Before | After |
|---|---:|---:|
| ahead | 663 | 8 |
| over | 1,677 | 8 |
| over and live, nothing found | 823 | 46 |

The answers of the program before and of this one are the same to the byte on the same data.

## Where it still loses

SQL written by hand with this order and another condition, where I changed nothing: the morning brief's new requests 112 -> 121 ms, the same with none new 104 -> 115; the onboarding's seeded post 111 -> 134, as if there were 200,000 posts. Others won: the retention's daily pass with nothing due 26 -> 0, every row of a table 399 -> 268.

A write costs more: one request 5.8 -> 6.7 microseconds, one booking 15 -> 21, before the disk.

## The first start, and the version before

A site with 200,000 requests and 200,000 bookings (210 MB), debug build:

| | |
|---|---|
| start of the version before | 0.5 s |
| **first start of this one** | **2.4 to 2.8 s**, once |
| later starts | 0.5 s |
| the file | 210 -> 246 MB |

**The version before runs on it unhurt** (`5a6b64908` on the upgraded data): it starts, signs in, makes and changes a request, makes a place, a service, a doctor and a booking, and answers all lists; then this one again; `integrity_check` is ok. There, a search that finds nothing is slower than before, since that version walks the new index (`F`); no answer changes.

## Counted numbers

`MODULE_SQLITE_ONLY_QUERIES` 336 -> 339: the three lines of the bookings' indexes; no index on a record's field is made without `json_extract`. `LINES_IN_A_CIRCLE` fell, 10,366 -> 10,363.

## Not run

The 22 parts, a use by a second session (15 does it), a release build of the program, and a disk slower than this machine's: a first start on a small server will take longer than here, and was not measured.
