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
| before | 8 to 11 | 61 to 90 |
| with `Find`, without SQL (appt-1) | 16 to 20 | 179 to 215 |
| **now** | 8 to 15 | 67 to 86 |

**What holds it, by itself, at every build** (`crates/core/tests/debt_guard.rs`; the reader G tried 60 texts on it, and what slipped through is closed and tested):

- a file without its "Why SQL" line: red. The line gives a measured number or names what `Find` can't say, and a reader accepts it
- a query that takes anything but one whole text of its own file: red
- a text that is not one single `SELECT`, or that names a table the module has not declared: red
- its function takes a `Read`, which is thrown away at the end and never saved; a write can't call it

**What is not quite as before:** a place stored broken (not JSON) made the whole list an error; now only where a booking in question names it. Everything else that is missing or gone reads as empty, as before, and tests hold that.

**The numbers from now on:**

| | Before | Now | From here |
|---|---|---|---|
| SQL that writes outside the kernel, lines | not counted | 204 | only down, to 0 |
| other raw queries of the modules | 322 | 317 | only down |
| texts in the allowed folders | 0 | 3 | up only with a reason and a reader's yes |
| lines only SQLite understands, outside and in the folders | 431 + 0 | 423 + 20 | the sum went up by 12: the names now come by a join, in two texts |

**Next, and prepared the same way:** the hourly pass of booking. It reads its candidates here first, then opens the write and checks each one again. With 6,000 bookings another command waits at most 72 ms for it, before 370. The same reminders, none twice (`claude/appt-5b`).

**The question to you:** may the other modules follow this form?
