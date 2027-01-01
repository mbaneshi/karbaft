# A "no" takes back what is on its way

Asked for by session 5 on 31 December 2026, after F2's look at `claude/no-closes-chat`. On that branch, with `claude/engine-withdraw` merged in for `outbox::withdraw`.

**Before:** a "no" stopped every new message. One that waited in the outbox still left, and one that had failed could be sent again by hand.

**Now**, in the same write as the "no" (`crm/src/take_back.rs`):

- A message that waits for that person, number or chat is removed. A failed one loses its text.
- Who is closed is asked of the same list as before a message is sent: the second business with the same number or chat too.
- One in the sender's hands at that moment (its lease is two minutes) is left alone. The same holds for one that failed once or twice and waits for its next try: that try is at most two minutes away, so it may still go after the "no". From the third failure on it is taken. What is left is taken by the notices' job, which asks each minute. Closing that gap whole is the kernel's (F, later).
- **The "no" comes first.** When it can't be asked what is on its way, the "no" is written all the same, with a warning in the log, and the job asks again. Only an error of the taking back itself undoes the write (F2).
- **"Send again"** (`outbox.retry`) asks for the "no" first, of the messages in the table below that are taken back: refused with `do_not_contact`, or `unreadable_no` while one can't be read, with words in three languages. How (F): each module that queues messages has a read for the program alone, `<module>.ask_again`, narrowed by `id`; its answer gives `why`, a code, or null when the message may go or is another's. An error refuses too. The write takes the lock first and asks then, so no "no" can come in between. `crates/modules/all/tests/ask_again.rs` sees that no module is left out in silence: one that calls `outbox::enqueue` has the read or stands there with its reason.
- For later, on F's list: `OTHER_CLIENTS` and `OTHERS` in crm are functions one module sets for another; a named read each instead.
- A "no" taken back brings no message back: what was withdrawn stays withdrawn.
- A business that is **made** with a "no" already on it takes back nothing in that write; the notices' job does within a minute. (A type may not take the old creation hook any more.)
- While a "no" can't be read, nothing is taken back on a guess. Once it can, the next round does it.
- A draft becomes "rejected", with a line on the deal that it was taken back; a notice's receiver becomes "left out: said no". Nothing is written for that: a message that is gone from the outbox was taken back, since only this removes one, and the page says so from that. (An older program, gone back to, says "sent" of it.) What was queued counted for the day, and that stays: the day's cap isn't given back.

## Whose messages

| Who queued it | Taken back |
|---|---|
| a drafted message, a notice to clients | yes |
| the conversations page (`channels`) | yes; it shows as "unknown" there, its record is not rewritten |
| a follow-up to a request (`leads`), a booking approved and told (`approve_and_tell`), a card for an offer (crm's nudge) | yes, since the look of m2 and the steward. They keep no id of their message, but they asked about the "no" when they were queued, and every SMS that asked ends with the **opt-out line**: it is known by that. One queued before the owner changed that line is not found |
| booking's own confirmations and reminders, shop, charges | no: they don't ask about a "no" today either. Whether they should is a question for the founder. An approval told on the evening before stands for the reminder too; taken back, that patient gets neither |
| the owner's own notices | never |

## Tried

- `crm/tests/take_back.rs` (eight), `channels/tests/reply.rs` (one). Four faults planted, among them "takes back everybody's": each red.
- **One test of `claude/no-closes-chat` says something else now**, in `channels/tests/reply.rs`, `a_reply_to_a_chat_somebody_closed_elsewhere_is_refused`: a reply queued before the "no" was still there after it; now it is taken back.
- `server/tests/no_takes_back.rs` (three), with the real sender. **A message being sent while the "no" comes** has either left, and the draft says "sent", or was taken back, and it says "rejected": 24 rounds, six times over, 7 to 13 left and 11 to 17 taken back, none both, none twice. With the lease ignored on purpose it is red.
- `crm/tests/closed_chat.rs`: a deleted contact who had said "no" opens chat and number alike, the business's own "no" stays (the founder's word, as 5 and the steward passed it on).
- Not measured: the time of the write that says "no". It asks for the closed list (about 20 ms with 5,000 and 5,000) only when a message of ours waits or has failed; the job asks the same once a minute.
