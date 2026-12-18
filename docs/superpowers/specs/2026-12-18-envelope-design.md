# The envelope: one door for everything that enters or leaves KarBaft

**Date:** 2026-12-18 · **Status:** draft for the founder. The founder decided on 2026-12-18: (1) the spine lives in the **kernel**, built in stages; (2) migration is **strangler**, one door at a time; (3) the first proof is **one thin path through Bale**.
**Replaces the framing of:** `2026-12-17-file-module-design.md` (a file is one type of envelope) and retargets `2026-12-17-asset-library-slice1-design.md` (it becomes the library screen on envelope ids).
**Builds on:** `2026-12-17-ai-native-business-os-design.md`, ADR 0005, 0006, 0009, 0016, 0017, 0019, 0022, 0024, 0025, 0027, KERNEL.md (K1 to K8, two-consumers rule), `docs/PRIMITIVES.md` rows 6 to 12. **Related issues:** #324 (unified inbox), #459 (MCP design), #180, #334, #297, #359, #382 (gap 3), #447, #450, #293.

## 1. Intent
A business is a cell in an environment. Everything crossing its boundary is an **envelope**: a message, an emoji, a voice note, a photo, a PDF, a camera frame, a GPS point, a sensor reading, a form submission, an outgoing SMS, a file an agent made. KarBaft must admit it under policy, understand it, act on it with approval, and answer. Today there is no such type: intake is text with one field set, the outbox is a text string, files are a separate store, Bale updates are text, and three places store "a message" with three retention rules. Ten years from now formats, models and protocols will have changed. What must not change is the envelope's **identity, origin, policy and lineage**.

## 2. Principles (from five investigations; they converged)
1. The door stamps identity, origin and trust, and nothing downstream can forge them.
2. The original is immutable. What the system learns is a separate artifact with its processor, model and confidence.
3. Policy flows down a derivation and can only tighten.
4. Data and instructions are separate: an untrusted envelope can never choose a tool or a recipient.
5. Every actuator is a closed loop: a meter, a cap, a trip action and a kill switch outside the normal queue.
6. Approval is a scarce, first-class record, not a protocol feature.
7. New input types arrive as data (a receptor), not as kernel edits.
8. Protocols (MCP, A2A) are projections at the edge, never the shape.

