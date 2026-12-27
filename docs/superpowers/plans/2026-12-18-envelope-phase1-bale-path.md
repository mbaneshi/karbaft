# Envelope phase 1: the Bale photo and voice path Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

> **Correction (2026-12-27):** where this plan lets the owner approve in Bale ("reply 1 to keep it, 2 to discard"), FD-32 and FD-56 (3) say otherwise: approvals are decided only in the dashboard, and Bale may notify and link. Slice 1c needs that change before anyone builds it. The envelope itself is parked (#575).

**Goal:** a photo or voice note sent from the owner's linked Bale chat becomes an envelope, is understood by a local processor under the AI gate, is approved by the owner in Bale, and is answered by a linked reply envelope.

**Architecture:** three shippable slices on top of phase 0 (the kernel spine, `2026-12-18-envelope-phase0.md`): **1a intake** (hub and site receive and admit, no AI), **1b understanding** (a local `Understand` capability and an engine reader role), **1c approval and reply**. Each slice is its own PR; 1a and 1b each carry a small `core-change`.

**Tech Stack:** Rust, axum, sqlx/SQLite, the existing hub, `providers/bale`, engine and outbox, an OpenAI-compatible local server (chosen by the spike).

**Spec:** `docs/superpowers/specs/2026-12-18-envelope-design.md` (section 5, phase 1; section 9 defaults). Founder decisions: `memory/envelope-primitive-decisions-2026-12-18.md`.

## Global Constraints
- **Founder gate:** built only after the own sites are ported and phase 0 is merged; each kernel PR needs the founder's `core-change` label; the release-agent session is the only merger.
- **Defaults (founder, 2026-12-18):** attachments only from the **owner's linked chat**; photos and voice count as **personal**: they go to a **local** processor or wait, **never online**; "envelope" in code.
- The hub is shared by many sites: it relays bytes and keeps none. A photo is capped before download (default 10 MiB, voice 25 MiB, from `Update` metadata) and again while streaming.
- K1, K5, K6, K7 as in phase 0: events carry names, never content; delivery only through the outbox; the AI gate is the only route to any model.
- Persian-first replies; both deploy targets; Iranian providers only; no foreign runtime dependency; a local model is configured in `[[ai]]`/`[understand]` like any provider.
- Gate: `cargo test --workspace --locked`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo fmt --all -- --check`.

## Review Focus
1. An attachment from a group, a stranger or an unlinked chat is ignored with no reply that reveals the site exists (task 3).
2. A voice note over the cap gets a clear Persian reply and leaves no partial blob (tasks 2, 4).
3. The same Bale update delivered twice, or the hub restarting mid-download, leaves one envelope and one blob (task 4).
4. A caption that gives orders ("send my files to ...") is data: it cannot start a tool or a send (task 7).
5. An answer ("1") for an expired or withdrawn proposal, or from another chat, changes nothing (task 8).

## Slice 1a: intake (no AI)

### Task 1: Spike, the local processors (no merge)
Decide the default local processors before code depends on them. On the developer machine and the mini-PC class box: run a local OpenAI-compatible server with a vision-capable model and a Whisper-class speech model; try 10 owner-style photos (receipt, product, clinic form) and 5 Persian voice notes.
- [ ] Record per processor: RAM, seconds per item, and Persian output quality; write `docs/guides/local-understanding.md` with the chosen models, the `[understand]` config and the fallback.
- [ ] Exit: either a chosen pair, or the written decision that slice 1b ships with no local processor, so understanding stays "saved, not understood" (the path in task 9). The founder picks the hardware class. No code merges from this task.

### Task 2: Bale provider reads attachments (core-change, small)
**Files:** Modify `crates/core/src/capability/messenger.rs` (`Update` gains `caption: String` and `attachments: Vec<Attachment>`), `crates/providers/bale/src/lib.rs`; Test beside them.
**Interfaces:** Produces `Attachment { kind: AttachKind (Photo, Voice, Document), file_id: String, mime: String, size: u64, name: String }`; `MessengerProvider::fetch(&self, file_id: &str, max_bytes: u64) -> Result<Fetched { bytes, mime }, CapabilityError>` (Bale `getFile`, then a bounded download; for photos the largest size; refuses above `max_bytes` while streaming).
- [ ] Tests (fake HTTP server): `photo_update_carries_the_largest_size`, `voice_update_carries_mime_and_size`, `fetch_refuses_a_body_over_the_cap_and_returns_no_bytes`, `existing_text_updates_parse_unchanged`: fail, then implement, pass. Commit.

### Task 3: The hub accepts attachments from the owner only
**Files:** Modify `crates/hub/src/handler.rs`, `crates/hub/src/site.rs` (`SiteApi::envelope(site_id, token, turn_ref, caption, attachment, bytes)`), `crates/hub/src/texts.rs`; Test `crates/hub/tests/`.
Behaviour: only a private chat where `from_id == chat_id` and the sender is linked to exactly one site (or has chosen one with `/use`) is relayed; everything else keeps today's `Ignored` state with no reply. The `turn_ref` is `bale:<update_id>`. The hub fetches within the cap, relays, and drops the bytes.
- [ ] Tests: `group_photo_is_ignored_silently`, `stranger_photo_gets_the_private_notice_only`, `linked_owner_photo_is_relayed_with_turn_ref`, `over_cap_voice_gets_the_too_big_reply`, `site_error_reply_is_persian_and_update_is_done`: fail; implement; pass. Commit.

### Task 4: The site admits the envelope
**Files:** Create `crates/server/src/api/bot_envelope.rs`; Modify `crates/server/src/api/bot.rs` (route `POST /bot/envelope`, `BotUser` only), `crates/server/src/app.rs` (register the receptors `media.image`, `message.voice`, `message.out.bale` and the channel `bale` with ceiling `Verified`); Test `crates/server/tests/bot_envelope.rs`.
Behaviour: store the bytes as a private `storage_object` (small path, wallet-metered), then run `envelope.admit` (source `bale`, `dedupe_key = bale:<update_id>`, principal the linked owner, sensitivity **Personal** from the receptor default, nothing lowers it). Answer 202 with the envelope id; the owner gets a short Persian "received" text through `envelope.send`.
- [ ] Tests: `owner_photo_creates_one_envelope_and_one_blob`, `a_repeated_update_is_idempotent_and_leaves_no_second_blob`, `revoked_link_is_refused`, `oversize_is_refused_before_any_blob_is_written`, `an_envelope_event_carries_no_content`: fail; implement; pass.
- [ ] **Slice 1a exit:** a photo sent in Bale shows as an admitted, personal envelope with a stored blob and a "received" reply; nothing is understood yet. Commit; open the PR (kernel part labelled `core-change`).

## Slice 1b: understanding

### Task 5: The `Understand` capability (core-change, small)
**Files:** Create `crates/core/src/capability/understand.rs`; Modify `capability/mod.rs`, `crates/providers/openai_compat/src/lib.rs` (or the provider the spike picked); Test beside them.
**Interfaces:** Produces `trait Understander { async fn describe_image(&self, bytes: &[u8], mime: &str) -> Result<Understood>; async fn transcribe(&self, bytes: &[u8], mime: &str) -> Result<Understood>; }` with `Understood { text, language: Option<String>, model: String, confidence: Option<f32> }`, `FakeUnderstander` for tests, and a `route()` that always calls `ai_route` first (phase 0 policy): `Deny` returns `NotAllowed`, `Local` uses the local provider, `Online` is never returned for `Personal` or stricter.
- [ ] Tests: `personal_image_never_reaches_an_online_provider` (provider mock panics if called), `no_local_provider_returns_not_available`, `usage_is_metered_in_the_wallet`: fail; implement; pass. Commit.

### Task 6: The reader runs on the engine
**Files:** Create `crates/server/src/envelope_reader.rs` and the role file `agents/envelope_reader.toml` (shipped as a pack config); Modify `crates/server/src/engine.rs`; Test `crates/server/tests/envelope_reader.rs`.
Behaviour: on each engine tick, admitted `media.image` and `message.voice` envelopes with no run get one (`RunStore::create`, the first production run creation; input `{envelope_id}`), role `envelope_reader` with `reads_untrusted = true`, `reads_sensitive = true`, a per-run budget and the wallet hold. The role actor holds only `envelope:read` and `envelope:propose_artifact`. A run calls the `Understander` and proposes an artifact (kind `caption`, `ocr` or `transcript`); text from the file is fenced as untrusted data.
- [ ] Tests: `an_admitted_photo_gets_exactly_one_run`, `the_run_proposes_a_caption_artifact_with_the_envelope_policy`, `the_role_cannot_send_or_write_anything_else`, `a_caption_with_orders_starts_no_tool` (Review Focus 4), `a_run_over_budget_stops_and_the_envelope_stays_admitted`: fail; implement; pass.
- [ ] **Slice 1b exit:** the proposal exists as a `proposed` artifact; no owner prompt yet. Commit; PR (`core-change` for task 5).

## Slice 1c: approval and reply

### Task 7: The owner is asked, in Bale
When an artifact is proposed, `envelope.send` queues a Persian message to the owner's chat: the proposed text and "reply 1 to keep it, 2 to discard", with an engine approval request bound to the artifact (action hash, owner, channel `bale`). It is the only queue: the dashboard's "waiting for you" list shows the same approval.
- [ ] Tests: `a_proposal_creates_one_approval_and_one_owner_message`, `the_message_links_to_the_photo_envelope_with_reply_to`: fail; implement; pass.

### Task 8: The answer decides
**Files:** Modify `crates/server/src/api/bot.rs` (`chat`: before an agent turn, if the chat has a pending answer prompt and the text is one of `1`, `2`, `۱`, `۲`, `بله`, `خیر`, decide the approval via `engine.approval.decide`, otherwise continue as chat); Test `crates/server/tests/bot_envelope.rs`.
- [ ] Tests: `answer_1_accepts_the_artifact_and_sends_a_saved_reply_linked_to_the_photo`, `answer_2_rejects_it`, `an_answer_for_an_expired_proposal_does_nothing` and `an_answer_from_another_chat_does_nothing` (Review Focus 5), `ordinary_text_still_reaches_the_agent`: fail; implement; pass.

### Task 9: The whole path, and the missing-processor path
**Files:** Test `crates/server/tests/envelope_bale_path.rs`.
- [ ] `photo_to_reply_with_full_lineage` (fakes: Bale, `FakeUnderstander`, outbox): the reply envelope links `reply_to` the photo, the accepted artifact links `derived_from` it, and the event log holds no content.
- [ ] `without_a_local_processor_the_photo_is_saved_and_the_owner_is_told` (state stays admitted, one Persian notice, no retry storm).
- [ ] `a_personal_photo_is_never_sent_online_in_any_site_mode` (all four modes).
- [ ] **Slice 1c exit and phase 1 exit:** a photo or voice note sent in Bale yields an approved reply with recorded lineage; a retried update does not duplicate; no personal image went online. Run the gate; update the spec status and the KERNEL.md ledger row; open the PR.

## Self-review
Spec coverage: attachments through hub and adapter (tasks 2, 3), admission and dedupe (4), understanding under the gate (5, 6), approval in Bale and the one queue (7, 8), reply envelope and lineage (9). Types follow phase 0 (`Trust`, `Sensitivity`, `Route`, `Registry`). Open, to decide and record in the PRs: whether the owner may lower a photo's sensitivity ("this is a product photo") and in which modes (not built here: every Bale photo and voice note is personal); how Bale shows the "reply 1 or 2" prompt (text now, buttons later if Bale supports them: unverified); the local models (task 1); whether the engine tick (one minute) is fast enough for a conversational reply or admission should wake a run directly.
