# Stage 8: the envelope, first phases (the spine, then files). Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** H8 of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #628 (program), #575 (envelope code), #627 (every way in and out) · **Box:** 1 (the kernel) for the code, 3 (customer space) for the data.

**Goal:** Everything that enters a business's space gets, at the door, an identity, an origin, a trust level and a content hash that nothing later can change, and a sensitivity label that only a person can lower, on the record. Files are the first thing to carry them. One outbound door exists beside it.

**For a business owner:** on the Files screen every file says where it came from («خودتان بارگذاری کردید», «از فرم سایت», «ساختهٔ دستیار», «همراه قالب») and how private it is. A file that is already there is recognised when it arrives again. A file a visitor sent is never treated like one the owner uploaded, and a private file is not shared by a public link without the owner being asked. This is also what lets the assistant later read a photo or a PDF safely (stage 9).

## What already stands

The design and two plans are merged and are the authority; this plan does not repeat them:

- `docs/superpowers/specs/2026-12-18-envelope-design.md` (the design; the founder's three decisions of 2026-12-18: the spine lives in the kernel, migration is one door at a time, the first proof is a thin path through Bale).
- `docs/superpowers/plans/2026-12-18-envelope-phase0.md` (the spine, shipped dark: tables, `envelope.admit`, `envelope.send`, receptors and channels, policy inheritance, artifacts and links).
- `docs/superpowers/plans/2026-12-18-envelope-phase1-bale-path.md` (a photo or voice note through Bale).

Since those were written, the program has added pieces they could not name: the proposal store and the inbox (ADR 0037), jobs that run once and in lanes (ADR 0042), versioned documents (ADR 0043), runs with an owner (ADR 0051), the AI gate (ADR 0052), subscriptions (package B), and new rules for migrations, kernel line claims and storage behind a port (#758, #719). The program also set the order "files first" (Revision 1, row 8, accepted 2026-12-20) and settled the two file ids (R2).

**So this plan is two things:** the amendments that bring the phase 0 plan up to date (Part A), and a new plan for the files phase (Part B), which the design calls phase 2 and the program moves to the front.

## Part A: the spine, amended

Build `2026-12-18-envelope-phase0.md` task by task, with these changes. Where this table and that plan differ, this table wins.

| # | The phase 0 plan says | Now |
|---|---|---|
| A1 | Migration `0027_envelope.sql` with a line in `FROZEN.sha256` | A migration named by its UTC time, with its own checksum file under `frozen/`, and the three table names reserved in `module.rs` (`crates/core/migrations/README.md`) |
| A2 | Raise `CORE_LINE_BUDGET` by the measured lines plus 10 | One claim file, `crates/core/line-budget/575-envelope-spine.txt`, with the measured lines (`crates/core/line-budget/README.md`) |
| A3 | ADR 0030 | `docs/adr/0575-envelope.md`: a record's number is its issue's number (`docs/adr/README.md`); no row added to the README's table |
| A4 | SQL inside each command file | All envelope SQL in one file, `crates/core/src/envelope/sqlite.rs`, reached through `*_in` functions that join the caller's transaction; nothing new in `sdk.rs` that shows `sqlx` (#719, as `document/sqlite.rs` does) |
| A5 | `envelope.decide_artifact`, a human-only command, accepts or rejects an artifact (task 5) | One approval primitive (ADR 0037, decision R1): a processor stores its artifact as `proposed` in the envelope tables, under the envelope's own policy, and asks through `Proposals::submit` for `envelope.accept_artifact {artifact_id, hash}`, an `Ask` command with a dry run that shows the artifact. Approving in the inbox accepts it; rejecting marks it `rejected`. There is no second queue and no `decide_artifact` |
| A6 | `ai_route(sensitivity, class, mode, local_available)` with four site modes of its own (task 3) | The function stays pure, lives in `envelope/policy.rs`, and in Part A is called by nothing (the spine ships dark). Stage 9 wires it into the "decide" step of the AI gate (ADR 0052), which today takes no sensitivity. Its modes are the gate's: the site keeps the gate's three values, `off`, `online`, `local_only` (W4). `online` lets only what is below `personal` go online; `personal` or stricter goes to a local model or is refused, in every mode. The design's "documents only" becomes a per-kind switch in stage 9 (decision E8-3). The phase 0 tests written for four modes (`documents_only_blocks_media_online` and the four-mode rows of the table test) are replaced by the same table over three modes |
| A7 | (The design:) the engine's approval queue and its tick pick up admitted envelopes | Not in this stage. When understanding is built (stage 9), a subscription on `envelope.admitted` calls `engine.run.start`, and heavy processors are run-once jobs in their own lane |
| A8 | `envelope.send` is `Ask` | Unchanged. It is not grantable under plan K: no grant spec is declared for it |
| A9 | Fixtures and safety lists not named | Each new command has its fixture in `crates/server/tests/kernel_invariants.rs`; reads are in `READS`; writes an agent could reach are `Ask`; the test `no_public_route_admits_an_envelope_yet` stays |
| A10 | `KERNEL.md` row with consumers "intake, outbox, files" | The row names the consumer that exists when the pull request merges: none in Part A (dark), files after Part B. The kernel's rule is two consumers to enter, so this needs the founder's say (decision E8-11); the row carries a review date 60 days from Part A's merge, by which the second consumer (the outbox or the Bale path) is named |
| A11 | A receptor has one default sensitivity | A channel has a default sensitivity too, and the stricter of the channel's and the receptor's wins. One type has one definition everywhere: `media.image` is defined once, and the Bale channel's default (`personal`) makes a Bale photo personal without a second definition |

Everything else in the phase 0 plan stands, including its five review points and its rule that no existing door is moved and no production route calls it.

**Part A is done when** the phase 0 exit test passes: admit refuses a forged trust field, a derived artifact cannot loosen policy, an envelope of an unknown type is quarantined, and no payload text is in any event.

## Part B: files are envelopes

**Architecture:** The storage code keeps its tables, its ids and its routes. When a stored object becomes `ready`, the same transaction (the store's `mark_ready`) admits one envelope of payload kind `blob` whose `blob_id` is the object's id (unique: one envelope per object; Part B's own migration adds that unique index). The door that took the upload decides the channel, and the channel decides the trust ceiling; the caller never supplies trust. The content hash is the SHA-256 of the stored bytes. `storage_object.id` stays the id every existing link uses, so `/media/<id>`, downloads and share links answer as before. The asset library, when its own lane builds it, keeps its own id and points at the object id; it can read the envelope through that (R2). Deleting a file tombstones its envelope in the same transaction.

**Tech stack:** Rust (`crates/core/src/storage`, `crates/core/src/envelope`, `sha2`), SvelteKit dashboard.

### The doors files come through, and what each stamps

| Door (channel) | Who | Trust | Default sensitivity |
|---|---|---|---|
| `dashboard.upload` | a signed-in dashboard user, for the site's own files | `verified` | `business` for a private file; `public` for an image for the public site |
| `dashboard.for_member` | a dashboard user uploading into a member's space | `verified` | `personal` |
| `member.upload` | a signed-in end user (member), into their own space, as they can today | `external` | `personal` |
| `pack.apply` | the operator's pack | `internal` | `public` |
| `agent.file` | a run, for its owner | `agent` | the strictest of the sources it was made from; `business` if none |
| `form.upload` | a visitor (reserved for #450) | `external` | `personal` |
| `before_envelope` | files stored before this stage | `verified` when the object's subject is the site itself, `external` for any other subject | `public` for a site image, `business` for a site file, `personal` for any other subject |

A door that does not exist yet has no channel registered, and a file cannot claim it.

### Global constraints for Part B

- No route, id or URL that serves a file today changes. A site upgraded with files already stored serves every one of them as before.
- One envelope per stored object, written in the transaction that makes the object `ready`. If that write fails, the upload fails and Task B2 cleans up at once: the stored bytes and any image variants are deleted, the row is marked deleted and the quota hold is released. There is never a ready file without an envelope after this stage.
- Trust and sensitivity are derived at the door. The owner may raise a file's sensitivity at any time and may lower it with a confirmation; both are events with names and labels only. A change of label is copied to the file's artifacts in the same transaction, so an artifact is never milder than its file.
- The hash is computed from the bytes the store holds, never taken from the caller. For a file sent in one piece it is computed as it is written. For a file sent in parts, the parts go straight to the store, so the hash is computed afterwards by a run-once job (ADR 0042, in the lane for heavy work) that reads the stored bytes back in ranges, never whole into memory, and reports progress so its lease is renewed; until then the envelope is `received` and has no hash. On the cloud target that read is from the site's own bucket. The job reads through the blob store port, which is the one stated exception to "a command never calls a provider". A picture sent in one piece is re-encoded by the store, so the hash is always of the bytes as stored: the same photo sent by the two paths can have two hashes, and "already here" then stays silent.
- The labels are checked where a file leaves: making a public link for a file that is `personal` or stricter needs a person's explicit confirmation, which is recorded; an image for the public site must be `public`.
- No filename, hash, owner id or byte of content in an event, a log or an error. Events carry the envelope id, type, state, trust and sensitivity.
- **What is stored about a person, and how it is erased.** The envelope row holds the principal (the id of the dashboard user, the end user or the run), the subject, the times, the mime type, the size, the content hash, and a reference to the object, whose row holds the filename. Deleting the file, by a person or by retention, tombstones the envelope in the same transaction: the id, type, state and times stay; the principal id, subject, hash and object reference are cleared. The bytes, image variants and share links go as they do today. Today the object's own row keeps its filename, subject and type for 30 days before it is removed; this stage clears the filename and subject on that row at the delete. An artifact made from a file is deleted, not tombstoned, in the same transaction. A tombstoned envelope row is removed 30 days later with the object's row. What stays as it is today: the upload's event (actor, type and size, no name or content), the finished job rows that name an envelope id for 30 days, and backups, which follow the backup's own rule. An export of a person's data (ADR 0017) includes their files' envelope rows. `retention_until` comes from the receptor's default and can only be shortened by a stricter source.
- Both deploy targets; no new dependency; no network beyond the site's own store.
- Kernel rules of the lane: a claim file, the `core-change` label, fixtures, storage SQL in the storage port's file and envelope SQL in `envelope/sqlite.rs`.

### Review focus for Part B

1. An upload that fails between the object becoming ready and the envelope's write: neither exists afterwards.
2. The same bytes uploaded twice by the same person: two objects, two envelopes, the same hash; the second is reported as "already here" and nothing is blocked or merged.
3. A file's envelope from before this stage: created once by the upgrade job; a second run of the job adds none; the file was served throughout.
4. A share link for a `personal` file without the confirmation is refused; with it, it is made and the confirmation is in the event log.
5. Deleting a file and uploading the same bytes again: the new envelope has no link to the tombstoned one.
6. A newly uploaded large file whose hash job has not run yet can be downloaded by its owner, and cannot be given to a model or shared by a public link until it is `admitted`. A file from before this stage keeps sharing as it does today while its envelope is still being made.

---

### Task B1: File types and channels

**Files:** modify `crates/core/src/envelope/registry.rs` (register at boot), `crates/server/src/app.rs`; test `crates/core/tests/envelope_files.rs`.

**Interfaces:** receptors `file.private`, `media.image` and `file.generic` (the fallback for a stored object of any other type, so no upload is quarantined for its type alone), each with its inline cap of zero, its default sensitivity and its retention default; channels as in the table above, each with its trust ceiling.

- [ ] Tests first: a channel's ceiling wins over a receptor's default; an unregistered channel cannot be claimed; a file type the registry does not know falls to `file.generic`, not to quarantine.
- [ ] Implement, run, commit `feat(core): file types and upload channels for the envelope (#575)`.

### Task B2: A ready file is an admitted envelope

**Files:** a migration (the unique index on `blob_id`); modify `crates/core/src/storage/mod.rs` (`put_small`, `complete_upload`, `delete`, the sweep), `crates/core/src/storage/blob.rs`, `local.rs` and `crates/providers/s3` (a ranged read on the blob store port), `crates/core/src/envelope/admit.rs` (`admit_blob_in`, which joins the storage transaction), the upload routes in `crates/server/src/storage.rs` (pass the channel); test `crates/core/tests/envelope_files.rs`, and the storage suites unchanged.

**Interfaces:**
- `pub(crate) async fn admit_blob_in(conn, ctx, channel: &str, object: &StoredObject, hash: Option<&str>) -> anyhow::Result<EnvelopeId>`.
- A streaming hasher on the write path of a file sent in one piece.
- A run-once job `envelope.hash_blob {envelope_id}` for a file sent in parts: reads the stored bytes, writes the hash, moves the envelope from `received` to `admitted`. Keyed by the envelope id, so it runs once.
- `delete` and the retention sweep call `tombstone_in`.

- [ ] Tests first: `a_ready_file_has_exactly_one_envelope`; `a_failed_admit_fails_the_upload_and_leaves_nothing` (Review focus 1); `the_hash_is_of_the_stored_bytes`; `a_file_in_parts_is_received_then_admitted_by_the_job`; `delete_tombstones_in_the_same_transaction`; `no_filename_or_hash_in_any_event`; the existing storage and media tests pass unchanged.
- [ ] Implement, run `cargo test -p karb-core` and the server's storage tests, commit `feat(core): every stored file is admitted as an envelope with its origin and hash (#575)`.

### Task B3: Files stored before this stage

**Files:** `crates/core/src/envelope/backfill.rs`, one line in `crates/server/src/app.rs` (schedule it once at boot as a run-once job); test in `crates/server/tests/`.

- A job walks ready objects that have no envelope, in batches, admits each through channel `before_envelope`, and queues its hash job. It can be stopped and continued, and reports progress (ADR 0042). At boot it is scheduled only if at least one ready object has no envelope, so a finished site schedules nothing.

- [ ] Tests first: `backfill_runs_once` (Review focus 3); `files_are_served_while_it_runs`; `a_stopped_backfill_continues`.
- [ ] Implement, run, commit `feat(core): files from before the envelope get one, in the background (#575)`.

### Task B4: The labels where a file leaves

**Files:** modify `crates/core/src/storage/mod.rs` (`create_share`, `media_url`), the share route; tests.

- `create_share` for an envelope at `personal` or stricter requires `confirm_private: true` from a person, and writes the confirmation as an event. A new upload's envelope that is still `received` cannot be shared; an object from before this stage that has no envelope yet, or whose envelope is still `received`, is shared as today.
- A command `envelope.set_sensitivity {id, to, confirm?}`: `Ask`; raising needs no confirmation, lowering needs one; the object's owner or a person with the file's write permission.
- A read `envelope.of_object {object_id}` returns the labels, the origin and whether the same hash exists elsewhere for the same subject; permission of the file's read.

- [ ] Tests first: Review focus 4 and 6; `an_agent_cannot_lower_a_label_without_a_person`; `a_public_site_image_must_be_public`.
- [ ] Implement, run the two server safety tests, commit `feat(core): a private file is not shared by a public link without being asked (#575)`.

### Task B5: The Files screen

**Files:** the dashboard's files route and its API helper; tests.

- Each file shows its origin mark and its privacy label («عمومی», «کاری», «شخصی», …), with a control to change the label.
- On upload, «این فایل قبلاً اینجاست» with a link to the earlier one when the hash matches (Review focus 2).
- The share dialog shows the confirmation for a private file.
- The word "envelope" does not appear on the screen (decision E8-8).

- [ ] Tests first, implement, `pnpm -C web/dashboard check` and `test`, commit `feat(dashboard): each file shows where it came from and how private it is (#575)`.

### Task B6: The record

- [ ] One ADR for the envelope (Part A's, extended by Part B): the design's invariants, the amendments A1 to A10, the doors table, what is stored about a person and how it is erased. `KERNEL.md`: the envelope's row gains files as its consumer. The program file's ledger gets the measured kernel lines of both parts.
- [ ] Before each pull request: format, lint, the tests of the crates touched, `cargo test -p karb-server --no-default-features --features leads`, the dashboard build. State exactly which ran.

**Part B is done when** (the design's phase 2 test, as far as it applies here): an old `/media/<id>` still serves; every ready file on an upgraded site has one envelope; and the six review points hold.

## Pull requests

Three, in order, each `core-change`: Part A (dark); Part B tasks B1 to B3 (files admitted, nothing visible changes); Part B tasks B4 to B6 (the labels and the screen).

## Not here

- Reading a file: OCR, vision, transcription, search by meaning, and the `envelope_reader` role (stage 9).
- The Bale photo and voice path (`2026-12-18-envelope-phase1-bale-path.md` stands; it follows stage 9's local model, decision E8-1).
- Moving the outbox and the forms onto envelopes (the design's phases 3 and 4). In this stage the outbound door exists and nothing is moved onto it.
- The asset library's screens (its own lane), the large-file sharing module (#447), form uploads (#450: only its channel name is reserved).
- Sensors, streams, MCP and A2A projections (the design's phase 5).

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| E8-1 | Which proof comes first after the spine | **(a)** files, as the program's Revision 1 says; the Bale photo and voice path follows once a local model is chosen (stage 9). (b) the Bale path first, as decided on 2026-12-18, and files after it | (a) |
| E8-2 | How an artifact is accepted | **(a)** through the one proposal store and the inbox (amendment A5). (b) the envelope keeps its own accept and reject command and is listed in the inbox as a source | (a) |
| E8-3 | The site's AI setting | **(a)** stays `off`, `online`, `local_only`; `online` never sends anything `personal` or stricter; "documents only" becomes a switch per kind of file in stage 9. (b) the setting grows to the design's four modes now | (a) |
| E8-4 | A large file before its hash is computed | **(a)** it cannot be shared publicly or given to a model until the background job has finished. (b) it can be shared at once, and only reading by a model waits | (a) |
| E8-5 | The same file arriving twice | **(a)** both are kept and the screen says "already here". (b) the second upload is refused. (c) nothing is said | (a) |
| E8-6 | Files stored before this stage | **(a)** each gets an envelope in the background, trusted as its owner's kind. (b) only new files get one | (a) |
| E8-7 | Lowering a file's privacy label | **(a)** the owner may, with a confirmation that is recorded. (b) a label can only be raised | (a) |
| E8-8 | The word on screen | **(a)** no word: the Files screen shows origin and privacy, and "envelope" stays a code name. (b) «پاکت», as #575 proposed | (a) |
| E8-9 | A public link for a private file | **(a)** allowed after an explicit confirmation. (b) never: the owner must first lower the label | (a) |
| E8-10 | A file of a type the registry does not know | **(a)** admitted as a generic file with the door's trust, so no upload that works today starts failing. (b) quarantined until a person releases it | (a) |
| E8-11 | The kernel's two-consumer rule | **(a)** the spine enters dark with no consumer and files as its first, as the founder's decision of 2026-12-18 ("the spine lives in the kernel, built in stages") implies; its row carries a 60-day review date and names the second consumer. (b) the spine waits until two consumers are planned in one pull request series (files and the outbox) | (a) |
