# `leads` without SQL: what each query becomes

Job 2, by `accounts`, on `d0d7891c7`. Design only; no code yet.

## Open for F, before code that uses the name

1. **What is lost outside the kernel?** Without `SideTable`, `leads` keeps its
   own `CREATE TABLE`, `INSERT`, `UPDATE` and a `DELETE` in a hook that takes a
   raw connection: a module cannot say in words which rows go with a record.
   Is that enough for a new name?
2. **Is it a name for all modules?** I propose yes (two others below).

## Today's queries

| Where | Query today | Becomes | Kernel has it? |
|---|---|---|---|
| `follow_up::load` | a lead by id | `records().get("lead", id)` | yes |
| `owner.rs` | `COUNT(*), MIN(created_at)` where status is `new` or absent | `count` with `ne` for `contacted`, `won`, `lost`; then `find(…, limit 1)` for the oldest | yes |
| `number_settled` | every other lead whose phone ends like this one, joined to its follow-up | `find("lead", all.phone_ends("phone", tail))`, compare the normal form in Rust as today, then `row(FOLLOW_UP, id)` | **no**, neither |
| `follow_up_row` | one side row | `row(FOLLOW_UP, id)` | **no** |
| `Due`, `Claim` | `INSERT (OR IGNORE)` | `add_row(FOLLOW_UP, id, …)`, false if it is there | **no** |
| `Send` | `UPDATE … SET sent_at` | `set_row(FOLLOW_UP, id, …)` | **no** |
| `forget` (hook) | `DELETE` when the lead goes | nothing: the table says whose rows go with it | **no** |
| `SETUP` | `CREATE TABLE` text | a declaration, below | **no** |
| `on_created` (hook) | takes a connection to read the language and tell the owner | the record says what the owner is told; the kernel reads the language and sends, in the same transaction | **no** |

## The phone match

**Today** SQLite reads every lead and keeps the ones whose phone, spaces and
hyphens taken out, ends with the last ten digits; only those are parsed in
Rust. Reading all of them into Rust would be **new**, and slower at every size
(invented leads, release build, one machine, median of 15):

| Leads | Today | Read all in Rust | Index on a normalised phone |
|---|---|---|---|
| 100 | 0.3 ms | 1.4 ms | 0.2 ms |
| 1,000 | 1.2 ms | 13 ms | 0.2 ms |
| 10,000 | 8 ms | 137 ms | 0.4 ms |
| 100,000 | 72 ms | 1,239 ms | 0.5 ms |

It runs inside a write, with the database's write lock held. **So: not read
all.** One condition on `Find`, `phone_ends(field, digits)`, writes today's
SQL: same rows, same cost, nothing stored. A unique key is wrong here (one
number may send many requests). An index on the normalised phone would be
fastest, but needs a new table or column filled for old rows: a new stored
shape, so not in this job.

## How a module tells the kernel its table

```
const FOLLOW_UP: SideTable = SideTable {
    name: "leads_follow_up",            // starts with the module's id
    key: "lead",                        // TEXT PRIMARY KEY, the unique key
    columns: &[required("asked_at"), optional("sent_at")],   // all TEXT
    goes_with: "lead",                  // erase, delete, retention
};
m.setup(FOLLOW_UP);                     // no new way to register
```

**Index:** `leads` has none beyond the key, so the word has none. It is added
with the first module that needs one, not before.

**Same bytes:** the kernel writes the `CREATE TABLE` text exactly as it stands
today, spaces too, and a test compares `sqlite_master`. No migration, no new
stored shape. Answers of the API do not change.

```
let mut tx = db.write(Self::NAME).await?;
let lead = tx.records().get("lead", id).await?;            // has
if tx.row(&FOLLOW_UP, id).await?.is_none() {               // new
    tx.add_row(&FOLLOW_UP, id, &[("asked_at", now)]).await?;
    tx.audit(ctx, …).await?;                               // has
}
tx.commit().await?;

impl Entity for Lead {                                     // new, default: none
    fn owner_alert(ctx: &Ctx, data: &Value, lang: Lang) -> Option<Alert>;  // long and short text
}
```

## Who else would use `SideTable`

- `shop_claim_noted (claim TEXT PRIMARY KEY)`: add if not there. Fits as is,
  with no record it goes with (`goes_with` is then empty).
- `crm_outreach_followup (id TEXT PRIMARY KEY, reason TEXT NOT NULL)`: fits
  for create, read and write. The statement that fills it from old records in
  `SETUP` stays SQL; this word does not cover it.

`shop_order_move` would need a `remove_row` as well; `leads` needs none, so it
waits for `shop`. Tables with a key of several columns or with numbers
(`appointments_occupancy`, `shop_order_counter`) do not fit.

## What stays

`leads` still hands `tx.conn()` to `at`, `country_in` and the CRM's
`check_sms` and `send_sms`. No type and no SQL of its own, but the connection
passes through it. Closing that means changing those four, two of them in
`crm`. Not in this job unless 5 says so.

## The hardest queries of the five big modules

- **A write: the order guard of `shop`** (`order.rs`, a trigger). A placed
  order's sums and lines never change; `state` and `payment_state` move only
  along listed steps, and only while a named command holds the order. Words on
  records cannot say this. **Answer:** a kernel declaration "frozen after
  create" and "moves only by these steps, by these commands", checked in the
  one write path. Its own job, with `shop`; not built here, and the trigger
  stays until then.
- **A read: `BOOKABLE` in `appointments`** (four types, nested `EXISTS`, `OR`).
  **Answer:** several `find` calls and a loop in Rust. No new word; it runs
  only for the owner's readiness list.

## Budget (estimate)

One SDK name (`SideTable`); methods `row`, `add_row`, `set_row` on `Tx` and
`Read`; `Find::phone_ends` (new since the first budget, about 8 lines outside
the circle); one `Entity::owner_alert`. About 25 kernel lines inside the circle
(`entity`: rows go with their record; the alert in the create) and 80 outside.
Counters that fall: raw queries, SQLite-only lines (3) and storage types in
`leads`.

## Order with the shape stamp

The stamp goes in before the write path here. Its design is on
`claude/shape-stamp-design`; I found no code pushed yet. Both will touch
`entity/mod.rs` (create and update). I write no kernel code until its head is
named to me.
