# A shape stamp on every record, and why each booking came: design, for approval

Nothing here is built. Lines are on `dev` 4d456c5bd. **M** measured, **J** judgement, **U** unknown.

**In short:** the cause goes on the log line that says a record was created, and it can ship first. The stamp stands beside the record, and the database drops it on any write to the record's data, so an older program cannot leave a wrong one. No new column, no migration.

```
                 record            record_shape                     log, "created" line
before           data A, v3        (no row) = 0                     cause: –
after            data B, v4        1                                cause: from:notice/<id>
old program      data B', v4 or 5  (row dropped by the database)    unchanged
writes it                          = 0
```

## 1. The cause (ships first)

**Where:** the `cause` of the record's "created" line in the event log. The column exists, is inside the hash chain, the data browser shows it (`crates/daftar/src/catalogue.rs:101`), and the log refuses update and delete (`crates/core/migrations/0003_event_log.sql:22-25`). **M**

**Why it needs no reading version:** v0.18.35 writes and keeps the column, and each place in it that reads a cause looks for its own exact values or prefixes; a `from:` value matches none. **M** (read, every reader)

**What:** a closed word, and for a message of ours its id. No free text.

| Value | Means |
|---|---|
| `from:notice/<id>` | the owner's notice to clients (`crm_notice`) |
| `from:post/<id>` | a post published on a channel (`content_publication`) |
| `from:message`, `from:search`, `from:social`, `from:site`, `from:unknown` | the word alone |

The id is of a thing **sent to many**, never of one person's copy (not a recipient row, not an offer link). It is put in a link only if it has the shape of a generated id (a notice's key is text the screen sends, `crm/src/notice.rs:379`) and the message has at least two recipients. A link that names anything else counts as `from:unknown`. There is no "link" record today; one for messages sent outside the system would be a later `from:link/<id>`.

**After erasure:** an erased booking leaves its log line: record id, time, `from:notice/<id>`; no name, number or text. An erased message leaves an id that points at nothing: counts by message still add up, its text and date are gone. **J**

**How it travels:** link `…/page?from=notice.<id>` → the booking steps already read the page's query (`server/src/booking.rs:210`) and carry it on their links; `from` is carried with it → a hidden field on the form → the hold handler checks it against the list and puts it in the visitor's context instead of no cause (`booking.rs:302`, used at `:852`) → `appointment.hold` → the record is created (`appointments/src/hold.rs:445`) with that cause. No cookie: a visitor who wanders off the booking page first counts as unknown. **J** For shop orders the word must survive the cart's pages: not designed. **U** A tagged link lengthens an SMS; a short form of the id is not designed. **U**

"Web, staff or agent" (`hold.rs:414`) stays: it is who made the booking. Commands that already have a cause (`changeset:…`, `api:…`) keep it. No `from:` at all means "older than this". No referrer is read.

## 2. The stamp

**Comparing versions does not work:** v0.18.35 changes record data without moving `version` (`modules/shop/src/order.rs:963`, `crm/src/offer.rs:153`, `charges/src/records.rs:302`). **M**

**Instead:** a table `record_shape(kind, id, shape)` and two triggers per record table (after any update of `data`; after delete), made at start where the table is made (`core/src/entity/mod.rs:660`). Not a migration. The new program stamps as the last step of its own write; its own in-place writes must stamp again, by one kernel method. A missed one reads 0, never a wrong number. Tried in plain SQLite, not against the old program: every update of `data` and the delete dropped the stamp. **M** v0.18.35 names its columns and lists an unknown table as read only and masked. **J** The proof is the way there and back.

**Old rows:** no row, read as 0, "not known". No backfill.

**Another database:** the rule to keep is "a write to record data that does not stamp leaves no stamp". Each store meets it with its own triggers, or in its one write function once no module writes record data itself; one test states it for every store. **J**

## 3. Export and restore

- **The site's own export** carries neither stamps nor causes, and no bookings or orders at all (`server/src/home.rs:181`); records loaded from it are written anew and stamped then. **M** / **J**
- **A backup** is the whole database (`core/src/backup.rs:39`): stamps, triggers and log come back as they were. **J**
- **The copy made before an upgrade** has no `record_shape` and no `from:`: the new program makes the table, every record reads 0.

## 4. Outside a record

Settings, waiting approvals (`proposal.input`, `changeset.ops`, `engine_approval`), saved page versions and module side tables: **later**. Jobs and outbox: **never** (short-lived; finished text). Blocks: covered by their page's stamp. Event log: **never**: it cannot be rewritten; it keeps mostly names of changed fields, and after a rename old lines say the old name for good.

## 5. Versions, budget, limits

**N:** causes are written; the stamp table and triggers are made; the stamp is read. **N+1:** stamps are written. An old program drops a stamp instead of keeping it, on purpose: a kept one could lie.

**Budget:** no new `core::sdk` name; ways to register stay 17; one new method (stamp again) and a shape number on the record type; about 130 kernel lines, roughly 60 of them outside the circle. SQL in the kernel only. **J**

**Not:** a stamp inside `data`; a migration; backfill; rewriting the log; free text as a cause.
**Least sure:** 0 covers both "old" and "touched by an old program", which may still hold new keys, so the converter (job 3) must tell the shape from the content. **J** The extra writes on the booking path are not measured. **U**

## For the founder

| Choice | Recommended | What follows |
|---|---|---|
| Which causes | the words above, with the id for notices and posts | what is not stored from the first day can never be split later |
| Versions | causes in N, stamp writing in N+1 | causes are collected one version sooner, and the stamp still follows read-before-write |
| Old records | no number | nothing stored is rewritten, and 0 honestly means "not known" |