## 3. Today (verified on `dev`, 2026-12-18)
- Intake: `<type>.intake` commands and `POST /f/{slug}/{block}` (honeypot, 5 per 10 minutes per address, 16 KiB urlencoded, a `visitor` actor that holds only `<target>:intake`). Outbox: a `bale` or `sms` text row, written in the caller's transaction, backoff 30 s to 6 h, at-least-once. Files: `storage_object` (the only typed payload with a policy).
- Bale: the `Update` struct is `chat_id`, `text`, `from_id`, `message_id`, `chat_type`; the hub relays text to `POST /v1/bot/chat`. Photos, voice and documents are dropped.
- The event log carries names, not values (K6), so an envelope cannot live in it. The in-process bus is lossy. A module has no background job and no event hook.
- Engine: durable runs, an approval queue (`ApprovalStore::request`, `pending`), budgets and a wallet hold on every model call (since #408). Nothing creates a run in production yet.
- `sha2` is already a core dependency, so a content hash needs no new crate. The kernel is **26,724 lines against a budget of 26,750**.

## 4. Design
**Door.** One kernel entry, `envelope.admit`, a command (K3) with its own autonomy: `Auto` for a channel actor that holds `envelope:admit:<receptor>` (like `*.intake` today), `Ask` for agents. `envelope.send` is the outbound door, `Ask` for agents (K4).

**Envelope row** (kernel table, written in the caller's transaction, K1/K7):
| Group | Fields |
|---|---|
| Identity | `id` (uuidv7), `direction` (in, out), `type` (versioned, from the receptor registry), `dedupe_key` (unique with `source`) |
| Origin | `source` (channel), `principal` (person, channel, agent run, system) and its id, `occurred_at`, `received_at`, `subject` (the party it concerns) |
| Trust and policy | `trust` (external, verified, internal, agent), `sensitivity` (public, business, personal, medical, financial, location), `retention_until`, `visibility`, `consent_ref`, `licence` |
| Payload | `payload_kind` (inline, blob, stream), inline JSON or text up to a cap, `blob_id` (a `storage_object`), `content_hash`, `mime`, `size` |
| Lineage and state | `caused_by` (parent envelope), `run_id`, `state` (received, quarantined, admitted, understood, proposed, approved, delivered, failed, expired, tombstoned) |
The channel actor sets none of the trust fields: the door derives them from the channel's configured ceiling (a Bale chat linked to the owner is `verified`; a public form is `external`).

**Artifacts** (`envelope_artifact`): derived records: kind (text, transcript, OCR, caption, fields, summary, embedding reference), processor, version, model, language, confidence, content, status (proposed, accepted, rejected, superseded), the run that made it. **Links** (`envelope_link`): `derived_from`, `reply_to`, `evidence_for`. A purchase draft extracted from an invoice photo is a record that links back to the photo as evidence.

**Receptor registry.** A receptor is registered at boot by the kernel or a module: type id and version, schema, inline cap, default trust and sensitivity, retention default, decoder, policy hooks. Types for the first phases: `message.text`, `message.voice`, `media.image`, `document.pdf`, `form.submission`, `message.out.bale`, `message.out.sms`. Later: `sensor.window`, `location.point`, `video.clip`. An envelope whose type has no receptor is **quarantined**, never guessed at. Adding GPS touches no kernel code.

**Policy and the AI gate.** A derived artifact or envelope takes the maximum sensitivity and the strictest retention and consent of its sources. One function decides every AI call: `ai_route(envelope, site_mode)` returns deny, local or online. Pixels and audio cannot be redacted, so personal, medical, financial and location material never goes online (the privacy line); the site mode (off, documents only, all non-personal, local only) can only restrict further. The same labels are checked at serve, export and publish.

**Understanding off the request path.** Admission is a short write. Processors (OCR, vision, transcription, embedding) are registered, swappable and metered: each step emits a cost record to the wallet. The engine picks up admitted envelopes through its tick (no module hook needed) and runs a role `envelope_reader` with read tools (`envelope.read` returns the text projection fenced as untrusted data) and one write tool, `envelope.propose_artifact`. Nothing the reader writes is live until accepted.

**Control and data.** A run that reads an untrusted envelope has no effectful tool unless the effect is approved. The engine adds a rule to its gate: a step holding all three of private data, untrusted content and an outbound channel needs a human, whatever its risk tier.

**Approval.** One queue, the engine's (this closes #382 gap 3, "one waiting list"). An envelope references an `approval_id`; the approval binds the exact action hash, the approver and the channel. A Bale reply, the dashboard and later an MCP elicitation all deliver and collect the same record.

**Outbound.** `envelope.send` writes an outbound envelope; the existing outbox becomes its delivery state (the table stays; rows gain an `envelope_id`). Consent per channel is checked at send. Replies link with `reply_to`, which is the per-contact thread #324 asks for.

**Streams and sensors** never become one envelope per sample: an edge adapter batches into window envelopes (a summary plus a blob reference to the raw window with a short retention), and an anomaly is its own envelope. Raw retention is a policy field. Location is personal data.

**Projections.** An MCP server, an A2A endpoint and the existing `/v1/commands` are adapters over envelopes: a stable id, a hash, a mime type and a size; large bodies by `resource_link`, never embedded; streams as a rolling "latest N" resource. They come after phase 4.

**Invariants.** K1 and K7 hold (the admit row and the event are one transaction; a failed delivery never reverses the business operation). K2 and K6: the event carries names only; payloads never enter the log. K5: no command calls a provider; delivery goes through the outbox. K8: the kernel owns the envelope tables; modules write through commands. Two-consumers rule: intake, outbox and files each already have two or more consumers, so the envelope enters as `proposed` and freezes at the third phase.

## 5. Migration (strangler): the new grows beside the old
| Phase | What | Exit test |
|---|---|---|
| 0 | Spine: tables, `admit`, `send`, receptor registry, quarantine, policy propagation, the AI gate, tests with a fake channel. No door is moved. | admit refuses a forged trust field; a derived artifact cannot loosen policy; a typeless envelope is quarantined |
| **1 (first proof)** | **Bale photo or voice**: the Bale adapter and hub carry attachments (the `Update` struct grows `attachments`; file download metered, size and type capped); admit `media.image` or `message.voice`; the engine reader proposes a description, text or transcript under the AI gate; an approval in Bale; an outbound reply envelope delivered through the outbox. | a photo sent in Bale yields an approved reply with a recorded lineage; a personal image is never sent online; a retried update does not duplicate (dedupe) |
| 2 | Files: uploads write envelopes; `storage_object` becomes a blob payload; the asset library attaches to envelope ids; the three upload rule sets become profiles of one gate (#447, #450, ADR 0027) | an old `/media/<id>` still serves; replace keeps the id |
| 3 | Outbox: all outbound as envelopes; inbound replies threaded per contact (#324); email adapter | a customer's reply appears as an envelope linked `reply_to` |
| 4 | Intake: forms become `form.submission` envelopes; leads stay a consumer through a command | the old form endpoints answer the same; retention unchanged |
| 5 | Streams and sensors; the MCP and A2A projections | a sensor window summarised under quota |
Each phase is its own `core-change` PR with its own plan, written after the branch check, and states its **net kernel lines**.

## 6. Kernel size, honestly
The budget leaves **26 lines**. Phase 0 cannot fit, so it raises F20 by an explicit amount stated in its PR (my unverified estimate: several hundred lines for the tables, the door, the registry, the labels and the gate). Later phases should shrink the kernel (intake, outbox and storage code merges into the spine), but "moving code out only to satisfy the number is a regression" (ADR 0024), so each phase reports net lines and the founder labels it. Processors, the reader role, projections and the library screen live outside the kernel.

## 7. Goals, non-goals, anti-goals
Goals: one door in and out; origin and policy that cannot be forged; every derived thing traceable to its source; the first path working end to end. Non-goals: a message broker, a vector database, a rewrite of intake, outbox and storage in one step, live video. Anti-goals: an agent that launders a private file by reshaping it; approval prompts that train the owner to click through; a protocol that sets the data model.

## 8. Risks and reversal
A kernel change this size is hard to undo, so phase 0 ships dark (tables and tests, no door moved) and each door migrates behind a switch. The single SQLite writer limits admission rate; streams are batched at the edge. Approval fatigue is measured (approve-rate per action class). Unverified external claims (the July 2026 MCP release, C2PA dates, benchmark figures) are not relied on: the design needs none of them.

## 9. For the founder
1. **The kernel budget raise for phase 0:** I will state the exact line count in the phase 0 plan before any code; the PR needs your label.
2. **Bale attachments in phase 1:** the owner's linked chat only at first (verified principal), or any chat the hub serves?
3. **Which understanding in phase 1:** a description and extracted text for photos and a transcript for voice, with the per-site mode defaulting to "documents only"? Voice and photos of people count as personal, so by default they go to a local model or wait. Is that default right for the demo?
4. **Name:** "envelope" in code and screens, or a Persian term for owners? (the screen word can differ from the type name.)
5. **Order against your order of work:** this is platform foundation. Design now, build after the own sites are ported. Confirmed?

## 10. Not verified
The kernel line cost of phase 0 (an estimate); how the hub downloads Bale files and Bale's file size limits; whether the engine tick (one minute) is fast enough for a conversational reply, or admission should wake a run directly; Persian OCR and speech quality on the Iranian provider; how the event bus could trigger a run without polling; the exact retention defaults per type.
