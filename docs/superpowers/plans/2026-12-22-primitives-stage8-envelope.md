# Stage 8: the envelope, first phase (files). Plan

> **For agentic workers:** this plan is not built yet. **Working gate:** nothing of the envelope is built before the founder's own sites are ported, and files come after the platform work in the founder's order of work (FD-42). The gate holds until the founder says otherwise. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H8 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #575 (envelope code), #627 (every way in and out) · **Box:** 1 (the kernel) for the code, 3 (customer space) for the data.

**Goal:** Every file that enters a business's space gets, at the door, an identity, an origin, a trust level and a content hash that nothing later can change, and a sensitivity label that only a person can lower, on the record. Files are the first thing to carry them, and this stage builds only what files use.

**For a business owner:** on the Files screen every file says where it came from («خودتان بارگذاری کردید», «یکی از اعضا فرستاد», «همراه قالب», «از قبل اینجا بود») and how private it is. A file that is already there is recognised when it arrives again. A file a member sent is never treated like one the owner uploaded, and a private file is not shared by a public link without the owner being asked. This is also what lets the assistant later read a photo or a PDF safely (stage 9).

## What already stands

The design and two plans are merged and are the authority for the envelope as a whole; this plan does not repeat them:

- `docs/superpowers/specs/2026-12-18-envelope-design.md` (the design; the founder's three decisions of 2026-12-18: the spine lives in the kernel, migration is one door at a time, the first proof is a thin path through Bale).
- `docs/superpowers/plans/2026-12-18-envelope-phase0.md` (the whole spine: tables, `envelope.admit`, `envelope.send`, receptors and channels, policy inheritance, artifacts and links).
- `docs/superpowers/plans/2026-12-18-envelope-phase1-bale-path.md` (a photo or voice note through Bale).

Since those were written, the program has added pieces they could not name: the proposal store and the inbox (ADR 0037), jobs that run once and in lanes (ADR 0042), versioned documents (ADR 0043), runs with an owner (ADR 0051), the AI gate (ADR 0052), subscriptions (ADR 0049), and new rules for migrations, kernel line claims and storage behind a port (#758, #719). The program also set the order "files first" (Revision 1, stage 8, 2026-12-20) and settled the two file ids (R2).

**When it is built.** The phase 0 plan's gate holds: nothing of the envelope is built before the founder's own sites are ported. After that, files follow the platform work in the founder's order (FD-42). This is the working gate until the founder says otherwise; it is one gate, and no part of this plan starts ahead of it.

**What enters the kernel, and when.** The kernel's rule is two consumers to enter (`KERNEL.md`), and the founder has confirmed that the envelope gets no exception: it does not enter the kernel before something uses it. So this stage does not ship the spine on its own. It builds the parts of the spine that files call, inside file storage (`crates/core/src/storage`, which is kernel code already), in the same pull request as the first files tasks. No `KERNEL.md` row is added until a second consumer exists.

**So this plan is two things:** which parts of the phase 0 plan are built here and how they change (Part A), and the plan for the files phase (Part B), which the design calls phase 2 and the program moves to the front. They are built together.

## Part A: the part of the spine that files use

From `2026-12-18-envelope-phase0.md`, this stage builds five things: the `envelope` table and its types, the type and channel registry, label inheritance (`inherit`), admitting an envelope, and tombstoning one. Where this table and that plan differ, this table wins.

| # | The phase 0 plan says | Now |
|---|---|---|
| A1 | Migration `0027_envelope.sql` with a line in `FROZEN.sha256` | A migration named by its UTC time, with its own checksum file under `frozen/`, and the table name `envelope` reserved in `module.rs` (`crates/core/migrations/README.md`). It creates one table, `envelope`, with a unique index on `blob_id` where it is set, and adds one nullable column, `door`, to `storage_object` |
| A2 | Raise `CORE_LINE_BUDGET` by the measured lines plus 10 | One claim file, `crates/core/line-budget/575-envelope-files.txt`, with the measured lines (`crates/core/line-budget/README.md`) |
| A3 | ADR 0030 | `docs/adr/0575-envelope.md`: a record's number is its issue's number (`docs/adr/README.md`); no row added to the README's table |
| A4 | A module `crates/core/src/envelope/`, SQL inside each command file | A module inside file storage, `crates/core/src/storage/envelope/` (`types.rs`, `registry.rs`, `policy.rs`, `admit.rs`, `sqlite.rs`). All envelope SQL is in `sqlite.rs`, reached through `*_in` functions that join the caller's transaction; nothing new in `sdk.rs` that shows `sqlx` (#719, as `document/sqlite.rs` does). The module moves to `crates/core/src/envelope/` when its second consumer arrives |
| A9 | Fixtures and safety lists not named | Each new command has its fixture in `crates/server/tests/kernel_invariants.rs`; reads are in `READS`; the test `no_public_route_admits_an_envelope_yet` stays: no public route and no command a visitor can run admits an envelope |
| A10 | `KERNEL.md` row with consumers "intake, outbox, files" | No row in this stage. Files are the one consumer, and the code is part of file storage. The row is written, as `proposed` with its 60-day review date from that day, by the pull request that brings the second consumer (the Bale path, the outbox or form intake) |
| A11 | A receptor has one default sensitivity | A channel has a default sensitivity too, and the stricter of the channel's and the receptor's wins (this is what `inherit` is used for in this stage). One type has one definition everywhere: `media.image` is defined once, and a later Bale channel's default (`personal`) makes a Bale photo personal without a second definition |
| A12 | `envelope.admit`, a command with an input parsed from the caller (task 4) | An in-transaction function, `admit_blob_in`, called only by the store. It takes the door from the store and has no trust or sensitivity argument, so neither can be supplied by a caller. The event is `envelope.admitted` with `{type, state, trust, sensitivity}`. The command `envelope.admit`, with its permission, its dedupe key and its inline payload, is not built here |
| A13 | Tables `envelope`, `envelope_artifact`, `envelope_link` and a column on `outbox` (task 1) | Only `envelope`. Its columns for the principal id, the subject, the hash and the object reference can be empty, so that a tombstone can clear them. `caused_by` and `run_id` are kept as columns and are empty for every file in this stage |

The phase 0 plan's review points 2 and 3 apply as written (no payload text in an event; a channel's ceiling wins over a receptor's default). Its points 1, 4 and 5 belong to parts that are not built here.

### Not in this stage; returns with its first consumer

These parts of the phase 0 plan are not deleted. Each is built by the pull request that brings its first caller, with the change noted here.

- **`envelope.send`, the outbound door, and the `envelope_id` column on `outbox`.** They return when the outbox moves onto envelopes (the design's phase 3). `envelope.send` stays `Ask`. Whether an owner can let a workflow send without asking is a question for the bounded-autonomy plan (package K), which is still a draft; until that plan is accepted, nothing declares `envelope.send` as something an owner can pre-approve.
- **Artifacts and links (`envelope_artifact`, `envelope_link`, `envelope.propose_artifact`).** They return with understanding (stage 9). There is one approval primitive (ADR 0037, decision R1), so there is no `envelope.decide_artifact` and no second queue: a processor stores its artifact as `proposed` under the envelope's own policy and asks through `Proposals::submit` for `envelope.accept_artifact {artifact_id, hash}`, an `Ask` command with a dry run that shows the artifact. Approving in the inbox runs that command and the artifact becomes `accepted`. Rejecting a proposal, and letting one expire, run no command: they write the events `proposal.decided` and `proposal.expired`. So the envelope module declares two subscriptions (ADR 0049), one on each event, that run a system command `envelope.settle_artifact`. It loads the proposal named by the event, does nothing unless the proposal's command is `envelope.accept_artifact`, and moves the artifact from `proposed` to `rejected` or `expired`. It is safe to run twice. An artifact takes its file's label when it is made, follows every later change of that label in the same transaction, and is deleted, not tombstoned, with its file.
- **The routing function `ai_route` (task 3).** It returns with stage 9, which wires it into the "decide" step of the AI gate (ADR 0052). Its modes are the gate's three, `off`, `online`, `local_only` (W4); the design's four modes and the tests written for them are dropped. The rule "never online" covers pictures, sound and files that carry a label of `personal` or stricter, and is stated in the stage 9 senses plan (`docs/superpowers/plans/2026-12-22-primitives-stage9-senses.md`, a separate draft pull request), not here. Text with personal data replaced keeps going online in `online` mode as it does today; nothing in this stage changes the gate.
- **Picking up an admitted envelope.** When understanding is built (stage 9), a subscription on `envelope.admitted` calls `engine.run.start`, and heavy processors are run-once jobs in their own lane. The engine's approval queue and its tick are not used.
- **Quarantine, the dedupe key, inline payloads and `occurred_at`.** They return with the first door that admits something other than a stored file (the Bale path or form intake).

**Part A is done when** these hold, as part of Task B1 and B2's tests: no caller can supply trust or sensitivity; a channel's ceiling wins over a receptor's default; the stricter of two default labels wins; and no filename, hash or payload text is in any event.

## Part B: files are envelopes

**Architecture:** The storage code keeps its tables, its ids and its routes. When a stored object becomes `ready`, the same transaction admits one envelope of payload kind `blob` whose `blob_id` is the object's id (unique: one envelope per object). `storage_object.id` stays the id every existing link uses, so `/media/<id>`, downloads and share links answer as before. The asset library, when its own lane builds it, keeps its own id and points at the object id; it can read the envelope through that (R2). Deleting a file tombstones its envelope in the same transaction.

**How the envelope joins the store's transaction, and what names the door.** Today the store's private `mark_ready` opens its own transaction, reads the object's kind and type, sets it `ready` and writes `storage.uploaded`. It stays private and keeps its own transaction. Three things change:

- **The door is a value of a closed list in the store** (`storage::Door`), one per row of the table below. It is given by the code path that takes the upload, never read from the request: `put_small` gains a `door` argument and `StartUpload` a `door` field. The dashboard's storage routes name `dashboard.upload` for a signed-in dashboard user storing under the site's own subject, `dashboard.for_member` for a dashboard user storing under another subject, and `member.upload` for an end user; the pack code names `pack.apply`.
- **The door is written on the object's row when the row is inserted** (the new `storage_object.door` column). A file sent in parts is started in one request and finished in another, so the door is fixed by the request that started it, and the request that finishes it cannot change it.
- **`mark_ready` reads the door with the kind and type it already reads, and calls `admit_blob_in` on its own open transaction**, before it commits. It gains one argument, the hash when it is already known. The principal recorded is the actor of the call that makes the file ready. If the admit fails, the transaction rolls back and the object is still `uploading`; `put_small` and `complete_upload` then clean up as they do today when a later step fails (the stored bytes and any image variants are deleted, the row is marked deleted, the wallet hold is released).

**Tech stack:** Rust (`crates/core/src/storage`, `sha2`), SvelteKit dashboard.

### The doors files come through, and what each stamps

| Door (channel) | Who | Trust | Default sensitivity |
|---|---|---|---|
| `dashboard.upload` | a signed-in dashboard user, for the site's own files | `verified` | `personal` for a private file; `public` for an image for the public site |
| `dashboard.for_member` | a dashboard user uploading into a member's space | `verified` | `personal` |
| `member.upload` | a signed-in end user (member), into their own space, as they can today | `external` | `personal` |
| `pack.apply` | the operator's pack | `internal` | `public` |
| `before_envelope` | files stored before this stage | `verified` when the object's subject is the site itself, `external` for any other subject | `public` for a site image, `personal` for everything else |

A private file starts `personal` because an owner's private file is as likely a photo of a person or a scan of a document as a price list; the owner can lower it to `business` with one confirmation.

**Files stored before this stage.** An object's row records its subject and not who uploaded it. So an old file's envelope has no principal (its principal kind is `unknown`), its channel is `before_envelope`, and its trust comes from its subject as in the table. The Files screen shows it as «از قبل اینجا بود», not as uploaded by a named person.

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
- **A picture loses its metadata on both paths.** `put_small` re-encodes every picture with its metadata (EXIF, GPS) removed. A picture sent in parts gets the same treatment in `complete_upload`: after the parts are joined and before the object is ready, a picture within the re-encoding limit (`media::MAX_SOURCE_BYTES`) is read back, re-encoded by the same function and written over the same key, and its real size is the size after re-encoding. Its bytes are then in memory, so it is hashed at once and admitted with its hash, without the job. A private picture in parts that cannot be re-encoded (larger than the limit, or it does not decode) is kept, as it is today, but its envelope starts at `location`, which this stage ranks stricter than `personal`, and the share confirmation for it says that the picture may carry the place it was taken. An image for the public site that cannot be re-encoded is refused, as it is today.
- The labels are checked where a file leaves: making a public link for a file that is `personal` or stricter needs the person's confirmation, which is recorded; an image for the public site must be `public`.
- No filename, hash, owner id or byte of content in an event, a log or an error. Events carry the envelope id, type, state, trust and sensitivity.
- **What is stored about a person, and how it is erased.** The envelope row holds the principal (the id of the dashboard user or the end user; none for a file from before this stage), the subject, the times, the mime type, the size, the content hash, and a reference to the object, whose row holds the filename. Deleting the file, by a person or by retention, tombstones the envelope in the same transaction: the id, type, state and times stay; the principal id, subject, hash and object reference are set to empty (those four columns allow it). The bytes, image variants and share links go as they do today. The object's own row is kept for 30 days before it is removed, and its `filename` and `subject_id` columns are `NOT NULL`. At the delete, this stage writes the empty string to both. No live row can hold an empty string in either column (a stored filename is never empty and a subject id has at least one character), so the value cannot be mistaken for a real name or a real owner, and a deleted row is already left out of quotas and lists. A tombstoned envelope row is removed 30 days later with the object's row. What stays as it is today: the upload's event (actor, type and size, no name or content), the finished job rows that name an envelope id for 30 days, and backups, which follow the backup's own rule. An export of a person's data (ADR 0017) includes their files' envelope rows. `retention_until` comes from the receptor's default and can only be shortened by a stricter source.
- Both deploy targets; no new dependency; no network beyond the site's own store.
- Kernel rules of the lane: a claim file, the `core-change` label, fixtures, envelope SQL in `storage/envelope/sqlite.rs`.

### Review focus for Part B

1. An upload that fails between the object becoming ready and the envelope's write: neither exists afterwards.
2. The same bytes uploaded twice by the same person: two objects, two envelopes, the same hash; the second is reported as "already here" and nothing is blocked or merged.
3. A file's envelope from before this stage: created once by the upgrade job; a second run of the job adds none; the file was served throughout and its live links still answer.
4. A share link for a `personal` file without the confirmation is refused; with it, it is made and the confirmation is in the event log. An agent is refused with or without it.
5. Deleting a file and uploading the same bytes again: the new envelope has no link to the tombstoned one, and the deleted object's row holds no filename and no subject.
6. A newly uploaded large file whose hash job has not run yet can be downloaded by its owner, and cannot be given to a model or shared by a public link until it is `admitted`. A file from before this stage keeps sharing as it does today while its envelope is still being made.
7. Raising a file with a live public link to `personal`: the link stops answering in the same transaction.
8. A photo with location data sent in parts: the stored bytes hold no location data, as for one sent in one piece.
9. A file started through one door and finished by another caller keeps the door it was started through.

---

### Task B1: The envelope table, file types and channels

**Files:** a migration (the `envelope` table with its unique index on `blob_id`, the `door` column on `storage_object`) with its checksum file; create `crates/core/src/storage/envelope/` (`mod.rs`, `types.rs`, `registry.rs`, `policy.rs`, `sqlite.rs`); modify `crates/core/src/module.rs` (reserve the table name), `crates/server/src/app.rs` (register the types and channels at boot); the claim file `crates/core/line-budget/575-envelope-files.txt`; test `crates/core/tests/envelope_files.rs`.

**Interfaces:** `Trust`, `Sensitivity` (with `location` ranked stricter than `personal`), `State` and the `Envelope` row; `inherit`; receptors `file.private`, `media.image` and `file.generic` (the fallback for a stored object of any other type, so no upload is refused for its type alone), each with its inline cap of zero, its default sensitivity and its retention default; `storage::Door` and one channel per registered door, each with its trust ceiling and default sensitivity.

- [ ] Tests first: a channel's ceiling wins over a receptor's default; the stricter of the channel's and the receptor's default label wins; an unregistered channel (`form.upload`, `agent.file`) cannot be claimed; a file type the registry does not know falls to `file.generic`.
- [ ] Implement, run, commit `feat(core): the envelope table, file types and upload doors (#575)`.

### Task B2: A ready file is an admitted envelope

**Files:** modify `crates/core/src/storage/mod.rs` (`put_small`, `StartUpload`, `start_upload`, `complete_upload`, `mark_ready`, `mark_deleted`, the sweep), `crates/core/src/storage/blob.rs`, `local.rs` and `crates/providers/s3` (a ranged read on the blob store port), `crates/core/src/storage/envelope/admit.rs` (`admit_blob_in`, `tombstone_in`), the upload routes in `crates/server/src/api/storage.rs` and the pack code in `crates/server/src/pack.rs` (name the door); test `crates/core/tests/envelope_files.rs`, and the storage suites with only the new argument added.

**Interfaces:**
- `pub(crate) async fn admit_blob_in(conn, ctx, door: Door, object: &StoredObject, hash: Option<&str>) -> anyhow::Result<EnvelopeId>`, called by `mark_ready` on its open transaction. No trust or sensitivity argument.
- `put_small` hashes the bytes it holds, after re-encoding. `complete_upload` re-encodes a picture within the limit and hashes it; any other file in parts is admitted as `received`.
- A run-once job `envelope.hash_blob {envelope_id}` for a file in parts that was not hashed at once: reads the stored bytes in ranges, writes the hash, moves the envelope from `received` to `admitted`. Keyed by the envelope id, so it runs once.
- `mark_deleted` calls `tombstone_in` on its open transaction and writes the empty string to the row's `filename` and `subject_id`; `delete` and the retention sweep reach it as they do today.

- [ ] Tests first: `a_ready_file_has_exactly_one_envelope`; `a_failed_admit_fails_the_upload_and_leaves_nothing` (Review focus 1); `the_hash_is_of_the_stored_bytes`; `a_file_in_parts_is_received_then_admitted_by_the_job`; `a_photo_in_parts_loses_its_location_data` (Review focus 8); `a_private_picture_that_cannot_be_re_encoded_starts_at_location`; `the_door_is_fixed_when_the_upload_starts` (Review focus 9); `the_door_is_not_read_from_the_request`; `delete_tombstones_in_the_same_transaction`; `a_deleted_row_holds_no_filename_and_no_subject`; `no_filename_or_hash_in_any_event`; the existing storage and media tests pass.
- [ ] Implement, run `cargo test -p karb-core` and the server's storage tests, commit `feat(core): every stored file is admitted as an envelope with its origin and hash (#575)`.

### Task B3: Files stored before this stage

**Files:** `crates/core/src/storage/envelope/backfill.rs`, one line in `crates/server/src/app.rs` (schedule it once at boot as a run-once job); test in `crates/server/tests/`.

- A job walks ready objects that have no envelope, in batches, admits each through channel `before_envelope` with no principal, and queues its hash job. It can be stopped and continued, and reports progress (ADR 0042). At boot it is scheduled only if at least one ready object has no envelope, so a finished site schedules nothing.
- It revokes no link and changes no label a person set: a link that was live before the upgrade stays live.
- A picture from before this stage that was sent in parts (its row has a part size) and is within the re-encoding limit is re-encoded by its hash job before it is hashed, so it loses its metadata like a new one. One that cannot be re-encoded starts at `location`.

- [ ] Tests first: `backfill_runs_once` (Review focus 3); `files_are_served_while_it_runs`; `a_stopped_backfill_continues`; `an_old_file_has_no_principal`; `backfill_keeps_live_links`.
- [ ] Implement, run, commit `feat(core): files from before the envelope get one, in the background (#575)`.

### Task B4: The labels where a file leaves

**Files:** modify `crates/core/src/storage/mod.rs` (`create_share`, `media_url`), the share route; tests.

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

- [ ] One ADR, `docs/adr/0575-envelope.md`: the design's invariants as far as files use them, the amendments of Part A, the list of what returns with its first consumer, the doors table, what is stored about a person and how it is erased. No `KERNEL.md` row (amendment A10). The program file's ledger gets the measured kernel lines.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Part B is done when** (the design's phase 2 test, as far as it applies here): an old `/media/<id>` still serves; every ready file on an upgraded site has one envelope; and the nine review points hold.

## Pull requests

Two, in order, each `core-change`, and neither before the working gate opens: Part A with Part B tasks B1 to B3 (files admitted, nothing visible changes); Part B tasks B4 to B6 (the labels and the screen). There is no pull request for the spine alone.

## Not here

- Everything in "Not in this stage; returns with its first consumer" above: the outbound door, artifacts and links, the routing function, quarantine.
- Reading a file: OCR, vision, transcription, search by meaning, and the `envelope_reader` role (stage 9). The rule for what may go to an online model is in the stage 9 plan.
- The Bale photo and voice path (`2026-12-18-envelope-phase1-bale-path.md` stands; it follows stage 9's local model).
- Moving the outbox and the forms onto envelopes (the design's phases 3 and 4).
- A `KERNEL.md` row for the envelope (it comes with the second consumer).
- The asset library's screens (its own lane), the large-file sharing module (#447), form uploads (#450: only its channel name is reserved), files made by a run (the `agent.file` door).
- Sensors, streams, MCP and A2A projections (the design's phase 5).

## Decisions for the founder

No decision is open: every row this plan raised is settled, and the list below records each answer.

| # | Question | Options | Default |
|---|---|---|---|

### Settled

- **E8-1, which proof comes first.** Files; the Bale photo and voice path follows once a local model is chosen (stage 9). Source: the program's Revision 1, stage 8 ("files first"), `2026-12-20-ai-native-primitives.md`, 2026-12-20.
- **E8-2, how an artifact is accepted.** Through the one proposal store and the inbox; the envelope keeps no accept and reject command of its own. Source: decision R1 of the program, accepted by the founder on 2026-12-20, and ADR 0037. Artifacts themselves return with stage 9.
- **E8-3, the site's AI setting.** It stays `off`, `online`, `local_only`. Source: decision W4 of `2026-12-22-ai-lane-parallel-packages.md`, accepted by the founder on 2026-12-22. The rule "never online" for pictures, sound and personally-labelled files is stated in the stage 9 senses plan; redacted text keeps going online as it does today.
- **E8-4, a large file before its hash is computed.** It cannot be shared publicly or given to a model until the background job has finished. Source: an engineering choice of this plan.
- **E8-5, the same file arriving twice.** Both are kept and the screen says "already here". Source: an engineering choice of this plan.
- **E8-6, files stored before this stage.** Each gets an envelope in the background, with no principal and with trust taken from its subject. Source: an engineering choice of this plan.
- **E8-7 and E8-9, lowering a file's privacy label, and a public link for a private file (one answer).** An owner may make a private file less private or share it by a public link, with one recorded confirmation, by a person only, never an agent. Source: answered by the founder, 2026-12-22, as relayed by the supervisor session.
- **E8-8, the word on screen.** No word: the Files screen shows origin and privacy, and "envelope" stays a code name. Source: a wording choice of this plan.
- **E8-10, a file of a type the registry does not know.** Admitted as a generic file with the door's trust, so no upload that works today starts failing. Source: an engineering choice of this plan.
- **E8-11, the kernel's two-consumer rule.** No exception: the envelope does not enter the kernel before something uses it. This stage builds only what files use, inside file storage, and adds no `KERNEL.md` row until a second consumer exists. Source: answered by the founder, 2026-12-22, as relayed by the supervisor session.

**Timing (the working gate, not a founder decision).** Nothing of the envelope is built before the founder's own sites are ported, and files come after the platform work. Source: the gate of `2026-12-18-envelope-phase0.md` and the order of work FD-42; it holds until the founder says otherwise.
