# Booking's five reads by `Find`: run by use, old against new

31 December 2026, by m1. New: `claude/appt-reads-2` `858bbdf93`. Old: `claude/crm-booking-4` `45494a72a`.

**Verdict: yes, it may go in. 9,447 lines of answers and stored rows, none differs.**

The same test ran in both folders, each with its own target. It writes every answer and, after each part, every booking, taken cell, code,
event and message; ids, codes and links are random and were levelled for each made-up site by itself.

| Asked | What came, in both |
|---|---|
| The same key twice, with blanks, with the mobile written another way, for another slot | the same booking, no second code |
| The same key from another mobile | `idempotency.conflict` |
| Keys near it (`K1`, `k`, `k11`, `k1%`, empty, Persian) | are other keys |
| The key of a hold that was replaced, lapsed, confirmed, cancelled | the same booking with `expired`, `expired`, `booked`, `cancelled`; lapses at the tenth minute, not a millisecond before |
| Two holds of one mobile | the older expires, its slot is free |
| Eight at once for one slot, 40 rounds | one booking, seven `slot.taken` |
| One key eight times at once, 40 rounds | one booking; at most one answer has the code |
| One mobile for eight slots at once, 40 rounds | with a code one hold lives, seven are expired; without one, one booking, seven `limit.mobile` |
| The link: look, too late, cancel, again, not a link | the phone only where it can't be cancelled; a used link is unknown |
| Approve: early, on the eve, last minute, as it starts, at night, twice, other words, six at once (15 rounds) | one message, one yes |
| 16 fields of a booking, each taken away, null, or a number, then every read | the same answers and the same refusals |
| Rows that are not JSON | the database refuses such a booking and service; such a place loses only its phone, as before |
| 3 walks of 700 random steps, few mobiles, keys and slots, the clock going on | the same to the last row |

That the test sees: with `status = held` left out of the mobile's holds on purpose, all three walks differ. No such trial was made for the
other four reads.

**Not tried:** the order in which several holds of one mobile expire (the flow never leaves two) · speed, which m2 measured ·
over HTTP (m2 ran the server's tests) · the two counts of a day that went back to SQL.

Again: `booking-reads-by-use.rs` as `crates/modules/appointments/tests/by_use_tmp.rs` in both, `OUT=<folder> cargo test -p
karb-module-appointments --test by_use_tmp`, then `python3 booking-reads-by-use.py <old> <new>`.
