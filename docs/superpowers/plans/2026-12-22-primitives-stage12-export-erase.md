# Stage 12: export, import and erase, across everything derived. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H12 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #323 (data in and out), #498 (copies left after an erase) · **ADR:** 0017 (every site is exportable), which this stage builds and amends · **Builds on:** #823 (the home export: a site's shape as files) · **Box:** 1 (kernel and server) for the code, 3 (customer space) for the data.

**Goal:** Three things a business can always do with its data, each reaching every copy the system made along the way: take all of it out, bring it into a fresh site, and remove one person from it completely.

**For a business owner:** one button, «دریافت همهٔ داده‌ها», gives a file with everything the business owns, in an open format, that a fresh Karbaft site can be made from. On a customer's page, «دریافت اطلاعات این مشتری» gives what the business holds about that person, and «حذف همهٔ اطلاعات این مشتری» removes it everywhere: the record, the notes, the drafts written about them, what the assistant read and remembered from their files. Before removing, the screen shows what will go; afterwards it gives a receipt.

**Why now, and why one stage.** The stages before this one each add a store that holds something made from a record: versions of a page (stage 7), an envelope and what was read from a file (stages 8 and 9), a skill's outcome counts (stage 10), a fact and a conversation summary (stage 11), a vector (stage 9), a grant's use rows (plan K). Each of those plans states what it stores about a person and how that is erased. This stage turns those statements into one mechanism and one test, so that the next new store cannot be forgotten.

**Architecture:** One new kernel seam, the **derived-data register**. Every store that holds a copy of, or something made from, a record declares itself: which record types it derives from, how to find its rows by a source record's id, how they are erased inside the caller's transaction, and whether and how it is exported. Record erase (`<type>.erase` and the retention purge) calls the register after the row is removed, in the same transaction. The register sits beside the record store's `on_deleted` hook with a fixed split, so that each table has one place that removes its rows (see "One place per table" below). A store whose rows do not name the record they came from (a queued message, a proposal, a changeset, a run's input, a stored step, an approval, a job's input) gains a **source link**: the record's type and id, written when the row is made, so the row can be found again. A person is found through a **subject index**: every record type that has a field of the kernel's phone type, plus the end-user account, is searched by the normalised number; records can also be chosen by hand from their own pages, for a person known only by a name or a messenger id. A phone number is a way to find candidates, not proof that they are one person: the preview lists each record and a person chooses. Export writes one documented archive: the site's shape as the home export's tree (#823), then the data, the files and what the register marks as exported. Import reads that archive into an empty site through the same doors a person would use (the home tree's way in for the shape, the record store for records, the storage door for files), and rebuilds what can be rebuilt. A test fails the build unless every table is in exactly one of four classes: shape, data, derived, or a short reviewed list.

**Tech stack:** Rust (`crates/core`, `crates/server`, the modules), SvelteKit dashboard. The archive is a ZIP of JSON Lines and files; no new service.

**Sources:** ADR 0017 and its amendment (FD-1, FD-8); #323; #498; #823 (the home export); #835 (package G's plan, decision F-2, on how long a finished run is kept); the program `2026-12-20-ai-native-primitives.md`, Revision 1 row 12; the erasure statements of stages 7 to 11 and plan K; `CLAUDE.md` ("lead and customer data is personal data: retention rule, audit on export, redaction before any AI call"; "manifests seed, the dashboard owns").

**Needs first:** the stages whose stores it covers, and #823. It can be built in two steps: the register, record erase and the test as soon as stage 8 has merged (Tasks 1 to 3), and export and import after stage 11 (Tasks 4 to 7). The site export (Task 5) needs #823 merged; import (Task 6) also needs the home tree's way back into a site, which #823 does not have yet and which is built in the home lane, not here. A store that arrives later only adds its own declaration.

## Every table has one class

