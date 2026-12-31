# Tickets: what it is, and what stands in the way

The staff side is built on this branch; nothing of it is in `dev`. Read on `00f2518e3`.

A ticket is the one place where a person asks a business for something and the business answers: "put this photo there", "change the menu". Module `tickets`, label «تیکت‌ها», off unless built in (cargo feature `tickets`).

## One record

`ticket` (table `tickets_ticket`). One row, so one erase and one purge remove it, with no SQL.

| Field | What |
|---|---|
| `subject`, `body` | what was asked (1–120, 1–4000 characters) |
| `picture` | one media id, optional |
| `status` | `open`, `answered`, `asked`, `resolved` |
| `assignee` | a name as typed, as `work_task` has it |
| `replies` | list of `{at, by: staff or customer, text}`, at most 100 |
| `subject_id` | the signed-in customer (`end_user.id`), optional and hidden; nothing fills it yet. Without it "my tickets" would change the stored shape later, and deleting an account must find them |

Staff notes are not in this slice (below).

## Its life

```
open ──answer──▶ answered            (we replied)
     ──ask─────▶ asked               (we need something from the customer)
answered, asked ──customer replies──▶ open
any ──resolve──▶ resolved ──reopen──▶ open
```

"Reopened" is the event, not a fifth state.

## Who may do what

| Who | May |
|---|---|
| `ticket:read` | see all tickets |
| `tickets:answer` (staff) | answer, ask, resolve, reopen |
| `ticket:write` (the owner only) | open a ticket, change the whole record, delete it: what the customer wrote too |
| Owner | also erase |
| Assistant | propose; a person approves |
| Customer | open, see and answer their own, reopen. **Not buildable today, see below** |

Commands: `tickets.answer|ask|resolve|reopen`, each with the version the person saw (refused with `entity.conflict` when the ticket has moved on), and the generated `ticket.create|update|delete|erase`. The log keeps the status only, never text or a name.

## Inner notes: a record of their own, after the kernel can tie it

A note inside the ticket is hidden only by the habit of not naming it: a new page, an export or an assistant that reads the whole record would let it out. So `ticket_note`, with its own right `ticket_note:read`. It is not built: nothing says "this record goes with that one", so erasing a ticket would leave its notes, with their personal data.

**Proposal, about 30 kernel lines (at most 35):** `Entity::GOES_WITH: Option<&str>`, the name of the record's own `x-ref` field (about 5 lines with its place in the definition); the reference check passes over such a reference (about 3); and `delete`, `erase` and the purge delete those rows in the same transaction, each with its own "deleted" line in the log (one function, about 20). At the start: such a record has no hook, side table, saved versions or own children, so the parent's definition is enough to remove it.

The list and the form show these as «منتظر ما», «پاسخ دادیم», «منتظر مشتری», «حل شد»: whose turn it is. The field is read-only on the form.

## What it uses instead of repeating

- **owner's brief:** counts the open tickets (`ModuleBuilder::waiting`). Not the inbox: a ticket has nothing to approve.
- **crm_contact:** not used yet. A reference to another module's record makes the module depend on it, and the guard allows no such edge without an entry (`architecture`, f22). A ticket therefore has no link to a contact today.
- **media:** the picture is a media id; no file store of its own.
- **work_task:** not used. A module creates records of its own kinds only, so a ticket cannot open a task.
- **channels:** not used. Nothing is sent.

## Retention

730 days **from the last change**, open or not. Today the kernel counts only from the day of creation, so as built a ticket goes 730 days after it was opened.

**Proposal, at most 10 kernel lines:** `Entity::RETENTION_FROM_CHANGE: bool = false` (about 3), its place in the definition (about 3), and the sweep's column, `updated_at` instead of `created_at` (about 3). No SQL in the module; other records as now.

## A customer's own tickets

`GET /v1/tickets/mine` and `GET /v1/tickets/mine/{id}`, for a signed-in
customer (`Who::Member`, `address-member.md`). A customer is told the subject,
text, status, replies and times; not who on the staff has it. Another
customer's ticket, or one typed for a caller, is "not there". The list holds
the 100 changed last.

`POST /v1/tickets/mine` writes a ticket and `POST /v1/tickets/mine/{id}`
answers on one: 10 new tickets a day and 30 answers an hour for one customer;
what is refused does not count. The commands behind them name a customer, so
only a visitor's request may run them (a test holds this for every command).

