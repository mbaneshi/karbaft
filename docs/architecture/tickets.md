# Tickets: what it is, and what stands in the way

Design for review; nothing is stored yet. Read on `00f2518e3`.

A ticket is the one place where a person asks a business for something and the business answers: "put this photo there", "change the menu". Module `tickets`, label «تیکت‌ها», off unless built in (cargo feature `tickets`).

## One record

`ticket` (table `tickets_ticket`). One row holds everything, so one erase and one purge remove everything, with no SQL and no cascade.

| Field | What |
|---|---|
| `subject`, `body` | what was asked (1–120, 1–4000 characters) |
| `picture` | one media id, optional |
| `state` | `open`, `answered`, `waiting`, `resolved` |
| `contact` | optional reference to `crm_contact` |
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

- **inbox:** open tickets are waiting items (`ModuleBuilder::waiting`); no list of its own.
- **crm_contact:** a reference; no copy of a name or a phone.
- **media:** the picture is a media id; no file store of its own.
- **work_task:** not used. A module creates records of its own kinds only, so a ticket cannot open a task.
- **channels:** not used. Nothing is sent.

## Retention

730 days. Without a condition the sweep goes by the day of creation and would remove a ticket still open. Keeping open ones needs `RETENTION_WHERE`, which is a line of SQL text. **To decide:** allow that one declared line, or accept the plain rule.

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
- No view part runs a module's command from a screen. The staff screen is `list-detail` over `ticket` and its form; `answer` and `resolve` have no button.
