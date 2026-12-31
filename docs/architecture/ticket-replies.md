# A ticket's replies, as records that go with the ticket

A shape, read by F on 31 December 2026 (`claude/f-answers`, 17:53 UTC). No code
yet: it is built with the ticket, and tickets rest (FD-128).

## The kinds

| Kind | Fields | Says |
|---|---|---|
| `ticket_reply` | `ticket` (`x-ref`), `by` (`staff` or `customer`), `text` | `GOES_WITH = ["ticket"]`, `Customer::WithParent { gives: &["by", "text"] }`, `AUDIT_VALUES = ["by"]`, no `x-agent` |
| `ticket_note` | `ticket` (`x-ref`), `text` | `GOES_WITH = ["ticket"]`; says nothing of a customer |

`ticket_reply` takes the place of the `replies` list on `claude/ticket`, which
never reached `dev`, so no stored data changes. The limit of 100 replies a ticket
moves into the command. The command writes `by`, not the form.

## The customer's export

Each ticket row carries its replies. A child that does not say `WithParent` is
never exported, so an internal note cannot get out by habit.

## What the kernel must hold (F's conditions)

- `WithParent` is a variant of `Customer`, not a second constant. The type names
  exactly one `GOES_WITH` field, and its parent is itself a customer's type;
  otherwise the start is refused.
- `db.caller` does not reach a child without an owner of its own today: such a
  type is open to all. The kernel narrows it itself:
  - a customer reaches only a child whose parent is theirs, and writes only
    under their own parent;
  - a child of a customer's type that does not say `WithParent` gives a customer
    nothing;
  - with nobody named, or for the assistant, both are an error, as the parent is.
- The three `let Some(GoesWith) else return` places in `module_db.rs` and
  `customer_records.rs` become full `match`es, so a new variant cannot pass the
  guard unseen.
- `WithParent` stays out of the list an account's erasure walks (it goes through
  its parent) and passes the same start checks.

## The four tests

1. Another customer, with a reply's id: not there.
2. A reply under another customer's ticket: refused.
3. A note, through every door a customer has: never shown.
4. Nobody named: an error.
