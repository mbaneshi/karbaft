# Stage 12: export, import and erase, across everything derived. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H12 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #323 (data in and out), #498 (copies left after an erase) · **ADR:** 0017 (every site is exportable), which this stage builds and amends · **Box:** 1 (kernel and server) for the code, 3 (customer space) for the data.

**Goal:** Three things a business can always do with its data, each reaching every copy the system made along the way: take all of it out, bring it into a fresh site, and remove one person from it completely.

**For a business owner:** one button, «دریافت همهٔ داده‌ها», gives a file with everything the business owns, in an open format, that a fresh Karbaft site can be made from. On a customer's page, «دریافت اطلاعات این مشتری» gives what the business holds about that person, and «حذف همهٔ اطلاعات این مشتری» removes it everywhere: the record, the notes, the drafts written about them, what the assistant read and remembered from their files. Before removing, the screen shows what will go; afterwards it gives a receipt.

**Why now, and why one stage.** The stages before this one each add a store that holds something made from a record: versions of a page (stage 7), an envelope and what was read from a file (stages 8 and 9), a skill's outcome counts (stage 10), a fact and a conversation summary (stage 11), a vector (stage 9), a grant's use rows (plan K). Each of those plans states what it stores about a person and how that is erased. This stage turns those statements into one mechanism and one test, so that the next new store cannot be forgotten.

**Architecture:** One new kernel seam, the **derived-data register**. Every store that holds a copy of, or something made from, a record declares itself: which record types it derives from, how to find its rows by a source record's id, how to erase them inside the caller's transaction, and whether and how it is exported. Record erase (`<type>.erase` and the retention purge) calls the register after the row is removed, in the same transaction. A store whose rows do not name the record they came from (a queued message, a proposal, a changeset, a run's stored step, a job's input) gains a **source link**: the record's type and id, written when the row is made, so the row can be found again. A person is found through a **subject index**: every record type that has a field of the kernel's phone type, plus the end-user account, is searched by the normalised number; records can also be chosen by hand from their own pages, for a person known only by a name or a messenger id. Export is a walk over record types and the register that writes a documented archive. Import reads that archive into an empty site through the same doors a person would use (the pack path for the definition, the record store for records, the storage door for files), and rebuilds what can be rebuilt. A test fails the build when a table exists that is neither a record's own table, nor claimed in the register, nor on a short reviewed list of tables that hold nothing about a person.

**Tech stack:** Rust (`crates/core`, `crates/server`, the modules), SvelteKit dashboard. The archive is a ZIP of JSON Lines and files; no new service.

**Sources:** ADR 0017 and its amendment (FD-1, FD-8); #323; #498; the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 12; the erasure statements of stages 7 to 11 and plan K; `CLAUDE.md` ("lead and customer data is personal data: retention rule, audit on export, redaction before any AI call"; "manifests seed, the dashboard owns").

**Needs first:** the stages whose stores it covers. It can be built in two steps: the register, record erase and the test as soon as stage 8 has merged (Tasks 1 to 3), and export and import after stage 11 (Tasks 4 to 7). A store that arrives later only adds its own declaration.

## What "derived" covers

The register's first entries, and what each does at an erase and at an export. "Rebuilt" means it is not in the archive because import makes it again.

