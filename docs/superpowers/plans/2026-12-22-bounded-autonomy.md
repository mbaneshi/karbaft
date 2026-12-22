# Bounded autonomy: a standing grant on one workflow. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** K of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #599 (where autonomy lives), #598 (what the stop switches reach), #234, #235, #393 (the first workflow), #326 · **Box:** 1 (engine and kernel) for the code, 3 (customer space) for the data.

**Goal:** An owner can let one workflow do one kind of action without asking each time, inside limits the owner sets, and can take that back at once. Everything else keeps working as it does now: an agent proposes, a person approves.

**For a business owner:** after approving the same reminder twenty times, the owner can say "send these yourself: at most 20 a day, one per appointment, never at night". From then on the inbox shows one line per reminder sent, under «انجام‌شده بدون پرسش». When the day's limit is reached, the rest arrive as ordinary requests to approve. One switch stops it.

**Architecture:** A new record of permission, the **standing grant**: a person's approval given in advance, for one command, called by one workflow, within a stated scope and stated limits. It is data in the site's database. It is never in a prompt, a skill or a role, and no agent can create or change one. Only the workflow's owner (ADR 0051) can give it. The grant store and its limits live in the engine. The check sits where the engine's runner today files a request for approval: where a valid grant covers the step and every limit has room, the runner first reserves one place in the grant's use table, keyed by the step's own effect key, and then asks the kernel to run the command for the workflow's owner, with the permissions that person holds at that moment; otherwise the step becomes a request to approve, exactly as today. The kernel gains two small things: a command may declare, in code, that it can be covered by a grant and what must be limited (by default no command can), and one door that runs such a command for a named person on the engine's word. The effect's cause does not change, so exactly-once works as it does now; the reservation, keyed by the same step, is what ties an action to its grant and is counted once however often the step is replayed.

**Tech stack:** Rust (the engine, two small kernel additions), SvelteKit dashboard.

