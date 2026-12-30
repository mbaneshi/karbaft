# A shape stamp on every record, and why each record came: design, for approval

Nothing here is built. Lines are on `dev` 4d456c5bd. **M** measured, **J** judgement, **U** unknown.

**The line for `KERNEL.md`:** the shape stamp never lies, not even after an older program has written; and a cause is always a closed word that names no person.

```
                 record            record_shape                   log, "created" line
before           data A, v3        (no row) = 0                   cause: –
after            data B, v4        1                              cause: from:message
old program      data B', v4 or 5  (row dropped by the database)  unchanged
writes it                          = 0
```

## 1. The cause (ships first: booking and lead in N)

**What v0.18.52 does.** A cause is `from:` and one of five words: `unknown`, `site`, `search`, `social`, `message`. Never an id. Anything else a link or a form carries, `post.<id>` and `notice.<id>` included, is stored as `from:unknown`. Only two senders say a cause: the leads' own intake (`lead`) and the booking's hold. Orders, payment claims, purchase requests and offer replies say none.

**Where it stands:** the `cause` column of the event log, inside the hash chain, shown by the data browser; update and delete are refused. It stands on the record's "created" line. A booking's hold writes more lines as the same visitor, and they carry the same word:

- the booking's "updated" line, when the service needs no code and the hold books at once;
- the `job_once.scheduled` line of the booking's own hold-expiry job;
- the "updated" line of an earlier held booking of the same mobile, which the new hold expires, and the cancelling of that booking's job. There the word is the later visit's, not that booking's.

The count reads only "created" lines, so these do not change a number.

**One list, for booking, order and lead together.** A new word is only ever added; the meaning of an existing word never changes.

**Ids are not built.** A design of this document wrote the id of a notice or post sent to at least ten. v0.18.52 does not: nothing can yet tell that an id in a link was sent to many and not made by hand to mark one person, and the log cannot be rewritten. It comes back only when the kernel checks that itself, from a new row it writes after counting; that is new stored data and needs the founder first.

**One kernel function judges**, not a module or the server: what may enter a log that cannot be erased is one of the closed words.

**The way to count:** the kernel gives one read: the number of "created" lines by record type and cause.

**How it travels:** `…/page?from=search` → the site's own links on that page carry `from` on → the form holds it in a hidden field → the handler asks the kernel function and sets the visitor's cause: bookings (`server/src/booking.rs`, created in `appointments/src/hold.rs`), leads (the visitor's intake, `server/src/action.rs`, by a list that names `lead`). Shop orders: same list; carrying through the cart is N+1 work, not designed. **U** A tagged link lengthens an SMS. **U** A page larger than 4 MiB, or of unknown size, is sent as it is, without the word.

**No cookie, and not `visit_session`.** Its key is made from the address and browser (`server/src/bazdid/mod.rs:13-17`): people behind one shared address with the same phone would get each other's word, visitors who ask not to be tracked have no session, and it would tie a visit to a named record. **J** **This share is lost:** a later visit, another device, a typed address, or a link that did not carry the word counts as unknown. How large it is: **U**

"Web, staff or agent" (`hold.rs:414`) stays: who made it, not why. A command that has a cause (`changeset:…`, `api:…`) keeps it. After erasure the log keeps record id, time and cause: no name, number or text.

## 2. The stamp

Comparing versions does not work: v0.18.35 changes record data without moving `version` (`modules/shop/src/order.rs:963`, `crm/src/offer.rs:153`). **M**

**Instead:** `record_shape(kind, id, shape)` and **three triggers** per record table, made at start where the table is made (`core/src/entity/mod.rs:660`), no migration: after insert; after update of `data` **or `id`** (drops the old and the new id); after delete. Tried in SQLite 3.55: update, upsert, `INSERT OR REPLACE`, delete and `UPDATE OR REPLACE` onto a stamped id all leave no stale stamp; two triggers would not. **M** A test holds the cases. The program stamps as the last step of its own write; its in-place writes stamp again by one method. A missed one reads 0, never a wrong number. v0.18.35 on such a database is not tried yet. **U**

Two rules for whoever changes this later. A trigger's text never changes under one name: the names carry a number, a changed body takes the next one and drops the old name. `DROP TABLE` runs no delete trigger, and a rename takes the triggers along: whoever drops, rebuilds or renames a record table (a converter, for one) deletes its kind's stamps in the same transaction and makes the triggers again. Nothing in v0.18.35 or in N does either to a record table.

Old rows: no row = 0, "not known". No backfill. Another database keeps the same rule (a data write that does not stamp leaves no stamp) by its own triggers or in its one write function.

## 3. Export, restore, and what stays outside

The site's own export has no bookings, orders or leads, and no stamps or causes (`server/src/home.rs:181`). **M** A backup is the whole database: all of it comes back. The copy made before an upgrade reads every record as 0.
Settings, waiting approvals, saved page versions, module side tables: later. Jobs, outbox: never. Event log: never; it cannot be rewritten, and after a rename old lines keep the old name.

## 4. Versions and budget

**N:** causes written for bookings and leads, the count; the stamp table and triggers, the stamp read. **N+1:** stamps written; orders' cause. An old program drops a stamp instead of keeping it, on purpose.

**Budget:** no new `core::sdk` name, ways to register stay 17, two methods (stamp again; word for a link). About **170 kernel lines: about 100 outside the circle** (two new files that import nothing from the kernel: stamp, cause), **about 70 probably inside** (`entity`, the event log's count). **J**

**Least sure:** 0 covers both "old" and "touched by an old program", which may hold new keys, so the converter must tell the shape from the content. **J** The extra writes on the booking path are not measured. **U**

## For the founder

| Choice | Recommended | What follows |
|---|---|---|
| Which causes | five closed words, no id (v0.18.52) | what is not stored from the first day can never be split later |
| Versions | causes in N, stamp writing in N+1 | causes are collected one version sooner |
| Old records | no number | nothing stored is rewritten, and 0 honestly means "not known" |
