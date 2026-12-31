# A "no" closes the Bale chat too

The founder's yes: 31 December 2026, 22:43, in session 5's window. How: F, `docs/answers.md` on `claude/f-answers` 026c0c1d9, part 2. On `claude/crm-no-2`.

**Before:** who said "no" was closed by number everywhere. Their chat was closed only under their own business. Under another business that shares no number with it, the same chat got messages.

**Now a chat is closed exactly as a number is**, in the one place that knows (`said_no.rs`, `known`):

- The chats on the records of a business that said no are closed.
- Another business where one of those chats stands is closed too, as with a shared number: its messages by every way, and calls. One step, no further.
- A second chat of the same person is open until a record says it is theirs. Nobody guesses.
- A chat id kept as a number and one kept as a text are the same chat. A contact without a business closes its own.
- **Only an id that is a positive number is one person's chat** and leads on to another business. Every other id (a group's, which is negative; a name; one nobody can read) closes that chat alone, for all who share it, and nobody else's business. The "no" of the contact still closes its own business and number. A ruling of F and F2, not a word of the founder's.
- **The way back:** a person takes the "no" off the contact and off its business, which keeps it; then the chat is open again everywhere.
- **A contact who said "no" is deleted:** their chat opens as their number does, because no list of closed ones is kept beside the records (the founder, 31 December 2026, in F2's window: "let it open, like the number"). The "no" their business was given stays.
- **The owner's own chat** for notices never closes: those messages don't ask here at all.
- Compared by what is written: Persian and Arabic digits as Latin ones, spaces and signs nobody sees left out, and then as the number the sender reads: `+700`, `0700` and a stored `700.0` are chat 700.
- A contact whose record says its chat twice can't be gone by, so it holds everybody, like the four others on [the page of the unreadable no](crm-unreadable-no.md). The two small indexes have a new name for it (`..._suspect_3`), the old ones are dropped at the start.

**Who sends to a person on Bale: four, all through crm**; no sender outside crm writes to a customer's chat by itself. Looked for by every call of `outbox::enqueue` and every `"bale"` in the source. Each asks about the very chat the message goes to:

| Sender | When the chat is closed |
|---|---|
| `direct::send_bale` (a message from the conversations page) | `do_not_contact` |
| `direct::send_answer` (an answer within 24 hours) | `do_not_contact`, as for a number, also when that person wrote again |
| a drafted message, at its check and at its approval (`outreach.rs`) | `do_not_contact` |
| a notice to clients (`notice.rs`) | the list offers the next open way (another contact's chat, else SMS); one confirmed before is left out, not redirected, as for every change of way |

The others write to the owner (`core/notify.rs`, `server/brief.rs`) or to a public channel (`content`), or by SMS alone (`charges`, booking).

**What the owner sees** are the words that stand there for a closed number: "گفته تماس نگیرید", "this business or contact asked not to be contacted". They fit; nothing was added.

No table, field or stored shape changes.

**Cost:** the question behind each message, alone in SQLite with 5,000 businesses and 5,000 contacts, old and new in turn, 40 rounds: 17.3 -> 19.0 ms. The whole program was not timed.

## Tried

- The server's tests that name crm, on 40498e469: green but for the shared number.
- `crm/tests/closed_chat.rs` (nine tests), `channels/tests/reply.rs` (one, through the command). Five faults planted, one for each sender and one for the second business: each red.
- **A drafted SMS** asks about the very number it goes to now, as the chat is asked. Until then it asked only whether its business is closed, and the number of a business one step from the "no" went through. Tested at the check; the approval asks through the same place.
