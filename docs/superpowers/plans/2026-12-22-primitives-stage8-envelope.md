# Stage 8: the envelope, first phase (files). Plan

> **For agentic workers:** this plan is not built yet. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H8 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #575 (envelope code), #627 (every way in and out) · **Pull request of the spine:** #828 · **Box:** 1 (the kernel) for the code, 3 (customer space) for the data.

**Goal:** Every file that enters a business's space gets, at the door, an identity, an origin, a trust level and a content hash that nothing later can change, and a sensitivity label that only a person can lower, on the record. The envelope spine enters the kernel first, dark. Files are then the first thing to carry envelopes, built on that spine.

**For a business owner:** on the Files screen every file says where it came from («خودتان بارگذاری کردید», «یکی از اعضا فرستاد», «همراه قالب», «از قبل اینجا بود») and how private it is. A file that is already there is recognised when it arrives again. A file a member sent is never treated like one the owner uploaded, and a private file is not shared by a public link without the owner being asked. This is also what lets the assistant later read a photo or a PDF safely (stage 9).

## What already stands

The design and two plans are merged and are the authority for the envelope as a whole; this plan does not repeat them:

- `docs/superpowers/specs/2026-12-18-envelope-design.md` (the design; the founder's three decisions of 2026-12-18: the spine lives in the kernel, migration is one door at a time, the first proof is a thin path through Bale).
- `docs/superpowers/plans/2026-12-18-envelope-phase0.md` (the whole spine: tables, `envelope.admit`, `envelope.send`, receptors and channels, policy inheritance, artifacts and links).
- `docs/superpowers/plans/2026-12-18-envelope-phase1-bale-path.md` (a photo or voice note through Bale).

Since those were written, the program has added pieces they could not name: the proposal store and the inbox (ADR 0037), jobs that run once and in lanes (ADR 0042), versioned documents (ADR 0043), runs with an owner (ADR 0051), the AI gate (ADR 0052), subscriptions (ADR 0049), and new rules for migrations, kernel line claims and storage behind a port (#758, #719). The program also set the order "files first" (Revision 1, stage 8, 2026-12-20) and settled the two file ids (R2).

**The spine is written.** Pull request #828 holds the spine: the module `crates/core/src/envelope/`, its migration, its tests and its record, `docs/adr/0575-envelope.md`. This plan refers to it and does not plan its work again.

**When it is built.** The founder's answer on E8-11 is "Merge dark now": #828 merges into the kernel now, with nothing switched on by it. Files follow as its first consumer.

**What enters the kernel, and when.** The kernel's rule is two consumers to enter (`KERNEL.md`). The envelope enters before any consumer calls it, by the founder's exception to that rule (E8-11). #828 adds the `KERNEL.md` row, as `proposed`, with consumers "none yet; next: files". Its review date is 2027-02-20. The spine is 824 kernel lines (`crates/core/line-budget/575-envelope-spine.txt`). Like every kernel change it needs the founder's `core-change` label, which agents never apply.

**So this plan is two things:** what #828 ships and what this plan adds to it (Part A), and the plan for the files phase (Part B), which the design calls phase 2 and the program moves to the front. Part B builds on the spine. It keeps no envelope code of its own in the store beyond naming the door and calling the spine.

## Part A: the spine, and what this plan adds to it

### What #828 ships, dark

- **Tables** (migration `20261222213000_envelope.sql`, with its checksum file; it only adds): `envelope`, `envelope_artifact`, `envelope_link`. The three table names are reserved in `module.rs`. `envelope_artifact` stays empty until the stage that first reads an envelope.
- **The module** `crates/core/src/envelope/`: `types.rs`, `registry.rs`, `policy.rs`, `admit.rs`, `sqlite.rs`. Every query of the envelope tables is in `sqlite.rs`, in `*_in` functions that join the caller's transaction.
- **The in-process functions:** `admit_in` (a door admits one envelope, inline or a stored object, on its own transaction and under its own command's name), `inherit` (what is derived never loosens), `tombstone_in` (blanks a payload, keeps the labels), and the reads `Envelopes::get` and `Envelopes::links`.
- **The registry, offered through `core::sdk`:** a module declares a type with `ModuleBuilder::receptor` and a door with `ModuleBuilder::channel`, using `sdk::envelope::{Channel, Receptor, Direction, Trust, Sensitivity}`. A type or a channel declared twice, differently, stops the boot.
- **No command.** Admission is a function a door calls in process, because the caller of a command could name its own source and principal, and those are the door's to set.
- **Why it is dark:** no module of the product declares a channel or a type, so on a booted site the registry is empty and nothing can be admitted, and no existing door is moved. Two server tests hold this for both builds (`crates/server/tests/envelope_dark.rs`): `a_booted_site_declares_no_channel_and_no_type` and `no_command_and_no_route_admits_an_envelope`.
- **Its tests:** `crates/core/tests/envelope.rs`, and `a_module_declares_its_envelope_door_through_the_sdk` in `crates/server/tests/kernel_invariants.rs`.
- **Its record and its ledger row:** `docs/adr/0575-envelope.md`; a `KERNEL.md` row, `proposed`, consumers "none yet", by the founder's exception, review date 2027-02-20; 824 kernel lines (`crates/core/line-budget/575-envelope-spine.txt`).

### Where #828 and this plan's earlier amendments differ, and which stands

The default is #828 as shipped. Where this plan still wants something, the last column names the task that adds it, as a follow-up to the spine.

| # | Topic | #828 ships (stands) | Added on top by this plan |
|---|---|---|---|
| A1 | Migration | One migration named by its UTC time, with its checksum file under `frozen/`; three tables; a unique index on `(source, dedupe_key)` | A second migration: the column `storage_object.door` and a unique index on `envelope (blob_id)` where it is set (task B1). The spine's migration is released and never changes |
| A2 | Line claim | `crates/core/line-budget/575-envelope-spine.txt`, 824 lines | Each pull request of this plan adds its own claim file (`575-envelope-keep-until.txt`, `575-envelope-files.txt`, `575-envelope-labels.txt`) with its measured lines |
| A3 | The record | `docs/adr/0575-envelope.md`: a record's number is its issue's number | Task B6 adds the files decisions to the same record |
| A4 | Module location | `crates/core/src/envelope/`, with all SQL in `envelope/sqlite.rs` | Nothing moves. The store's side is one file, `crates/core/src/storage/door.rs`, which names the door and calls the spine. It holds no query of the envelope tables |
| A9 | Fixtures and safety lists | No command, so no command fixture; the two dark tests | Each new command of this plan gets its fixture in `crates/server/tests/kernel_invariants.rs`, each read is in `READS`, and the dark tests are changed once, by task B1 (see A14) |
| A10 | `KERNEL.md` row | Added by #828 as `proposed`, consumers "none yet", by the founder's exception, review date 2027-02-20 | The consumers column names files once task B2 merges. The date is not touched |
| A11 | Default labels | A channel has a default sensitivity and the stricter of the channel's and the type's wins; trust is the lower of the channel's ceiling and the type's default; one type has one definition | The file types and doors are declared so that these two rules give the doors table of Part B (task B1) |
| A12 | The door in | `admit_in(conn, ctx, registry, command, NewEnvelope)`, in process, with no trust, sensitivity or state argument. The door's actor needs `envelope:admit:<type>`. A stored object is admitted with its hash. There is no `envelope.admit` command | The store is the door for files: it calls `admit_in` on its own transaction, under its own command's name and as its own door actor, which holds `envelope:admit:<type>` for the three file types, and it names the uploader as the principal. No uploader is given an envelope permission. One change to the spine: a stored object's hash becomes optional, and without one the envelope is `received` (task B2) |
| A13 | Tables and columns | `envelope`, `envelope_artifact`, `envelope_link`. `principal_id` is `NOT NULL`; `principal_kind` is one of `person`, `channel`, `agent_run`, `system`; `subject`, `content_hash` and `blob_id` can be empty | No column changes. A file from before this stage is recorded with principal kind `system` and an empty principal id. Erasing a file writes the empty string to `principal_id` (task B2) |
| A14 | Who declares a door | Modules, through `ModuleBuilder` and `core::sdk` | The store is kernel code and not a module, so the kernel's own file types and doors are added to the same registry at boot (task B1). From then the dark tests assert that the file doors are the only ones declared and that a fresh site holds no envelope row |
| A15 | The door's type | A channel is a registered `Channel { id, ceiling, default_sensitivity }`, named by its id | `storage::Door`, a closed list in the store with one channel id per value (task B1) |
| A16 | Erasing | `tombstone_in` blanks the inline payload, the subject, an inline payload's hash and the content of the envelope's artifacts; labels stay. It has no caller yet | For a stored object's envelope it also blanks the principal id and the content hash (task B2), and it gets its callers (task B0) |
| A17 | Changing a label | The spine has no way to change a label after the door | The command `envelope.set_sensitivity`, with its query in `envelope/sqlite.rs` (task B4) |
| A18 | Where a model call may go | Not in the spine | One gate: stage 9 decides it inside the "decide" step of the AI gate (ADR 0052), and nowhere else. Not in this stage |

The phase 0 plan's review points 2 and 3 hold in #828 as written (no payload text in an event; a channel's ceiling wins over a type's default).

### What the phase 0 plan's later parts are now

None of these is in #828. Each returns with its first caller and is built by that caller's pull request, with the change noted here.

- **`envelope.send`, the outbound door.** Not in #828: no command, and the `outbox` table is not touched. It returns when the outbox moves onto envelopes (the design's phase 3), holding no second copy of a message's text or recipient. `envelope.send` will be `Ask`. Whether an owner can let a workflow send without asking is a question for the bounded-autonomy plan (package K), which is still a draft; until that plan is accepted, nothing declares `envelope.send` as something an owner can pre-approve.
- **Artifacts and links.** The tables `envelope_artifact` and `envelope_link` stay: #828 creates them, `admit_in` writes a `derived_from` link for an envelope made from another, and `envelope_artifact` stays empty. The code that writes an artifact is not in #828 and returns with understanding (stage 9). There is one approval primitive (ADR 0037, decision R1), so there is no `envelope.decide_artifact` and no second queue: a processor stores its artifact as `proposed` under the envelope's own labels and asks through `Proposals::submit` for `envelope.accept_artifact {artifact_id, hash}`, an `Ask` command with a dry run that shows the artifact. Three rules bind the pull request that brings it back. A rejected or expired artifact loses its text: rejecting a proposal, and letting one expire, run no command and write the events `proposal.decided` and `proposal.expired`, so the envelope declares two subscriptions (ADR 0049) that run a system command `envelope.settle_artifact`, which sets the artifact to `rejected` (the table has no `expired` status) with its content cleared, and is safe to run twice. An artifact follows every later change of its envelope's label in the same transaction. An artifact's content goes when its envelope is tombstoned, which the spine's `tombstone_in` already does.
- **Where a model call on labelled content may go.** Not in #828. It is decided with the AI gate in stage 9 (A18), over the gate's three modes, `off`, `online`, `local_only` (W4). The rule "never online" for pictures, sound and files labelled `personal` or stricter is stated in the stage 9 senses plan (`docs/superpowers/plans/2026-12-22-primitives-stage9-senses.md`, a separate draft pull request). Text with personal data replaced keeps going online in `online` mode as it does today; nothing in this stage changes the AI gate.
- **Picking up an admitted envelope.** Not in #828. When understanding is built (stage 9), a subscription on `envelope.admitted` calls `engine.run.start`, and heavy processors are run-once jobs in their own lane. The engine's approval queue and its tick are not used.
- **Quarantine, the dedupe key, inline payloads and `occurred_at`.** These are in #828, inside `admit_in`. Files use the dedupe key (the object's id) and none of the other three: a file of a type the registry does not know is admitted as `file.generic` (E8-10), so no file is quarantined. The end of a quarantined envelope's 30 days is applied by task B0. The first door that admits something other than a stored file (the Bale path or form intake) is their first caller.

**Part A is done when** #828 is merged with the founder's `core-change` label and its own tests pass, and task B0 is merged.

## Part B: files are envelopes

**Architecture:** The storage code keeps its tables, its ids and its routes. When a stored object becomes `ready`, the same transaction admits one envelope of payload kind `blob` whose `blob_id` is the object's id (unique: one envelope per object). `storage_object.id` stays the id every existing link uses, so `/media/<id>`, downloads and share links answer as before. The asset library, when its own lane builds it, keeps its own id and points at the object id; it can read the envelope through that (R2). Deleting a file tombstones its envelope in the same transaction.

**How the envelope joins the store's transaction, and what names the door.** Today the store's private `mark_ready` opens its own transaction, reads the object's kind and type, sets it `ready` and writes `storage.uploaded`. It stays private and keeps its own transaction. Three things change:

- **The door is a value of a closed list in the store** (`storage::Door`, in `storage/door.rs`), one per row of the table below, each with the id of its registered channel. It is given by the code path that takes the upload, never read from the request: `put_small` gains a `door` argument and `StartUpload` a `door` field. The dashboard's storage routes name `dashboard.upload` for a signed-in dashboard user storing under the site's own subject, `dashboard.for_member` for a dashboard user storing under another subject, and `member.upload` for an end user; the pack code names `pack.apply`.
- **The door is written on the object's row when the row is inserted** (the new `storage_object.door` column). A file sent in parts is started in one request and finished in another, so the door is fixed by the request that started it, and the request that finishes it cannot change it.
- **`mark_ready` reads the door with the kind and type it already reads, and calls the spine's `admit_in` on its own open transaction**, before it commits, under the store's own command name and as the store's door actor (A12). It gains one argument, the hash when it is already known. The envelope's dedupe key is the object's id, so a second admit of the same object returns the first envelope. The principal recorded is the actor of the call that makes the file ready. If the admit fails, the transaction rolls back and the object is still `uploading`; `put_small` and `complete_upload` then clean up as they do today when a later step fails (the stored bytes and any image variants are deleted, the row is marked deleted, the wallet hold is released).

**Tech stack:** Rust (`crates/core/src/envelope`, `crates/core/src/storage`, `sha2`), SvelteKit dashboard.

### The doors files come through, and what each stamps

| Door (channel) | Who | Trust | Sensitivity of what comes through |
|---|---|---|---|
| `dashboard.upload` | a signed-in dashboard user, for the site's own files | `verified` | `personal` for a private file; `public` for an image for the public site |
| `dashboard.for_member` | a dashboard user uploading into a member's space | `verified` | `personal` |
| `member.upload` | a signed-in end user (member), into their own space, as they can today | `external` | `personal` |
| `pack.apply` | the operator's pack | `internal` | `public` for a site image, `personal` for a private file |
| `before_envelope` | files stored before this stage, under the site's own subject | `verified` | `public` for a site image, `personal` for everything else |
| `before_envelope.other` | files stored before this stage, under any other subject | `external` | `personal` |

How the spine's two rules give this table: each file type's default trust is `internal`, so the door's ceiling decides the trust. The types `file.private` and `file.generic` default to `personal` and `media.image` to `public`; the doors `dashboard.upload`, `pack.apply` and `before_envelope` default to `public`, the other three to `personal`; the stricter wins. A door has one ceiling, which is why files from before this stage have two doors.

A private file starts `personal` because an owner's private file is as likely a photo of a person or a scan of a document as a price list; the owner can lower it to `business` with one confirmation.

**Files stored before this stage.** An object's row records its subject and not who uploaded it. So an old file's envelope names no person: its principal kind is `system` and its principal id is empty, its channel is one of the two `before_envelope` doors, and its trust comes from its subject as in the table. The Files screen shows it as «از قبل اینجا بود», not as uploaded by a named person.

**Doors that are not registered in this stage.** A door that does not exist yet has no channel registered, and a file cannot claim it.

- `form.upload` (a visitor's file through a form): its name is reserved for #450; trust `external`, default `personal`.
- `agent.file` (a file a run makes for its owner): no code path stores a file for a run today, so the door is not registered. When it is, trust is `agent`, and the label is the strictest label of everything the run read, taken from the run's own record of its reads and not from what the run says its sources were. The door waits until runs keep that record.

### Global constraints for Part B

- No route, id or URL that serves a file today changes. A site upgraded with files already stored serves every one of them as before, and a link that was live before the upgrade stays live.
- One envelope per stored object, written in the transaction that makes the object `ready`. If that write fails, the upload fails and nothing is left (see above). There is never a ready file without an envelope after this stage.
- Trust and sensitivity are derived at the door. A label is changed only by a person: raising needs no confirmation, lowering needs one, and both are events with names and labels only.
- **Raising a label ends what the old label allowed.** Raising a file to `personal` or stricter revokes every live public link of that file in the same transaction, as deleting the file does. The owner can make a new link with the confirmation. An image for the public site must be `public`: raising its label is refused with a message that says to remove the image from the site instead.
- **A person may make a private file less private, or share it by a public link, with one recorded confirmation** (answered by the founder, 2026-12-22). The confirmation comes from a person only: a signed-in dashboard user, or a member acting on their own file where members can share today. An agent, a run or the system cannot give it, an agent cannot ask for it through the inbox, and the store keeps refusing an agent that asks for a link, as it does today.
- The hash is computed from the bytes the store holds, never taken from the caller. A file sent in one piece is held in memory by `put_small`, so it is hashed there, after a picture is re-encoded and before it is written. A file sent in parts goes straight to the store, so its hash is computed afterwards by a run-once job (ADR 0042, in the lane for heavy work) that reads the stored bytes back in ranges, never whole into memory, and reports progress so its lease is renewed; until then the envelope is `received` and has no hash. On the cloud target that read is from the site's own bucket. The job reads through the blob store port, which is the one stated exception to "a command never calls a provider".
- **A picture loses its metadata on both paths.** `put_small` re-encodes every picture with its metadata (EXIF, GPS) removed. A picture sent in parts gets the same treatment in `complete_upload`: after the parts are joined and before the object is ready, a picture within the re-encoding limit (`media::MAX_SOURCE_BYTES`) is read back, re-encoded by the same function and written over the same key, and its real size is the size after re-encoding. Its bytes are then in memory, so it is hashed at once and admitted with its hash, without the job. A private picture in parts that cannot be re-encoded (larger than the limit, or it does not decode) is kept, as it is today, but its envelope starts at `location`, which the spine ranks stricter than `personal`, and the share confirmation for it says that the picture may carry the place it was taken. An image for the public site that cannot be re-encoded is refused, as it is today.
- The labels are checked where a file leaves: making a public link for a file that is `personal` or stricter needs the person's confirmation, which is recorded; an image for the public site must be `public`.
- No filename, hash, owner id or byte of content in an event, a log or an error. Events carry the envelope id, type, state, trust and sensitivity.
- **What is stored about a person, and how it is erased.** The envelope row holds the principal (the id of the dashboard user or the end user; empty for a file from before this stage), the subject, the times, the mime type, the size, the content hash, and the id of the object, whose row holds the filename. Deleting the file, by a person or by retention, tombstones the envelope in the same transaction: the id, type, state, labels and times stay; the subject and the hash are cleared and the principal id is set to the empty string. The object's id stays on the envelope so that the two rows are removed together. The bytes, image variants and share links go as they do today. The object's own row is kept for 30 days before it is removed, and its `filename` and `subject_id` columns are `NOT NULL`. At the delete, this stage writes the empty string to both. No live row can hold an empty string in either column (a stored filename is never empty and a subject id has at least one character), so the value cannot be mistaken for a real name or a real owner, and a deleted row is already left out of quotas and lists. A tombstoned envelope row is removed 30 days later with the object's row. What stays as it is today: the upload's event (actor, type and size, no name or content), the finished job rows that name an envelope id for 30 days, and backups, which follow the backup's own rule. An export of a person's data (ADR 0017) includes their files' envelope rows. A file type is kept until deleted (`retention_days` of zero); a keep-until date, where a stricter source sets one, can only be shortened.
- Both deploy targets; no new dependency; no network beyond the site's own store.
- Kernel rules of the lane: a claim file per pull request, the founder's `core-change` label (agents never apply it), fixtures, and every query of the envelope tables in `crates/core/src/envelope/sqlite.rs`.

### Review focus for Part B

1. An upload that fails between the object becoming ready and the envelope's write: neither exists afterwards.
2. The same bytes uploaded twice by the same person: two objects, two envelopes, the same hash; the second is reported as "already here" and nothing is blocked or merged.
3. A file's envelope from before this stage: created once by the upgrade job; a second run of the job adds none; the file was served throughout and its live links still answer.
4. A share link for a `personal` file without the confirmation is refused; with it, it is made and the confirmation is in the event log. An agent is refused with or without it.
5. Deleting a file and uploading the same bytes again: the new envelope has no link to the tombstoned one, the tombstoned one holds no hash and no principal, and the deleted object's row holds no filename and no subject.
6. A newly uploaded large file whose hash job has not run yet can be downloaded by its owner, and cannot be given to a model or shared by a public link until it is `admitted`. A file from before this stage keeps sharing as it does today while its envelope is still being made.
7. Raising a file with a live public link to `personal`: the link stops answering in the same transaction.
8. A photo with location data sent in parts: the stored bytes hold no location data, as for one sent in one piece.
9. A file started through one door and finished by another caller keeps the door it was started through.
10. Before the first envelope row exists on a real site, task B0 is merged: keep-until and quarantine are applied and erase has its callers.

---

### Task B0: Before the first real row

Three things come before the first envelope row exists on a real site. Two are built here, as follow-ups to the spine in `crates/core/src/envelope/`, and merge before task B2. The third binds the pull request that brings back the artifact path.

**Files:** `crates/core/src/envelope/` (`mod.rs`, `sqlite.rs`, a new `sweep.rs`), `crates/server/src/app.rs` (declare the job and the subscription), `crates/server/tests/kernel_invariants.rs` (fixtures); the claim file `crates/core/line-budget/575-envelope-keep-until.txt`; test `crates/core/tests/envelope.rs`.

- **Keep-until and quarantine are applied.** A kernel job `envelope.sweep`, on an interval (ADR 0031), tombstones every envelope whose keep-until date has passed, which includes a quarantined envelope at the end of its 30 days, and removes a tombstoned row 30 days after that. An envelope that names a stored object is ended through the store's own delete, so its bytes, variants and links go with it. It works in batches and is safe to run twice.
- **Erase gets a caller.** `tombstone_in` is called by the sweep above, by the store's `mark_deleted` when the owner deletes what the envelope carried (task B2), and by a subscription on `end_user.erased` and `end_user.purged` that runs a system command `envelope.erase_subject`: it tombstones every envelope whose subject is that person, through the store's delete where the envelope names a stored object.
- **A rejected or expired artifact loses its text.** No code writes an artifact until stage 9, so no artifact row can exist before then. The rule is stated in Part A ("Artifacts and links") and is a condition of the pull request that brings the artifact path back: that pull request ships `envelope.settle_artifact` and its two subscriptions together with the first code that stores an artifact.

The `KERNEL.md` row already carries its review date, 2027-02-20, from #828; this task does not touch it.

- [ ] Tests first: `an_envelope_past_its_keep_until_is_tombstoned`; `a_quarantined_envelope_is_gone_after_its_30_days`; `a_tombstoned_row_is_removed_30_days_later`; `the_sweep_ends_a_file_through_the_store`; `erasing_a_person_tombstones_their_envelopes`; `the_sweep_twice_changes_nothing`.
- [ ] Implement, run `cargo test -p karb-core` and the two server safety tests, commit `feat(core): the envelope applies keep-until and erases on request (#575)`.

### Task B1: File types and upload doors

**Files:** a second migration (the `door` column on `storage_object`, the unique index on `envelope (blob_id)` where it is set) with its checksum file; create `crates/core/src/storage/door.rs` (`Door`, the file receptors and channels); modify `crates/server/src/app.rs` (add the store's declarations to the registry that `modules.envelopes()` builds), `crates/server/tests/envelope_dark.rs`; the claim file `crates/core/line-budget/575-envelope-files.txt`; test `crates/core/tests/envelope_files.rs`.

**Interfaces:** receptors `file.private`, `media.image` and `file.generic` (the fallback for a stored object of any other type, so no upload is refused for its type alone), each inbound, with an inline cap of zero, default trust `internal`, its default sensitivity, `retention_days` of zero, and `allowed_channels` set to the file doors; `storage::Door` and one channel per registered door, each with its trust ceiling and default sensitivity as in the doors table. The spine's `Trust`, `Sensitivity`, `State`, `Envelope` and `inherit` are used as shipped.

- [ ] Tests first: each row of the doors table gives its trust and its label; a channel's ceiling wins over a type's default; the stricter of the channel's and the type's label wins; an unregistered channel (`form.upload`, `agent.file`) cannot be claimed; a file type the registry does not know falls to `file.generic`; no module's actor holds `envelope:admit:<type>` for a file type. The dark tests change once: `a_booted_site_declares_only_the_file_doors` replaces `a_booted_site_declares_no_channel_and_no_type` (a fresh site still holds no envelope row), and `no_command_and_no_route_admits_an_envelope` is kept as it is.
- [ ] Implement, run, commit `feat(core): file types and upload doors for the envelope (#575)`.

### Task B2: A ready file is an admitted envelope

**Files:** modify `crates/core/src/envelope/admit.rs` (the hash of a stored object becomes optional), `crates/core/src/envelope/sqlite.rs` (`set_hash_in`; `tombstone_in` also blanks a stored object's principal id and hash), `crates/core/src/storage/mod.rs` (`put_small`, `StartUpload`, `start_upload`, `complete_upload`, `mark_ready`, `mark_deleted`, the sweep), `crates/core/src/storage/blob.rs`, `local.rs` and `crates/providers/s3` (a ranged read on the blob store port), the upload routes in `crates/server/src/api/storage.rs` and the pack code in `crates/server/src/pack.rs` (name the door), `KERNEL.md` (the row's consumers column names files); test `crates/core/tests/envelope_files.rs`, and the storage suites with only the new argument added.

**Interfaces:**
- `mark_ready` calls the spine's `admit_in(conn, ctx, registry, command, NewEnvelope)` on its open transaction: the source is the channel id of the object's `Door`, the dedupe key is the object's id, the principal is the uploader, and `ctx` is the store's door actor, which holds `envelope:admit:<type>` for the three file types. No trust or sensitivity argument exists. `Payload::Blob`'s `content_hash` becomes `Option<String>`: with a hash the envelope is `admitted`, without one it is `received`. `admit_in` keeps its `envelope:admit:<type>` check.
- `put_small` hashes the bytes it holds, after re-encoding. `complete_upload` re-encodes a picture within the limit and hashes it; any other file in parts is admitted as `received`.
- A run-once job `envelope.hash_blob {envelope_id}` for a file in parts that was not hashed at once: reads the stored bytes in ranges, writes the hash, moves the envelope from `received` to `admitted`. Keyed by the envelope id, so it runs once.
- `mark_deleted` calls the spine's `tombstone_in` on its open transaction and writes the empty string to the row's `filename` and `subject_id`; `delete` and the retention sweep reach it as they do today.

- [ ] Tests first: `a_ready_file_has_exactly_one_envelope`; `a_second_admit_of_one_object_returns_the_first`; `a_failed_admit_fails_the_upload_and_leaves_nothing` (Review focus 1); `the_hash_is_of_the_stored_bytes`; `a_file_in_parts_is_received_then_admitted_by_the_job`; `a_photo_in_parts_loses_its_location_data` (Review focus 8); `a_private_picture_that_cannot_be_re_encoded_starts_at_location`; `the_door_is_fixed_when_the_upload_starts` (Review focus 9); `the_door_is_not_read_from_the_request`; `an_uploader_holds_no_envelope_permission`; `the_principal_is_the_uploader_not_the_store`; `delete_tombstones_in_the_same_transaction`; `a_tombstoned_file_holds_no_hash_and_no_principal`; `a_deleted_row_holds_no_filename_and_no_subject`; `no_filename_or_hash_in_any_event`; the spine's own tests and the existing storage and media tests pass.
- [ ] Implement, run `cargo test -p karb-core` and the server's storage tests, commit `feat(core): every stored file is admitted as an envelope with its origin and hash (#575)`.

### Task B3: Files stored before this stage

**Files:** `crates/core/src/storage/backfill.rs`, one line in `crates/server/src/app.rs` (schedule it once at boot as a run-once job); test in `crates/server/tests/`.

- A job walks ready objects that have no envelope, in batches, admits each through `before_envelope` or `before_envelope.other` by its subject, as the system actor with an empty principal id, and queues its hash job. It can be stopped and continued, and reports progress (ADR 0042). At boot it is scheduled only if at least one ready object has no envelope, so a finished site schedules nothing.
- It revokes no link and changes no label a person set: a link that was live before the upgrade stays live.
- A picture from before this stage that was sent in parts (its row has a part size) and is within the re-encoding limit is re-encoded by its hash job before it is hashed, so it loses its metadata like a new one. One that cannot be re-encoded starts at `location`.

- [ ] Tests first: `backfill_runs_once` (Review focus 3); `files_are_served_while_it_runs`; `a_stopped_backfill_continues`; `an_old_file_names_no_person`; `an_old_file_of_another_subject_is_external`; `backfill_keeps_live_links`.
- [ ] Implement, run, commit `feat(core): files from before the envelope get one, in the background (#575)`.

### Task B4: The labels where a file leaves

**Files:** modify `crates/core/src/storage/mod.rs` (`create_share`, `media_url`), the share route, `crates/core/src/envelope/sqlite.rs` (`set_sensitivity_in`, `of_blob_in`), `crates/core/src/envelope/mod.rs` (the command and the read); the claim file `crates/core/line-budget/575-envelope-labels.txt`; tests.

- `create_share` for an envelope at `personal` or stricter requires `confirm_private: true` from a person, and writes the confirmation as an event. It refuses an agent, as it does today, whatever is sent. A new upload's envelope that is still `received` cannot be shared; an object from before this stage that has no envelope yet, or whose envelope is still `received`, is shared as today.
- A command `envelope.set_sensitivity {id, to, confirm?}`, for a signed-in dashboard user with the file's write permission. Its autonomy is `Never`: an agent cannot run it and cannot ask for it through the inbox. Raising needs no confirmation; lowering needs `confirm: true`, which is recorded in the event. Raising to `personal` or stricter revokes the file's live links in the same transaction. Raising an image for the public site above `public` is refused. A member changing the label of their own file is not in this stage.
- A read `envelope.of_object {object_id}` returns the labels, the origin and whether the same hash exists elsewhere for the same subject; permission of the file's read.

- [ ] Tests first: Review focus 4, 6 and 7; `an_agent_cannot_change_a_label`; `an_agent_cannot_propose_a_label_change`; `lowering_without_the_confirmation_is_refused`; `a_public_site_image_must_be_public`.
- [ ] Implement, run the two server safety tests, commit `feat(core): a private file is not shared by a public link without being asked (#575)`.

### Task B5: The Files screen

**Files:** the dashboard's files route and its API helper; tests.

- Each file shows its origin mark and its privacy label («عمومی», «کاری», «شخصی», …), with a control to change the label. Lowering shows the confirmation; raising a file that has a live link says the link will stop working.
- On upload, «این فایل قبلاً اینجاست» with a link to the earlier one when the hash matches (Review focus 2).
- The share dialog shows the confirmation for a private file.
- The word "envelope" does not appear on the screen.

- [ ] Tests first, implement, `pnpm -C web/dashboard check` and `test`, commit `feat(dashboard): each file shows where it came from and how private it is (#575)`.

### Task B6: The record

- [ ] Add to `docs/adr/0575-envelope.md`, which #828 created: files as the first consumer, the doors table, the additions of Part A's table (A1 to A18), what is stored about a person and how it is erased, and what task B0 built. The program file's ledger gets the measured kernel lines of each pull request.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Part B is done when** (the design's phase 2 test, as far as it applies here): an old `/media/<id>` still serves; every ready file on an upgraded site has one envelope; and the ten review points hold.

## Pull requests

Four, in order. Each changes the kernel and needs the founder's `core-change` label, which agents never apply.

1. **#828, the spine, dark.** Already written: tables, the in-process door, the registry, no command. Merged by the founder's exception (E8-11). This plan adds nothing to it.
2. **Before the first real row:** task B0. Still dark: no door is declared.
3. **Files admitted:** tasks B1 to B3. Nothing visible changes.
4. **The labels and the screen:** tasks B4 to B6.

## Not here

- What returns with its first caller in "What the phase 0 plan's later parts are now" above: `envelope.send` and the outbox on envelopes, the artifact path with `envelope.accept_artifact`, where a model call on labelled content may go, a door for inline payloads.
- Reading a file: OCR, vision, transcription, search by meaning, and the `envelope_reader` role (stage 9). The rule for what may go to an online model is in the stage 9 plan.
- The Bale photo and voice path (`2026-12-18-envelope-phase1-bale-path.md` stands; it follows stage 9's local model). It is the first module to declare a door through `core::sdk`.
- Moving the forms onto envelopes (the design's phase 4).
- The asset library's screens (its own lane), the large-file sharing module (#447), form uploads (#450: only its channel name is reserved), files made by a run (the `agent.file` door).
- Sensors, streams, MCP and A2A projections (the design's phase 5).

## Decisions for the founder

No decision is open: every row this plan raised is settled, and the list below records each answer.

| # | Question | Options | Default |
|---|---|---|---|

### Settled

- **E8-1, which proof comes first.** Files; the Bale photo and voice path follows once a local model is chosen (stage 9). Source: the program's Revision 1, stage 8 ("files first"), `2026-12-20-ai-native-primitives.md`, 2026-12-20.
- **E8-2, how an artifact is accepted.** Through the one proposal store and the inbox; the envelope keeps no reject command and no queue of its own. Source: decision R1 of the program, accepted by the founder on 2026-12-20, and ADR 0037. The spine ships the `envelope_artifact` table and no artifact code; `envelope.accept_artifact`, which the inbox runs, returns with stage 9.
- **E8-3, the site's AI setting.** It stays `off`, `online`, `local_only`. Source: decision W4 of `2026-12-22-ai-lane-parallel-packages.md`, accepted by the founder on 2026-12-22. The rule "never online" for pictures, sound and personally-labelled files is stated in the stage 9 senses plan; redacted text keeps going online as it does today.
- **E8-4, a large file before its hash is computed.** It cannot be shared publicly or given to a model until the background job has finished. Source: an engineering choice of this plan.
- **E8-5, the same file arriving twice.** Both are kept and the screen says "already here". Source: an engineering choice of this plan.
- **E8-6, files stored before this stage.** Each gets an envelope in the background, naming no person and with trust taken from its subject. Source: an engineering choice of this plan.
- **E8-7 and E8-9, lowering a file's privacy label, and a public link for a private file (one answer).** An owner may make a private file less private or share it by a public link, with one recorded confirmation, by a person only, never an agent. Source: answered by the founder, 2026-12-22, as relayed by the supervisor session.
- **E8-8, the word on screen.** No word: the Files screen shows origin and privacy, and "envelope" stays a code name. Source: a wording choice of this plan.
- **E8-10, a file of a type the registry does not know.** Admitted as a generic file with the door's trust, so no upload that works today starts failing. Source: an engineering choice of this plan.
- **E8-11, the kernel's two-consumer rule.** "Merge dark now": the spine of #828 (its three tables, the in-process `admit_in` and `inherit`, the registry offered through `core::sdk`, no command registered; 824 kernel lines) enters the kernel now, dark, by the founder's exception to the two-consumer rule, with a `KERNEL.md` row whose review date is 2027-02-20. Files then build on it as its first consumer. The question put to the founder was "Envelope spine (#828): merge it dark into the kernel now, or hold it and build it inside file storage with files?". Source: answered by the founder, 2026-12-22, in the `contract-crate` session, as relayed by the supervisor session.
