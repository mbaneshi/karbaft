# Envelope phase 0 (the kernel spine, shipped dark) Implementation Plan

> **Number (2026-12-27):** where this plan names `docs/adr/0030-envelope.md`, the envelope has no decision record in `dev`; 0030 is the journeys module.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** the kernel can admit, classify, link and send envelopes under policy, with no existing door moved and no production route calling it.

**Architecture:** a new `crates/core/src/envelope/` module (types, registries, policy, door commands, artifacts, send) written in the same style as `translation.rs`: `Command` implementations over the pool, one `BEGIN IMMEDIATE` transaction each, events with names only. One migration adds the tables. Everything is registered at boot and unused until phase 1.

**Tech Stack:** Rust, sqlx/SQLite, `serde`, `schemars`, `sha2` (already a core dependency), the existing `testkit`.

**Spec:** `docs/superpowers/specs/2026-12-18-envelope-design.md` (sections 4, 5 phase 0, 6, 9). Founder decisions: `memory/envelope-primitive-decisions-2026-12-18.md` (kernel spine, strangler, Bale first proof, four defaults).

## Global Constraints
- **Founder gate:** nothing here is built before the own sites are ported, and the phase 0 PR needs the founder's `core-change` label; the agent merges only on that label with green CI. The release-agent session is the only merger.
- K1 and K7: the admit row and its event are one transaction; a failed delivery never reverses the business operation. K2 and K6: events carry names, classes and flags, **never payload values**. K3: every mutation is a `Command`. K4: agents never write without approval (`AUTONOMY = Ask`). K5: commands never call providers; delivery goes through the outbox. K8: only the kernel writes the envelope tables.
- F20: `CORE_LINE_BUDGET` is 26,750 and `crates/core/src` is 26,724 lines. This phase raises the constant by **the measured net lines plus 10**, stated in the PR (task 8).
- Migrations are frozen once released: add `0027_envelope.sql` and its `shasum -a 256` line to `crates/core/migrations/FROZEN.sha256` (test `frozen_migrations.rs`).
- Persian-first and both deploy targets: no filesystem or network access in this module; payload bytes stay in `storage_object`, never in these tables.
- Gate: `cargo test -p karb-core --locked`, `cargo test -p karb-server --locked --no-default-features --features leads`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo fmt --all -- --check`.

## Review Focus
1. Two different sources using the same `dedupe_key` are two envelopes; the same source and key twice is one envelope and one event (task 4).
2. Payload text never reaches `event_log`, including for quarantined envelopes (task 4).
3. A channel ceiling lower than a receptor's default wins: an external channel cannot create an `internal` envelope (task 4).
4. A derived envelope or artifact never has a more permissive policy than its parent, also when the parent is later tombstoned (tasks 3 and 5).
5. An `occurred_at` more than one day in the future is refused; one in the past is accepted and keeps `received_at` as the truth (task 4). Two racing admits with one key leave one row (task 4).

## File structure
`crates/core/src/envelope/mod.rs` (re-exports, `register_commands`), `types.rs` (enums, row structs), `registry.rs` (receptors and channels), `policy.rs` (inheritance and the AI gate), `admit.rs` (`envelope.admit`), `artifact.rs` (artifacts, links, decisions), `send.rs` (`envelope.send`); `crates/core/migrations/0027_envelope.sql`; tests in `crates/core/tests/envelope.rs`. Small, one responsibility each.

### Task 1: Tables and types
**Files:** Create `migrations/0027_envelope.sql`, `envelope/types.rs`, `envelope/mod.rs`; Modify `FROZEN.sha256`, `crates/core/src/lib.rs`; Test `tests/envelope.rs`.
**Interfaces:** Produces `Direction {In, Out}`, `Trust {External, Agent, Verified, Internal}` with `rank()` and `authorizes() -> bool` (only Verified and Internal), `Sensitivity {Public, Business, Personal, Financial, Location, Medical}` with `rank()`, `State {Received, Quarantined, Admitted, Understood, Proposed, Approved, Delivered, Failed, Expired, Tombstoned}`, `PayloadKind {Inline, Blob, Stream}`, `Envelope` (all columns of spec section 4), and `async fn get(&SqlitePool, id: &str) -> Result<Option<Envelope>>`.
Tables: `envelope` (unique index on `(source, dedupe_key)` where `dedupe_key` is not null), `envelope_artifact`, `envelope_link`; column `envelope_id` (nullable) added to `outbox`.
- [ ] Write `envelope_row_roundtrips` and `sensitivity_ranks_order_as_the_spec_says` (assert `Public < Business < Personal < Medical` and `Trust::External.authorizes() == false`); run them: they fail to compile.
- [ ] Add the migration, the types and `get`; add the checksum line; run `cargo test -p karb-core --locked --test envelope --test frozen_migrations`: pass.
- [ ] Commit `feat(core): envelope tables and types (dark)`.

### Task 2: Receptor and channel registries
**Files:** Create `envelope/registry.rs`; Test `tests/envelope.rs`.
**Interfaces:** Produces `Receptor { type_id: &'static str, version: u32, max_inline_bytes: usize, default_trust: Trust, default_sensitivity: Sensitivity, retention_days: u32, allowed_channels: &'static [&'static str], validate: fn(&Value) -> Result<(), String> }`, `Channel { id: &'static str, ceiling: Trust }`, `Registry { fn register_receptor(&mut self, Receptor), fn register_channel(&mut self, Channel), fn receptor(&self, &str) -> Option<&Receptor>, fn channel(&self, &str) -> Option<&Channel> }`. A duplicate `type_id` with a different definition panics at boot, like module blocks.
- [ ] Test `duplicate_receptor_with_other_definition_is_a_boot_error`, `unknown_type_has_no_receptor`: fail.
- [ ] Implement; pass. Commit.

### Task 3: Policy inheritance and the AI gate
**Files:** Create `envelope/policy.rs`; Test `tests/envelope.rs`.
**Interfaces:** Produces `Policy { sensitivity, retention_until: Option<DateTime>, visibility, consent: Option<String> }`, `fn inherit(own: Policy, sources: &[Policy]) -> Policy` (maximum sensitivity, earliest retention, most private visibility, a source's missing consent keeps consent missing); `SiteMode {Off, DocumentsOnly, NonPersonal, LocalOnly}`, `Route {Deny, Local, Online}`, `PayloadClass {Text, Document, Media, Audio}`, `fn ai_route(s: Sensitivity, c: PayloadClass, mode: SiteMode, local_available: bool) -> Route`.
Rules: `Off` is `Deny`. At `Personal` or stricter the answer is `Local` if available else `Deny`, never `Online`. `LocalOnly` is `Local` or `Deny`. `DocumentsOnly` is `Online` only for a `Document` at `Business` or milder, otherwise as `LocalOnly`. `NonPersonal` is `Online` below `Personal`.
- [ ] Tests (table-driven): `inherit_never_loosens` (a `Public` own policy with a `Medical` source yields `Medical`), `a_policy_with_no_sources_keeps_its_own`, `ai_route_never_online_for_personal_or_stricter` (every mode x class x `local_available`), `documents_only_blocks_media_online`: fail.
- [ ] Implement as pure functions; pass. Commit.

### Task 4: `envelope.admit`
**Files:** Create `envelope/admit.rs`; Modify `envelope/mod.rs`; Test `tests/envelope.rs`.
**Interfaces:** Consumes the registry and `inherit`. Produces `AdmitInput` (`deny_unknown_fields`: `type`, `source`, `dedupe_key?`, `principal_kind`, `principal_id`, `occurred_at?`, `subject?`, `caused_by?`, `payload`) and `Admit::new(pool, Arc<Registry>)` implementing `Command` with `NAME = "envelope.admit"`, `PERMISSION = "envelope:admit"`, `AUTONOMY = Ask`, `Output { id, state, duplicate: bool }`. Inside, the actor must also hold `envelope:admit:<type>`.
Behaviour: trust is `min(channel.ceiling, receptor.default_trust)`, never taken from input; an unknown type is stored `Quarantined`; inline larger than the cap is refused `envelope.too_large`; the event is `envelope.admitted` or `envelope.quarantined` with `after = {type, state, trust, sensitivity}` and no payload.
- [ ] Tests: `forged_trust_field_is_rejected` (input with `"trust":"internal"` fails to parse), `trust_is_the_lower_of_channel_and_receptor`, `same_source_and_key_is_one_envelope_and_one_event`, `same_key_from_two_sources_is_two`, `unknown_type_is_quarantined_not_guessed`, `oversize_inline_is_refused`, `future_occurred_at_over_one_day_is_refused`, `payload_text_never_appears_in_event_log` (scan every `event_log` row after admitting a message containing a phone number), `two_racing_admits_with_one_key_leave_one_row`, `an_agent_admit_needs_approval`: fail.
- [ ] Implement in one `BEGIN IMMEDIATE` transaction (insert, then `eventlog::append`); pass. Commit.

### Task 5: Artifacts and links
**Files:** Create `envelope/artifact.rs`; Test `tests/envelope.rs`.
**Interfaces:** Produces `ProposeArtifact` (`envelope.propose_artifact`, `Ask`): input `envelope_id`, `kind` (text, transcript, ocr, caption, fields, summary), `processor`, `processor_version`, `model?`, `language?`, `confidence` (0 to 1), `content`; the artifact's sensitivity and retention are copied from the envelope, never from input. `DecideArtifact` (`envelope.decide_artifact`, human only): `accept` or `reject`; accepting marks an older accepted artifact of the same envelope, kind and processor `superseded`. `Link {relation: derived_from | reply_to | evidence_for}` written by admit when `caused_by` is set.
- [ ] Tests: `artifact_takes_the_envelope_policy`, `reprocessing_adds_a_new_artifact_and_supersedes_on_accept`, `an_agent_cannot_accept_its_own_artifact`, `derived_envelope_cannot_be_more_permissive_than_its_parent` (parent `Medical`, receptor default `Public`: child is `Medical`), `policy_survives_a_tombstoned_parent`: fail.
- [ ] Implement; pass. Commit.

### Task 6: `envelope.send` and the outbox link
**Files:** Create `envelope/send.rs`; Modify `crates/core/src/outbox.rs` (store `envelope_id`, set the envelope `Delivered` or `Failed` where delivery already records status); Test `tests/envelope.rs`.
**Interfaces:** Produces `Send` (`envelope.send`, `Ask`): input `type` (an outbound receptor such as `message.out.bale`), `channel`, `recipient`, `body`, `reply_to?`, `caused_by?`. In one transaction it writes the outbound envelope (`state = Queued` as `Admitted`), the `reply_to` link, and calls `outbox::enqueue` with the envelope id.
- [ ] Tests: `send_writes_envelope_and_outbox_row_together`, `a_medical_derived_reply_cannot_go_by_sms` (receptor `allowed_channels`), `failed_delivery_marks_the_envelope_failed_and_keeps_the_business_row` (K7, with `FakeMessenger` failing), `reply_links_to_the_incoming_envelope`: fail.
- [ ] Implement; pass. Commit.

### Task 7: Wiring, docs and the budget
**Files:** Modify `crates/server/src/app.rs` (register `Admit`, `ProposeArtifact`, `DecideArtifact`, `Send` after the translation commands, build the registry with no receptors yet), `crates/core/tests/architecture.rs` (F20), `KERNEL.md`; Create `docs/adr/0030-envelope.md`; Test `crates/server/tests/`.
- [ ] Test `no_public_route_admits_an_envelope_yet` (the server's routes and `h0_safety.rs` list no envelope command as visitor-callable) and `existing_intake_and_outbox_behave_as_before` (run the intake and outbox suites unchanged): pass after wiring.
- [ ] Measure `find crates/core/src -name '*.rs' | xargs cat | wc -l`, set `CORE_LINE_BUDGET` to that plus 10, and say the net in the commit and the PR body.
- [ ] ADR 0030 (one-way door: the kernel gains a primitive; reversal is dropping the tables, since no door moved) and a `proposed` row in the KERNEL.md ledger (consumers: intake, outbox, files).
- [ ] Run the four gate commands; open the PR as `core-change` (founder labels), tell the release-agent its number. Commit.

## Self-review
Spec coverage: door, row, artifacts and links, registry and quarantine, policy and the AI gate (tasks 1 to 5), outbound and outbox (6), wiring, ADR and budget (7). Not in phase 0, by design: approval binding to the engine, Bale attachments, understanding jobs (phase 1); moving files, outbox, intake (phases 2 to 4). Types match across tasks (`Trust`, `Sensitivity`, `Policy`, `Registry`). Open for the executor, to decide and record in the PR: which `ActorKind` the production channel actor has (tests use a human-kind actor named `channel:<id>` holding `envelope:admit:*`), where channel ceilings are configured, and the exact sensitivity rank of `Financial` and `Location`.
