# `leads` without SQL: what each query becomes

Job 2, by `accounts`, on `d0d7891c7`. `Find::phone_ends`, `SideTable` and `RecordHook` are built, on the shape
stamp's branch (`f6808d8ea`). `leads` names no storage type and writes no SQL.

**Size:** 395 kernel lines. 356 were approved first; F (22:53) and 5 then
approved at most 398. 25 lines are in the circle (17,948 → 17,973): the trait's
new `created` and the two calls on the delete path must stand where the trait
and the delete are.

**The count of waiting requests** in `owner.rs` is `13`'s (`bb074af8f`): new,
or without a status; an unknown status is not counted. Mine counted it.

**The old hook** is on its way out: 19 types still write `on_created`, and a
test holds that the number only falls.

## Decided (the founder, about 21:57, on F's reading)

**`SideTable`: yes.** A module creates, reads and writes its own side rows
without SQL and without a connection, in the record's transaction, so only the
kernel knows the table's form. (Going with the record is not new: `on_deleted`
does it today.) Conditions:

- **a) Closed column kinds:** moment, day, id, number, yes/no, a declared word.
  No free text, no personal data: those belong in a record. The bytes stay
  `TEXT`; the kernel checks the value.
- **b) A side write is not an event.** A commit that wrote and logged none is
  still refused; a test holds it.
- **c) The shape is one number in the declaration,** not on the row. A new
  column is optional; a column's meaning never changes. A row goes where its
  record goes. A table without a record says why its rows stay and until when.
- **d) A builder, not an open struct.**

**`Find::phone_ends`: yes.** **`owner_alert` on `Entity`: no.** The hook gets a
handle that knows the site's language and "tell the owner"; the words stay in
`leads`. The new hook stands beside `on_created`; only `leads` uses it first.

"Done" means: no SQL, no storage type, **four calls still take the
connection** (below).

## Today's queries

| Where | Today | Becomes |
|---|---|---|
| `follow_up::load` | a lead by id | `records().get("lead", id)` (there today) |
| `owner.rs` | `COUNT(*), MIN(created_at)`, status `new` or absent | `count` and `find` for `new`, and the rows without a status beside them (there today) |
| `number_settled` | other leads whose phone ends alike, joined to the side row | `find("lead", all.phone_ends("phone", tail))`, compare in Rust as today, `row(…)` |
| `follow_up_row`, `Due`, `Claim`, `Send` | `SELECT`, `INSERT`, `UPDATE` on the side table | `row`, `add_row`, `set_row` |
| `forget` | `DELETE` in a hook | nothing: the table says whose rows go with it |
| `SETUP` | `CREATE TABLE` text | the declaration |
| `on_created` | a connection, for the language and telling the owner | the kernel handle |

```
fn follow_up() -> SideTable {
    SideTable::new("leads_follow_up").shape(1)
        .key("lead", Id)
        .required("asked_at", Moment)
        .optional("sent_at", Moment)
        .goes_with("lead")
}
```

The kernel writes the `CREATE TABLE` text as it stands today, spaces too. No
migration. Unique key: the table's key. Index: `leads` has none.

**The same builder, on paper, for `appointments_occupancy`:**
`.key_of([("calendar_id", Id), ("cell_start", Moment)])`,
`.required("booking_id", Id)`, `.required("kind", Word(&["work", "buffer"]))`,
`.optional("expires_at", Moment)`, `.index(["booking_id"])`,
`.goes_with("booking")` by `booking_id`, not by the key. It needs: several key
columns, an index, a `CHECK` for the word, and "goes with" through a column.
It has no number; `shop_order_counter` does (`Number`). The unique index on
`appointments_booking` is on a record table and is not reached. Built now:
only what `leads` needs.

## Who else would use it

- `crm_outreach_followup_opportunity (id, opportunity)`: two ids. Fits.
- `shop_claim_noted (claim)`: an id, with no record to go with. Fits once it
  says why its rows stay.
