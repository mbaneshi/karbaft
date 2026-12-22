# AI-native primitives: the program

**Date:** 2026-12-20 · **Status:** approved by the founder on 2026-12-20 ("go"): the defaults P1 to P8 below stand, and stage 1 starts. **Revised the same evening** after a check of the whole backlog, and again while stage 2 was planned: read "Revision 1", "Revision 2" and "Revision 3" at the end first; where they differ from the text above, the later revision wins. The founder accepted the defaults R1 to R6 of Revision 1 on 2026-12-20 ("continue with your own suggestion"). **Issue:** #628 (AI infra 3). **Supersedes:** the "first real run" plan (closed PR #650), which solved one flow inside the engine and avoided the kernel.
**Builds on:** `PRINCIPLES.md` (principles 1, 2, 3, 6, 8), `KERNEL.md`, `docs/PRIMITIVES.md` rows 10 to 12, `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md`, ADR 0005, 0006, 0016, 0020, 0025, and the checks made for #626 and #627. Those checks are working notes held outside this repository (#557).

This is the map. Each stage below gets its own implementation plan, task by task, written when its turn comes. Stage 1's plan is `2026-12-20-primitives-stage1-jobs.md`.

## What the founder decided (2026-12-20)

1. The foundation is seven primitives, built as primitives: in the kernel where they belong, usable by every module and every agent. A use case proves a primitive; it is never the goal of a plan.
2. The kernel line limit (F20) may rise by a stated amount with each primitive.
3. A rule is an engine run, not a separate executor.
4. The first proactive proof is the lead follow-up with one model step. The file-understanding tracer (#622) is a price list that becomes a knowledge source.

## Why these are extractions, not guesses

The kernel rule is "two consumers to enter, three to freeze". Each primitive below already exists in the code several times, written separately:

- twelve background loops, each its own timer (seven in `crates/server/src/app.rs`, five elsewhere), plus the engine's minute tick;
- three approval lists (page changesets, engine approvals, CRM drafts), and a fourth case that queues nothing (an agent's `Ask` command is refused);
- two agent loops (`crates/core/src/agent/turn.rs` and `crates/engine/src/runner.rs`), each with its own wallet hold, its own tool rules and its own idea of who the agent acts for;
- hand-written read commands for agents (`knowledge.search`, `appointment.day`, the assistant's page reads), one per need.

A module today cannot declare background work or react to another module's event: `ModuleBuilder` has no method for either.

## The seven primitives

Signatures are sketches to fix the shape. The stage plans fix the exact ones.

### 1. Job (scheduler)

**What it is.** Durable background work declared as data: "run this command every N", and "run this command once at time T". The state survives a restart, a job never overlaps itself, and each job can be paused and seen.

```rust
pub struct JobDecl { pub name: &'static str, pub command: &'static str, pub every: Duration, pub perms: &'static [&'static str] }
// module: m.job(JobDecl { .. })
// once:   jobs::at(tx, when, Once { key, command, input, perms, cause })   // stage 3
```

**Lives in:** `crates/core` (`jobs`), declared through the SDK; the server owns the one dispatcher task.
**Consumers at entry:** `appointment.run_due` and `crm.pulse.run`, both already "a timer that runs a command as the system". The kernel's own loops (retention, wallet hold expiry, outbox) and the engine tick move later, one at a time.
**Replaces:** two hand-written loops in the server, which stops naming those modules.
**Done when:** both jobs run through the dispatcher with the same effects as today, a restart does not re-run a job that is not due, and a paused job stays quiet.

### 2. Subscription (trigger)

**What it is.** "When this event is committed, run this command, now or after a delay." A durable bookmark on the event log, so a restart loses nothing and nothing fires twice.

```rust
pub struct SubscriptionDecl { pub name: &'static str, pub event: &'static str, pub command: &'static str, pub delay: Duration, pub perms: &'static [&'static str] }
// module: m.on(SubscriptionDecl { .. });  input is {entity_type, entity_id, event, at}
```

**Lives in:** `crates/core`, on top of Job: its scanner is a job, its delayed work is `jobs::at`, keyed by the event's sequence number.
**Consumers at entry:** engine workflows (an event starts a run). **Stated plainly:** that is one kind of consumer. The second is named in the stage plan (candidates: the CRM referral ask that today lives inside the pulse scan; a shop request follow-up) and the primitive carries the ledger's 60-day review date.
**Replaces:** the in-engine trigger scan of the superseded plan; over time, polling scans that exist only because nothing could subscribe.
**Done when:** an event creates exactly one delayed command across a restart, and events from before a subscription was switched on do not fire.

### 3. Proposal (human in the loop)

**What it is.** One store for "a non-human wants to run a command that needs a person". The proposal pins the command and a hash of its input, records who proposed it and why, and expires. The person who approves is the one who executes it, with their own permissions (ADR 0025). One inbox lists everything waiting.

```rust
pub enum Submitted { Ran(Value), Proposed(ProposalId) }
impl Commands { pub async fn submit(&self, ctx: &Ctx, name: &str, input: Value, why: &Why) -> Result<Submitted, CommandError>; }
impl Proposals {
    pub async fn propose(&self, ctx: &Ctx, command: &str, input: &Value, why: &Why) -> anyhow::Result<ProposalId>;
    pub async fn decide(&self, ctx: &Ctx, id: &ProposalId, approve: bool) -> Result<Value, CommandError>;
    pub async fn pending(&self) -> anyhow::Result<Vec<Proposal>>;
}
```

`Commands::run` is unchanged: a person's call runs, an agent's `Ask` call is refused. `submit` is the door for non-humans: an `Auto` command runs, an `Ask` command becomes a proposal, a `Never` command is refused.

**Lives in:** `crates/core`. The engine's approval store (`approval.rs` and `approval/decide.rs`, about 800 lines) moves in and loses its engine-only fields; the engine keeps a thin adapter that parks a run on a proposal.
**Consumers at entry:** engine approvals (moved); the chat assistant's `Ask` calls (queued instead of refused; page edits keep changesets); the CRM pulse, which proposes the existing `crm.outreach.approve` for each draft so it appears in the inbox while CRM's own queue screen keeps working.
**Replaces:** the engine's private store; the dead end in the kernel gate; the missing screen for engine approvals. Page changesets stay a separate, previewable batch and are listed in the same inbox.
**Done when:** one endpoint and one screen list every waiting decision, an approval executed from either screen settles the other, and an agent's `Ask` call leaves a proposal a person can find.

### 4. Run (runtime)

**What it is.** Durable multi-step execution with a journal, a budget, kill switches and exactly-once effects. It exists in `crates/engine` and stays there. The changes: a run has an owner; a run can start with fixed steps, so a rule with no model is the same thing as an agent; a run is started by a command (`engine.run.start`), which a subscription, a job or a person calls; a workflow is data.

**Lives in:** `crates/engine`. No kernel lines.
**Consumers at entry:** the lead follow-up workflow; then the chat assistant, which becomes a run in stage 6 and takes about 1,300 lines out of the kernel.
**Carries over from the superseded plan:** its tasks 2 (owner), 4 (workflow definitions), 5 (fixed steps), 6 (the on/off switch), 9 and 10 (the follow-up record and the end-to-end test), and D4, the explicit list of internal writes for the Rule of Two (#235).
**Done when:** the lead follow-up runs end to end on karbaft.ir, survives a restart, and an answered lead costs nothing.

### 5. Delegated actor (who is acting)

**What it is.** One place decides what a non-human may do. Code-declared jobs act as the system with exactly the permissions they declare, as the two loops do today. Anything configured as data (a workflow, an agent role) acts for the person who switched it on, never above that person, and never decides its own proposals.

```rust
impl Actor {
    pub fn job(perms: &[&str]) -> Actor;                                        // stage 1
    pub fn agent_in_role(owner: &Actor, role: &str, allowed: &[String]) -> Actor; // stage 4
}
```

**Lives in:** `crates/core/src/auth.rs`. `Actor::agent_for` stays; the engine's `role_actor` becomes a call to the kernel.
**Consumers at entry:** jobs (stage 1), engine roles and the chat assistant (stage 4).
**Done when:** every write by a non-human names its job or its owner in the event log's cause, and no code outside the kernel builds an agent's permissions by hand.

### 6. Read projection (tool calling)

**What it is.** A record declares which of its fields an agent may read; the kernel generates the read tools. Reading business data stops being one hand-written command per need.

```rust
pub trait Entity { const AGENT_FIELDS: &'static [&'static str] = &[]; /* beside INTAKE_FIELDS */ }
// generated when the list is not empty: <type>.read {id} and <type>.find {where, limit}
// Auto, permission <type>:read, refused for a visitor, audited without values
```

**Lives in:** `crates/core/src/entity`.
**Consumers at entry:** `lead` (message, page, status: the follow-up's context, which replaces the hand-written read of the superseded plan) and one more named in the stage plan (candidates: `shop_product`, `booking` with the mobile masked as `appointment.day` does today).
**Replaces:** per-need read commands. The F1 safety test gets one reviewed class entry for generated reads, as it has for `*.intake`.
**Done when:** an engine role reads a lead through the generated tool and receives no name and no phone.

### 7. AI gate (safety)

**What it is.** One door for every model call, in a fixed order: decide (deny, local model, online), redact, hold the wallet, call with failover, capture, write one telemetry row. Today the chat assistant and the engine each do part of this; engine calls write no `ai_invocation` row.

```rust
pub struct AiCall { pub class: &'static str, pub sensitivity: Sensitivity, pub request: AiRequest, pub hold_ref: String }
impl AiGate { pub async fn call(&self, ctx: &Ctx, call: AiCall, r: &mut Redactor) -> Result<AiResponse, AiGateError>; }
```

**Lives in:** `crates/core/src/capability`. The engine's routing, retries and circuit breaker stay provider wrappers handed to the gate.
**Consumers at entry:** the chat assistant and the engine runner, both existing.
**First version:** the behaviour of today (text goes online, redacted) plus one site setting, `off | online | local_only`. Sensitivity labels and the "never online" rule for pictures and sound arrive with the envelope.
**Done when:** neither loop holds the wallet or writes telemetry itself, and a site switched to `off` makes no model call from either.

## Stages

Each stage lands with its consumers moved, behind its own tests, and can stop there with the system working.

| Stage | Builds | Consumers moved in the same stage | Kernel |
|---|---|---|---|
| 1 | Job (`every`), `Actor::job` | `appointment.run_due`, `crm.pulse.run` | grows |
| 2 | Proposal, `Commands::submit`, the inbox endpoint and screen, "an approval waits" notice | engine approvals, the assistant's `Ask` calls, CRM pulse drafts | grows; engine shrinks |
| 3 | Subscription, `jobs::at`, Read projection, `engine.run.start` | engine workflows; `lead` and one more entity | grows |
| 4 | Run: owner, fixed steps, workflows as data, internal writes (#235), `agent_in_role` | the lead follow-up, live on karbaft.ir | a few lines |
| 5 | AI gate | the chat assistant and the engine runner | about even |
| 6 | The chat assistant becomes a run | the dashboard chat and the Bale bot | shrinks by about 1,300 |

After stage 6: the envelope and senses (with the price-list tracer, #622), then memory, then goals, in the order of the 2026-12-17 spec. Content (#623) and the studio (#617) come after those.

Stage 2 can swap with stage 1 if the inbox is wanted first. Read projection (in stage 3) and the AI gate (stage 5) depend on nothing else here and can move earlier. The rest is in dependency order.

## The kernel line limit

`crates/core/src` has 27,078 lines against a limit of 27,100. Rough estimates, replaced by the measured number in each pull request:

| After stage | Change | Limit needed |
|---|---|---|
| 1 | about +350 | 27,500 |
| 2 | about +850 (about 800 of them leave the engine) | 28,400 |
| 3 | about +500 | 28,900 |
| 4 | about +15 | 28,900 |
| 5 | about +100 | 29,000 |
| 6 | about −1,300 | 27,700 |

Each kernel pull request raises the limit by exactly what it adds, says so in its description, and needs the founder's `core-change` label. By a rough count only about a quarter of the kernel is the primitive layer; the rest is features in the same crate (file storage, the data browser, the site model, the theme, plans, payments). A later change should make the alarm count the primitive layer only.

## Decisions for the founder

The first option is the default the stage plans are written for.

| # | Question | Options |
|---|---|---|
| P1 | Who a non-human acts as | **(a)** code-declared jobs act as the system with declared permissions, as today; anything configured as data acts for the person who switched it on. (b) everything as the system |
| P2 | One approval store | **(a)** the engine's store moves into the kernel as the proposal store. (b) three stores stay, with one screen over them |
| P3 | Page changesets | **(a)** stay a separate previewable batch, listed in the same inbox. (b) rebuilt on proposals now |
| P4 | CRM drafts | **(a)** the pulse proposes the existing approve command; CRM's own queue keeps working. (b) CRM stays out of the inbox for now |
| P5 | Subscription with one kind of consumer | **(a)** enters the kernel now, second consumer named in stage 3, review date applies. (b) stays in the engine until a second consumer exists, as the kernel rule says |
| P6 | Reads for agents | **(a)** a record lists its agent-readable fields; generated reads get one class entry in the safety test. (b) hand-written reads, one reviewed entry each |
| P7 | Rule of Two and internal writes (#235, a security rule) | **(a)** an explicit `internal_writes` list in the engine policy; anything not listed still counts as outbound. (b) two roles with a handoff |
| P8 | Stage order | **(a)** as listed, jobs first. (b) proposal and inbox first |

## What is not hidden

- This is six stages, most with a kernel pull request that needs the founder's label. It is several times the work of the superseded plan.
- Stages 1 and 2 move live code (the CRM pulse, appointments, engine approvals). Each move is behaviour-preserving and is tested as such, but it touches what runs on karbaft.ir today.
- Nothing proactive with a model runs until stage 4. Stage 2 is the first thing an owner sees (the inbox).
- Subscription enters with one kind of consumer (P5).
- The first job dispatcher runs due jobs one after another. That is fine for the two slow jobs of stage 1 and must change before a five-second loop such as the outbox moves onto it.
- The line counts are estimates.

## Not in this program

The envelope and senses, memory, goals, content and the studio. A Persian case set for judging a model or a prompt (#626, question 4) should be built alongside, and is its own small task.

## Revision 1: after the backlog check (2026-12-20)

The founder asked for every open issue and future plan to be checked against this program before more is built, naming six areas: the studio, the lead engine, UI change, the file manager, business context, and changing the app from the UI. The check's working notes are held outside this repository (#557); what it changes in the program is written here.

### What holds

The seven primitives cover scheduled work, event triggers, one approval inbox, durable runs, who a non-human acts as, record reads, and one gate for text model calls. The early slices of the studio, UI change and app change need almost nothing from them and are not blocked by this program.

### Three changes to the seven

1. **Proposal carries a change, and can be previewed.** A proposal still pins one command and a hash of its input, but that input may be a list of ops applied as a whole, which is how a page change and a multi-record change (#179) fit. A command may offer a dry run; the proposal shows its result before a person decides. The op format is the one the page model RFC adopts from the studio ("a change is a list of ops, validated once at the end"), shared with the UI lane. The founder asked on 2026-12-20, as recorded in the conversation-first editor spec, for approval to be one primitive and not a view over three stores: so page changesets move onto proposals in a later stage, and stage 2 is designed for that from the start.
2. **Read projection reads the record's definition.** The fields an agent may read are marked with an `x-agent` keyword in the record's schema, beside `x-label` and `x-permission`, not listed in a second Rust constant. The generated reads stay.
3. **Jobs need lanes and progress before heavy work.** Stage 1 runs due jobs one after another. Rendering, file understanding and the outbox need jobs that run side by side and report progress. That comes with run-once jobs in stage 3.

### Added to the program

Foundation pieces the six areas need that none of the seven gives, most widely needed first.

| Stage | Piece | Needed by | Design today |
|---|---|---|---|
| 7 | **Document:** a versioned record with history, pin and revert, changed by ops, one version per applied change | studio, UI change, app change, file manager, business context | none unified; the page model RFC has pinning, the studio spec asks the question |
| 8 | **Envelope, first phases:** identity, origin, trust and a content hash on everything that enters, files first; one outbound door | lead engine, file manager, business context, studio | `2026-12-18-envelope-design.md` (draft) |
| 9 | **Senses on the AI gate:** image, sound and document reading, with the rule that personal pictures and sound never go online; search by meaning | file manager, business context, lead engine, studio | AI-native spec part B, #359 |
| 10 | **Skills as data, prompt packs, a Persian case set** to judge a model or a prompt | studio, lead engine, business context, app change | AI-native spec C1 and R, #389; the case set is a small task that should start now |
| 11 | **Memory and goals:** facts with source, trust and expiry that the owner can correct; a goal with a measure | business context, lead engine, studio | one paragraph each (AI-native spec C2, #326) |
| 12 | **Export, import and erase across derived data** | all | ADR 0017; no spec for the derived parts. Until this stage, every stage above states what it stores about a person and how it is erased |

Stages 7 to 12 each get their own plan. Their order after stage 6 follows need: 7 and 8 first.

### Built in other lanes, with a shared contract here

- **Node, Change and Definition; binding and action; scale** (the UI lane: the page model RFC, PRs #645, #654, #659, #662). Shared with this program: Change is the input of a Proposal; Definition is where `x-agent` and the AI gate's sensitivity labels live.
- **Render port and publisher port** (the content lane: #361, #623). They need job lanes (change 3) and nothing else from the seven.
- **File seams** (routes, serve gate, upload gate, resumable storage: the file module, asset library and transfer specs).
- **Governed self-extension** (#594, research only) and **streaming chat** (#634).

### Decisions (accepted 2026-12-20)

The first option of each row was the default. The founder accepted all six defaults on 2026-12-20.

| # | Question | Options |
|---|---|---|
| R1 | Approvals | **(a)** one primitive: proposals carry a change and a preview from stage 2, and page changesets move onto them in a later stage. (b) page changesets stay their own store for good (the earlier P3 default) |
| R2 | Two file models | **(a)** an asset keeps its own id and a unique storage object id, as the asset library slice says; the envelope adds its id in its files phase; the file module's "asset id equals the storage object id" is retired. (b) one id for all three |
| R3 | Several shapes called composition | **(a)** adopt the page model RFC's section 5.10: one node shape, the studio's change model, separate layout models for pages and for time; the studio conforms when it resumes. (b) keep three shapes |
| R4 | Reads for agents | **(a)** generated per record type from `x-agent`. (b) two generic commands, `entity.list` and `entity.get`, with redaction (#387) |
| R5 | Order | **(a)** an area whose next slice needs nothing from the seven goes ahead in its own lane now (content stills, the asset library's first slice, the page model's first stages); only its AI parts wait. (b) everything waits for stage 6 |
| R6 | Kernel line limit | **(a)** one ledger of every lane's claim, kept in this file (below); later the alarm counts the primitive layer only. (b) each lane raises it alone |

### Kernel line ledger

Estimates, each replaced by the measured number when its pull request opens. The limit was 27,100 with 27,078 used before stage 1.

| Claim | Lines | Source |
|---|---|---|
| Stage 1, jobs | +436 (measured, PR #677; alone it sets the limit to 27,536) | this program |
| Stage 2a, proposals and the inbox | about +1,100, of which about 650 leave the engine | stage 2 plan |
| Stage 2b, submit and dry run | about +250 | stage 2 plan |
| Stages 3 to 6 | about +500, +15, +100, then −1,300 | this program |
| Page model, first stage | about +60 and −890 | the page model RFC |
| Stage 7, versioned Document | +1,239 (measured, PR #725, rebased on stage 3a: 32,848 before, 34,087 after; the limit becomes 34,092) | stage 7 plan |
| UI primitives, stage 1 (Definition) | measured, PR #679; alone it sets the limit to 27,441 | the UI lane |
| UI primitives, stage 2a (Node) and 2b (Change) | 2a +397 measured (draft PR #683); 2b about +200 | the UI lane |
| UI primitives, later stages | the rest of about +910 and −250 | the UI primitives inventory |
| Envelope, phase 0 | several hundred | the envelope design |
| Stable names migration | about +150 to 200 | #545 |
| File and transfer seams | not estimated | their specs |

Nothing here is summed yet, because the lanes' estimates are not comparable.

**Two lanes raise the same constant.** PR #677 and PR #679 both change `CORE_LINE_BUDGET` from 27,100. Whichever merges second is rebased, and its limit is set to the line count measured after both, not to either number above. The same holds for every later kernel pull request: measure on the rebased branch, state the number in the description.

## Revision 2: while stage 2 was planned (2026-12-20)

Reading the three approval paths closely changed how stage 2 reaches the same result. The plan is `2026-12-20-primitives-stage2-proposals.md`; where it differs from the text above, it wins.

1. **Page changesets and CRM drafts are listed through an inbox source, not as second proposal rows.** `changeset.approve` and `crm.outreach.approve` are human-only commands, and a proposal never runs a human-only command. Each store keeps its one state, so nothing is settled twice. The result promised in P4 is unchanged: the draft is in the inbox and CRM's own screen keeps working.
2. **`submit` lives on the proposal store** (`Proposals::submit`), so `Commands` stays free of storage. It queues only a command that offers a dry run: nothing is approved unseen.
3. **The preview is a dry run.** A command may say what it would do without writing. Generated record writes get one for every record type; `page.change` (the UI lane) is the second. This is the seam through which page changesets move onto proposals later (R1).
4. **Stage 2 is two pull requests.** 2a: the store, the engine moved onto it, the inbox with three sources, the notice. 2b: `submit`, the dry run, and the assistant proposing record changes.
5. **The engine's two approval commands are removed in 2a.** `proposal.decide` replaces them; nothing outside tests called them.
6. **Kernel lines** are in the ledger above: 2a is larger than the first estimate because the inbox and its two kernel jobs were not counted.

## Revision 3: the order after stage 2 (2026-12-21)

The founder asked how far the studio is from sitting on this foundation, and approved a change of order so that a hand-operated studio can start sooner. After stage 2:

1. **Stage 3a:** jobs that run once at a set time, run side by side in lanes and report progress (the Job half of stage 3, Revision 1 change 3). Rendering, file understanding and the outbox need it.
2. **Stage 7:** the versioned Document.
3. The studio's hand-operated slice may then start in its own lane, together with the asset library's first slice and the render port from their lanes. It conforms to the shared node shape (R3).
4. **Stage 3b** (subscription, read projection, `engine.run.start`), then stages 4, 5 and 6, then 8 to 12.

The cost, stated to the founder before he decided: the first proactive run with a model (stage 4, the lead follow-up) moves later by the time stages 3a and 7 take.

The same day he accepted the seven decisions S2-1 to S2-7 of the stage 2 plan, with S2-2 as amended there.
