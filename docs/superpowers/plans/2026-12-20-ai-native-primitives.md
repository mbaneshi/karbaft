# AI-native primitives: the program

**Date:** 2026-12-20 · **Status:** approved by the founder on 2026-12-20 ("go"): the defaults P1 to P8 below stand, and stage 1 starts. **Issue:** #628 (AI infra 3). **Supersedes:** the "first real run" plan in PR #650, which solved one flow inside the engine and avoided the kernel.
**Builds on:** `PRINCIPLES.md` (principles 1, 2, 3, 6, 8), `KERNEL.md`, `docs/PRIMITIVES.md` rows 10 to 12, `docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md`, ADR 0005, 0006, 0016, 0020, 0025, and the research records of #626 and #627 (PRs #646 and #647).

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
