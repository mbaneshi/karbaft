# Coverage audit: what the six areas need beneath them that the seven primitives do not give

**Date:** 2026-12-20 · **For:** #628 and the primitives program (`docs/superpowers/plans/2026-12-20-ai-native-primitives.md`), part of the foundation audit (#557). **Status:** research record, non-authoritative.
**Why:** the founder asked for every open issue and future plan to be checked before more is built, naming six areas: the studio, the lead engine, UI change, the file manager, business context, and changing the app from the UI.
**How it was made:** a read-only pass over the specs, today's triage of the open issues, about sixty issue bodies and the open pull requests. Nothing was built or run. The body below was produced by one delegated reading pass. Five of its claims, the ones that change the program, were then read again at their sources and held: the approval statement in the conversation-first editor spec (PR #654, section 5); `x-agent` in the UI primitives inventory (PR #659); the change model and "candidate, not admitted" in the page model RFC; the two asset id rules in the file module and asset library specs. Tags: **[R]** = the text or code was read. **[I]** = inferred.
P1 Job, P2 Subscription, P3 Proposal, P4 Run, P5 Delegated actor, P6 Read projection, P7 AI gate. Stages S1 to S6 are those of `docs/superpowers/plans/2026-12-20-ai-native-primitives.md` (the plan).
The plan itself says the envelope, senses, memory, goals, content and studio are "Not in this program" [R].

