# A pause after "may have arrived": the outbox on half a page

F read the first form of this page and said yes to the rule, with changes (`claude/f-answers`, `docs/answers.md`, 2026-12-31 02:22 UTC). This is the page as built, in `crates/core/src/outbox.rs`.

**What was wrong.** A send without an answer (`CapabilityError::Unknown`) is finished: `failed`, delivery `unknown`, never sent again by itself. The run stops there, but the job comes back after 5 seconds and took the next message. A provider that takes requests and answers none turned the whole queue into "not known", one message per run, and the owner had to send each by hand.

**The rule.** After a "may have arrived", nothing more is sent on that channel for 1 minute. When the next one ends the same way: 2, 4, 8, 16, then 30 minutes at most. In ten minutes of outage 4 messages are lost (at 0, 1, 3 and 7 minutes) and the rest wait.

**What ends it.** Any clear answer of the provider: it took a message, or it refused one (a wrong number, a bad token, the quota). `Unavailable` (no connection, a 5xx) says neither: the count stays, and the queue's own back-off goes on.

**Where it is kept.** In memory, per channel, in the sending job (`SendDue`). Not read from the rows: "send again" turns the same row back to `pending`, which would shorten the pause. Not by moving `next_at`: that is also the lease of a row being sent. A restart forgets the pause, which costs one more message. A pause with more than 30 minutes left is not believed: the server's clock went back (F2).

**Per channel, not per provider.** Bale and SMS are held apart. Two SMS providers share one pause; per provider only when it is needed.

**"Send again" by hand waits too.** Sign-in codes don't go through this queue, so no pause keeps anybody outside.

**What is still open, each a change of its own.**
1. The owner reads "sending is paused until ...". Today the page only says how many messages wait and since when. This comes before 2.
2. Bale: 502 becomes "may have arrived".

The SMS providers' 502 and 504 stay as they are: SMS is parked.
