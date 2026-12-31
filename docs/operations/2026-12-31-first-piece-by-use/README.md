# The first piece on karbaft.ir, by use: v0.18.54 against v0.18.55

By the steward, 31 December 2026, 05:33 UTC. Old: `ceca9c04f`. New: `f47975323`. A second look beside m2's (e34c9c9d4), written anew and not from m2's program.

**Verdict: the same for every record the program itself can write. Two differences, both only on rows spoiled by hand, both an error in place of another answer.**

| | crm | booking |
|---|---|---|
| lines compared | 10,102 | 10,272 |
| differ | 58 | 1 |
| SHA-256 of the two programs (first 16) | 1f923f5009899c60 · a51849a4e21e81b8 | 85c10cd13324fd63 · 6c318b393a4fff65 |

**Asked.** crm, 16 invented sites with 350 steps: log an activity, attach a demo, mark a deal won, open the demo link (again within ten minutes, to the second), deals that are gone, fields taken away or of another kind; then every deal, activity and event. booking, 14 sites with 90 steps: book and hold with eight ways to write a mobile, the low-slots alert, and every sixth step all seven counts, each booking's contact and data, and the names for its pages, also for what is gone.

**The two differences**

1. **A deal whose stored data is the bare word `null`:** a command on it was refused as "business and title are required", now it is an internal error. Nothing is written in either. No command writes such a row. **Worth a repair? No:** the refusal stays a refusal, and the new answer is the truer one: the row is broken, not the person's input.
2. **A weekly hours rule without its weekday:** the list of hours is an error, before the rule counted with an empty day. The form requires the weekday. This is the one known since the join; its repair is in the second piece (17a03809f). It also shows that the comparison sees a difference.

**Not seen:** the low-slots alert going out (it was asked 135 times and never had an alert to send on these sites, so only its silence was compared; the module's own tests send it) · a visitor's own hold (run as the owner), the pages over HTTP, the server's callers of the counts, times. Known apart from this: the brief's count of a day is slower at thousands of bookings; `claude/appt-count` brings it back.

**Again:** `crm.rs.txt` and `appt.rs.txt` (with its shim in place of the line SHIM) as `tests/by_use_tmp.rs` of the two modules, in two checkouts, **each with its own CARGO_TARGET_DIR**, `OUT=<file>`; then `python3 cmp.py <old> <new> 9`. Masked: ids, tracking codes, the machine's clock.