Sources read in full or in large part: the plan; the Eisenhower matrix; specs ai-native-business-os, envelope, file-module, asset-library-slice1, transfer, knowledge-library, render-service, revenue-circulation, crm-v1, ui-catalog (grep), composer (grep), theme-engine (grep), page-model RFC (#651, merged as #652), conversation-first editor (PR #654), ui-descriptor (PR #645), ui-primitives inventory (PR #659 draft), studio composition (PR #644 draft), content engine (PR #362, not on dev), io-inventory (PR #647). Issue bodies read: 178-183, 234, 235, 293, 297, 323, 324, 326, 331, 333, 334, 359, 361, 377, 380 (head), 387-393, 415, 421, 446, 450, 459, 537, 539, 545, 557, 589-594, 604, 605, 612, 613, 617, 618, 619, 622, 623, 634, 635, 639. Not opened in full: #343 to #356, the research issues #298-#316, pricing issues, port issues #422-#430 except #421.

---

## 0. State of the work in flight (read from `gh pr list`)

| PR / branch | What it builds | Area it serves |
|---|---|---|
| branch `feat/656-jobs` (worktree `.worktrees/jobs`), no open PR seen | Stage 1: Job; commit "the pulse is a declared job" [R] | all (P1) |
| #645 (UI catalog foundation) | 16 kit entries, widget registry, descriptor spec `2026-12-20-ui-descriptor-design.md` [R] | UI change, App change |
| #644 (draft, studio foundation) | crate `karb-module-studio`: Composition + 11 ops, pure, not wired, 35 tests [R] | Studio |
| #654 (conversation-first editor) | chat inside the page editor, proposal shown in preview, uses existing changesets [R] | App change, UI change |
| #659 (draft) | research: six UI primitives (Node, Scale, Definition, Binding, Action, Change) [R] | UI change, App change, Studio |
| #662 (packs variety) | each industry pack gets its own look and variants (#660) [R] | UI change |
| #650 (draft) | superseded "first real run" plan (C0 slice 1) [R: plan says superseded] | Lead, Business context |
| #646, #647 | research records for AI-infra unknowns and the I/O inventory [R] | foundation |
| #663 | draft edge-contract and security spec [R] | none of the six |
| #561 | agent guard hook, agent dev-system design [R] | none of the six |
| #586 | Individual Needs Matrix research | Business context (#634, #635) |

Not on `dev` and not an open PR: the content engine design (`.worktrees/content-engine`, PR #362 per its own header) [R]. No open PR builds: assets module, library module, transfer module, render port, envelope, memory, goals, embeddings [R: not in `gh pr list`; modules list in `.worktrees/jobs/crates/modules` has no assets, library, transfer, studio].

---

## 1. Studio (carousel, poster, video, audio from one composition document)

### 1.1 Today
- On `dev`: nothing. No studio, render or publisher code. The nearest code is `crates/core/src/storage/media.rs` (image variants 320 to 1920) [R: file-module spec §2]. [R]
- On PR #644 (draft): `crates/modules/studio`, document and ops only; "does not depend on karb-core, is not registered in modules/all" [R].
- Specs: `.worktrees/studio/.../2026-12-20-studio-composition-design.md`, render-service spec (draft, takumi spike), content-engine design (draft), issue #623 (content ADK, stills first, "planning only") [R].

### 1.2 Mechanisms underneath, with evidence

| # | Mechanism | Evidence (issue / spec, quote) | Covered by | 
|---|---|---|---|
| a | A composition as typed data, same edits for person and agent | #617 "edited by a person and by the agent through the same Commands" [R] | not covered (PR #644 is the data type only) |
| b | A versioned document with history, stored somewhere | studio spec §5: "No ADR covers versioned documents yet" [R]; #617 "Needs a versioned document (ADR 0011 direction)" [R] | not covered |
| c | Batched edits so the hash-chained log stays small | studio spec §5 "whether each change, each saved version or each approved changeset writes the event is open" [R] | not covered |
| d | Which ops are Auto or Ask for an agent | studio spec §5 "not decided" [R] | partly: P3 `submit` gives Auto/Ask/Never routing (S2); per-op levels still undecided |
| e | Render stills in process; video via frames to ffmpeg | render-service spec "RenderPort: render(template_id, locale, slots, brand)" [R]; studio §4 spike [R] | not covered |
| f | Heavy work off the request path, with progress | studio §4: ffmpeg "631 to 666 MB" [R]; render spec "Metered and capped through the wallet" [R] | partly: P1 `jobs::at` once (S3); the plan says the dispatcher "runs due jobs one after another" and must change for fast loops [R]; no progress, no concurrency cap [I] |
| g | A file with identity, origin, hash | studio D9 "Media is named by a storage id... becomes an envelope id when that lands" [R] | not covered |
| h | Vision and speech input to the model | studio §5 "Vision and speech input... are not designed" [R]; #359 table of AvalAI endpoints [R] | not covered (P7 first version is text only) |
| i | A model call under a budget with failover | content-engine §4.2 "Model classes, not model names" [R] | covered: P7 (S5) for the gate; model classes are config in engine [R] |
| j | Run a creative pipeline with approval (plan, draft, adapt, approve, publish) | content-engine §4.4 "one approval covers the piece and its variants" [R]; #389 [R] | covered: P4 Run (S4) + P3 (S2) |
| k | Publish to site and Bale channel, withdraw, schedule | content-engine §4.5 "Publisher port: publish(variant, when) -> receipt, withdraw(receipt)" [R]; #388 [R] | partly: P1 `jobs::at` for the time; the port itself is not covered |
| l | Prompt packs and a Persian evaluation set | content-engine §4.3 "a small evaluation set (inputs plus a rubric)" [R]; plan "Persian case set... its own small task" [R] | not covered |
| m | A description of UI as data for an editor, "time runs left to right in RTL" | studio §5 "A time line editor is a new class of UI for the catalog (FD-27)" [R] | not covered (UI area) |
| n | Business context for the writer (products, posts, analytics) | #387 "entity.list ... and entity.get as read commands" [R] | partly: P6 (S3), but see conflict C5 |
| o | Memory of voice and past posts; similarity check | #623 "similarity check against past posts" [R] | not covered |
| p | Measure results per post and channel | #390 "bazdid attributes visits, leads and sales to posts and channels" [R] | not covered (goals and metrics gap) |

### 1.3 Foundation gaps (Studio)
Versioned document (b, c); render port and heavy-work queue (e, f); senses (h); envelope or file identity (g); publisher and channel port (k); prompt packs and evaluation (l); node/ops format shared with pages (a, see UI area).

---

## 2. Lead (lead engine and sales loop)

### 2.1 Today
- Modules `leads` and `crm` on `dev`: `crates/modules/crm/src/outreach.rs` (draft, approve, mark_sent, log_reply), `pulse.rs` (follow-up drafts on a 10 minute timer in `crates/server/src/app.rs`), demo link `/d/{tag}` (`crates/server/src/demo_link.rs`) [R: io-inventory rows 23, 24].
- Revenue circulation S1 to S5 released; "#472 and #494 are ancestors of v0.18.11" [R: #545 body]. S6 has a plan file (`plans/2026-12-20-revenue-circulation-s6.md`) [R: file exists]. S7 (content and video) and S8 (AI wording) not started [R: spec §6].
- Stage 1 of the plan moves the pulse onto a declared job [R: branch commit].
- Not built: unified inbox (#324), inbound reply capture ("no reply path into the CRM exists today", spec §5.2) [R], sales-loop dashboard (#377, on hold).

### 2.2 Mechanisms underneath

| # | Mechanism | Evidence | Covered by |
|---|---|---|---|
| a | Work that runs on a schedule (follow-ups due, stale review) | revenue spec §5.3 "tokio interval task"; #393 "A trigger that creates runs on a schedule" [R] | covered: P1 (S1) for pulse; P1 `jobs::at` (S3) for per-lead delayed work |
| b | React to an event (won from payment; referral after N days; lead unanswered for N hours) | revenue spec §5.1 "`won` set from the payment event"; ai-native C3 "lead unanswered for N hours" [R] | covered: P2 (S3); plan names the CRM referral ask as the second consumer candidate [R] |
| c | A person approves a machine's draft; one inbox | revenue §5.4 "joins the one list when C0 lands"; plan P4 [R] | covered: P3 (S2), CRM drafts via `crm.outreach.approve` |
| d | A durable multi-step run with one model step | plan "first proactive proof is the lead follow-up with one model step" [R] | covered: P4 (S4) |
| e | An agent reads lead fields without name and phone | plan P6 "receives no name and no phone" [R] | covered: P6 (S3) |
| f | Delegated actor for the pulse and workflows | plan P1 "act as the system with exactly the permissions they declare" [R] | covered: P5 (S1 for jobs, S4 for roles) |
| g | A model call under budget and redaction | revenue §3 "no clinic names or phones to AI"; #181 [R] | partly: P7 (S5) redacts text; "Names, health details... go as they are" (ai-native R10) [R] |
| h | Two-way messages per contact; reply capture; unsubscribe | #324 "threaded per contact and linked to the CRM record" [R]; revenue §5.2 "Replies and 'stop' are logged by hand in v1" [R] | not covered (envelope phase 3) |
| i | One outbound door with consent, cap, cancel | io-inventory gap 3 "Five sends skip the outbox" [R]; #499 "cancel a queued outbox message and check a channel is available" [R] | not covered |
| j | Attribution tag per outgoing asset, funnel read model | revenue §5.5 "counts per stage per week and per asset_tag" [R] | not covered (metrics read model) |
| k | Goals with a measure (outcome trial) | #393 "Measure... no_show_rate" ; #392 pack goals [R] | not covered |
| l | Memory of what worked; learn step | revenue §1 "learn"; "learning automatically is a later slice" §5.5 [R] | not covered |
| m | Retention, erase-lead, outbox copy after erase | #498 "retention rule, outbox copy after erase, and an erase-lead command" [R] | not covered (erasure across derived data) |
| n | Import contacts (vCard, Excel mapping) | #331 [R] | not covered (import wizard) |
| o | Templated video as outreach proof | revenue §5.6 "Video (v1, templated, in-house)" [R] | not covered (RenderPort) |
| p | Voice note or business-card photo becomes a lead draft | #180 "business-card photo plus 'register this as a customer' produces a CRM proposal" [R] | not covered (envelope, senses) + partly P3 for the proposal |
| q | Multi-record proposal ("business, contact, won opportunity, follow-up") | #179 "one changeset of 3-4 operations, previewed and applied atomically" [R] | partly: P3 pins one command and one input hash [R]; a batch with preview is the page-changeset shape, which the plan keeps separate (P3) |
| r | Lead dashboard: pipeline, KPI board | #377 (on hold) [R] | not covered (Binding/Action in UI area) |

### 2.3 Foundation gaps (Lead)
Envelope and two-way channel thread (h, p); outbound door (i); goals and metrics read models (j, k); memory (l); erasure and import (m, n); render port (o); multi-op proposal with preview (q).

---

## 3. UI change (design system, catalog, themes, dashboard, page model)

### 3.1 Today
- Public pages: `crates/core/src/site/page.rs` (two-level sections and blocks), `blocks.rs` (19 block defs, 39 variants), `theme.rs` (11 looks, 3 type pairs, all Vazirmatn), `crates/server/src/render.rs` (MiniJinja, template override dir) [R: RFC §2.1].
- Dashboard: SvelteKit, 23 `*.catalog.ts` entries in `web/dashboard/src/lib/components`, `SchemaForm.svelte`, `x-` vocabulary used 400+ times but never written down [R: #618, descriptor §2].
- Packs use almost none of the range: "0 blocks with a variant, 0 of 84 sections with a band" [R: inventory §c].
- Decided 2026-12-20: RFC option C, typed node tree, stages "Now, 0, 1, 2, 3" [R: RFC top]. The founder "remains unsatisfied with the UI side" and wants one more discussion [R].

### 3.2 Mechanisms underneath

| # | Mechanism | Evidence | Covered by |
|---|---|---|---|
| a | A description of UI as data (typed tree, `{id,type,variant?,props,style?,children?}`) | RFC §5.4; inventory "Node: four declarations and eleven walkers" [R] | not covered by the seven; PR #645 and #659 only |
| b | One description per entry, checked at boot (`x-` vocabulary, catalogue out of kernel) | descriptor §5.1 "stops the boot on a keyword that is not in the table" [R]; RFC stage 1 [R] | not covered; PR #645 is the spec and kit part |
| c | Site-level scales (spacing, type ramp, motion, breakpoints) | RFC §5.6 "Two sites with the same tree and different scales read as different designs" [R] | not covered |
| d | Versioned compositions that a page pins; move to a newer version after preview | RFC §5.7 "a page pins the version it used" [R] | not covered (versioned document gap) |
| e | A change as a list of ops, one version, one approval | RFC §5.10 item 2 "Studio's rule... is adopted for page trees" [R]; inventory "Change" [R] | partly: P3 holds the approval; ops list and tree ops not covered; page changesets stay separate [R: plan P3] |
| f | A preview that has no side effects and is faithful | ui-catalog spec "Preview: faithful and isolated" [R]; #82 gap noted in that spec [R] | not covered by primitives; exists for pages (`/v1/changesets/{id}/preview/{page_id}`) [R: PR #654 spec §2] |
| g | Binding (a node shows business data) and Action (a node runs a command) | inventory "Binding and Action are missing from the RFC" [R] | partly: P6 gives named read sources (inventory §d says a generated `find` is a source with shape records) [R]; P3 `submit` is the Action door [R]; the node-side contract is not covered |
| h | An agent that edits the page conversationally with approval | PR #654 spec §1; #653 [R] | partly: P3 (S2) for the proposal; page changesets remain the live path |
| i | Fenced custom CSS and HTML | RFC §5.8 "a module `custom`... No kernel change" [R] | not a primitive; a module (RFC) |
| j | Catalogue moves out of the kernel (about 890 lines) | RFC §5.1 "+60 lines of contract and −890 lines of catalogue" [R] | not covered; one `core-change` PR (RFC stage 1) |
| k | Module blocks and sections | module-sections spec [R]; seam `ModuleBuilder::block` exists [R] | exists |
| l | Island blocks inside a size budget | island-blocks spec; RFC stage 3 "Islands: BlockDef.island" [R] | not covered; needs `core-change` |
| m | Dashboard patterns fed by the engine (ToolCallCard, ApprovalInbox, RunTrace) | #618 B4 [R] | depends on P3 inbox (S2) and P4 |
| n | Persian typefaces vendored | RFC D6 [R] | not a primitive |

### 3.3 Foundation gaps (UI)
Node and Change (a, e); Definition with `x-agent`, `x-permission` (b); Scale (c); versioned composition (d); Binding and Action contract (g); preview for any proposal (f).

---

## 4. File manager (files, assets, media, large sharing, "any file in, understood")

### 4.1 Today
- `storage_object` and `storage_variant` (migration 0018); `crates/core/src/storage/{blob.rs,media.rs,mod.rs}`; S3 adapter `crates/providers/s3`; dashboard `/files` tile grid; share links `/s/{token}`; wallet metering of bytes [R: file-module §2, transfer §3].
- No `assets` module, no hash, no origin, no "used in", no replace [R: file-module §2; io-inventory gap 7].
- Three upload rule sets (staff media, member ADR 0027, intake) [R: io-inventory row 17].
- Picker bug fix PR #463 was in flight when the specs were written; not in the open PR list now [R].

### 4.2 Mechanisms underneath

| # | Mechanism | Evidence | Covered by |
|---|---|---|---|
| a | A file with identity, origin and a content hash | io-inventory gap 7 "no content hash and no uploader column"; envelope §4 "content_hash" [R] | not covered (envelope) |
| b | A file with meaning: alt, licence, consent, focal point, group, archive | asset-library-slice1 §3 entity `asset` [R] | not covered (module `assets`, slice 1 needs "no kernel change and no AI") |
| c | Search by words, Persian-normalised | slice1 "FTS5 side table `assets_search`" [R] | not a primitive; module |
| d | Search by meaning | file-module slice 5 "meaning search"; ai-native R8 "keyword only (SQLite FTS5)... misses the same idea in other words" [R] | not covered (embeddings; no embedding code found [I]) |
| e | A usage index rebuilt on save and on a schedule | file-module §5 "A module job reads pages, settings and shop products on save and on a schedule" [R] | covered: P1 (S1) for the schedule, P2 (S3) for "on save" |
| f | React to an upload and understand the file | file-module L2 "An upload-complete event... starts an engine run with a role `file_reader`" [R]; §11 "How a module subscribes to the upload event without polling" unresolved [R] | covered: P2 (S3) + P4 (S4) for the trigger and the run |
| g | Understanding output as suggestions, never silent writes | file-module L2 "stored as suggestions (field, value, model, confidence, run, state)" [R] | partly: P3 pins a command and its input; a suggestion store with confidence is not covered |
| h | Model calls for OCR, vision, transcription, embeddings under budget | #359 table; file-module L2 "wallet hold on each call" [R] | partly: P7 covers the gate for text; "the contract needs content parts for images and audio (#297, step 1)" [R] is not covered |
| i | Personal images never go online ("privacy line") | file-module §5 "pixels and audio cannot be redacted"; envelope "never goes online" [R] | not covered: plan P7 says labels and the rule "arrive with the envelope" [R] |
| j | Replace keeps id and URL; serve gate (consent, licence, quarantine) | file-module §5 "The kernel `/media/{id}` route asks the module's resolver" [R] | not covered: needs one kernel seam, `core-change` |
| k | One upload gate with named profiles | file-module §9 item 1 "Three upload rule sets... become profiles of one gate" [R] | not covered |
| l | Resumable multipart to 50 GB; list parts; range; lifecycle | transfer §3 "a way to list uploaded parts so a browser can resume (no such route anywhere)" [R] | not covered |
| m | Traffic and storage quota tied to a plan; grace; sweep hook | transfer §3 "grace period and 'plan lapsed' deletion" [R]; §5 "extends the kernel sweep through a hook" [R] | not covered (Job covers a timer, not the kernel sweep hook [I]) |
| n | Abuse path: report, disable link, rate limits | transfer §5 "Abuse (new, it does not exist today)" [R] | not covered; module work |
| o | Per-owner wallet vs site wallet | transfer §3 "the wallet bills the operator, not the owner" [R]; #446, #639 [R] | not covered (on hold) |
| p | Export and import package of files and metadata, dry run | file-module §5 "`assets.jsonl`... audited"; #323 [R] | not covered |
| q | Camera capture, receipt reading, duplicate guard | #334 "Duplicate guard: the same receipt... is never recorded twice" [R] | not covered |
| r | Bale and dashboard attachments | #180, #297 [R]; io-inventory gap 8 "Attachments are dropped at the provider" [R] | not covered (envelope phase 1) |
| s | Module adds its own HTTP routes | transfer §3 "a module cannot add its own HTTP routes" [R] | not covered |
| t | A module hook to ask "may this be served" and to subscribe to events | slice1 §2 "A module has no background job and no event hook" [R] | partly: P1 and P2 give job and event hook; serve gate not covered |

### 4.3 Foundation gaps (File manager)
Envelope or file identity (a, r); senses and the privacy line (h, i); meaning search (d); module seams: serve resolver, route, sweep hook, member profile, upload gate (j, k, m, s, t); resumable storage API (l); export and import package (p); suggestion store (g).

---

## 5. Business context (what the AI knows about a business)

### 5.1 Today
- Business profile ("brain"): `crates/core/src/agent/brain.rs`; the assistant reads pages and the profile only [R: content-engine §3].
- Module `knowledge`: `kb_source`, FTS5 keyword search, chunking, Persian normaliser [R: knowledge-library §2]. `knowledge.search` is "filtered out of the toolbox" [R: content-engine §3].
- Engine (`crates/engine`): roles in TOML, no production role, nothing creates a run [R: ai-native §4 R2, R3; plan].
- No memory facts, no goals, no embeddings, no skills as data [R: ai-native §4; I: grep of `crates` found no embedding code, see section 11].
- Whole conversation sent on each turn, no limit (R6) [R].

### 5.2 Mechanisms underneath

| # | Mechanism | Evidence | Covered by |
|---|---|---|---|
| a | An agent reads these records (products, leads, bookings, analytics) | #387 "entity.list... and entity.get as read commands"; ai-native C1 [R] | partly: P6 (S3); see conflict C5 |
| b | An MCP server and "how an agent learns a business" | #459 "how an agent knows the context of any business and what it can interact with" [R] | not covered; plan "Projections... after phase 4" in envelope [R]; design-only issue |
| c | Memory: facts with source, date, trust, expiry; owner sees, corrects, deletes | ai-native C2 "listed in the dashboard where the owner corrects or deletes it" [R]; #635 [R] | not covered (plan: "then memory") |
| d | Summarise long conversations | ai-native C2 "summarised past a size limit"; R6 [R] | not covered |
| e | Skills as versioned records, only narrow a role | ai-native C1 "A skill can only narrow what its role may do" [R] | not covered (prompt packs, content-engine §4.3) |
| f | Evaluation of answers with fixed Persian cases | ai-native R9 "No evaluation of answer quality was found" [R]; #637 [R] | not covered |
| g | Goals with measure, target, period; pack default goals | #326 "KPI, a target and a period"; #392 [R] | not covered ("then goals") |
| h | A background agent on a schedule, quiet day costs nothing | ai-native A "A quiet day costs nothing and sends nothing" [R] | covered: P1 + P4 (S1, S4) for the machinery; goals themselves not |
| i | An interview that builds profile, goals and site | #333 "Answers become proposals, not silent writes" [R] | partly: P3; interview skill and profile writes not covered |
| j | Understand files, photos, voice into knowledge sources | ai-native B; #622 tracer "price list that becomes a knowledge source" [R] | not covered (envelope, senses) |
| k | Search by meaning | ai-native B "meaning search" [R] | not covered |
| l | Personal data placeholders; redaction before every model call | #181 [R] | covered for text: P7 (S5), existing `Redactor` restores values [R: io-inventory row 27]; not for images or names |
| m | A model call under a budget, one door | plan P7 [R] | covered: P7 (S5) |
| n | Provenance of every AI change: who asked, model, prompt version, sources | #183 [R] | partly: P5 names the job or owner in the cause; P7 writes the telemetry row; prompt version and sources not covered |
| o | Untrusted data fenced from instructions; Rule of Two | #235; envelope principle 4 [R] | covered: P4 (S4) carries "D4, the explicit list of internal writes (#235)" [R]; fencing of tool results not covered (io-inventory gap 5) |
| p | A reader's approved reads must not leak (`knowledge.search` restricted sources) | #234 [R] | partly: P5; denylist is engine policy |
| q | Consumer chat runtime: stream, cancel, history, memory | #634 [R] | not covered; plan S6 makes the assistant a run [R] |
| r | Business map (how each business type works) as data | #280, #283, #284 (research) [R: titles only] | not covered |
| s | Export of all memory, delete across derived data | #635 "including derived indexes" [R] | not covered |

### 5.3 Foundation gaps (Business context)
Memory (c, d, s); goals and metrics (g); skills, prompt packs, evaluation (e, f); senses and meaning search (j, k); envelope (j); read fields home (a, see C5); provenance detail (n); realtime chat runtime (q).

---

## 6. App change by UI (an owner or an agent changing the application itself)

### 6.1 Today
- The agent can edit pages only: four page commands queued as one changeset per turn, never applied until a person approves; preview via the public renderer [R: PR #654 spec §2; io-inventory row 12, 25].
- Owner can change theme settings, block order, variants through the dashboard [R: RFC §2.3].
- Custom fields exist as an ADR (0010, name only) [R: ls]; data browser "daftar" [R].
- A new block type, variant, typeface needs a developer and often a kernel change [R: RFC §2.3].
- Modules are compile-time crates; production builds `--no-default-features --features leads` [R: project CLAUDE.md]. "Dynamic build in provisioning" is #325 (parked) [R].
- Research only, not approved: #594 governed self-extension, #593 business as a codebase, #380 assistant that builds your own software, #589 [R].

### 6.2 Mechanisms underneath

| # | Mechanism | Evidence | Covered by |
|---|---|---|---|
| a | Propose a change to any record (not only pages), preview, approve, apply atomically | #179 "assistant can propose create/update on any entity, not only page edits" [R] | partly: P3 (S2) pins one command and one input hash; the atomic multi-op batch with preview stays the page-changeset shape (P3 default) [R] |
| b | A person approves the machine's proposal; one inbox | plan P3 [R] | covered: P3 (S2) |
| c | Conversation knows the page being edited; proposal in preview | PR #654 spec §4 "The turn knows the page" [R] | partly built (slice 1); depends on P3 for the id later [R: spec §5] |
| d | Page tree ops (insert, move, wrap, set_style, pin) | RFC §5.10 [R] | not covered (Change primitive of #659) |
| e | Undo, revert, restore | #604 "no revert, undo or restore command exists" [R]; #183 "undoable where the command allows it" [R] | not covered |
| f | Versioned configuration, history of settings and knowledge | #593 "History of configuration and knowledge" [R]; theme revisions exist per `settings` [R: PRIMITIVES row 4] | not covered |
| g | Schema versions for module and JSON fields | #605 "module schemas aren't versioned" [R] | not covered |
| h | Module boundaries enforced (manifest `kernel`, `provides`, SDK range) | #612 "never enforced" [R] | not covered; prerequisite for modules built by anyone but us [I] |
| i | AI-generated capabilities: declarative before executable; sandbox | ai-native C4 "starts with an RFC" (ADR 0016 "never writes code"); #594 [R] | not covered |
| j | Enable a module on a site without a rebuild | #613 "6 of 8 industry packs need modules the production leads build doesn't have"; `pack apply` refuses [R] | not covered |
| k | The agent knows what exists and what it may do (catalogue, vocabulary) | #618 "so the agent can be told which pattern fits which entity"; descriptor §3 gap 3 [R] | not covered (Definition); P6 gives reads only |
| l | A command denylist for agents | #234 [R] | partly: P5; denylist enforced in engine policy |
| m | Owner-visible provenance "why did this change?" | #183 [R] | partly (see 5.2 n) |
| n | A trigger from the owner's data ("when X, propose Y") authored by the owner | ai-native C3 "A workflow is a record: trigger, condition, skill or command, approval" [R]; plan Run "a workflow is data" [R] | covered: P2 + P4 (S3, S4), authoring UI not |
| o | Actor of owner-configured automation never above the owner | plan P5 "never above that person" [R] | covered: P5 (S4 `agent_in_role`) |
| p | Dashboard screen composed from an entity schema | #618 B5 "Entity detail screen composed from the entity schema" [R] | not covered (Binding) |
| q | An owner or agent adds fields or entity types | not found as an issue; ADR 0010 "custom fields" exists as a document [R: ls only, not read] | could not determine (see section 11) |

### 6.3 Foundation gaps (App change)
Multi-op proposal with preview (a); revert and versioned history (e, f); Definition / vocabulary the agent reads (k); Node and Change (d); governed extension and schema versioning (g, h, i, j, q); module enablement without rebuild (j).

---

## 7. THE GAP TABLE (most widely needed first)

Count = areas of the six that need it (St Studio, Le Lead, UI, Fi File, Bc Business context, Ap App change). "Before" = must exist before the area can start; "With" = can come with the area.

| # | Gap (what it is) | Areas that need it | Existing design | Work in flight | Before or with |
|---|---|---|---|---|---|
| 1 | **Versioned document with history, pin, revert.** Stored tree, many small edits, one saved version per change, restore. | St, UI, Ap, Fi (replace keeps id, revisions), Bc (history of knowledge) = 5 | none unified. Studio §5 asks the question; RFC §5.7 (pin versions); #593 research. ADR 0011 is "invoices and gapless numbering" per studio spec [R], not a precedent | PR #644 (ops only, no storage); RFC stage 2 not started | **Before** Studio stage 2 and RFC stage 2; **before** App change can offer undo |
| 2 | **Envelope: one door in and out** (identity, origin, trust, hash, lineage, quarantine; two-way thread; one outbound door with consent, cap, cancel). | Le, Fi, Bc, St (media id D9) = 4 | `2026-12-18-envelope-design.md` (draft; "Design now, build after the own sites are ported") | none; #575 parked; PR #647 research; #499 (cancel) open | **Before** file understanding (Fi L2), #622 tracer, Bale photo path; **with** Lead sends and Studio publish |
| 3 | **Senses plus privacy line**: image, audio, OCR, extract content parts in the AI contract; personal pictures never online. | Fi, Bc, Le (#180), St (vision loop, captions) = 4 | #359 (facts), ai-native part B, file-module §5 privacy line, envelope "ai_route" | none. P7 first version is text only [R] | **Before** any "any file in, understood" work |
| 4 | **Shared description and op format for UI as data**: Node (tree), Change (ops), Definition (`x-` vocabulary incl. `x-agent`, `x-permission`, checked at boot). | UI, Ap, St (slots, op naming), Bc (what an agent may read) = 4 | RFC `2026-12-20-page-model-layout-as-data-rfc.md`; `2026-12-20-ui-descriptor-design.md`; inventory (research, PR #659 draft); decisions U1 to U9 await the founder | PR #645 (descriptor, widget registry), #654, #662 | **Before** RFC stage 2 and the agent editing trees; Definition first (U3 default) |
| 5 | **Multi-op proposal with a side-effect-free preview** (a batch of commands across entities, shown, approved, applied atomically). | Ap, Le (#179 register customer), UI, St (frame thumbnails), Bc (interview writes) = 5 | #179 acceptance; ui-catalog "Preview: faithful and isolated"; plan P3 keeps page changesets separate | none for non-page entities; #654 uses page changesets | **Before** App change beyond pages; **with** P3 otherwise |
| 6 | **Prompt packs, skills as data, Persian evaluation set.** | St, Le (S8 wording), Bc, Ap (assistant quality) = 4 | ai-native C1 and R; content-engine §4.3; #389; plan "its own small task" | #637 (benchmark spike) filed; nothing built | **With** the first model-writing run; evaluation set **before** any prompt change goes live [I] |
| 7 | **Export, import and erase across derived data** (open package; dry run; erase transcripts, embeddings, drafts, outbox copies). | Le (#498, #331), Fi (#323, assets.jsonl), Bc (#635), Ap (business as codebase), St (media consent) = 5 | ADR 0017 (export); file-module §5; #323 and #635 are issues without a spec | none | **With**; erase part **before** any model writes to leads at scale [I] |
| 8 | **Memory** (facts with source, trust, expiry, owner-correctable; summarising). | Bc, Le (learn step), St (voice, past posts), Ap (long conversations) = 4 | ai-native C2 (one paragraph); #635, #634 design issues | none | **With** Business context; plan puts it "then memory" after S6 |
| 9 | **Goals and metric read models** (goal, target, period; funnel; per-post results). | Bc, Le, St (#390) = 3 (UI: KPI board #377 weak) | #326, #392, #393; PRIMITIVES row 13 "planned"; revenue §5.5 | none | **With** (the plan says "then goals") |
| 10 | **Module extension seams**: module routes, serve gate (resolver), sweep hook, per-mount member profile, upload gate profiles, resume route. | Fi (assets, transfer), UI (custom module), St (editor routes) = 3 | file-module §5; transfer §4 and §6 slice 2 | none | **Before** assets slice 2 and transfer slice 2 |
| 11 | **Render port and heavy-work queue** with progress and concurrency cap (stills in process, video through ffmpeg). | St, Le (S7 video proof), Fi (renditions, OCR processors "off the request path") = 3 | render-service spec (draft); studio §4 spike (scratch); revenue §5.6 | none; PR #644 is data only | **Before** Studio stage 1 stills and #388 cards; P1 `jobs::at` helps but is sequential [R] |
| 12 | **Publisher and channel port** (publish at time, receipt, withdraw; Bale sendPhoto). | St, Le (S7), Bc (digest to owner) = 3 | content-engine §4.5; revenue §5.8 `ChannelPort`, `PublisherPort` | ChannelPort partly built in S4 (manual, Bale) [I: from #545 B2 wording and spec]; no PublisherPort | **With** Studio or content slice 2 (#388) |
| 13 | **Governed self-extension and schema evolution**: module schema versions, manifest enforcement, declarative-first AI-made capabilities, enable a module without a rebuild. | Ap, UI (owner compositions), Bc (owner-edited skills) = 3 | ai-native C4 (RFC first); #594 research; Extension Ladder in `docs/KARBAFT_MASTER_REFERENCE.md` (named by #594, not read) | none; #605, #612, #613, #325 are open findings | **Before** App change can add fields, modules or tools |
| 14 | **Meaning search** (embeddings, retrieval). | Bc, Fi, St (similarity), Le (weak) = 3 | #359 (`/embeddings`), ai-native B "then meaning search" | none | **With**; needs gap 3 |
| 15 | **Binding and Action contract** for nodes (data source by name with shape; command by name). | UI, Ap (#618 B5), Le (#377 board) = 3 | inventory §6 and §7 (research); descriptor `x-shape`, `x-command` "added only when a consumer needs them" | none | **With** UI stage 2 |
| 16 | **Scale primitive** (site scales, looks as data, motion, breakpoints). | UI, St (brand tokens per channel) = 2 | RFC §5.6; inventory §2 | #662 uses existing range only | **With** UI |
| 17 | **Realtime**: streaming chat, cancel, progress of long jobs. | Bc (#634), St (render progress), Ap (conversation) = 3 | #634 issue; #327 and #353 (parked) | none | **With** |
| 18 | **Resumable large-object storage API** (list parts, range, lifecycle). | Fi only = 1 | transfer §3 and §6 slice 1 spike | none | **With** transfer |

Plan note [R]: the plan builds P1 to P7 and stops at S6; gaps 2, 3, 8, 9, 14 are listed as "After stage 6" and gaps 11, 12 as "Content (#623) and the studio (#617) come after those".

---

## 8. Per primitive: open issues it would close or unblock

Only claims with a textual link are listed. "Closes" = the issue's stated gap goes away. "Unblocks" = the issue names that mechanism as a precondition.

- **P1 Job (S1).** Closes #656 (R). Unblocks: #393 step 2 ("A trigger that creates runs on a schedule", R); #326 heartbeat; #390 schedule triggers; #388 scheduled publish (needs `jobs::at`, S3); file-module slice 2 usage index (R: "A module job reads pages... on a schedule"); #356 active health checks [I]; #582 is a bug in the pulse and is not closed by moving it [I].
- **P2 Subscription (S3).** Unblocks: #326 ("a business event" trigger, R); #393; #390; file-module L2 upload-complete trigger (R, §11 open question); revenue S6 "won from the payment event" and referral (R/I); envelope phase 1 "how the event bus could trigger a run without polling" (R, §10).
- **P3 Proposal (S2).** Closes the dead end where an agent's `Ask` call is refused (R: io-inventory gap 4). Unblocks or partly closes: #382 gap 3 "one waiting list" (cited in ai-native, issue number not in the open list); #182 (approval UX needs a record to link to, R); #179 (single-command part only); #238 and #237 engine approval follow-ups (I); #498? no; #628 (the C0 plan, R); #622 tracer's approval step (R); #415 S4/S5 drafts in the inbox (R); #653 conversation uses its ids (R: spec §5).
- **P4 Run (S4).** Unblocks: #326, #393, #389 (`content_writer` role), #390, #622 (the run step), #235 (carried as D4, R), #361 slice 3 and 4, #333 interview [I]; S6 closes ai-native R1 (two agent loops).
- **P5 Delegated actor (S1 job, S4 role).** Partly closes #234 (the denylist part stays in engine policy, I); closes ai-native R2 "engine's owner is the system actor" (R); partly #183 (cause names the job or owner, R).
- **P6 Read projection (S3).** Closes #387's first checkbox in a different shape (see C5); partly #459 question 2 "what does an agent know about one business" (R); unblocks #361 slice 1 and the lead follow-up context (R).
- **P7 AI gate (S5).** Partly closes #181 (text only; R: redactor exists), #183 (telemetry row, R: "engine calls write no ai_invocation row"), ai-native R4 (wallet hold, done in #408 per envelope §3). Does not unblock #359, #297, #180, #334 because the first version is text only (R).

Nothing in the seven closes: #324, #293, #297, #334, #359, #447, #617, #618, #443, #323, #331, #633-#635, #594, #593 (R: by absence in the plan).

---

## 9. Conflicts (two sources ask for incompatible things)

**C1. Where approvals live (five statements).**
1. Plan P2/P3: the engine's store (`approval.rs`, ~800 lines) moves into the kernel as the Proposal store; page changesets stay a separate previewable batch listed in the same inbox [R].
2. Envelope §4 "Approval: One queue, the engine's... An envelope references an `approval_id`" [R]. Engine's queue is bound to durable runs ("run id, tool, step") [R: revenue §3].
3. Revenue circulation §5.4: outreach uses the kernel `Ask` path and "has its own" queue until C0 [R]; the plan's P4 says CRM keeps its own queue screen too [R].
4. #179 asks for one changeset of 3 to 4 operations applied atomically; P3 pins one command and one input hash [R]. A multi-op batch has no home in the plan except the page changeset shape.
5. Inventory U4 asks that Change (ops) and Proposal share a format; its default keeps changesets separate [R]. PR #654 spec §5 says the founder asked for "approval to become one primitive rather than a view over three stores" [R].
Effect: Lead, App change, UI and Business context each assume a different inbox contract.

**C2. Two file models.**
- file-module §4 B: "the asset id equals the storage object id" [R: line in the approach table]. Slice 1 §2: "the asset cannot reuse the storage object's id. It keeps its own id and a unique `object_id`" [R]. Same family of specs, opposite rules, and slice 1 is the one a PR would follow.
- Envelope header: "Replaces the framing of `file-module-design.md` (a file is one type of envelope) and retargets `asset-library-slice1-design.md` (it becomes the library screen on envelope ids)" [R]. Slice 1 is built on `storage_object` ids, with no kernel change.
- Upload gate: file-module "one gate with named profiles" vs transfer §4 "a per-mount member profile that allows large files and shares" as a kernel seam [R]; envelope phase 2 turns the three rule sets into profiles of the envelope gate [R].
- Size: file-module slices 1 to 5 take effect before the envelope exists; the envelope says migration is "strangler, one door at a time" [R]. If assets slice 1 ships first, it will have to be retargeted.

**C3. One document, several "Composition" words and shapes.**
- RFC §5.7: a composition is a named subtree with slots, versioned, pinned by pages [R]. Studio: `Composition { tracks: [Track { items }] }` [R]. #623: `Composition` is a "typed document: items, props, optional time ranges" in a content ADK contract (Brief, Composition, Asset) [R]. Descriptor §5.5: a flat ordered list [R].
- RFC §5.10 reconciles by shared envelope `{id,type,variant?,props}` and Studio's op model, but PRs #645 and #644 have not been asked to adopt it yet (D8 is a pending default) [R: RFC says "ask PR #645 to use `children`"].
- Placement: #617 asks whether a versioned document is a kernel primitive; #623 says "not a new kernel primitive: it is a module on top of the engine" [R]; RFC says the site model is "a candidate, not admitted" [R]. Ids differ: Studio 1 to 64 `[A-Za-z0-9_-]`, pages 1 to 40 `[a-z0-9-]` [R: RFC §5.10 item 4].
- Studio vs content ADK: #623 wants stills first and parks the timeline editor and video (matrix verdict "the scope is too big for now"); PR #644 and spec go the other way, building the time-based document first [R].

**C4. Order of work.**
- Plan: after S6, "envelope and senses... then memory, then goals... Content (#623) and the studio (#617) come after those" [R].
- #623 and the matrix: stills content is the real demand now, "#361 and #388 to #391 ... must be handled as one track", and #623 wants the second consumer to be "one dental client's Bale or site post" [R]. Content slices 1 and 2 have "No AI work" [R: #387, #388] yet the plan places them after S6 [R].
- Tracer bullet: plan says "price list that becomes a knowledge source (#622)" [R]; #622's exit test says "A receipt photo sent in Bale becomes an approved expense entry" [R].
- #545 sells offer A first with no AI [R]; the AI-native order says "Building starts after own sites are ported" (ai-native §7) [R]; the primitives program started on 2026-12-20 regardless [R: plan "go"].

**C5. How an agent reads business data (two designs for #387).**
- content-engine §4.1 / #387: generic `entity.list` and `entity.get`, personal fields redacted unless the role declares `reads_sensitive` [R].
- Plan P6: each record lists `AGENT_FIELDS`; kernel generates `<type>.read` and `<type>.find` [R].
- Inventory §d: `AGENT_FIELDS` "should be an `x-` keyword (`x-agent`)... not a second list beside `INTAKE_FIELDS`" [R], i.e. the field facts live in Definition, not in the Rust trait the plan sketches.
- Descriptor spec: redaction and masking by `x-permission` "Rust still decides" [R].

**C6. Kernel line budget claims.** Limit now 27,100 with 27,078 used [R: plan]. Claims on it: plan stages +350, +850, +500, +15, +100, then −1,300; RFC stage 1 +60 −890; inventory "+910 and −250" before the catalogue leaves; envelope phase 0 "several hundred lines"; file-module resolver seam; transfer resume route and member profile; U1 rename "+150 to 200" [R: #545 P4]; ZarinPal #543 "needs the core-change label" [R]. The plan's table and the inventory's table are both estimates, and no document sums them [I].

**C7. Smaller.**
- Revenue spec §5.3 says the pulse is a tokio timer and "the FD-48 job runner... is not used", while §8 [call] says "The pulse uses the existing job runner" [R]. Superseded by P1 but the spec is not amended [I].
- Chat runtime: #634 wants it "outside the kernel budget"; plan S6 makes the chat assistant a Run and takes ~1,300 lines out of the kernel [R]. Compatible only if the "consumer chat" is a separate thing from the owner assistant [I].
- File-module §3 puts the content hash at "no content hash, so no dedup" (#293) and envelope puts `content_hash` on the envelope row; slice 1 of the asset library has no hash column [R].
- Modules are "compile-time crates" (project rule) while #594, #380 and RFC D4 speak of owner-made or agent-made capabilities [R]; the only runtime-extension routes found are packs (data) and the fenced hatch module [R].

---

## 10. What each area can start on today (inferred from the table above)

- Lead: S6 and S7 can proceed; they need gap 12 and 11 only for S7. [I]
- UI change: "Now" step (packs refresh, #662) and RFC stage 0 (fenced hatch module) need nothing from the seven or from the gap table. Stage 1 needs one `core-change`. [R: RFC §6]
- Studio: stills through the render port need gaps 11 and 12 and the C3 decision; nothing from the seven. [I]
- File manager: assets slice 1 needs nothing (spec says so, R); slices 2 and 5 need gaps 10, 2, 3.
- Business context: reads need P6 (S3); memory and goals have no design beyond a paragraph.
- App change: needs gaps 5, 1, 13 before it goes beyond page edits.

---

## 11. Could not determine

- Whether an embedding or vector store exists in code: my grep of `crates` for "embedding", "vec0", "vector" hit only `crates/fleet-proto/tests/vectors.rs` and `crates/hub/src/handler.rs` (file not opened). Treated as none. [I]
- ADR 0010 (custom fields) and `docs/KARBAFT_MASTER_REFERENCE.md` (Extension Ladder): only the names were seen, not the text. App change item 6.2 q is therefore unresolved: whether owners can already add fields to a record.
- Whether the revenue circulation slices S4 and S5 are on `dev` (the matrix and #545 imply released in v0.18.11 for #472 and #494; the commit log was not checked).
- Whether PR #463 (picker fix) merged: not in the open list; not checked as closed.
- `docs/architecture/2026-12-18-agentic-workflow-architecture.md` and `data/platform/agentic/` (PR #519) were not found in `docs/architecture` on `dev`; #537 and #539 cite them. I did not open PR #519. Their content on skills, memory, goals could therefore not be compared.
- The study body of #343, #356, #422 to #430, #443 to #451 (except #446, #450), #496, #520 to #540 (except #537, #539), research issues #298 to #316: not read.
- The `studio` and `content-engine` worktrees are branches; whether they changed after I read them was not checked.
- Whether any live site has AI configured (ai-native §4 says it was not checked either).
- Whether the ChannelPort and approval queue of revenue S4 are on `dev`; the `crm` module's `outreach.rs` is named in io-inventory (row 23, at `0c262080`) so the draft, approve and reply commands exist [R]; the port trait itself was not located.
- Email: no sending code found (io-inventory §c). Webhooks and inbound SMS: not found. [R]
- Persian OCR and speech quality on the Iranian provider: unverified in every source [R: envelope §10].