| Store | Made from | At erase of the source | In a site export |
|---|---|---|---|
| Search entries (knowledge, memory and other full-text side tables) | a record's text | deleted | rebuilt |
| Document versions and pins (ADR 0043) | a page, the theme, a skill | deleted with the document | kept ones and the newest 20 |
| Proposals and changesets, found by their source link | a proposed change | the stored input, summary and result are blanked in the erase's transaction; the decision and its ids stay | not exported |
| Outbox rows, found by their source link | a message to a person | a message not yet sent is cancelled (a new `cancelled` state); the recipient and body are blanked (#498, point 2) | not exported |
| CRM drafts and activities about a lead | a lead, a contact | deleted, in the order that lets the lead go (#498, point 3) | exported with the lead |
| Conversations and their summaries | an owner's chat | follow their own retention; an erased customer's name inside them is covered by decision X12-4 | exported only if X12-7 says so |
| Engine runs and steps, and run-once job rows, found by their source link | a run or job that was given the record | the stored input and result are blanked; ids, tools and times stay | not exported |
| Sign-in codes and sessions; appointment hold codes | an end user's phone | deleted with the account or the record | not exported |
| The record store's own revisions and audit detail | a record's earlier values | deleted with the record | not exported |
| Translations of a record | a record's text | deleted with the record | exported with the record |
| Payments, purchases and the wallet's ledger | a payment | kept, as decision X12-13 says, and named on the receipt | exported |
| Visit sessions and analytics | a visit | hold no phone or name; follow their own retention | not exported |
| The owner's bot links and bot turns | the owner's own chat | the owner's side, not a customer's; follow their own retention | not exported |
| Envelopes, artifacts (stages 8, 9) | a file | the envelope is tombstoned, artifacts deleted, bytes and variants deleted | the file, its labels and origin, and accepted artifacts |
| Vectors (stage 9) | a knowledge chunk | deleted | rebuilt |
| Memory facts (stage 11) | the owner's words | not about a customer by rule; a fact is erased by the owner | exported |
| Goals and their daily numbers; skill outcome counts; grant use rows | counts | hold no person; grant use rows that carry a hashed record id are deleted | goals exported; counts not |
| Image variants, share links | a stored file | deleted | variants rebuilt; links not exported |
| Telemetry of model calls | a call | holds no content; kept | not exported |
| The event log | every write | holds names, ids, labels and, per record type, the values of the fields that type lists as safe to audit; a test added here fails if a field of a personal type is on such a list; kept (decision X12-3) | exported as a separate audit file, never imported |
| Backups | the whole database | cannot be changed; an erased person leaves the backups as they age out, in 30 days | not applicable |

## Global constraints

- **One transaction per record.** A record's erase and every derived store's erase for it commit together or not at all; the engine's tables are in the same site database and join it. Bytes in the blob store are removed by a job queued in that transaction, so they go even if the server stops in between. Erasing a person is a list of such record erases, done one after another: if it stops part way, the receipt shows what is done and what is left, and running it again finishes the rest.
- **A source link is written from this stage on.** Rows made before it have none. For those, messages are matched by the normalised recipient; older proposals, changesets, steps and job rows leave by their own retention (90 days at most), and the receipt says so with the date.
- **An erase is never blocked by a reference.** A record that points at an erased one keeps the id and shows «حذف‌شده» in its place, as the record store already does for an erase.
- **Records the law requires a business to keep** (decision X12-13) are not erased: they are listed on the preview and the receipt as kept, with the reason.
- **Erase is `Never` for an agent, and so is export.** A person runs them, on the dashboard, with a permission of their own (`site:erase_person`, `site:export`), held by the owner on a new site.
- **Nothing is erased unseen.** The erase of a person has a dry run that returns, per store, how many rows would go, and names what cannot go at once (backups) and what stays by design (the event log's ids). The same numbers come back as the receipt.
- **Audit on export.** Every export writes one event: who, when, which kind (site or person), and counts per record type. No value, no name, no phone.
- **No personal value in any event, log or error** of this stage, including the erase's own event: it carries the record types and counts only.
- **An export holds no secret:** no provider key, token, session, password hash, one-time code, share-link token or wallet credential.
- **The archive is an open, documented format** (`docs/guides/export-format.md`): a manifest with the format's version, the site's definition as a pack, one JSON Lines file per record type, a folder of files with a list of their labels and hashes, and the audit file. It is the same on `cloud` and `onprem`.
- **Import only into an empty site,** through the normal doors, with a dry run. It never overwrites.
- **Manifests seed, the dashboard owns:** the definition part of an export is a pack; applying it follows `pack apply`'s rule of adding only what is missing.
- **What this stage itself stores about a person:** nothing new. The receipt and the events hold counts. An export file is held for download for 24 hours and then deleted; the link works only for the person who made it.
- Kernel rules of the lane: a claim file, the `core-change` label, fixtures, a migration only if a table is needed, storage SQL behind its port, an ADR numbered by its issue.

## Review focus

1. A lead with a CRM draft, a queued message, a proposal waiting, an uploaded file that was read, and a knowledge source made from that file, all made after this stage: after "erase this customer" no table holds the phone, the name or the message text, and a search for any of them finds nothing. The test scans every table and the blob store, and allows only the exceptions the receipt names: records kept by law, and the owner's own conversations until their retention (decision X12-4).
2. The erase stops half way (the process is killed after the commit, before the bytes are deleted): after a restart the bytes are gone.
3. Two records hold one phone number, one of them written before numbers were normalised on save: a one-time job normalises such rows, the subject index then shows both records in the preview, and the person decides.
4. A new module adds a table and declares nothing: the build fails with the table's name. The test runs under the full feature set and under the production one, and includes the tables the engine creates at start.
5. Export, import into a fresh site, export again: the two archives hold the same records, files and definition (compared by content hash, leaving out the listed times).
6. An export requested by a person without the permission, or by an agent, is refused and leaves no file.
7. An import of an archive of a newer format version is refused with a clear message, and writes nothing.

---

### Task 1: The derived-data register and the test (kernel)

**Files:** create `crates/core/src/derived.rs`; a migration (source-link columns on `outbox`, `proposal`, `changeset` and `job_once`; the outbox's `cancelled` state), and the engine's next schema step for its runs and steps; modify `crates/core/src/module.rs` (`ModuleBuilder::derived`), `crates/core/src/sdk.rs` (export the declaration type), `crates/core/src/entity/mod.rs` (erase and purge call the register), `crates/server/tests/kernel_invariants.rs` (the every-table test).

**Interfaces (sketches; the build fixes the exact ones):**
```rust
pub struct DerivedDecl { pub name: &'static str, pub of: &'static [&'static str], pub tables: &'static [&'static str], pub erase: EraseFn, pub count: CountFn, pub export: Exported }
pub enum Exported { No, Rebuilt, Rows(ExportFn) }
// module: m.derived(DerivedDecl { .. });   kernel stores register the same way at boot
pub(crate) async fn erase_in(conn: &mut SqliteConnection, ctx: &Ctx, source_type: &str, source_id: &str) -> anyhow::Result<Counts>;
```
`erase` and `count` receive the caller's connection and the source's type and id. The record store's `remove` already runs in one transaction; the register joins it there, as document erase does today. The doors that make a copy (`outbox::enqueue`, `Proposals::propose`, a changeset's proposal, `jobs::at`, the engine's run start) take an optional source and store it. Declarations are checked at boot: a table claimed twice, or an `of` type that does not exist, stops the server.

- [ ] Tests first: `erase_of_a_record_calls_every_store_that_derives_from_it`; `a_failed_store_rolls_the_whole_erase_back`; `the_retention_purge_goes_through_the_register`; `every_table_is_a_record_derived_or_reviewed` (Review focus 4).
- [ ] Implement; run `cargo test -p karb-core` and `cargo test -p karb-server --test kernel_invariants`.
- [ ] Commit `feat(core): every store made from a record declares itself, and erase reaches all of them (#628)`.

### Task 2: The existing stores declare themselves

**Files:** the kernel's own stores (`document`, `proposal`, `changeset`, `outbox`, `storage`, `jobs`, and the envelope once it exists), the engine's journal, and each module with a side table (`knowledge`, `crm`, and later `memory`, `skills`, `goals`); one small commit per crate.

- The outbox's declaration cancels unsent messages and blanks recipient and body for the erased record's messages (#498, point 2). The CRM's deletes drafts and activities in the order that frees the lead (#498, point 3); a draft that is queued is first cancelled in the outbox, then erased.
- Stores that hold no person go on the reviewed list with one line saying why.

- [ ] Tests first, per store: after the source's erase, a scan of that store finds no value of the source. Implement. Commit per crate, for example `feat(crm): a lead's drafts and activities go with the lead (#498)`.

### Task 3: Erase a person

**Files:** create `crates/core/src/subject.rs` (the subject index and the two commands); modify the server's routes; tests in `crates/server/tests/erase_person.rs`.

**Interfaces:**
- `subject.find {phone}`: a read; returns, per record type that has a phone field and for the end-user account, the ids that match the normalised number. Permission `site:erase_person`.
- `subject.erase {phone, records: [{type, id}], confirm}`: `Never` for an agent. Its dry run returns the counts per store and the two notes (backups, the event log). It erases each chosen record through its own erase path (so each type's hooks and the register run), the end-user account if chosen, and writes one event with types and counts.

- [ ] Tests first: Review focus 1, 2 and 3; `an_erase_that_stops_part_way_is_finished_by_running_it_again`; `a_record_kept_by_law_is_listed_and_not_erased`; `an_agent_is_refused`; `the_receipt_equals_the_preview`; `the_event_holds_counts_only`.
- [ ] Implement; run the server's tests and the two safety tests.
- [ ] Commit `feat(core): remove one person from everything the site holds, with a preview and a receipt (#628)`.

### Task 4: Export one person

**Files:** extend `crates/core/src/end_user.rs`'s export and `subject.rs`; tests.

- `subject.export {phone, records}`: `Never` for an agent; returns an archive of the chosen records, their files and what the register marks as exported for them; writes the audit event.

- [ ] Tests first, implement, commit `feat(core): give a person everything the site holds about them (#323)`.

### Task 5: Export a site

**Files:** create `crates/server/src/export.rs` (the `karb export` command-line verb and the job behind the dashboard button), `docs/guides/export-format.md`; tests in `crates/server/tests/export.rs`.

- A run-once job (ADR 0042) writes the archive to the site's data folder and reports progress; the dashboard offers it for download for 24 hours.
- The definition part is written as a pack (the "export that writes state back" of ADR 0017's amendment). A pack can already carry modules, the theme, pages, posts, plans, seed rows and media; this task adds a writer that makes one from a site, and two fields: settings groups without secrets, and skills as the owner has them.

- [ ] Tests first: Review focus 6; `an_export_holds_no_secret` (scans the archive for every configured secret and token); `the_audit_event_holds_counts_only`; `a_site_of_10,000_records_exports_within_the_measured_time` recorded in `docs/metrics.md`.
- [ ] Implement, commit `feat(server): export everything a business owns, in an open format (#323)`.

### Task 6: Import into a fresh site

**Files:** create `crates/server/src/import.rs` (`karb import <file> [--dry-run]`); tests in `crates/server/tests/roundtrip.rs`.

- Refuses a site that is not empty and an archive of a newer format. Applies the definition through the pack path, records through a new kernel door for import only, which accepts a record's id and creation time, runs the type's checks, starts its version at 1 and writes one `<type>.imported` event (the record store's normal create always makes a new id), files through the storage door (a channel `import`, with each file's label kept and its trust set by the door). Rebuilds search entries, variants and hashes by jobs; vectors are rebuilt only when the owner's switch allows it (stage 9), since that costs money.

- [ ] Tests first: Review focus 5 and 7; `a_record_that_fails_todays_checks_is_reported_and_skipped_in_the_dry_run`.
- [ ] Implement, commit `feat(server): make a fresh site from an export, with nothing lost (#323)`.

### Task 7: The screens and the record

**Files:** the dashboard's settings route (the export button and its progress), the customer and lead screens (the two person actions with the preview and the typed confirmation), tests; the ADR; `KERNEL.md`.

- [ ] Tests first: the preview lists each store's count in plain Persian; the confirmation asks the person to type «حذف»; the receipt; the export's progress and its 24-hour note.
- [ ] Implement; `pnpm -C web/dashboard check` and `test`.
- [ ] Amend ADR 0017 with what is now built, and write this stage's own ADR: the register, the table above as decided, what cannot be erased at once and why. `KERNEL.md` gains the register's row with its consumers.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Done when:** on a demo site with sample data, Review focus 1 and 5 pass as end-to-end tests, and the founder has run one export and one person-erase by hand and read the receipt.

## Not here

- Import from other systems: Excel and CSV wizards, WordPress, accounting software (#323's first need, #314). This stage imports only its own archive.
- Merging an archive into a site that already has data.
- Changing or deleting inside backups; a longer or shorter backup period.
- Removing a dashboard user's own traces from the site (who edited what): decision X12-9 names it and leaves it to its own plan.
- The posted, immutable documents of ADR 0011, which follow their own legal rule.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| X12-1 | How a person is found | **(a)** by phone number, in every record type that has a phone field, plus the end-user account, and by adding records by hand from their own pages; the preview shows them all and a person chooses. (b) only from one record's page, that record alone | (a) |
| X12-2 | Is an erase final | **(a)** yes, at once, after a preview and a typed confirmation. (b) the records are hidden for 7 days and can be brought back, then erased | (a) |
| X12-3 | The event log after an erase | **(a)** stays: it holds ids, names of commands and labels, never a value. (b) the erased records' ids in it are replaced by a fixed word | (a) |
| X12-4 | A customer's name the owner typed into a chat with the assistant | **(a)** conversations follow their own 90-day retention and are not searched at an erase; the preview says so. (b) the erase also deletes every conversation message that holds the phone number | (a) |
| X12-5 | Backups | **(a)** stated on the receipt: the person leaves the backups within 30 days as they age out. (b) the next backup is taken at once and older ones are deleted early | (a) |
| X12-6 | Messages already queued to that person | **(a)** cancelled and blanked with the erase. (b) sent first, then blanked | (a) |
| X12-7 | What a site export holds beyond records and files | **(a)** the definition as a pack, skills, memory facts, goals, kept document versions and accepted artifacts; not conversations, not counts, not the things that are rebuilt. (b) as (a) plus the owner's conversations | (a) |
| X12-8 | Who may export and erase | **(a)** a person with `site:export` or `site:erase_person`, which the owner holds on a new site; never an agent, never from Bale. (b) the owner only | (a) |
| X12-9 | A dashboard user who leaves | **(a)** their ids stay on what they did, as an audit needs; a separate plan covers removing a staff member's traces. (b) this stage also replaces their id with a fixed word everywhere | (a) |
| X12-10 | The export file | **(a)** kept for download for 24 hours, only for the person who made it, then deleted. (b) also protected by a password the person sets | (a) |
| X12-11 | Import | **(a)** only into an empty site. (b) also into a site with data, skipping what exists | (a) |
| X12-12 | Order | **(a)** the register and person-erase as soon as stage 8 has merged; export and import after stage 11. (b) all of it after stage 11 | (a) |
| X12-13 | Records the law requires keeping (payments, the wallet's ledger, posted invoices under ADR 0011, e-invoicing records) | **(a)** kept, with the person's fields cut down to what the law needs, and named on the preview and the receipt. (b) the erase is refused while such a record exists, until its legal period ends | (a) |