When an account goes, see `tickets-account-deletion.md`: the module's own way
has a gap, and F has said it belongs in the kernel. No customer's ticket on a
real site before that is in.

No page yet. `tickets-pictures/customer/` is a **sketch** over the real
addresses on a throwaway site with made-up data, marked «طرح» in the corner:
list, conversation, writing, sent, the staff's side and «resolved» with its
undo; phone and desktop, light and dark. To the customer these are always
«messages», never tickets. The sentence after sending about when to expect an
answer is the site owner's, empty by default: only drawn, nothing stores it. The photo is a marked empty place: nothing takes one.

## What is missing for the customer side

A customer who is not on the site does not learn that there is an answer. SMS
costs money, so whether to send one is the owner's choice; none is sent.

A customer cannot hand a module a picture, and the module has no page of its
own on the site. The staff's read of one record carries no creation time.

## The second use: our customers write to us

The ticket starts in their dashboard and must appear on karbaft.ir, through the control room's API. Missing: a way for a module to hand a record to another site; an identity for the sending site that karbaft.ir checks; an intake there that takes the same ticket twice and keeps one; and the way back for the answer. None of it is designed here.

## Also found

- `new-karb.md` names record types without the module's prefix; several modules add it, which doubles it in the table's name. This design follows the guide.
- A built module is switched on until someone switches it off; a manifest cannot say "off at first".
- No view part runs a module's command from a screen.

## What staff can't do yet

The list and the form come from the record itself; no page was written. So:

- no button for answer, ask, resolve or reopen: these run through the API (`POST /v1/commands/tickets.answer`) or a person approves the assistant's proposal. The button is a document running a command (#1493); `tickets.resolve` is its first sample;
- the form edits the record as it is, for the owner only: a reply added there gets no time and no author by itself, and an earlier one can be changed;
- staff can't open a ticket (that is `ticket:write`) or write an inner note;
- no contact is linked to a ticket.
- the screen is the record's own list: no one-sentence purpose with one main button chosen by us, no counts and tabs by whose turn it is ("open" is ours; "answered" and "waiting" are theirs), no "last answer" column, not "the longest waiting for us first", no words of our own when the list is empty, and no reason and way out beside an action that cannot be done.

## The pictures, on made-up data

`tickets-pictures/`: the list (`list-wide`, `list-phone`), the list the brief links to (`waiting-wide`), one ticket's form with its status first (`form-wide`, `form-phone`) and its replies (`replies-wide`, `replies-phone`), as the record's own list and form draw them. A reply's time is in the site's calendar. A reply is still a set of locked fields, not a conversation. In the list the title stands first and the status second: the columns' order is the list's.

## Words a screen still lacks (for `cell-design`)

- **A conversation:** a view part that draws a record's list of `{at, by, text}` as turns. The one conversation part is the assistant's own and is not a view type.
- **The longest waiting first:** a list ordered by a field of the record, waiting ones first. It sorts by last change only, and a ticket keeps no "waiting since".
- **Tabs by status:** the list filters by a `?status=` link, with no control on the page to choose one.
- **Counts of each state above the list:** no read counts a type by a field's value, and the record list has no place for blocks over it.

## What a new module touches outside its folder

| Why | Files |
|---|---|
| Wiring (4) | `Cargo.lock`, `modules/all/Cargo.toml`, `modules/all/src/lib.rs`, `server/Cargo.toml` |
| Names (4) | `routes/tickets/names/en.json`, `pt.json`, `server/tests/names.txt`, `names_list.rs` |
| Texts (3) | `routes/tickets/texts.ts`, `en/texts.ts`, `pt/texts.ts` |
| Tests that list every module, record or command (4) | `h0_safety.rs`, `home_export.rs`, `kernel_invariants.rs`, `pack_demo.rs` |
| Its own test in the server (1) | `server/tests/tickets.rs` |

16 files, plus this page and four pictures. Measured before on v0.18.40: 18.

**Red until tickets joins:** CI does not build the `tickets` feature, so run `scripts/ci-test -p karb-server --features tickets`. `names_list` compares the ticket's names only in a build with it; its stored-shapes half fails there until the join writes the new shapes' lines.

## The waiting queue

`ModuleBuilder::waiting` carries, for tickets, how many are open (our turn), the day the oldest of them was opened, and one tap to the list filtered to them (`?status=open`).
Missing: who waits, since when it has been our turn (not since it was opened), and a tap to the one ticket: it is a count per module, not one line per waiting person.
