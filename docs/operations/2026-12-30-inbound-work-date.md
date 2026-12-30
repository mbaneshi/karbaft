# Why `inbound_work.rs` turned red on v0.18.53

**A fixed date in the test. Not v0.18.53, and not the machine.**

The test stores its events with the time `2026-12-22T12:00Z`. The site it starts sweeps with the real clock and empties event bodies older than 7 days (`BODY_DAYS`, `crates/core/src/inbound.rs`). Since 29 December 12:00 UTC the sweep empties the body before the event is processed, and the event ends as `failed`. That is what stood in the database of a failed run.

The kept test program of `cd6923b4a`, ten runs of the whole file each:

| Wall clock | At once | Red |
|---|---|---|
| today, 30 December | 5 | 10 of 10 |
| 29 December 11:50 UTC | 5 | 0 of 10 |
| 29 December 11:50 UTC | 10 | 0 of 10 |
| 29 December 12:05 UTC | 10 | 10 of 10 |

- Only the wall clock of the program was moved, by a small library loaded before it.
- A piece of the queue ran beside all of these, so there is no number for a quiet machine. Which tests of the file fail differs from run to run: it is a race with the sweep.
- During the red piece, 16:27:41 to 16:33 UTC, nothing else ran on the machine. The last disk measurement had ended before.
- The date and the 7 days are the same on dev `52a085423`, so dev and every version should be red now. That was read, not run.

**Repair:** in the test alone: take the event's time from today. The sweep is right and stays.

**Worth one run:** the whole suite with the clock 30 and 60 days ahead, to find other fixed dates before they go off.
