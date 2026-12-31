# A pause after "may have arrived": the outbox on half a page

For F, before any code. All of it would be in `crates/core/src/outbox.rs`. Nothing here is built.

**What is wrong today.** A send without an answer (`CapabilityError::Unknown`) is finished: `failed`, delivery `unknown`, never sent again by itself. The run stops there, but the job comes back after 5 seconds and takes the next message. A provider that takes requests and answers none turns the whole queue into "not known", one message per run, and the owner has to send each by hand. That is so now for a timeout and for a 504 of Bale. It is why a 502 of Bale is still sent again by itself: ten minutes of 502 would finish up to about 120 messages.

**The rule.** After a "may have arrived", nothing more is sent on that channel for 1 minute. When the next one ends the same way: 2, 4, 8, 16, then 30 minutes at most. One message that is taken ends it. In ten minutes of outage 4 messages are lost (at 0, 1, 3 and 7 minutes) and the rest wait.

**How, without a new column.** `run_due` asks the outbox before it takes a channel's rows: how many rows are `failed` with delivery `unknown` since the last `sent_at` on this channel, and when the newest was claimed (its `next_at` minus `LEASE_SECS`; a finished row keeps its lease). Still inside the pause: skip the channel. It survives a restart and holds for messages queued during the pause.

**Not by moving `next_at` of the waiting rows.** `next_at` is also the lease. Moving it on a row that another run is sending would make that run's result fail to be recorded, and the message would go out twice. It would also miss messages queued later.

**Cost (an estimate).** About 30 lines in the kernel, no new name in `core::sdk`, no migration, one read per channel and run.

**The test.** Three messages waiting, a provider that always answers "may have arrived", a clock that is moved by hand, a run every 5 seconds for a minute: one message is finished, two wait. After the minute the second goes. Then the provider works again: the third goes out at once, and the pause is back at 1 minute.

**What it opens afterwards, each a change of its own.**
- Bale: 502 becomes "may have arrived".
- Kavenegar and Melli Payamak: every 5xx is "not arrived" today, so after a 502 or 504 the text is tried again and a paid SMS may go out twice. The same two codes become "may have arrived".

**Questions for F.**
1. The pause is per channel. With two SMS providers, one that gives no answer also holds the other for a minute, because `Unknown` never fails over. Is that right, or should the pause be per provider? The row of an unknown send doesn't store its provider today.
2. "Send again" by hand during a pause: should it wait too (simple, but the owner sees nothing happen for up to 30 minutes), or go at once?
