# The hourly pass, each booking in a write of its own: many at once, and cut short

31 December 2026, by m1, the second session. New: `claude/appt-pass-1` `a303de5f4` (`043dcbdfcc18`). Old: `b02a928ad` (`a5533c533354`). A folder and a target for each.

**Verdict: yes, it may go in. Nobody is reminded twice and nobody is forgotten, with everybody moving at once and with a pass cut short anywhere.**

What must hold was worked out from the bookings and the messages alone, not with booking's code: every stamp has its message, every message its stamp, one number
gets one message for each time it holds, and after one whole pass everybody who still comes tomorrow has been told. 333 lines, the same in both programs.

| Asked | How often | Found |
|---|---|---|
| Two passes at once on 24 bookings; meanwhile 4 cancelled, 4 moved, 3 made, 4 reminded by their own job, in every second round 3 deleted | 20 rounds | right at once, right after one more pass; a pass with nothing left sends 0; grid and jobs whole |
| A pass dropped at a moment of its own, three times, then a whole one | 30 rounds, 90 drops | right after every drop; 24 messages at the end, each time. It was caught with 0 to 22 messages sent |
| The database refuses the nth message, or the stamp after it (n = 0, 1, 5, 12, 23) | 10 passes | the pass fails aloud; the next one ends with 24 |

**What is better now:** the ten broken passes kept 0, 1, 5, 12 and 23 reminders; the old program lost them all each time. And the others get their turn: of 30 deletions
29 went through between two writes of the pass; in the old program 28 had to give way.

**Planted faults, all three seen:** the look at `reminded_at` inside the write left out (people reminded twice); only seven looked at (people forgotten);
every error taken for the booking's own (a broken pass says nothing).

Not asked: how long a pass over thousands takes now that each is a write of its own; the odd rows themselves, which m2's `pass_goes_on` holds; the server's tests.

One thing to know, no condition: if the only booking a pass looks at is an odd one, the whole job counts as failed, every hour until somebody repairs the row. That is what the code says it wants.
