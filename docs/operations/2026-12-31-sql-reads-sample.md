# A complex read that stays SQL: the sample

For the founder. The list of coming and past bookings, as every module would do it once you have said yes. Nothing on the screen changes.

**Before:** the SQL stood in the middle of the command, put together at run time from pieces, in five queries. Nothing said why, nothing counted it, nothing stopped the next one from writing.

**Now:** one folder in the module, `src/sql/`, one file for each list, and the command only calls it:

```rust
//! Why SQL: an order and a limit by the moment, and names from three other
//! records, which `Find` can't say; about 200 ms with it, 70 so, at 20,000 bookings.
const AHEAD: &str = "SELECT ... FROM appointments_booking b LEFT JOIN ...";
```

| The same answers, in ms | 2,000 bookings | 20,000 bookings |
|---|---|---|
| before | 8 to 10 | 61 to 71 |
| with `Find`, without SQL (appt-1) | 16 to 20 | 179 to 215 |
| **now** | 7 to 10 | 62 to 80 |

**What holds it, by itself, at every build** (`crates/core/tests/debt_guard.rs`):

- a file without its "Why SQL" line, a text put together at run time, a word that writes, or a table the module has not declared: red
- its function takes a `Read`, which is thrown away at the end and never saved; a write can't call it
- two tests: real bookings with today's answers, and a broken row, which is an error where it is asked for and never a wrong line in the list

**The numbers from now on:** SQL that writes outside the kernel, 204 lines, may only fall, to 0. SQL that reads in the allowed folders, 2 queries, is reported. All other raw queries, 322 -> 317, may only fall.

**The next one that would need it:** the hourly pass of booking. Without SQL it gives the same answers but is slower (49 -> 66 ms with 600 bookings, about 470 -> 720 ms with 6,000), and one of its reads has an OR. It runs inside a write, so its form in the folder has to be settled first; until then it waits (`claude/appt-5b`).

**The question to you:** may the other modules follow this form?
