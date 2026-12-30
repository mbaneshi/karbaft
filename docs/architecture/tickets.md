# Tickets: what it is, and what stands in the way

The staff side is built on this branch; nothing of it is in `dev`. Read on `00f2518e3`.

A ticket is the one place where a person asks a business for something and the business answers: "put this photo there", "change the menu". Module `tickets`, label «تیکت‌ها», off unless built in (cargo feature `tickets`).

## One record

`ticket` (table `tickets_ticket`). One row holds everything, so one erase and one purge remove everything, with no SQL and no cascade.

| Field | What |
|---|---|
| `subject`, `body` | what was asked (1–120, 1–4000 characters) |
| `picture` | one media id, optional |
| `state` | `open`, `answered`, `waiting`, `resolved` |
| `assignee` | a name as typed, as `work_task` has it |
| `replies` | list of `{at, by: staff or customer, text}`, at most 100 |
| `notes` | list of `{at, text}`, staff only; what a customer is shown is built by naming fields, and this one is never named |

## Its life

```
open ──answer──▶ answered            (we replied)
     ──ask─────▶ waiting             (we need something from them)
answered, waiting ──customer replies──▶ open
any ──resolve──▶ resolved ──reopen──▶ open
```

"Reopened" is the event, not a fifth state.

## Who may do what

| Who | May |
|---|---|
| Staff with `ticket:read` | see all tickets, notes included |
| Staff with `ticket:write` | open, answer, ask, note, resolve, reopen |
| Owner | also erase |
| Assistant | propose; a person approves |
| Customer | open, see and answer their own, reopen. **Not buildable today, see below** |

Commands: `tickets.answer` (with `waiting: true` to ask), `tickets.note`, `tickets.resolve`, `tickets.reopen`, and the generated `ticket.create|update|delete|erase`. The log keeps the state only, never text or a name.

## What it uses instead of repeating

- **owner's brief:** counts the open tickets (`ModuleBuilder::waiting`). Not the inbox: a ticket has nothing to approve.
- **crm_contact:** not used yet. A reference to another module's record makes the module depend on it, and the guard allows no such edge without an entry (`architecture`, f22). A ticket therefore names no person today.
- **media:** the picture is a media id; no file store of its own.
- **work_task:** not used. A module creates records of its own kinds only, so a ticket cannot open a task.
- **channels:** not used. Nothing is sent.

## Retention

730 days from the day of creation, so a ticket still open goes too. Counting from the last change, or keeping open ones, cannot be said without a line of SQL text (`RETENTION_WHERE`), which is not used.

## What is missing for the customer side (slice 1 stops here)

On the code as it is, a module cannot serve a signed-in customer of a site:

1. An address is for a person of the dashboard or an anonymous visitor (`Who`, `core/src/address.rs`). The signed-in customer is known to the server only (`Subject`, `server/src/end_users.rs`).
2. An address answers GET only. The one POST a module gets is a public page's intake: anonymous, form-encoded, no file.
3. No visitor or customer can hand a module a picture.

So the customer side needs, in the kernel and the server: a third `Who` that gives the module the subject's id and nothing else; a POST for an address; and one upload bound to that subject. It is not worked around here.

## The second use: our customers write to us

The ticket starts in their dashboard and must appear on karbaft.ir, through the control room's API. Missing: a way for a module to hand a record to another site; an identity for the sending site that karbaft.ir checks; an intake there that takes the same ticket twice and keeps one; and the way back for the answer. None of it is designed here.

## Also found

- `new-karb.md` names record types without the module's prefix; several modules add it, which doubles it in the table's name. This design follows the guide.
- A built module is switched on until someone switches it off; a manifest cannot say "off at first".
- No view part runs a module's command from a screen.

## What staff can't do yet

The list and the form come from the record itself; no page was written. So:

- no button for answer, note, resolve or reopen: these run through the API (`POST /v1/commands/tickets.answer`) or a person approves the assistant's proposal;
- the form edits the record as it is: a reply or a note added there gets no time and no author by itself, and an earlier reply can be changed;
- no person is linked to a ticket.
- the screen is the record's own list: no one-sentence purpose with one main button chosen by us, no counts and tabs by whose turn it is ("open" is ours; "answered" and "waiting" are theirs), no "last answer" column, not "the longest waiting for us first", no words of our own when the list is empty, and no reason and way out beside an action that cannot be done.

## The waiting queue

`ModuleBuilder::waiting` carries, for tickets, how many are open (our turn), the day the oldest of them was opened, and one tap to the list filtered to them.
Missing: who waits, since when it has been our turn (not since it was opened), and a tap to the one ticket: it is a count per module, not one line per waiting person.
