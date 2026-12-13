# RFC: one approval model for the engine and the kernel

**Status:** decided. The founder accepted all six recommendations on 2026-12-13 (see §7). **Decision owner:** the founder. **Date:** 2026-12-13.
**Drives:** engine phase B, step 1 (nothing in phase B can pass its exit check until this is settled).
**Code state verified:** Karbaft `dev` at `e4ab6fe` (engine phase A merged as #220). File references are relative to the Karbaft repository root.

**In one paragraph.** Karbaft's kernel already decides what an AI agent may do with every command, and it is strict: an agent can run nothing on its own except public intake forms. Phase A of the engine added a second approval mechanism of its own. The two do not connect: a person approves a step in the engine's queue, and the kernel then refuses the step anyway, because the engine runs it as an agent. This RFC lays out what the code does today, the ways to make it one model, and a recommendation: **keep the engine's approval store, but have the approved command run as the approving person at the moment of approval**, which is exactly how the kernel's own changesets work.

---

## §1. Verified current state

Every statement below was read in the code at the commit above.

### The kernel

1. **The autonomy gate.** `Commands::run` checks the actor's permission, then the command's autonomy. People and the system pass. For an agent actor, an `Ask` command returns `NeedsApproval` and a `Never` command returns `Forbidden` (`crates/core/src/command.rs:227-248`).
2. **Agents are denied by default, and a test enforces it.** The kernel fitness test F1 gives an agent every permission, runs every registered command, and fails if any command other than `*.intake` runs (`crates/server/tests/h0_safety.rs:224-262`). The rule it protects is K4: "agents write only through approval" (`crates/core/src/entity/commands.rs:120-126`).
3. **What each command allows an agent** (static declarations plus the generated entity commands):

   | Autonomy | Commands |
   |---|---|
   | `Auto` | `<type>.intake` only (the public form's fields) |
   | `Ask` | `<type>.create`, `<type>.update`, `<type>.delete` for every entity type (pages, posts, FAQ items, leads, CRM records, knowledge sources…); `settings.update`; `page.set_block`; `page.add_block`; `crm.log_activity`; `modules.set_enabled`; `notify.link_code`; and `knowledge.search` |
   | `Never` | `<type>.erase`; `wallet.topup_request`; `plans.save`; `plans.refund`; `outbox.retry`; `changeset.approve`; `changeset.reject`; and all six `engine.*` commands |

   - `knowledge.search` is a read, and it is `Ask`. Its own comment says flipping it to `Auto`, with a reviewed entry in the F1 allowlist, "belongs to the wave that wires it as an agent tool" (`crates/modules/knowledge/src/lib.rs:216-223`).
   - There are no read commands for entities at all. The generated commands are create, update, delete, intake and erase.
4. **Changesets are a page-and-theme mechanism, on purpose.** A changeset may hold only `page.set_block`, `page.add_block`, `page.update`, `page.create`, and `settings.update` for the `theme` group (`crates/core/src/changeset.rs:32-43`). Anything else is rejected with "only page and theme edits can be queued in a changeset", and the code gives the reason: anything simulation does not replay "would be approved without the owner seeing its effect" (`changeset.rs:761-772`).
5. **How a changeset is approved** (`changeset.rs:843-898`):
   - one approval at a time (an in-process lock); the changeset must still be `proposed`;
   - a staleness check against the page and settings versions it was based on, then a fresh simulation;
   - each op runs through `Commands::run` **as the approver**, with `cause = "changeset:<id>"` on the context ("Each op runs as the approver, and its events say why");
   - each op commits on its own; a later failure leaves the changeset `partial`;
   - there is no expiry.
6. **The existing site agent never executes a write.** It simulates each write, tells the model "queued for owner approval", and proposes one changeset at the end of the turn (`crates/core/src/agent/turn.rs:269-283, 381-420, 799-808`). `Changesets::propose` has no other caller and is not a command.
7. **One cause per event.** `Ctx.cause` is a single optional string and is written to `event_log.cause` (`crates/core/src/ctx.rs:16`, `crates/core/src/eventlog.rs:168, 205`).
8. **Where a person decides today.** HTTP routes under `/v1/changesets`, and the dashboard's agent page. The chat bot only sends a link to that page; nothing can be decided from chat (`crates/server/src/api/changesets.rs:22-106`, `crates/server/src/api/bot.rs:289-306`).

### The engine (phase A)

9. **Its own approval store.** `engine_approval` holds: id, run id, tool, input, content hash, summary, provenance, status, requested-at, decided-at, decided-by (`crates/engine/src/schema.rs`). There is no result column and no expiry.
10. **Deciding executes nothing.** `ApprovalStore::decide` accepts only a human, flips the status and writes an event (`crates/engine/src/approval.rs:131-170`).
11. **The runner executes later, as an agent.** For a tool whose configured tier needs approval, the runner requests one and parks the run. When the run resumes and the approval is `approved` and unchanged, it calls `run_tool`, which calls `Commands::run` with the role's agent actor (`crates/engine/src/runner.rs:343-410`). For every `Ask` command the kernel answers `NeedsApproval`; the step is recorded as failed and the model is told the tool failed.
12. **Exactly-once rests on the event cause.** A tool's effect counts as applied when any event carries `cause = "engine:<run_id>:<step_no>"` (`crates/engine/src/journal.rs:307-315`).
13. **Identity.** Role actors hold exact permission strings bounded by an owner actor; at boot that owner is the permissionless system actor, so today no agent can run anything.

### The spec

14. "A run waiting on an approval is parked on a changeset" (engine spec §5.1; requirement R-141).
15. "Risk tiers R0–R4 on every command; R3 forces Ask, R4 forces Never for agents" (R-204).
16. An approval is bound to the content's hash (R-214); the Bale approval card offers approve, edit and reject (§5.3, R-053).

---

## §2. Why this needs a decision and not a patch

- **The mismatch is structural.** Phase A approves in one place and executes in another, as an actor the kernel refuses by design. The phase A tests pass only because their tools are declared `Auto`.
- **Phase B cannot pass without it.** Its exit check is one read ("what came in this week?") and one approved write ("add service X at price Y"). Today both are refused: the read because `knowledge.search` is `Ask` and no entity read commands exist, the write because of item 11.
- **The spec's answer does not fit as written.** "Park on a changeset" assumes changesets can carry any command. They carry four page commands and theme settings, and that limit is a safety rule, not an oversight.
- **Each quick fix breaks something that is tested or deliberate:**
  - flipping write commands to `Auto` breaks K4 and the F1 test;
  - letting an agent actor through the gate when it claims an approval changes the kernel's most sensitive check;
  - queuing arbitrary commands in changesets breaks "approve only what you can preview".

---

## §3. Decision points

### Q1. Who executes an approved step, and where does the approval live?

| Option | What it is | For | Against |
|---|---|---|---|
| **A. Engine approval, executed by the approver at decision time** | `engine.approval.decide` runs the command itself, as the approving person, with `cause = "engine:<run>:<step>"`, then records the result. The runner never executes an approved step; it finishes the step from the stored result. | No kernel change. Same semantics as `changeset.approve` (item 5). K4 and F1 stay true. The engine's exactly-once key still lands in the event. The person executes exactly the content they saw, so the content-hash check holds by construction. The approver must hold the command's permission, so nobody approves what they could not do themselves. | Events name the person as the actor, with the run in `cause`; "which agent asked" is in the engine's journal, not the event. The command runs inside the approve request, so a slow command makes approving slow. Two approval stores remain (changesets for page edits, engine approvals for everything else). |
| B. Engine approval, executed later by the runner under the approver's identity | The runner loads the approver's actor from `decided_by` and runs the tool as that person on its next tick. | Approving stays instant. | Needs an actor loader and trust that stored identity equals current permissions. A person's permissions can change between approving and executing. The runner impersonating people is a new, riskier capability than anything the kernel has today. |
| C. Core changesets become the only queue | Generalise changeset ops to any command; the engine proposes a changeset per step and parks on `changeset:<id>`. | Matches the spec's wording. One store, one dashboard list. | A kernel change in a guarded module, under the `core-change` label. It removes or weakens "approve only what you can preview": there is no simulation for a CRM write or a send. Staleness only exists for pages and settings. Approval overwrites the cause with `changeset:<id>`, so the engine's exactly-once key has to be redesigned. |
| D. Change the kernel gate | An agent actor may run an `Ask` command when the context carries a verified engine approval. | The audit is the most literal: actor is the agent, approver recorded beside it. | Changes `Commands::run`, the gate every safety property hangs on. F1 has to grow an exception. Any bug in "verified approval" lets an agent write unattended. |

**Recommendation: A.** It is the only option that needs no kernel change, and it is not a new idea: it is what the kernel already does for changesets, applied to commands that cannot be simulated. It also retires a whole class of phase A risk, because the engine stops executing approved writes as an agent at all.

What A does not give: a single store. That is acceptable if the owner sees a single list (Q5).

### Q2. How do risk tiers relate to kernel autonomy?

Today the tier comes only from the engine's config. A tool the kernel calls `Never` could be configured as R3 and, under option A, would then run when a person approves it, although the kernel says an agent must never start it.

| Option | Meaning |
|---|---|
| (a) Config only | As today. Relies on the config author never mis-tiering a command. |
| **(b) Kernel autonomy is a floor** | `Never` in the kernel: the tool is never offered to a model and never approvable, whatever the config says. `Ask`: always needs approval. `Auto`: the config's tier decides. Checked when the config loads against the command registry (which already exposes each command's autonomy), and again at run time. |
| (c) Drop tiers, use autonomy only | Simpler, but loses R0–R2 distinctions the kill switch and Rule of Two use. |

**Recommendation: (b).** It is requirement R-204 made mechanical, and it needs no kernel change.

### Q3. How do agents read?

| Option | Meaning |
|---|---|
| **(a) Reads become `Auto`, one reviewed command at a time** | Flip `knowledge.search` to `Auto` and add it to the F1 allowlist, as its own comment anticipates. Phase B adds entity read commands (list, get, counts) the same way: `Auto`, allow-listed, returning data tagged untrusted. Each addition is a small, separately reviewed change. |
| (b) Approve every read | Unusable for a conversation. |
| (c) Read outside the command registry | Breaks "tools are commands" and skips permissions and audit. |

**Recommendation: (a).** The allowlist stays the single reviewed place that says what an agent may do unattended.

### Q4. The "edit" button on the approval card

Under option A the person's decision can carry edited input: `decide(approve, edited_input)`. The engine executes what the person submitted, records the edit ratio, and tells the model the final content. The alternative is reject-and-redo, which costs a model call and a second approval.

**Recommendation:** edited input on approve, built with the Bale card, not in the first cut.

### Q5. Site edits by engine roles

Core changesets give page and theme edits a real simulation, a private preview and a staleness check. The engine should keep using them for those four commands when an engine role edits the site, and use engine approvals for everything else. The owner sees one list (dashboard and Bale) that reads both stores.

**Recommendation:** yes, but later. Phase B's exit check does not edit pages; the new service shows on the site because pages render from data.

### Q6. Do approvals expire?

Changesets have staleness instead of expiry. Engine approvals have neither: an approval granted a week later still runs.

**Recommendation:** an `expires_at` on engine approvals, default 24 hours, after which the step fails and the model is told. The founder may prefer a different default.

---

## §4. Constraints that are not up for debate here

- Changes under `crates/core/src` need the founder-applied `core-change` label; core migrations are frozen.
- One worker per tenant database; model calls are serialised per process.
- The engine identifies an effect by the event's `cause`. A tool whose events do not carry the caller's cause would run twice after a crash; a kernel-wide test for this is still owed (final review, phase A).
- The engine's tables have no schema-evolution path yet (`CREATE TABLE IF NOT EXISTS` only). Option A adds columns, so that path has to exist first.
- Out of scope: the Bale approval card itself, per-tenant approver routing, and earned auto-send (A4).

---

## §5. Prompt for a second opinion

Paste this into another model or send it to a reviewer. It contains no private detail.

```
Context: a Rust server has a command registry. Every command declares what an AI-agent actor may
do with it: Auto (run directly), Ask (needs human approval) or Never. A kernel test asserts that
an agent holding every permission is refused by every command except a small reviewed allowlist.
The kernel also has "changesets": an agent proposes page edits, the kernel simulates and previews
them, and on approval each edit runs through the registry AS THE APPROVING HUMAN, with the
event's cause set to the changeset id. Changesets accept only commands that can be simulated.

A newer "engine" runs durable agent runs. It has its own approval table (tool, input, content
hash, status). Today a human approves there, and later a background worker executes the tool as
the agent actor, which the kernel refuses. The engine detects "this effect already happened" by
looking for an event whose cause is "engine:<run>:<step>".

We need one coherent model. Preferred direction: keep the engine's approval table, and execute
the approved command inside the approve call, as the approving human, with the engine's cause.
The worker never executes approved steps; it reads the stored result.

Questions:
1. What failure modes does "execute as the approver at decision time" have that "execute later
   as the agent with a verified approval" does not, and the reverse?
2. For audit, is it better that the event's actor is the human with the agent run in the cause,
   or the agent with the approver recorded beside it? Why?
3. How should a crash between "command committed" and "approval marked approved" be handled so
   the command never runs twice?
4. Is there a sound reason to prefer one generalised approval store over two specialised ones
   (one with simulation and preview for page edits, one content-hash-bound for everything else)?
5. What is a sensible default expiry for a pending human approval of an outbound action?

Constraints: one worker process per tenant database (SQLite); a one-person team; kernel changes
are expensive and reviewed by the founder; nothing may weaken the default-deny test.
```

---

## §6. If the recommendations are accepted: implementation outline

Each step is separately verifiable. None touches `crates/core`.

1. **Schema evolution for engine tables.** A version row and ordered, idempotent steps, so columns can be added on a database that already has the phase A tables.
2. **`engine_approval` gains** `step_no`, `result` and `expires_at`.
3. **`decide(approve)` executes.** Under a per-store lock: the approval is `pending` and not expired; the run is still parked on this approval; if an event with the step's cause already exists, skip execution; otherwise run the command as the approver with that cause. On a command error, return the error and leave the approval `pending`. On success, store the result, mark it `approved`, write the event.
4. **The runner stops executing approved steps.** On resume: `approved` finishes the step from the stored result; `rejected` and expired tell the model why; it never calls the command.
5. **Autonomy floor (Q2).** Validation at config load against the registry, and the same check at run time.
6. **Tests that use real commands.** An exit-level test in which a real `Ask` command (for example `faq_item.create`) goes through approval: the event names the human and carries the engine cause; the agent cannot run it directly; two people approving at once run it once; a crash between execution and marking does not run it twice.
7. **The kernel-wide cause test** owed from phase A: every command an agent can reach writes an event with the caller's cause when it changes data.
8. **Reads (Q3),** as their own small changes: `knowledge.search` to `Auto` with its allowlist entry, then entity read commands.

**If this turns out wrong.** Steps 2–4 live in two engine files and one table. Moving to option C or D later means changing where execution happens, not unpicking data: the approval rows, hashes and results stay valid.

---

## §7. Decision

The founder accepted all six recommendations on 2026-12-13.

| # | Question | Decision |
|---|---|---|
| Q1 | Who executes an approved step, and where does the approval live? | **A.** The engine's approval store stays. The approved command runs as the approving person, at decision time, with the engine's cause. The runner never executes an approved step. |
| Q2 | How do risk tiers relate to kernel autonomy? | **(b).** Kernel autonomy is a floor: `Never` is never offered or approvable, `Ask` always needs approval, `Auto` takes its tier from config. Checked at config load and at run time. |
| Q3 | How do agents read? | **(a).** Read commands become `Auto` one at a time, each with a reviewed entry in the F1 allowlist. |
| Q4 | The "edit" button on the approval card | **Yes.** Edited input on approve is what runs. Built with the Bale card, not in the first cut. |
| Q5 | Site edits by engine roles | **Core changesets,** for the four page commands and theme settings. Later; not needed for phase B's exit check. |
| Q6 | Do approvals expire? | **Yes, after 24 hours** by default. |

**What this changes in the spec.** Requirement R-141 and engine spec §5.1 say a waiting run "is parked on a changeset". With this decision that reads: a waiting run is parked on an approval, which is a core changeset for page and theme edits and an engine approval for every other command. It is recorded as decision D-7 in the engine spec.

**Next.** §6 is the input to the implementation plan for phase B's first step. The second opinion in §5 is optional and no longer blocks anything.
