# A shape stamp on every record: design, for approval

Nothing here is built. Lines are on `dev` 4d456c5bd. **M** measured, **J** judgement, **U** unknown.

**In short:** the stamp stands beside the record, not in it. The database drops it on any write to the record's data, so an older program cannot leave a wrong one behind. The cause goes on the log line that says the record was created. No new column, no migration.

```
                 record (shop_shop_order)        record_shape                log, "created" line
before stamps    data A · version 3              (no row)          = 0       cause: –
after            data B · version 4              order, id → 1     = 1       cause: from:search
after way back,  data B' · version 4 or 5        (row dropped      = 0       cause: from:search
old program      (old program wrote)              by the database)           (unchanged)
```

## 1. Staying true after a way back

Comparing the row's `version` with a version kept beside the stamp is **not enough**. v0.18.35 changes a record's data without moving `version`: the order on a payment claim (`crates/modules/shop/src/order.rs:963`), an offer reply (`crm/src/offer.rs:139`), a demo's check result (`fleet/src/demo.rs:290`). **M** (read in the v0.18.35 source)

Instead, two triggers on each record table: after any update of `data`, and after a delete, delete that record's stamp. The new program writes the stamp as the last step of its own write. Tried on SQLite 3.55: an update with a new version, one that keeps the version, one with the same bytes, and a delete each dropped the stamp; an untouched row and an update of `version` alone kept it. **M**

The new program's own in-place writes (the three above, `order.rs:435`, `charges/src/records.rs:302`) drop it too. Each must stamp again, by one kernel method. A missed one reads as 0, never as a wrong number. **J**

## 2. What adds it

A table `record_shape(kind, id, shape)` and the triggers, made at start where each record table is made (`crates/core/src/entity/mod.rs:660`). Not a migration: rule 4 of `STORED_SHAPES.md` stays untouched and the names list sees no new file. **M** (`crates/server/tests/names_list.rs` compares migration files)

v0.18.35 on such a database: its inserts and reads name their columns in tables it knows, so insert, read and export are as before; no check that refuses an unknown table was found; its delete and its erase fire the delete trigger. Its data browser lists the new table as read only and masked. **J** — the proof is the way there and back in "done".

## 3. Old rows

**0, "before stamps": no row, no backfill.** It means "shape not known": written before stamps, or by a program that does not stamp. Everything reads it as today. A number for old rows would be a guess. **J** The first stamped shape of each type is 1; its owner raises it when the shape changes.

## 4. Shapes outside a record

| What | When | Why |
|---|---|---|
| Records, pages among them | now | every write passes one place |
| Blocks inside a page | never a number of their own | named by `type` and `variant`; the page's stamp covers the document |
| Saved page versions (`document_version`) | later | restoring one is a normal write, checked and stamped then |
| Settings | later | one row per group, with its own version |
| Waiting for approval (`proposal.input`, `changeset.ops`, `engine_approval`) | later | replayed through commands, which check them; they expire or are decided |
| Jobs | never | short-lived |
| Outbox | never | finished text |
| Event log | **never** | hash-chained; update and delete are refused by triggers (`migrations/0003_event_log.sql:22-25`). It keeps mostly the names of changed fields. An old line cannot be converted: after a field is renamed, old lines say the old name for good |
| Module side tables (plain SQL) | later | when a module's data becomes records (job 2 onward) |

## 5. The cause of a new booking or order

**The `cause` of the record's "created" line in the event log.** The column exists, v0.18.35 writes and reads it, it is inside the hash chain, the data browser shows it (`crates/daftar/src/catalogue.rs:101`), and erasing a record leaves the log. **M** A booking is created at `appointments/src/hold.rs:445` and its "web, staff, agent" (`hold.rs:414`) stays what it is: who made it, not why.

Values, a closed list, no free text, so no personal data: `from:unknown`, `from:site`, `from:search`, `from:social`, `from:message`. **The list is the founder's to choose.** It comes from a link to the site that carries one of these words; anything else is `from:unknown`. No referrer is read. Where a command already has a cause (`changeset:…`, `api:…`) it stays, and the demand counts as unknown. No `from:` at all means "older than this". Carrying the word through the booking form's steps is not designed yet. **U**

## 6. Which version reads, which writes

- **N:** makes the table and triggers, reads the stamp (absent = 0), reads `from:`. Writes neither.
- **N+1:** writes both.

The old program does not *keep* a stamp: it drops it, by design. That is weaker than rule 3's "keeps it when the row is saved again", and it is the point: a kept stamp could lie. Safety alone would allow one version; two follows the rule. **J**

## 7. Kernel budget

| | |
|---|---|
| New names modules see (`core::sdk`) | 0; ways to register stay 17 |
| New methods | one, to stamp again after an in-place write |
| New, on the record type | a shape number, default 1 |
| Lines | about 120: ~60 in a new file that imports nothing from the kernel (outside the circle), ~40 in `entity/mod.rs` (probably inside it), ~20 for the list of causes. **J** |
| SQL | in the kernel only; no module's SQL counter moves |

## 8. What I would not do, and what I am least sure of

Not: put the stamp inside `data` (a new stored key, and it goes stale); add a migration; backfill old rows; rewrite the log; stamp settings, jobs or outbox now; take free text as a cause.

**Least sure:** whether 0 is enough for the converter (job 3). After a way back, a new-shaped record that the old program touched is also 0, and may still hold new keys. So the converter must never take 0 to mean "oldest"; it has to tell from the content. **J** The cost of the extra delete and insert on the booking path is not measured. **U**