| Class | What it is | At an export | At an erase |
|---|---|---|---|
| Shape | the rows and settings groups on the home export's reviewed list (#823): published content, catalogue and set-up | written as the home export's tree | not a person's data by that list's rule |
| Data | every other record type's table; unpublished rows of a shape type (a draft page); the settings groups outside the home list, without secrets; a module's own table that is its primary data and not a copy (the licences catalogue); the end-user accounts | written under `data/` | records go through their own erase; a module data table declares whether it can hold a person |
| Derived | a store in the register (the table below) | as its declaration says: rows, rebuilt, or not exported | as its declaration says |
| Reviewed | a table that holds no customer's data and nothing a business takes with it: schema versions, locks, counters; and the identity of this installation (dashboard users, roles, sessions, permission grants), which is never exported and never imported | not exported | not touched; one line of reason each |

A module declares a data table beside its records (`ModuleBuilder::data_table`, with how its rows are exported and imported). The every-table test places each table in exactly one class, and the round trip (Review focus 5) compares every table of the first three classes, so a table that export does not walk fails the build by name.

## What "derived" covers

The register's first entries, and what each does at an erase and at an export. "Rebuilt" means it is not in the archive because import makes it again. Where a store has a period of its own, the row states it; periods marked "this stage" are set here.

| Store | Made from | At erase of the source | In a site export |
|---|---|---|---|
| Search entries (knowledge, memory and other full-text side tables) | a record's text | deleted | rebuilt |
| Document versions and pins (ADR 0043) | a page, the theme, a skill, a versioned record | deleted with the document or the record | kept ones and the newest 20 |
| Proposals, found by their source link | a proposed change | the stored input, summary and result are blanked in the erase's transaction; the decision and its ids stay. Apart from an erase, a settled proposal is blanked 30 days after it settles and a waiting one ends at its expiry | not exported |
| Changesets, found by their source link | a proposed change to pages | the stored operations, summary and result are blanked in the erase's transaction; the decision and its ids stay. Apart from an erase, a decided changeset is removed after 365 days and an undecided one stays until it is decided | not exported |
| Outbox rows, found by their source link | a message to a person | a message not yet sent is cancelled (a new `cancelled` state); the recipient and body are blanked (#498, point 2) | not exported |
| CRM drafts and activities about a lead | a lead, a contact | deleted, in the order that lets the lead go (#498, point 3) | exported with the lead |
| The assistant's chat history and its summaries | an owner's chat: what was typed, the replies, and the result of every tool the assistant called, stored as the owner's own data | kept 90 days from each message and then removed; whether an erase reaches into them is decision X12-4 | not exported |
| Engine runs, their steps and their approvals, found by their source link | a run that was given the record: the run's input, each step's output, an approval's input and summary | blanked; ids, tools, hashes, costs and times stay. Apart from an erase, a finished run is removed with its steps and approvals 90 days after it ends: the rule #835 proposes in its decision F-2, built there if the founder picks it and here otherwise. A run still waiting stays until it ends | not exported |
| Run-once job rows, found by their source link | a job that was given the record | the stored input and result are blanked; ids and times stay. Apart from an erase, a finished job is removed after 30 days and a waiting one stays until it runs | not exported |
| Sign-in codes and sessions; appointment hold codes | an end user's phone | deleted with the account or the record | not exported |
| Translations of a record | a record's text | deleted with the record | exported with the record |
| Payments, purchases and the wallet's ledger | a payment | kept, as decision X12-13 says, and named on the receipt | exported |
| Visit sessions and analytics | a visit | hold no phone or name; visit sessions are removed after 30 days | not exported |
| The owner's bot links and bot turns | the owner's own chat | the owner's side, not a customer's; a bot turn row holds a key and a state, no text, and is removed after 90 days | not exported |
| Envelopes, artifacts (stages 8, 9) | a file | the envelope is tombstoned, artifacts deleted, bytes and variants deleted | the file, its labels and origin, and accepted artifacts |
| Stored files and their rows | an upload | the bytes are deleted by the queued job; the row's file name is blanked in the erase's transaction, so the row that waits for the storage sweep names nothing | exported with their record |
| Vectors (stage 9) | a knowledge chunk | deleted | rebuilt |
| Memory facts (stage 11) | the owner's words | not about a customer by rule; a fact is erased by the owner | exported; imported switched off |
| Goals and their daily numbers; skill outcome counts; grant use rows | counts | hold no person; grant use rows that carry a hashed record id are deleted | goals exported; counts not |
| Image variants, share links | a stored file | deleted | variants rebuilt; links not exported |
| Telemetry of model calls | a call | holds numbers and names, no content; the table accepts a delete only for rows older than 400 days, so each row is kept 400 days and then removed by the sweep | not exported |
| The event log | every write | append-only and hash-chained, so no row is changed or removed. A row holds ids, the command, labels and, per record type, the before and after values of the fields that type lists as safe to audit. A record's history is read from these rows: there is no separate store of a record's earlier values to erase. This stage takes personal and free-text fields off every such list (Task 2), so that what is logged from then on names no person; values logged earlier stay, and the receipt says so | exported as a separate audit file, never imported |
| Settings revisions | a settings group's earlier values | append-only; the site's own settings, not a customer's; on the reviewed list | not exported |
| An export file waiting for download | a site or person export | every export file still held is deleted in the erase's last step; the receipt notes that a file already downloaded is outside the site | not applicable |
| Backups: nightly, the one `karb data put` takes before its write, and off-site copies | the whole database | cannot be changed; each kind is kept 30 days and then removed (Task 2 brings the last two under that period), and the receipt names each kind with the date the person leaves it | not applicable |

## One place per table

- **A module's side rows of its own record type** are removed by that type's `on_deleted` hook, which the record store already runs inside the delete, erase and purge transactions. The hook stays the only code that removes them. The register's declaration for those tables carries the table names, the count and the export rule, and names the hook as its eraser (`Erase::ByHook`).
- **A store that holds a copy of a record it does not own** (the outbox, proposals, changesets, jobs, the engine's journal, the storage rows, and a module that derives from another module's type) declares an erase function (`Erase::Fn`), which the register calls.
- A declaration never has both, and boot refuses a table named by two declarations. The per-store scan of Task 2 holds both kinds to the same result.

## Global constraints

- **One transaction per record.** A record's erase and every derived store's erase for it commit together or not at all; the engine's tables are in the same site database and join it. Bytes in the blob store are removed by a job queued in that transaction, so they go even if the server stops in between. Erasing a person is a list of such record erases, done one after another: if it stops part way, the receipt shows what is done and what is left, and running it again finishes the rest.
- **A source link is written from this stage on.** Rows made before it have none. For those, messages are matched by the normalised recipient. The others leave by the periods in the table: a settled proposal is blanked after 30 days, a decided changeset is removed after 365 days, a finished job after 30 days, a finished run after 90 days; the receipt gives the latest of those dates. A row that is still waiting (an undecided changeset, a waiting job, a parked run) has no date: the preview shows how many such rows were made before this stage, so the person can decide them first.
- **An erase is never blocked by a reference.** A record that points at an erased one keeps the id. The record store leaves a missing target out of the titles it returns, and the dashboard's record screens show «حذف‌شده» for an id that has no title; this stage adds the same wording to any screen of its own that lists references.
- **Records the law requires a business to keep** (decision X12-13) are not erased: they are listed on the preview and the receipt as kept, with the reason.
- **Erase is `Never` for an agent, and so is export.** A person runs them: on the dashboard, with a permission of their own (`site:erase_person`, `site:export`), held by the owner on a new site; or a customer, signed in, for their own number only (two rules below).
- **One permission and one event name per act.** Taking personal data out of a site is one act: the Daftar CSV download, the person export and the site export all need `site:export` and all write `data.exported`, with a `kind` of `table`, `person` or `site`. `data:export` is replaced by `site:export`, and a migration moves each role's grant. Removing a person is one act: `site:erase_person` replaces `end_user:erase`, the dashboard's "erase this account" becomes the person erase with the account already on the list, and the act writes one `subject.erased` event. Each record still writes its own `<type>.erased`, and the account its `end_user.erased`, as today.
- **A customer's own two doors reach the same stores.** `/u/account/export` returns the account and the records that carry the phone the account signed in with. `/u/account/erase` shows the customer the same preview as the dashboard's, built from that phone, with nothing chosen; what they choose is erased through the same path, then the account. Records kept by law are listed as kept. The customer needs no dashboard permission: the signed-in account is the authority, for its own number only.
- **Nothing is erased unseen, and nothing is chosen for the person.** A phone number can be shared by a family or an office. The preview lists every record found, each with its type, its name and its date, and starts with none chosen; the person ticks the records that belong to the one being removed. The dry run then returns, per store, how many rows would go. The same numbers come back as the receipt.
- **The receipt names what stays.** Each with its reason and, where there is one, its last date: records kept by law; the event log's rows, including values audited before this stage; the chat history until its 90 days end (decision X12-4); rows without a source link; each kind of backup; an export file downloaded earlier.
- **Audit on export.** Every export that can hold personal data writes one `data.exported` event: who, when, which kind (table, person or site), and counts per record type. No value, no name, no phone. The home export (`karb home export`, #823) holds no personal data by its reviewed list and writes no event, by its own design; the rule applies to the archive around it.
- **No personal value in any event, log or error** of this stage, including the erase's own event: it carries the record types and counts only.
- **An export holds no secret:** no provider key, token, session, password hash, one-time code, share-link token or wallet credential.
- **The archive is an open, documented format** (`docs/guides/export-format.md`), the same on `cloud` and `onprem`. Its shape part is the home export's tree exactly as #823 writes it (`modules.json`, `definitions/`, `records/`, `settings/`, `translations/`), so one writer defines a site's shape. Around it: `data/<type>.jsonl` (one JSON Lines file per record type), `data/settings/` and `data/tables/` (the other settings groups and the module data tables), `files/` with a list of labels and hashes, and `audit/` (the event log).
- **Shape and data are split in one place:** the home export's reviewed list. A row or a settings group on it is shape; everything else a business owns is data. A row of a shape type that is not published (a draft page) is data, and so is a field the home tree leaves out of a shape row; both are written under `data/`, so the round trip keeps them and the home tree stays what the site shows.
- **One head file:** `HEAD.json`, the name #823 uses. There is no second manifest. In a full archive it also carries the archive format's version and a hash per file; the fields #823 writes keep their meaning.
- **Command names:** `karb export` and `karb import` are the full archive; `karb home export` is the shape alone. `karb data import` exists today and stays what it is: a bulk load through a module's `<module>.import` command.
- **Import only into an empty site,** through the normal doors, with a dry run. It never overwrites.
- **Import never brings in an identity or a permission:** no dashboard user, role, session or permission grant is read from an archive, whatever it holds. The fresh site keeps the owner it was made with.
- **Imported text that would steer the assistant waits for the owner.** Skills, memory facts and the assistant's profile from an archive become prompt text. They are imported switched off, and each is switched on only when the owner has read and confirmed it.
- **An imported record carries its origin:** the archive's id and the word `import`, on the row's event and where the type keeps an origin, so a screen and the assistant can tell it from a record made on this site.
- **The module list is applied whole.** A shape with a module list switches those modules on and every other module off, as `pack apply` does with a `modules` list. On an empty site that is the wanted result; the dry run prints each switch. Everything else in the shape follows the rule "manifests seed, the dashboard owns": only what is missing is added.
- **What this stage itself stores about a person:** nothing new. The receipt and the events hold counts. An export file is held for download for 24 hours and then deleted, or deleted sooner by an erase; the link works only for the person who made it.
- Kernel rules of the lane: a claim file, the `core-change` label, fixtures, a migration only if a table is needed, storage SQL behind its port, an ADR numbered by its issue.

## Review focus

1. A lead with a CRM draft, a queued message, a proposal waiting, an uploaded file that was read, and a knowledge source made from that file, all made after this stage: after "erase this customer" no table holds the phone, the name or the message text, and a search for any of them finds nothing. The test scans every table and the blob store, and allows only the exceptions the receipt names: records kept by law, and the chat history until its 90 days end (decision X12-4). A second case holds an export file made an hour earlier and a deleted upload whose row still waits for the storage sweep: after the erase the file is gone and the row names nothing.
2. The erase stops half way (the process is killed after the commit, before the bytes are deleted): after a restart the bytes are gone.
3. Two records hold one phone number, one of them written before numbers were normalised on save, and they belong to two people who share the phone: a one-time job normalises such rows, the preview lists both with name and date and with neither chosen, and after the person erases one, the other is untouched in every store.
4. A new module adds a table and declares nothing: the build fails with the table's name. The test runs under the full feature set and under the production one, and includes the tables the engine creates at start.
5. Export, import into a fresh site, export again: the two archives hold the same shape, records, module data tables and files (compared by content hash, leaving out the listed times). The comparison walks every table of the shape, data and derived classes, so a table that export skips fails here by name. The site used has a draft page and a filled licences catalogue.
6. An export requested by a person without the permission, or by an agent, is refused and leaves no file.
7. An import of an archive of a newer format version is refused with a clear message, and writes nothing.
8. An archive that carries a dashboard user, a role and a session is imported: none of them exists afterwards. Its skills, memory facts and assistant profile are present and switched off, and no model call reads them until the owner confirms each.
9. A customer signed in at `/u` erases themselves: the records they chose go from every store as in focus 1, and their export beforehand held those records.
10. A field of a personal type, a field with a personal name and a free-text field are each put on a type's audited-values list in a fixture: the build fails three times, each with the type and the field.
11. A message waiting in the outbox before the migration is still waiting after it, and is sent.

---

### Task 1: The derived-data register and the test (kernel)

**Files:** create `crates/core/src/derived.rs`; a migration (source-link columns on `outbox`, `proposal`, `changeset` and `job_once`; the outbox's `cancelled` state), and the engine's next schema step (source-link columns on `engine_run` and `engine_approval`; a step is found through its run); modify `crates/core/src/module.rs` (`ModuleBuilder::derived`, `ModuleBuilder::data_table`), `crates/core/src/sdk.rs` (export the declaration types), `crates/core/src/entity/mod.rs` (erase and purge call the register), `crates/server/tests/kernel_invariants.rs` (the every-table test).

**Interfaces (sketches; the build fixes the exact ones):**
```rust
pub struct DerivedDecl { pub name: &'static str, pub of: &'static [&'static str], pub tables: &'static [&'static str], pub erase: Erase, pub count: CountFn, pub export: Exported }
pub enum Erase { ByHook, Fn(EraseFn) }   // ByHook: the type's own on_deleted removes these rows
pub enum Exported { No, Rebuilt, Rows(ExportFn) }
pub struct DataTable { pub table: &'static str, pub holds_person: bool, pub export: ExportFn, pub import: ImportFn }
// module: m.derived(DerivedDecl { .. });   kernel stores register the same way at boot
pub(crate) async fn erase_in(conn: &mut SqliteConnection, ctx: &Ctx, source_type: &str, source_id: &str) -> anyhow::Result<Counts>;
```
An erase function and `count` receive the caller's connection and the source's type and id. The record store's `remove` already runs in one transaction, and runs the type's `on_deleted` hook in it; the register joins it there, as document erase does today, and calls only the `Erase::Fn` declarations (see "One place per table"). The doors that make a copy (`outbox::enqueue`, `Proposals::propose`, a changeset's proposal, `jobs::at`, the engine's run start and its approval request) take an optional source and store it. Declarations are checked at boot: a table claimed twice, or an `of` type that does not exist, stops the server.

The outbox's status is a CHECK constraint on the table, so the `cancelled` state is a table rebuild in the migration (new table, copy, swap, indexes), not an added value. The rebuild keeps every row and its status.

- [ ] Tests first: `erase_of_a_record_calls_every_store_that_derives_from_it`; `a_failed_store_rolls_the_whole_erase_back`; `the_retention_purge_goes_through_the_register`; `every_table_is_in_exactly_one_class` (Review focus 4: shape, data, derived or reviewed, with the reviewed list's reason per table); `a_hook_table_and_an_erase_function_never_share_a_table`; `a_pending_message_survives_the_outbox_rebuild_and_is_sent` (Review focus 11, on the upgrade fixture).
- [ ] Implement; run `cargo test -p karb-core` and `cargo test -p karb-server --test kernel_invariants`.
- [ ] Commit `feat(core): every store made from a record declares itself, and erase reaches all of them (#628)`.

### Task 2: The existing stores declare themselves

**Files:** the kernel's own stores (`document`, `proposal`, `changeset`, `outbox`, `storage`, `jobs`, and the envelope once it exists), the engine's journal (`engine_run`, `engine_step`, `engine_approval`), and each module with a side table (`knowledge`, `crm`, `appointments`, `licenses`, and later `memory`, `skills`, `goals`); the record types' audited-values lists; `crates/core/src/backup.rs` and `crates/server/src/main.rs` (`karb data put`); `deploy/karb-offsite`. One small commit per crate.

- The outbox's declaration cancels unsent messages and blanks recipient and body for the erased record's messages (#498, point 2). The CRM's deletes drafts and activities in the order that frees the lead (#498, point 3); a draft that is queued is first cancelled in the outbox, then erased.
- A module whose `on_deleted` already removes its side rows (`knowledge`, `crm`, `appointments`) declares those tables with `Erase::ByHook`; the hook is not copied into the register.
- The engine's declaration blanks a run's input, its steps' outputs and its approvals' input and summary. The 90-day removal of finished runs is built here unless #835 has built it (its decision F-2).
- The storage declaration blanks the file name on the row at the erase and queues the bytes' removal.
- `licenses` declares its catalogue tables as data tables that hold no person. Tables that fit no other class go on the reviewed list with one line saying why.
- **Audited values.** A record type lists the fields whose values may be written to the event log. This task takes every personal and free-text field off those lists, starting with `notes` on `crm_business`, and adds a test that reads every list and fails on a field of a personal type (`x-type: phone` and the like), on a field whose name is on a reviewed list of personal names (such as `phone`, `mobile`, `email`, `address`, `notes`), and on a free-text field (a string with no fixed set of values and no format). An exception is written beside the type that needs it, with its reason. A field taken off a list is masked in Daftar and absent from the record's history from then on, which is the same rule seen from the screen.
- **Backups under one period.** `karb data put` rotates its backup folder as `karb backup` does, 30 days by default. `karb-offsite` records what it sent and removes off-site copies older than 30 days; where the channel that holds them offers no removal, the operator's guide gains a dated step and the receipt names off-site copies as removed by hand. The change to `deploy/` is installed only on the founder's go, like every production step.

- [ ] Tests first, per store: after the source's erase, a scan of that store finds no value of the source. `no_audited_field_is_personal_or_free_text` (Review focus 10). `a_data_put_backup_older_than_the_period_is_rotated`; the off-site script's test covers the removal. Implement. Commit per crate, for example `feat(crm): a lead's drafts and activities go with the lead (#498)`.

### Task 3: Erase a person

**Files:** create `crates/core/src/subject.rs` (the subject index and the two commands); modify the server's routes: `crates/server/src/api/end_users.rs` (the dashboard's account erase becomes the person erase, under `site:erase_person`), `crates/server/src/end_users.rs` (the customer's own erase), the roles' seed and a migration of grants (`end_user:erase` to `site:erase_person`); tests in `crates/server/tests/erase_person.rs`.

**Interfaces:**
- `subject.find {phone}`: a read; returns, per record type that has a phone field and for the end-user account, each match of the normalised number with its type, id, name and date. Nothing in the answer is marked as chosen. Permission `site:erase_person`; a customer's own call is bound to the phone of the signed-in account.
- `subject.erase {phone, records: [{type, id}], confirm}`: `Never` for an agent. `records` is required and is never filled in by the server. Its dry run returns the counts per store and the list of what stays (the constraint "The receipt names what stays"). It erases each chosen record through its own erase path (so each type's hook and the register run), the end-user account if chosen, deletes every export file still held, and writes one `subject.erased` event with types and counts.

- [ ] Tests first: Review focus 1, 2, 3 and 9; `an_erase_that_stops_part_way_is_finished_by_running_it_again`; `a_record_kept_by_law_is_listed_and_not_erased`; `an_agent_is_refused`; `the_receipt_equals_the_preview`; `the_receipt_names_everything_that_stays`; `the_event_holds_counts_only`; `a_role_that_held_end_user_erase_holds_site_erase_person_after_the_upgrade`; `a_customer_cannot_find_or_erase_by_another_number`.
- [ ] Implement; run the server's tests and the two safety tests.
- [ ] Commit `feat(core): remove one person from everything the site holds, with a preview and a receipt (#628)`.

### Task 4: Export one person

**Files:** extend `crates/core/src/end_user.rs`'s export and `subject.rs`; `crates/core/src/daftar/` (the CSV download moves to `site:export`, with the migration of grants, and keeps writing `data.exported`, now with `kind: table`); tests.

- `subject.export {phone, records}`: `Never` for an agent; returns an archive of the chosen records, their files and what the register marks as exported for them; writes `data.exported` with `kind: person`.
- The customer's own export (`/u/account/export`) returns the account, as today, and the records that carry the account's phone, through the same function; it writes the same event with the account as the actor.

- [ ] Tests first, implement, commit `feat(core): give a person everything the site holds about them (#323)`.

### Task 5: Export a site

**Needs:** #823 merged.

**Files:** create `crates/server/src/export.rs` (the `karb export` command-line verb and the job behind the dashboard button), `docs/guides/export-format.md`; tests in `crates/server/tests/export.rs`.

- A run-once job (ADR 0042) writes the archive to the site's data folder and reports progress; the dashboard offers it for download for 24 hours.
- The shape part is produced by calling the home export (#823) into the archive's root. This task adds no writer of its own for a site's shape, and changes nothing in the home tree's layout; it adds the archive's fields to `HEAD.json`.
- The data part is this task's: for each record type, the rows that the home tree does not hold (every row of a type off its list, the unpublished rows of a type on it, and the fields it leaves out); the settings groups off its list, without secrets; the module data tables through their declared exporters; skills, memory facts, goals and the assistant's profile as the owner has them; then files and the audit file. The secrets rule of the constraints applies to every part.

- [ ] Tests first: Review focus 6; `an_export_holds_no_secret` (scans the archive for every configured secret and token); `an_export_holds_no_user_role_or_session`; `the_shape_part_equals_a_home_export_of_the_same_site`; `a_draft_page_is_in_the_data_part_and_not_in_the_shape`; `the_audit_event_holds_counts_only`; `a_site_of_10,000_records_exports_within_the_measured_time` recorded in `docs/metrics.md`.
- [ ] Implement, commit `feat(server): export everything a business owns, in an open format (#323)`.

### Task 6: Import into a fresh site

**Needs:** #823 merged, and the home tree's way back into a site (built in the home lane; if it is not there when this task starts, this task waits for it and does not write a reader of its own for the shape).

**Files:** create `crates/server/src/import.rs` (`karb import <file> [--dry-run]`); tests in `crates/server/tests/roundtrip.rs`.

- Refuses a site that is not empty and an archive of a newer format.
- Applies the shape through the home tree's way in. Its module list is applied whole (listed modules on, every other off), and the dry run prints each switch.
- Brings in records through a new kernel door for import only, which accepts a record's id and creation time, runs the type's checks, starts its version at 1, marks the row's origin as `import` with the archive's id, and writes one `<type>.imported` event (the record store's normal create always makes a new id). Module data tables go through their declared importers.
- Brings in files through the storage door (a channel `import`, with each file's label kept and its trust set by the door).
- Reads no dashboard user, role, session or permission grant, and no sign-in code or end-user session. A part of an archive that holds one is skipped and named in the dry run and the result.
- Brings in skills, memory facts and the assistant's profile switched off. The dashboard lists them after an import, and each is switched on by the owner one at a time, after reading it; none is given to a model before that.
- Rebuilds search entries, variants and hashes by jobs; vectors are rebuilt only when the owner's switch allows it (stage 9), since that costs money.

- [ ] Tests first: Review focus 5, 7 and 8; `a_record_that_fails_todays_checks_is_reported_and_skipped_in_the_dry_run`; `an_imported_record_names_its_archive`; `a_module_off_the_archives_list_is_off_after_import`.
- [ ] Implement, commit `feat(server): make a fresh site from an export, with nothing lost (#323)`.

### Task 7: The screens and the record

**Files:** the dashboard's settings route (the export button and its progress), the customer and lead screens (the two person actions with the preview and the typed confirmation), tests; the ADR; `KERNEL.md`.

- [ ] Tests first: the preview lists each found record with its type, name and date and with none ticked, and the erase button stays off until one is; it then lists each store's count in plain Persian; the confirmation asks the person to type «حذف»; the receipt, with what stays and until when; the export's progress and its 24-hour note; after an import, the list of skills, memory facts and the profile waiting for the owner; the customer's own screen at `/u` (the same preview, in the public theme).
- [ ] Implement; `pnpm -C web/dashboard check` and `test`.
- [ ] Amend ADR 0017 with what is now built (the home export as the shape half, the archive around it), and write this stage's own ADR, numbered by its issue: the register and its split with `on_deleted`, the four classes, the tables above as decided, the one permission and event per act, what cannot be erased at once and why. `KERNEL.md` gains the register's row with its consumers.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Done when:** on a demo site with sample data, Review focus 1, 5 and 8 pass as end-to-end tests, and the founder has run one export and one person-erase by hand and read the receipt.

## Not here

- Import from other systems: Excel and CSV wizards, WordPress, accounting software (#323's first need, #314). This stage imports only its own archive.
- Merging an archive into a site that already has data.
- Changing or deleting inside a backup; a backup period other than 30 days.
- Changing or removing rows of the event log.
- A writer or a reader of a site's shape: both belong to the home lane (#823 and what follows it).
- Removing a dashboard user's own traces from the site (who edited what): X12-9 below names it and leaves it to its own plan.
- The posted, immutable documents of ADR 0011, which follow their own legal rule.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| X12-4 | The assistant's chat history after an erase. For 90 days it holds the results of the tools the assistant called, which are copies of the customer records it read, beside what the owner typed | **(a)** it is kept for its 90 days and not searched at an erase; the preview and the receipt say so, with the last date. (b) the erase also deletes the chat messages that hold the erased records, found by the record's id and by the phone number | (a) |
| X12-13 | Records the law requires a business to keep (payments, the wallet's ledger, posted invoices under ADR 0011, e-invoicing records) | **(a)** kept, with the person's fields cut down to what the law needs, and named on the preview and the receipt. (b) the erase is refused while such a record exists, until its legal period ends. Either way this needs a legal answer first: which fields the law requires, and for how long | (a) |
| X12-2 | Is an erase final | **(a)** yes, at once, after the preview, the person's own choice of records and a typed confirmation. (b) the chosen records are hidden for 7 days and can be brought back, then erased; for those 7 days every copy in the derived stores stays too | (a) |

### Settled

These need no answer from the founder. Each is recorded with what the plan does and where that comes from.

- **X12-1, how a person is found.** By phone number in every record type that has a phone field, plus the end-user account, and by adding records by hand from their own pages. A number can be shared, so the preview lists each record with its name and date and starts with none chosen. An engineering choice of this plan.
- **X12-3, the event log after an erase.** Settled technically. The log is append-only and hash-chained, so its rows are not changed. Personal and free-text fields come off every audited-values list (Task 2), a test checks field types, field names and free text, and the receipt says that values audited earlier stay.
- **X12-5, backups.** Every kind of backup is kept 30 days: the nightly ones, the one `karb data put` takes, and the off-site copies, the last two brought under the period in Task 2. The receipt names each kind with its date. Settled technically.
- **X12-6, messages already queued to that person.** Cancelled and blanked with the erase. An engineering choice of this plan.
- **X12-7, what a site export holds beyond records and files.** The shape as the home export's tree, the module data tables, skills, memory facts, goals, the assistant's profile, kept document versions and accepted artifacts; not the chat history, not counts, not the things that are rebuilt. On import, skills, memory facts and the profile arrive switched off until the owner confirms each. Settled technically; the default is changed to this.
- **X12-8, who may export and erase.** A person with `site:export` or `site:erase_person`, which the owner holds on a new site; never an agent, never from Bale. One permission and one event name per act: these two replace `data:export` and `end_user:erase`. A customer may export and erase their own records from their own account. An engineering choice of this plan.
- **X12-9, a dashboard user who leaves.** Their ids stay on what they did, as an audit needs; a separate plan covers removing a staff member's traces. An engineering choice of this plan.
- **X12-10, the export file.** Kept for download for 24 hours, only for the person who made it, then deleted; deleted sooner by an erase. An engineering choice of this plan.
- **X12-11, import.** Only into an empty site. Dashboard users, roles, sessions and permission grants are never imported, and each imported record carries its origin. An engineering choice of this plan.
- **X12-12, order.** The register and the person erase as soon as stage 8 has merged; export after stage 11 and #823; import after the home tree has its way back in. An engineering choice of this plan.