**Sources:** FD-32, FD-55 and FD-56 in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`; ADR 0025 (the engine), ADR 0037 (proposals), ADR 0051 (runs with an owner), ADR 0052 (the AI gate); #599, #598, #234, #235, #393; the program `2026-12-20-ai-native-primitives.md`, primitives 3 and 5.

**Needs first:** packages A (#763), B (#766), D (#767) and E (#778) merged. The first workflow needs the appointments module, so it is proved on a dental demo site.

## The nine answers

### 1. Where a level lives

On a workflow that a person switched on (ADR 0051), as rows of a grant table. A workflow with no grant behaves as today. No level number is stored anywhere: the level a workflow runs at is read from what it holds (the table in answer 8). A grant belongs to exactly one workflow and one command. It is not inherited by a role, a skill, another workflow or a later version of the same workflow: the grant records a hash of the workflow's definition (its file and the prompt or skill it names) and lapses when that changes (decision B-6).

### 2. What a standing grant holds

| Field | Meaning |
|---|---|
| `workflow`, `command` | The one workflow and the one command |
| `scope` | Fixed values the command's input must carry, taken from what the command declares as its scope keys. Example: the message template's id. A call whose input differs in a scope key is not covered |
| `per_day` | Most actions in one day of the site's calendar. Required |
| `per_subject` | Most actions for one subject (one appointment, one enquiry, one order) in a stated number of days. Required when the command declares a subject |
| `people_per_day` | Most different people reached in one day. Required for a command that reaches a person |
| `quiet` | Hours of the day in which nothing runs under the grant |
| `until` | The date the grant ends by itself. At most 90 days ahead; the owner renews it |
| `granted_by`, `granted_at` | The user id of the person, who is the workflow's owner, and when |
| `workflow_hash` | What the workflow's definition was when the grant was given |

A limit on money is not in this plan. A command whose action has a price must first declare where that price is read from before it can be grantable; the first command is bounded by its counts.

A grant is never edited. A change makes a new grant with a new id and ends the old one, so the limits that held at any past moment can always be read.

### 3. What can never be granted

Decided in code, not in data, so no screen and no file can widen it:

- A command is grantable only if it declares a **grant spec**: its scope keys, its subject, and which limits a grant for it must set. No declaration, no grant. This holds for every command that exists today.
- A `Never` command, at any level.
- A command that moves money out (a payment, a refund, a wallet change), changes a price or a plan.
- A command that changes who may do what: users, roles, permissions, tokens, the site's AI setting, a workflow's switch, a skill, a grant, a stop switch.
- A decision: approving or rejecting a proposal or a changeset.
- Anything that publishes or changes what the public sees: pages, the theme, posts, products.
- Deleting, erasing or exporting records.
- A message whose wording a model wrote. Under a grant only wording the owner has approved goes out: a fixed template whose blanks are filled from records (decision B-4).
- A message to a person who has no open appointment, order or enquiry with the business. A grant never starts contact.

A test in `crates/server/tests/h0_safety.rs` holds the reviewed list of grantable commands; a command that declares a grant spec without an entry there fails the build.

### 4. Who may grant, and how it is taken back at once

**Who.** The workflow's owner, the person who switched it on (ADR 0051), provided they hold the new permission `engine:grants` (on a new site, the site's owner does) and, themselves, the permission the command needs. On the dashboard only (FD-32, FD-56 point 3), enforced the same way `proposal.decide` is: Bale may tell the owner and link to the screen. The commands that create and end a grant are `Never` for an agent. A grant is offered for a workflow only after it has earned it (decision B-3): by default, at least 20 of its requests were approved in the last 30 days and no more than one in ten was rejected. The confirm screen shows what the grant would have done over the last seven days: how many actions, and to how many people.

**Taking it back.** Each of these stops the next action; none waits for a run to finish, because the grant is read again at the moment of each action, also when a step is replayed after a restart:

| Switch | Reach |
|---|---|
| End this grant (on its line in the inbox and on the workflow's screen) | this workflow's actions fall back to asking |
| The workflow's own switch (ADR 0051) | the workflow starts nothing and its runs end |
| Pause this role, pause all agents (ADR 0025) | every run of the role, or every run |
| Hold everything outbound (ADR 0025) | every step that would send waits, with or without a grant, until the hold is lifted. It acts on steps not yet run |
| The site's AI setting `off` (ADR 0052) | every model call. A workflow of fixed steps calls no model, so it is stopped by the four switches above, and the screen says so |

A grant also ends by itself: at `until`; when its owner loses `engine:grants` or the command's permission, or is removed; when another person becomes the workflow's owner; when the workflow's definition changes. The inbox carries one button, «توقف همهٔ کارهای خودکار», which is "pause all agents" and is shown to a person who holds `engine:control`.

So that these switches reach every action a grant allows, grants exist only for engine runs: nothing outside the engine can act under one.

### 5. What happens at a limit

The action is not done and is not dropped. The call becomes an ordinary proposal in the inbox, with the reason named: «به سقف روزانه رسید», «در ساعت سکوت», «برای این نوبت قبلاً فرستاده شده». The owner gets one notice a day at most that a limit was reached, with a link. If the inbox is at its own cap, the run ends as it does today and the owner is alerted. Falling back needs the command to offer a dry run (ADR 0037), so a grantable command must have one. Nothing goes over a limit, and nothing stops silently.

### 6. How the owner sees what ran without asking

- The inbox gains a list, «انجام‌شده بدون پرسش»: one line per action, newest first, with what was done, for which record (a link, not a name), when, and under which grant.
- A line has «برگرداندن» where the command names an inverse command (for example, cancelling a message that is scheduled and not yet sent). Where no undo exists (a message already sent), the line says so. Decision B-7 is whether a short delay before sending is added so that an undo exists.
- Each grant's line on the workflow's screen shows today's use against each limit.

### 7. What is recorded

- `grant.created`, `grant.ended` (with the reason: by a person, lapsed by date, lapsed by change, lapsed by permission) in the event log, with the grant's id, the workflow, the command, the limits and the granting person's id.
- Every action under a grant keeps the cause ADR 0051 writes (`engine:<run>:<step>:for:<owner>`), unchanged. The reservation row holds the grant's id, the day and that step's effect key, and a `grant.used` event carries the same three ids. From any event, "who allowed this" is one lookup: the cause gives the step, the step gives the reservation, the reservation gives the grant, and the grant gives the person, the date and the limits that held.
- The use table is those reservation rows: per grant and day they give the count and the number of different people. People are told apart by a hash of the subject record's id; no name and no phone is stored. Rows are kept 90 days.
- **What is stored about a person:** the user id of the person who gave a grant, treated on erase like every other record of what that user did; and the hashed record ids in the use table, which are removed after 90 days and when the record they point to is erased.

### 8. L0 to L5 against what the code has

FD-56 names L0 to L5 as the proposed vocabulary. No approved document defines each level, so this table is the proposed definition (decision B-1).

| Level | Meaning | In the code |
|---|---|---|
| L0 | No AI | The site's AI setting is `off` (ADR 0052). People run commands |
| L1 | Reads and answers | `Auto` read commands; engine tier R0 |
| L2 | Drafts | Writes that only prepare something inside the business and send nothing: a draft record, a changeset; tiers R1 and R2 |
| L3 | Proposes each action; a person approves each one | `Ask` commands; tier R3; proposals and the inbox |
| L4 | Acts alone on one kind of action, inside a standing grant | `Ask` commands whose code declares a grant spec, called by a workflow that holds a grant. New in this plan |
| L5 | Chooses its own aims, or widens its own limits | Not offered. `Never` commands and tier R4 stay out of an agent's reach at every level |

A site, a role or an agent has no level. A workflow is at the highest level that any of its steps reaches.

### 9. The first workflow above "ask", and the test

**The workflow** is step 4 of #393: on a dental site, the day before an appointment that is not yet confirmed, send one extra reminder with the clinic's approved wording. It is a workflow of fixed steps: no model writes anything. It is a second nudge, separate from the day-before reminder the module already sends: a subscription (package B) on the event that reminder writes, with a delay of some hours, calls `engine.run.start` with the appointment's id as the key. The workflow's first step reads the appointment and stops unless it is still unconfirmed; its second step is the one granted command, a new `Ask` command in the appointments module that sends the approved template for one appointment and offers a dry run. Its scope key is the template, its subject is the appointment.

**The test that a limit holds** (`crates/server/tests/grant_limits.rs`):

1. A grant of 3 a day, one per appointment. Five appointments are due. Result: exactly 3 messages queued, 2 proposals in the inbox with the reason "daily limit", 3 lines in the done list.
2. The server is stopped after the second send and started again. Result: still exactly 3 sends and 2 proposals; no appointment has two messages.
3. The grant is ended between the first and second send. Result: 1 send, 4 proposals. A step that had reserved a place and is replayed after the grant ended gives its place back and becomes a proposal.
4. "Hold everything outbound" is on. Result: 0 sends and 0 proposals; the five runs wait. When the hold is lifted: 3 sends, 2 proposals.
5. The workflow's file is changed and the folder loaded again. Result: the grant has lapsed, for runs started before the change as well as after; 0 sends, 5 proposals; `grant.ended` names the reason.
6. The owner loses the appointments permission. Result: the grant has ended with that reason; 0 sends; the runs end as ADR 0051 says for a tool the owner can no longer lend.
7. Two runs act at the same instant with one place left. Result: one send, one proposal.

## Global constraints

- An approval boundary is never removed, only answered in advance: a command that is `Ask` stays `Ask`. The kernel's refusal of an agent's direct call to an `Ask` command does not change, and the proposal store does not change. The new door accepts only a command that declares a grant spec, and only from the engine.
- The command runs for the workflow's owner, loaded by the kernel as ADR 0051 loads a run's owner, with the permissions that person holds at the moment of the action, never more. This is ADR 0025's rule, "the person who approves is the one who executes", applied to an approval given in advance.
- No grant, limit or scope is ever read from a prompt, a model's output, a skill or a workflow file.
- Iranian providers only; both deploy targets; no network needed for any check.
- No name, phone or message text in an event, a log, an error or the use table.
- Kernel rules of the lane apply: a claim file under `crates/core/line-budget/`, the `core-change` label, storage behind a port with all SQL in one file and `*_in` functions, fixtures in `kernel_invariants.rs`, a migration named by its time with its checksum file, an ADR numbered by its issue (`docs/adr/README.md`).

## Tasks

### Task 1: The grant spec and the door (kernel)

**Files:** modify `crates/core/src/command.rs` (an optional grant spec on a command, default none; `Commands::run_granted`), `crates/core/src/sdk.rs` (export the spec type only); `crates/core/tests/granted.rs`; `crates/server/tests/h0_safety.rs` (the reviewed list of grantable commands).

**Interfaces (sketches; the build fixes the exact ones):**
```rust
pub struct GrantSpec { pub scope_keys: &'static [&'static str], pub subject_key: Option<&'static str>, pub reaches_person: bool, pub undo: Option<&'static str> }
// Command: const GRANT: Option<GrantSpec> = None;
impl Commands { pub async fn run_granted(&self, owner_sub: &str, cause: &str, name: &str, input: Value) -> Result<Value, CommandError>; }
```
`run_granted` refuses a command with no grant spec, loads the person and their present permissions itself, and runs the command as that person under the given cause. It is not exported through the SDK: a module cannot call it.

- [ ] Tests first: a command without a spec is refused; a removed person is refused; the command's own permission check runs against the person's present permissions; a grantable command missing from the reviewed list fails the safety test; an agent's direct call is still refused.
- [ ] Implement; run `cargo test -p karb-core --test granted` and the two server safety tests.
- [ ] Commit `feat(core): a command may say it can be covered by a grant, and one door runs it for a named person (#599)`.

### Task 2: The grant store and the runner (engine)

**Files:** create `crates/engine/src/grant.rs` (the store, limits, reservations; all its SQL), the engine's next schema step, `crates/engine/tests/grant.rs`; modify `crates/engine/src/runner.rs` (the branch that today files a request for approval), `crates/engine/src/workflow.rs` (the workflow hash).

**Interfaces:**
```rust
pub enum Covered { Yes(GrantId), No, OverLimit(&'static str) }
impl Grants { pub async fn reserve(&self, workflow: &str, command: &str, input: &Value, effect_key: &str) -> anyhow::Result<Covered>; pub async fn give_back(&self, effect_key: &str) -> anyhow::Result<()>; }
```
`reserve` checks the grant (active, owner unchanged, hash unchanged, scope, quiet hours, every limit) and writes the reservation in one immediate transaction; the same effect key reserves once. The runner then calls `run_granted`. A command refused before any effect gives its place back.

- [ ] Tests first: a grant missing a required limit is refused; a step outside the scope is not covered; the same step replayed counts once; two steps at one instant with one place left get one place; a lapsed, ended or expired grant covers nothing; a grant is never updated in place; at a limit the step becomes a request to approve with the reason.
- [ ] Implement; run the engine's tests.
- [ ] Commit `feat(engine): a covered step runs for the workflow's owner within its limits; anything else asks (#599)`.

### Task 3: Commands to give and end a grant

**Files:** `crates/engine/src/commands.rs`, the two server safety tests, the system map.

- `engine.grant.offer {workflow, command}`: a read; says whether the workflow has earned a grant (decision B-3) and what the last seven days would have been.
- `engine.grant.give {workflow, command, scope, limits, until}` and `engine.grant.end {id}`: `Never` for an agent; permission `engine:grants`; `give` only by the workflow's owner; decided on the dashboard as `proposal.decide` is.
- `engine.grant.list`, `engine.grant.use {id}`, `engine.grant.done {before?, limit?}` (the done list): reads.

- [ ] Tests first, implement, run, commit `feat(engine): give, end and inspect a standing grant (#599)`.

### Task 4: The dashboard

**Files:** the inbox route (the done list, the undo, the stop-all button), the workflow screen (the grant's line, today's use, give and end), tests.

- [ ] Tests first: the give screen shows the seven-day preview and every limit before the confirm; the done list and its undo; «به سقف روزانه رسید» on a fallen-back proposal; the stop-all button.
- [ ] Implement; `pnpm -C web/dashboard check` and `test`.
- [ ] Commit `feat(dashboard): give a workflow a bounded grant, see what it did, take it back (#599)`.

### Task 5: The first workflow and the limit test

**Files:** the new reminder command in `crates/modules/appointments` with its dry run, its grant spec and its entry in `h0_safety.rs`; the subscription that starts a run; the workflow file in the dental pack; `crates/server/tests/grant_limits.rs` (the seven cases of answer 9).

- [ ] Tests first (the seven cases), implement, run.
- [ ] Write the ADR (the nine answers as decided; what is stored about a person and how it is erased); `KERNEL.md` gains a row for the grant spec and its door, with its one consumer and its review date (decision B-2); the measured kernel lines go in the claim file.
- [ ] Commit `feat(appointments): the extra reminder may run under a bounded grant (#393)`.

**Done when:** on a dental demo site with sample data, the seven cases pass, and the reminder runs for a week under a grant with the done list matching the messages queued. Switching a grant on for a real clinic is the founder's step (#393: "step 4 starts only on the founder's go").

## Not here

- Goals and the background agent (plan H11 and the heartbeat's plan); a grant given by an agent; a grant across sites; pricing by outcome (#394).
- Model-written messages under a grant, and any grant for publishing, money or deletion (answer 3).
- Approving from Bale (FD-32, FD-56 point 3).
- A second grantable command. Each new one is its own reviewed change: a grant spec in code and an entry in the safety test.

## Decisions for the founder

The first option of each row is the default this plan is written for.

| # | Question | Options | Default |
|---|---|---|---|
| B-1 | What L0 to L5 mean | **(a)** the table in answer 8 becomes the definition, recorded in the ADR. (b) the levels stay a planning vocabulary and the product speaks only of "asks first" and "acts within limits" | (a) |
| B-2 | What enters the kernel | **(a)** only the grant spec on a command and one door that runs a grantable command for a named person; the store, the limits and the counting stay in the engine. The door enters with one consumer (the engine), which the kernel's two-consumer rule does not allow without the founder's say; it carries a 60-day review date. (b) the whole grant store enters the kernel beside proposals. (c) nothing enters the kernel until a second consumer exists, and the plan waits | (a) |
| B-3 | When a grant may be offered | **(a)** after the workflow has earned it: at least 20 approvals in 30 days and at most one in ten rejected. (b) any time the owner asks. (c) only when the founder switches it on for that site | (a) |
| B-4 | Wording under a grant | **(a)** only wording the owner approved: a fixed template filled from records. (b) model-written wording is allowed inside a grant, checked against forbidden phrases | (a) |
| B-5 | Which limits are required | **(a)** a daily count always, plus per-subject and people a day wherever the command declares them, and an end date of at most 90 days; a money limit comes with the first grantable command that has a price. (b) a daily count and an end date only | (a) |
| B-6 | When the workflow's definition (its file, prompt or skill) changes | **(a)** the grant lapses and the owner gives it again, seeing the new text. (b) the grant stays if only the wording changed | (a) |
| B-7 | Undo for a message | **(a)** no delay: a sent message has no undo, and the line says so. (b) every message under a grant waits 10 minutes, in which the owner can cancel it | (a) |
| B-8 | At a limit | **(a)** the rest become requests to approve, with one notice a day. (b) the rest wait for the next day | (a) |
| B-9 | The first workflow | **(a)** the extra reminder for an unconfirmed appointment on a dental demo site (#393 step 4). (b) the appointment reminder that already exists, moved under a grant. (c) an acknowledgement to a new enquiry | (a) |
| B-10 | Who may give a grant | **(a)** the workflow's owner, if they hold the new permission `engine:grants` (the site's owner does on a new site), on the dashboard only. (b) the site's owner only, whoever switched the workflow on | (a) |
| B-11 | The stop-all button | **(a)** in the inbox, for a person who holds `engine:control`. (b) on the settings screen only | (a) |
