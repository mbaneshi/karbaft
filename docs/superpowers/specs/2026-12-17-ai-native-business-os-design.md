# AI-native business OS: platform, senses, heartbeat

**Status:** draft, waiting for the founder's approval. **Order chosen by the founder (2026-12-17):** platform, then senses, then heartbeat.
**Box:** 1 (engine) and 3 (customer space).
**Ties together:** #326, #359, #382, #297, #180, #387–#390. It does not replace those issues.

## 1. Intent

A business is treated as a living thing. It senses what happens inside and around it, remembers, notices what matters, and proposes or acts, also while the owner sleeps. An individual is a business of one and was used as the lens; the product is for businesses.

Ten-year picture, small solid steps: every part below ships on one site and is checked before the next starts.

## 2. Goals, non-goals, anti-goals

Goals:
- One way to run an AI agent in karb, with cost, approval and audit applied to all of it.
- What the business knows, and how it works, are data the owner can read and change.
- The agent understands text, files, images and voice, and video later.
- The agent works unprompted toward the owner's goals.

Non-goals: a consumer product for individuals (#344, #380, on hold); a central multi-tenant AI service; training models.

Anti-goals:
- An agent action that reaches the outside world without approval.
- Spend that can exceed the prepaid wallet.
- A skill or memory the owner cannot see, correct or delete.
- A foreign service on the critical path.

## 3. Constraints

- Iranian providers only on the critical path (FD-21); local model through the same contract.
- Both deploy targets, `cloud` and `onprem`; RAM per site stays a measured metric.
- One SQLite per business. A business's data is never read for another's.
- Kernel changes need the `core-change` label. New code goes in `crates/engine` or a module unless two consumers justify the kernel.
- Lead and customer data: retention, audit on export, redaction before any AI call.

## 4. Review: the AI in karb today

Read from `origin/dev` on 2026-12-17. Whether AI is configured on any live site was not checked.

**Solid**
- One provider adapter for AvalAI and local models, with failover.
- Phone numbers, emails and card numbers are masked before a model call and restored after.
- The site assistant holds money in the wallet before each call and records telemetry without prompt text.
- The assistant's edits become changesets the owner previews and approves.
- The engine has durable runs, park and wake, exactly-once effects, risk tiers, budgets, kill switches, retries and a circuit breaker.

**Gaps**

| # | Finding | Effect | Where |
|---|---|---|---|
| R1 | Two agent loops: the assistant (`core/agent/turn.rs`) and the engine runner (`engine/src/runner.rs`) | Money, approval and tool rules are built twice and already differ; two approval queues | #382 |
| R2 | The engine's owner is the system actor, so its model is offered no tools | Engine runs cannot do anything | `server/src/engine.rs` |
| R3 | Nothing in production creates a run, and no production role exists | Nothing is proactive | #326 |
| R4 | Engine model calls take no wallet hold; alerts are only logged | Background work could overspend, silently | #382 |
| R5 | The assistant's tools are page reads, the business profile and four page edits | It cannot search the knowledge base or see leads, bookings or shop | #387 |
| R6 | The whole stored conversation is sent on every turn; no limit or summary was found | Cost and context grow with use | new |
| R7 | Messages are text only | No files, images or voice | #359 |
| R8 | Knowledge search is keyword only (SQLite FTS5) | Misses the same idea in other words | #359 |
| R9 | No evaluation of answer quality was found | A prompt or model change cannot be judged | #389 |
| R10 | Masking works on text patterns only | Names, health details, images and audio go to the provider as they are | new |

## 5. Approaches

| | Approach | Trade-off |
|---|---|---|
| A | Heartbeat first: safety gaps, a schedule, a morning brief | Tests the whole loop early; looks modest |
| B | Senses first: files, images, voice | Demos well; nothing proactive |
| C | Platform first: memory, workflows, skills, sandbox | Matches the long picture; longest wait for outside feedback |

Recommended: A. **Chosen by the founder: C, then B, then A.** To shorten the wait for feedback, every part below ends with a test on one real site, karbaft.ir (builder's default, founder can change).

## 6. Design

Each part gets its own plan and ships separately, in this order.

### C0. One agent loop
The engine becomes the only runner. The chat assistant becomes a run that answers a person who is waiting, keeping its API, changesets and per-call wallet hold. A run has a real owner identity and a role that lists its tools. One "waiting for you" list covers all approvals. Closes R1, R2, R4.
*Done when:* the assistant behaves as before on the engine, a run stops when the wallet cannot cover the next call, and an engine alert reaches the owner.

### C1. Read tools and skills as data
Read-only tools for business context (#387): knowledge search, leads, bookings, shop, analytics. A **skill** is a versioned record: purpose, instructions, allowed tools, inputs, approval points. Skills ship with industry packs and are edited by the owner. A skill can only narrow what its role may do, never widen it. Closes R5.
*Done when:* one skill (reply to a new lead) is run by hand on karbaft.ir and its draft waits for approval.

### C2. Memory
Three kinds: the business profile (exists), knowledge sources (exist), and **facts** the agent learns. A fact has text, source, date, trust and an expiry, and is listed in the dashboard where the owner corrects or deletes it. A fact from an AI or an outside page is marked so and never counts as an instruction. Long conversations are summarised past a size limit. Search stays keyword until B adds meaning search. Closes R6.
*Done when:* a fact told in one conversation is used in a later one, and deleting it stops that.

### C3. Workflows
A workflow is a record: **trigger → condition → skill or command → approval**. This part builds the triggers (manual, a time, a business event) and the job queue behind them (`docs/PRIMITIVES.md` rows 10 and 11). It switches nothing on by default. Every workflow has a budget cap and an off switch.
*Done when:* "lead unanswered for N hours → draft a follow-up" runs on karbaft.ir and survives a restart without running twice.

### C4. Sandbox
The agent writes small tools and runs them in isolation: no network, no secrets, no direct database, time and memory limits; data goes in and out only as declared inputs and outputs. This changes ADR 0016 ("never writes code"), so it starts with an RFC and a throwaway spike on the mini PC target. If no isolation fits both targets, C4 stops and B starts.
*Done when:* the RFC is approved and one generated report tool runs under those limits.

### R. Evaluation (runs alongside C0–C4)
A fixed set of Persian cases per skill, with expected tool calls and forbidden actions, run before a prompt or model change. Closes R9.

### B. Senses (after C)
As #359: add `transcribe`, `vision`, `ocr`, `extract` and `embed` to the AI contract, metered like chat. Files are stored objects passed by reference. Order: files and images, then voice, then meaning search, then video (sound and sampled frames; provider support not checked). Before any personal file is sent out, the owner switches that kind on for the site, because masking does not cover it (R10).
*Done when:* a photo of an invoice and a Persian voice note each become a correct draft record on karbaft.ir.

### A. Heartbeat (after B)
As #326: goals with a measure, target and period; a workflow that runs each morning, reads the measures, and writes one short brief: what it noticed, what that is based on, one question, up to three proposals. A quiet day costs nothing and sends nothing. Research on the outside world (market, competitors, season) is read-only, cites its sources, and cannot call tools that change anything.
*Done when:* the founder gets the brief on karbaft.ir for seven days running and marks whether each one was worth reading.

### Builder's calls (check these)
- **Drafts are not sent.** Approving a lead reply or follow-up saves it; the owner sends it by hand. Sending needs an outbound command, consent and metering, and is later work.
- **Senses fill records that already exist.** A voice note becomes a lead draft; a photo or document becomes a knowledge source with the fields read from it. No accounting or invoice records in this spec.
- **Live tests do not block the next part.** A part may start once its automated tests pass; its karbaft.ir test stays open until the founder deploys, with AI configured and a funded wallet. karbaft.ir ships `leads` only, so booking and shop read tools are proved by automated tests.
- **Outside research starts from sources the owner supplies** (addresses, documents). Web search is a later, optional extra (FD-21).

## 7. Open, for the founder

1. **When does building start?** Today's order puts AI after site provisioning, and porting own sites is top priority. This spec changes neither until the founder says so. That includes whether the C0 safety fixes (R4) may go ahead on their own.
2. **May a sense be online-only?** Every feature is meant to work `onprem`, but whether a local model can handle Persian voice, document reading and images well enough is not known. Proposal: a sense works where the configured provider offers it and is visibly off elsewhere; no local speech or OCR engine in the first version.

## 8. Left to the builder

Table shapes, API names, the queue's internals, the summary method, and how C0 is split into pull requests.