- `crm_outreach_followup (id, reason)`: **does not fit (a).** `reason` is the
  draft's free text, kept a second time so an edit cannot unmark an automatic
  follow-up. The text stays in the draft record, where it already is. The side
  row would hold only which of the two marks it is (a declared word); holding
  the words themselves unchanged is a rule on the record ("frozen after
  create", below). That changes a stored shape: its own job.

## The side rows today, and after this change

| Question | Today | After |
|---|---|---|
| In the full backup and restore? | Yes: the backup copies the whole database file | the same |
| In a complete export? | There is none. `karb home export` writes no lead and no side row. The data dashboard's CSV gives one table at a time, this one too | the same |
| Gone with the lead? | Erase and delete: yes, tested. Retention: not tested by me | the same, by the declaration |
| A shape number? | **No** | in the declaration only |
| What tells an older program a row changed form? | **Nothing** | nothing in the database. The rule holds it: only new optional columns, old meanings kept. The kernel must add such a column itself (`CREATE TABLE IF NOT EXISTS` does not) |
| Writes in the audit? | As events on the lead (`lead.followup_due`, `lead.followup_sent`; its deletion). **No event names the side table** | the same |

## The phone match

**Today** SQLite reads every lead and keeps the ones whose phone, spaces and
hyphens taken out, ends with the last ten digits; only those are parsed.
Reading all of them into Rust would be new, and slower (invented leads,
release build, one cloud machine, median of 15):

| Leads | Today | Read all in Rust | Index on a normalised phone |
|---|---|---|---|
| 100 | 0.3 ms | 1.4 ms | 0.2 ms |
| 1,000 | 1.2 ms | 13 ms | 0.2 ms |
| 10,000 | 8 ms | 137 ms | 0.4 ms |
| 100,000 | 72 ms | 1,239 ms | 0.5 ms |

It runs with the write lock held. `phone_ends` writes today's condition: same
rows, same cost, nothing stored. An index would need a new column filled for
old rows: a new stored shape, not in this job.

## What stays

Four functions still take the connection: `at`, `country_in`, and the CRM's
`check_sms` and `send_sms`.

## The hardest queries of the five big modules

- **A write: the order guard of `shop`** (a trigger). A placed order's sums and
  lines never change; `state` and `payment_state` move only along listed steps,
  only while a named command holds the order. Words on records cannot say this.
  **Answer:** a declaration "frozen after create" and "moves only by these
  steps, by these commands", checked in the one write path. Its own job; the
  trigger stays until then.
- **A read: `BOOKABLE` in `appointments`** (four types, nested `EXISTS`).
  **Answer:** several `find` calls and a loop in Rust; no new word.

## Tests written first, against today

- `crates/modules/leads/tests/as_today.rs`: the schema of every `leads_` table
  and index, to the byte; a number answered once is known however it is stored
  (spaces, hyphens, `+98`, `0098`).
- `crates/server/tests/brief_api.rs`: the waiting count leaves out an answered
  request and takes one without a status.
- Already there, in `follow_up.rs`: erase and delete take the side row along;
  the commands' answers.

## Built differently from the sketch above

- Only two column kinds, `Id` and `Moment`: what `leads` needs.
- `shape` must be 1: the kernel cannot add a later column yet, so it refuses
  to pretend.
- `row`, `add_row` and `set_row` reach only a table the module declared at
  boot, never a record table and never a name made at run time.
- The kinds refuse free text. They cannot tell that an `Id` holds a phone
  number: that stays a matter of review.
- `RecordHook` gives the base language and the notice to the owner. Its
  `records()` is not built: no hook needs it yet.
- Only the creation hook has the new form (`Entity::created`).
- A type that writes both `on_created` and `created` is **not refused at start**:
  the running program has no mark of whether a type replaced a trait's default
  method. A test reads the modules' source instead. Today both would run, old first.

## Budget: what it came to

| | Approved | Measured |
|---|---|---|
| SDK names | 3 | 3 (`SideTable`, `Column`, `RecordHook`): 103 → 106 |
| Kernel lines in the circle | ~25 | 25 (17,948 → 17,973) |
| Kernel lines in all | 398 | 395 (about 270 are `side_table.rs`) |

In the modules, against dev `697f955c2`: raw queries 370 → 363, SQLite-only
lines 493 → 491, storage types 302 → 292.
