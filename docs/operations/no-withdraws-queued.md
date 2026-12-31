# A "no" takes back what is on its way

Asked for by session 5 on 31 December 2026, after F2's look at `claude/no-closes-chat`. On that branch, with `claude/engine-withdraw` merged in for `outbox::withdraw`.

**Before:** a "no" stopped every new message. One that waited in the outbox still left, and one that had failed could be sent again by hand.

**Now**, in the same write as the "no" (`crm/src/take_back.rs`):

- A message that waits for that person, number or chat is removed. A failed one loses its text, so `outbox.retry` refuses it, as it does with any message without text. `outbox.retry` itself is not changed: the kernel asks no module.
- Who is closed is asked of the same list as before a message is sent: the second business with the same number or chat too.
- One in the sender's hands at that moment (its lease is two minutes) is left alone. If it fails after all, the notices' job takes it within a minute. In that minute somebody could still send it again by hand.
- While a "no" can't be read, nothing is taken back on a guess. Once it can, the next round does it.
- A draft becomes "rejected", with a line on the deal that it was taken back; a notice's receiver becomes "left out: said no". What was queued counted for the day, and that stays: the day's cap isn't given back.

## Whose messages

| Who queued it | Taken back |
|---|---|
| a drafted message, a notice to clients | yes |
| the conversations page (`channels`) | yes; it shows as "unknown" there, its record is not rewritten |
| a follow-up to a request (`leads`), an approved card for a request, a booking or an offer (`direct::send_sms`) | **no: they keep no id of the message.** It would need a new column in `crm_outreach_direct`, which is a stored shape, so a question for the founder |
| booking's confirmations and reminders, shop, charges | no: they don't ask about a "no" today either. Whether they should is a question for the founder |
| the owner's own notices | never |

## Tried

- `crm/tests/take_back.rs` (four), `channels/tests/reply.rs` (one). Four faults planted, among them "takes back everybody's": each red.
- **One test of `claude/no-closes-chat` says something else now**, in `channels/tests/reply.rs`, `a_reply_to_a_chat_somebody_closed_elsewhere_is_refused`: a reply queued before the "no" was still there after it; now it is taken back.
- Not measured: the time of the write that says "no". It asks for the closed list (about 20 ms with 5,000 and 5,000) only when a message of ours waits or has failed; the job asks the same once a minute.
