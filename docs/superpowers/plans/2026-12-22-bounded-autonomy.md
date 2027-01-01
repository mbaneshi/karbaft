# Bounded autonomy: a standing grant on one workflow. Plan

> **For agentic workers:** this plan is not built until the founder has answered the table "Decisions for the founder" at the end. Then: REQUIRED SUB-SKILL: use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans, task by task. Steps use checkbox (`- [ ]`) syntax.

**Date:** 2026-12-22 · **Package:** K of `2026-12-22-ai-lane-parallel-packages.md` · **Issues:** #599 (where autonomy lives), #598 (what the stop switches reach), #234, #235, #393 (the first workflow), #326 · **Box:** 1 (engine and kernel) for the code, 3 (customer space) for the data.

**Goal:** An owner can let one workflow do one kind of action without asking each time, inside limits the owner sets, and can take that back at once. Everything else keeps working as it does now: an agent proposes, a person approves.

**For a business owner:** after approving the same reminder twenty times, the owner can say "send these yourself: at most 20 a day, one per appointment, never at night". From then on the inbox shows one line per reminder sent, under «انجام‌شده بدون پرسش». When the day's limit is reached, the rest arrive as ordinary requests to approve. One switch stops it.

**Architecture:** A new record of permission, the **standing grant**: a person's approval given in advance, for one command, called by one workflow, within a stated scope and stated limits. It is data in the site's database. It is never in a prompt, a skill or a role, and no agent can create or change one. Only the workflow's owner (ADR 0051) can give it. The grant store and its limits live in the engine. The check sits where the engine's runner today files a request for approval, after the checks every tool step already passes (the stop switches, whether the step's effect has already happened, the run's lease). Where a valid grant covers the step and every limit has room, the runner first reserves one place in the grant's use table, keyed by the step's own effect key, and then asks the kernel to run the command for the workflow's owner, with the permissions that person holds at that moment; otherwise the step becomes a request to approve, exactly as today. The kernel gains three small things: a command may declare, in code, that it can be covered by a grant and what must be limited (by default no command can); one door that runs such a command for a named person; and the check that door makes itself before it runs anything, through a port the engine fills once at boot, so no caller reaches a grantable command without a reservation under a live grant. The effect's cause does not change, so exactly-once works as it does now; the reservation, keyed by the same step, is what ties an action to its grant and is counted once however often the step is replayed.

**Tech stack:** Rust (the engine, three small kernel additions), SvelteKit dashboard.

**Sources:** FD-32, FD-55 and FD-56 in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`; ADR 0025 (the engine), ADR 0037 (proposals), ADR 0051 (runs with an owner), ADR 0052 (the AI gate); #599, #598, #234, #235, #393; the program `2026-12-20-ai-native-primitives.md`, primitives 3 and 5.

**Needs first:** packages A (#763), B (#766), D (#767) and E (#778) merged. The first workflow needs the appointments module, so it is proved on a dental demo site.

## The nine answers

### 1. Where a level lives

On a workflow that a person switched on (ADR 0051), as rows of a grant table. A workflow with no grant behaves as today. No level number is stored anywhere: the level a workflow runs at is read from what it holds (the table in answer 8). A grant belongs to exactly one workflow and one command. It is not inherited by a role, a skill, another workflow or a later version of the same workflow: the grant records a hash of the workflow's definition (its file and the prompt or skill it names) and lapses when that changes (decision B-6).

A run keeps the steps it was started with: it is pinned to the configuration that was loaded when it started, and a later change to the folder does not change it. So the hash is checked on both sides. At each action the engine computes the workflow's hash from the run's pinned configuration and compares it with the hash the grant recorded. A run that still holds earlier steps is not covered by a grant given for the present ones, and a run with the present steps is not covered by a grant given for earlier ones; in both cases the step asks.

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

**Who.** The workflow's owner, the person who switched it on (ADR 0051), provided they hold the new permission `engine:grants` (on a new site, the site's owner does) and, themselves, the permission the command needs. On the dashboard only (FD-32, FD-56 point 3): Bale may tell the owner and link to the screen. Two rules in code hold this. The commands that create and end a grant are `Never` for an agent, and, as `proposal.decide` does, they refuse every actor that is not a person. A message in Bale reaches commands only as a turn of the linked person's agent, and a job or a subscription runs as the system, so both are refused; a person's actor is built for a signed-in dashboard session (and for the operator's own command line on the host, which holds no `engine:grants`). A test in `h0_safety.rs` calls both commands as an agent, as a job, as a visitor and through the Bale chat route and expects a refusal each time, and it holds the reviewed list of places that build a person's actor, so a new way in is a reviewed change. A grant is offered for a workflow only after it has earned it (decision B-3): by default, at least 20 of its requests were approved in the last 30 days and no more than one in ten was rejected. The confirm screen shows what the grant would have done over the last seven days: how many actions, and to how many people.

**Taking it back.** Each of these stops the next action; none waits for a run to finish, because the grant is read again at the moment of each action, also when a step is replayed after a restart:

| Switch | Reach |
|---|---|
| End this grant (on its line in the inbox and on the workflow's screen) | this workflow's actions fall back to asking |
| The workflow's own switch (ADR 0051) | the workflow starts nothing, its runs end, and every grant it holds ends in the same transaction. Switching it on again brings none back: the owner gives a grant again |
| Pause this role, pause all agents (ADR 0025) | every run of the role, or every run |
| Hold everything outbound (ADR 0025) | every step that would send waits, with or without a grant, until the hold is lifted. It acts on steps not yet run |
| The site's AI setting `off` (ADR 0052) | every model call. A workflow of fixed steps calls no model, so it is stopped by the four switches above, and the screen says so |

A grant also ends by itself: at `until`; when its owner loses `engine:grants` or the command's permission, or is removed; when another person becomes the workflow's owner; when the workflow is switched off; when the workflow's definition changes. An ended grant never becomes live again, whatever is switched back. The switch keeps its owner when the same person turns a workflow off and on, so the owner being unchanged is not what a grant rests on: the off switch ends the grant's row, and each action also checks that the workflow is on. The inbox carries one button, «توقف همهٔ کارهای خودکار», which is "pause all agents" and is shown to a person who holds `engine:control`.

Every switch acts on actions not yet taken. A message a step has already put in the send queue is not pulled back by any of them: not by ending the grant, not by the workflow's switch, a pause or the hold. The only way back is the undo on that message's line in the done list, where the command names one (answer 6). The screens of each switch say so.

So that these switches reach every action a grant allows, grants exist only for engine runs: nothing outside the engine can act under one. The door holds this itself (Task 1): it runs a command only for a step of an engine run that has a reservation under a live grant, whoever calls it. Module crates cannot name the door at all, because it is not in the SDK and the SDK boundary test (`crates/core/tests/sdk_boundary.rs`) fails a module that names anything else in the kernel. For the other crates (the server, the providers, the hub), the safety test scans the source and holds the reviewed list: one caller of the door, in the engine, and one place that binds its check, in the server's wiring.

### 5. What happens at a limit

The action is not done and is not dropped. The call becomes an ordinary proposal in the inbox, with the reason named: «به سقف روزانه رسید», «در ساعت سکوت», «برای این نوبت قبلاً فرستاده شده». The owner gets one notice a day at most that a limit was reached, with a link. Falling back needs the command to offer a dry run (ADR 0037), so a grantable command must have one.

The inbox has its own cap on waiting requests. A run that cannot file its request waits and tries again every 5 minutes; the granted path keeps that, on purpose. Ending the run would drop the action, and running it would go over the limit. While it waits, the step holds no place in the use table. Each retry reads the grant and its limits again: if the limit has room by then (a new day, or quiet hours over) the step runs under the grant, and otherwise it files its request as soon as the inbox has space. The plan adds one thing: the day's notice also says when requests are waiting because the inbox is full, so the wait is not silent. The notice goes through the kernel's owner notice (`notify::owner`), the path the appointment alerts use.

Nothing goes over a limit, and nothing stops silently.

### 6. How the owner sees what ran without asking

- The inbox gains a list, «انجام‌شده بدون پرسش»: one line per action, newest first, with what was done, for which record (a link, not a name), when, and under which grant.
- A line has «برگرداندن» where the command names an inverse command (for example, cancelling a message that is scheduled and not yet sent). Where no undo exists (a message already sent), the line says so. Decision B-7 is whether a short delay before sending is added so that an undo exists.
- Each grant's line on the workflow's screen shows today's use against each limit.

### 7. What is recorded

- `grant.created`, `grant.ended` (with the reason: by a person, lapsed by date, lapsed by change, lapsed by permission, workflow switched off) in the event log, with the grant's id, the workflow, the command, the limits and the granting person's id.
- Every action under a grant keeps the cause ADR 0051 writes (`engine:<run>:<step>:for:<owner>`), unchanged. The reservation row holds the grant's id, the day and that step's effect key.
- When the command has committed, one `grant.used` event is written for the step, carrying the grant's id, the day and the step's effect key in its payload. It is written in the transaction that marks the reservation as used, so a replay that finds the effect done and the mark missing writes it then, and never twice. It is not written under the step's cause: an event under that cause is how the engine knows the effect has happened, so only the command's own events carry it.
- **How long.** The three grant events are rows of the event log and are kept as long as the log is. The 90-day removal below applies to the use table only, and a grant's own row is never removed. So "who allowed this" has an answer for as long as the action's own event exists, from the log alone: the action's cause gives the step, the `grant.used` event that names that step gives the grant, and `grant.created` gives the person, the date and the limits that held. During its 90 days the reservation row gives the same answer in one lookup.
- The use table is those reservation rows: per grant and day they give the count and the number of different people. People are told apart by a hash of the subject record's id; no name and no phone is stored. Rows are kept 90 days.
- **What is stored about a person:** the user id of the person who gave a grant, in the grant's row and its events, treated on erase like every other record of what that user did; and the hashed record ids in the use table, which are removed after 90 days and when the record they point to is erased. A `grant.used` event names a grant and a step, never a subject.

### 8. L0 to L5 against what the code has

FD-56 names L0 to L5 as the proposed vocabulary. No approved document defines each level, so this table is the proposed definition (decision B-1). A level says how much is done without a person asking for it or approving it. It does not say whether a model is involved: the site's AI setting (ADR 0052) is a separate switch that stops model calls, and a workflow of fixed steps at L4 keeps acting while that setting is `off`.

| Level | Meaning | In the code |
|---|---|---|
| L0 | Nothing acts unasked | No workflow's switch is on (ADR 0051) and the assistant is not used. People run commands |
| L1 | Reads and answers | `Auto` read commands; engine tier R0 |
| L2 | Drafts | Writes that only prepare something inside the business and send nothing: a draft record, a changeset; tiers R1 and R2 |
| L3 | Proposes each action; a person approves each one | `Ask` commands; tier R3; proposals and the inbox |
| L4 | Acts alone on one kind of action, inside a standing grant | `Ask` commands whose code declares a grant spec, called by a workflow that holds a grant. New in this plan |
| L5 | Chooses its own aims, or widens its own limits | Not offered. `Never` commands and tier R4 stay out of an agent's reach at every level |

A site, a role or an agent has no level. A workflow is at the highest level that any of its steps reaches.

### 9. The first workflow above "ask", and the test

**The workflow** is step 4 of #393: on a dental site, the day before an appointment that is not yet confirmed, send one extra reminder with the clinic's approved wording. It is a workflow of fixed steps: no model writes anything. It is a second nudge, separate from the day-before reminder the module already sends.

**What starts a run.** The day-before reminder records its send as an ordinary update of the booking, and a subscription has no filter beyond the event's name (ADR 0049). So the module gains one event of its own, `booking.reminder_queued`, written in the transaction that queues that reminder; an edit of the booking does not write it. A subscription (package B) on that event, with a fixed delay of some hours, runs a new small engine command, `engine.run.on_event`. A subscription hands its command `{entity_type, entity_id, event, at}`, while `engine.run.start` takes `{workflow, input, key}` and refuses any other field, so this command sits between the two. It takes exactly the subscription's input, finds the workflows whose file names that event (one new optional field of a workflow file, `on_event`), and starts each one that is on through the same code as `engine.run.start`, with the input `{"id": <entity_id>}` and the key `<event>:<entity_id>`. A key starts one run per workflow, so a job that is tried again, or the same event read twice, starts nothing more. The command is `Never` for an agent and needs `engine:run`, which the subscription declares as its only permission. A workflow that is off starts nothing, and an event that came while it was off is not replayed. Package F needs the same step for the lead follow-up; whichever of the two is built first adds the command and the other uses it.

**The steps.** The first is a new read in the appointments module, `appointment.reminder.due {booking}`. It answers `{"due": true}` only when the booking's status is `booked` (so not `confirmed`, and not cancelled or expired), its start is still ahead, reminders are on for it, and no extra reminder has gone out for it; the workflow's `stop_unless` points at `/due`, so the run ends there for every other booking. It is an `Auto` read and returns no name and no phone. The second step is the one granted command, a new `Ask` command in the appointments module that sends the approved template for one appointment and offers a dry run. Its scope key is the template, its subject is the appointment. It makes the same check again in its own transaction and sends nothing when the answer has changed, because hours can pass between the two steps and a request to approve can wait longer.

**When it falls.** The day-before reminder is queued at the location's reminder hour (18 unless the clinic changed it), in the location's own time zone, and the subscription's delay is fixed in code. So the extra reminder falls at that hour plus the delay. The grant's `quiet` hours and its day are read in the site's time zone (decision B-12). Task 5 fixes the delay so that, with the default hour, the extra reminder falls outside the quiet hours the give screen proposes.

**The test that a limit holds** (`crates/server/tests/grant_limits.rs`):

1. A grant of 3 a day, one per appointment. Five appointments are due. Result: exactly 3 messages queued, 2 proposals in the inbox with the reason "daily limit", 3 lines in the done list.
2. The server is stopped after the second send and started again, once before that send's command committed and once after it committed but before the step was marked done. Result: still exactly 3 sends and 2 proposals; no appointment has two messages. In the second variant the replayed step finishes as already done, keeps its place in the count and its line in the done list, and has exactly one `grant.used` event.
3. The grant is ended between the first and second send. Result: 1 send, 4 proposals. A step that had reserved a place, had not yet run its command and is replayed after the grant ended gives its place back and becomes a proposal. A step whose command had already committed stays counted and done.
4. "Hold everything outbound" is on. Result: 0 sends and 0 proposals; the five runs wait. When the hold is lifted: 3 sends, 2 proposals.
5. The workflow's file is changed and the folder loaded again. Result: the grant has lapsed, for runs started before the change as well as after; 0 sends, 5 proposals; `grant.ended` names the reason.
6. The owner loses the appointments permission. Result: the grant has ended with that reason; 0 sends; the runs end as ADR 0051 says for a tool the owner can no longer lend.
7. Two runs act at the same instant with one place left. Result: one send, one proposal.
8. The inbox is at its cap when the daily limit is reached. Result: the remaining runs wait and try again every 5 minutes, holding no place; nothing is sent over the limit; the owner gets one notice. When a request is decided and the inbox has space, the waiting steps become proposals.
9. The workflow is switched off and then on again by the same person. Result: its grant has ended with the reason "workflow switched off" and stays ended; 0 sends, 5 proposals, until the owner gives a grant again.
10. The workflow's file is changed and the owner gives a new grant, while a run started before the change still waits. Result: that run's step asks; a run started after the change is covered.
11. An appointment is edited three times after its day-before reminder, and the subscription's job for the reminder event runs twice. Result: one run for that appointment.
12. `run_granted` is called directly, with no reservation, with a reservation for another step, and with a cause that names another person. Result: refused each time, and nothing is sent.
13. A location's reminder hour puts the extra reminder inside the grant's quiet hours. Result: 0 sends; each becomes a proposal with the reason «در ساعت سکوت».

## Global constraints

- An approval boundary is never removed, only answered in advance: a command that is `Ask` stays `Ask`. The kernel's refusal of an agent's direct call to an `Ask` command does not change, and the proposal store does not change. The new door accepts only a command that declares a grant spec, and runs it only after its own check: the cause is the effect of a step of an engine run, the named person is that run's owner, and the engine's grant store confirms a reservation for exactly that step, command and input under a live grant. With no grant store bound, the door refuses everything.
- The command runs for the workflow's owner, loaded by the kernel as ADR 0051 loads a run's owner, with the permissions that person holds at the moment of the action, never more. This is ADR 0025's rule, "the person who approves is the one who executes", applied to an approval given in advance.
- No grant, limit or scope is ever read from a prompt, a model's output, a skill or a workflow file.
- Iranian providers only; both deploy targets; no network needed for any check.
- No name, phone or message text in an event, a log, an error or the use table.
- Kernel rules of the lane apply: a claim file under `crates/core/line-budget/`, the `core-change` label, storage behind a port with all SQL in one file and `*_in` functions, fixtures in `kernel_invariants.rs`, a migration named by its time with its checksum file, an ADR numbered by its issue (`docs/adr/README.md`).

## Tasks

### Task 1: The grant spec and the door (kernel)

**Files:** modify `crates/core/src/command.rs` (an optional grant spec on a command, default none; the `GrantCheck` port; `Commands::run_granted`), `crates/core/src/sdk.rs` (export the spec type only); `crates/core/tests/granted.rs`; `crates/server/tests/h0_safety.rs` (the reviewed list of grantable commands, and the reviewed list of the door's callers).

**Interfaces (sketches; the build fixes the exact ones):**
```rust
pub struct GrantSpec { pub scope_keys: &'static [&'static str], pub subject_key: Option<&'static str>, pub reaches_person: bool, pub undo: Option<&'static str> }
// Command: const GRANT: Option<GrantSpec> = None;
#[async_trait] pub trait GrantCheck: Send + Sync { async fn covers(&self, owner_sub: &str, cause: &str, command: &str, input: &Value) -> Result<(), CommandError>; }
impl Commands { pub fn bind_grant_check(&self, check: Arc<dyn GrantCheck>); pub async fn run_granted(&self, owner_sub: &str, cause: &str, name: &str, input: Value) -> Result<Value, CommandError>; }
```
What `run_granted` checks itself, in this order, for every caller:

1. The command declares a grant spec.
2. A grant check is bound. It is bound once at boot, by the server's wiring, to the engine's grant store; a second binding stops the boot, as a second approval guard does. With none bound the door refuses everything.
3. The cause has the form the engine gives the effect of a step of a run with an owner (`engine:<run>:<step>:for:<owner>`), and its owner is the named person. Any other cause is refused, so the door cannot be used to act under a cause of the caller's choosing.
4. The person exists. The door loads them and their present permissions itself, and the command's own permission check runs against those.
5. The bound check says yes. The engine answers yes only when a reservation exists for exactly that effect key, that command and that input, under a grant that is live and was given by that person.

Only then does the command run, as that person, under that cause. The grant check is therefore part of the door and cannot be skipped by calling the door from somewhere else. The door is not exported through the SDK, so a module crate cannot name it (`crates/core/tests/sdk_boundary.rs`); the safety test scans the other crates and fails when `run_granted` is named outside its one caller in the engine, or `bind_grant_check` outside the server's wiring.

- [ ] Tests first: a command without a spec is refused; with no check bound everything is refused; a cause of another form, or one that names another person, is refused; a call the bound check does not cover is refused; a removed person is refused; the command's own permission check runs against the person's present permissions; a grantable command missing from the reviewed list fails the safety test; a caller missing from the reviewed list fails the safety test; an agent's direct call is still refused.
- [ ] Implement; run `cargo test -p karb-core --test granted` and the two server safety tests.
- [ ] Commit `feat(core): a command may say it can be covered by a grant, and one door runs it for a named person (#599)`.

### Task 2: The grant store and the runner (engine)

**Files:** create `crates/engine/src/grant.rs` (the store, limits, reservations; all its SQL), the engine's next schema step, `crates/engine/tests/grant.rs`; modify `crates/engine/src/runner.rs` (the branch that today files a request for approval), `crates/engine/src/journal.rs` (the granted form of `run_tool`), `crates/engine/src/workflow.rs` (the workflow hash, computed from a configuration so that it can be taken from a run's pinned one; the off switch ends the workflow's grants).

**Interfaces:**
```rust
pub enum Covered { Yes(GrantId), No, OverLimit(&'static str) }
pub struct Step<'a> { pub workflow: &'a str, pub pinned_hash: &'a str, pub owner_sub: &'a str, pub command: &'a str, pub input: &'a Value, pub effect_key: &'a str }
impl Grants { pub async fn reserve(&self, step: &Step<'_>) -> anyhow::Result<Covered>; pub async fn give_back(&self, effect_key: &str) -> anyhow::Result<()>; pub async fn mark_used(&self, ctx: &Ctx, effect_key: &str) -> anyhow::Result<()>; }
```
`reserve` checks the grant (active, the workflow on, owner unchanged, the grant's hash equal to the hash of the run's pinned workflow, scope, quiet hours, every limit) and writes the reservation, with a hash of the input, in one immediate transaction; the same effect key reserves once. `Grants` also fills the kernel's `GrantCheck` port from the same rows.

**The order of a covered step.** A tool step today runs through `run_tool`, which first asks whether an event already exists under the step's cause and, if so, reports the step as already done without running anything, and then checks that this worker still holds the run's lease. The granted path keeps both, in this order:

1. The stop switches, as for every tool step.
2. Already done? If the step's effect has committed, the step finishes as already done. Its reservation is kept and marked used, so it stays in the count and in the done list. The grant is not read: an action that has happened is never turned into a request.
3. `reserve`. Not covered, or over a limit: the step files its request as today.
4. The lease, checked immediately before the command, as today. A worker that has lost it stops and leaves the reservation; the next worker replays the same step under the same effect key, which reserves nothing new.
5. `run_granted`. On success, `mark_used` writes `grant.used`. A command refused before any effect gives its place back.

`WorkflowStore::set` with `on = false` ends every grant of the workflow in its own transaction, with `grant.ended`; with `on = true` it touches no grant.

- [ ] Tests first: a grant missing a required limit is refused; a step outside the scope is not covered; the same step replayed counts once; a step replayed after its command committed is not run again and stays in the count and the done list; a worker without the lease runs nothing; two steps at one instant with one place left get one place; a lapsed, ended or expired grant covers nothing; a grant given for other steps than the run's pinned ones covers nothing; switching the workflow off ends its grants and switching it on brings none back; a grant is never updated in place; at a limit the step becomes a request to approve with the reason; at a limit with the inbox full the run waits, holds no place, and reads the grant again at each retry; `grant.used` is never written under the step's cause.
- [ ] Implement; run the engine's tests.
- [ ] Commit `feat(engine): a covered step runs for the workflow's owner within its limits; anything else asks (#599)`.

### Task 3: Commands to give and end a grant

**Files:** `crates/engine/src/commands.rs`, the two server safety tests, the system map.

- `engine.grant.offer {workflow, command}`: a read; says whether the workflow has earned a grant (decision B-3) and what the last seven days would have been.
- `engine.grant.give {workflow, command, scope, limits, until}` and `engine.grant.end {id}`: `Never` for an agent, and refused for every actor that is not a person, as `proposal.decide` is; permission `engine:grants`; `give` only by the workflow's owner, only for a workflow that is on, and it records the hash of that workflow in the configuration loaded at that moment.
- `engine.run.on_event {entity_type, entity_id, event, at}` (answer 9), unless package F has added it: `Never` for an agent; permission `engine:run`.

**How earned trust is counted.** Per workflow and per command, from rows the system already keeps. A request the engine files has the key `<run>:<step>`, and the run's row names its workflow, so the count is: the engine's requests for this command from runs of this workflow, decided by a person in the last 30 days, approved against rejected. A request that expired counts as neither. A settled request keeps its status, its command and its key after its text is blanked at 30 days, so the count reads no message text. The count goes by the workflow's name, across changes to its file; what protects the owner after a change is that the grant lapses and the give screen shows the new text (B-6). Actions taken under a grant are not approvals and add nothing to the count, so a grant that ran to its end date may be renewed by its owner without a new count, while one that a person ended needs the count again.
- `engine.grant.list`, `engine.grant.use {id}`, `engine.grant.done {before?, limit?}` (the done list): reads.

- [ ] Tests first (among them: `give` and `end` refused for an agent, a job, a visitor and the Bale chat route; the count for two workflows that call the same command is kept apart; an expired request counts as neither; a renewal after the end date needs no count, one after a person ended the grant does), implement, run, commit `feat(engine): give, end and inspect a standing grant (#599)`.

### Task 4: The dashboard

**Files:** the inbox route (the done list, the undo, the stop-all button), the workflow screen (the grant's line, today's use, give and end), tests.

- [ ] Tests first: the give screen shows the seven-day preview and every limit before the confirm, names the time zone the quiet hours and the day are read in, and warns when the workflow's usual hour falls inside the quiet hours chosen; the done list and its undo; «به سقف روزانه رسید» on a fallen-back proposal; the stop-all button; each switch's screen says that a message already queued is not pulled back and points to the undo; after the workflow is switched off and on, its screen shows no grant.
- [ ] Implement; `pnpm -C web/dashboard check` and `test`.
- [ ] Commit `feat(dashboard): give a workflow a bounded grant, see what it did, take it back (#599)`.

### Task 5: The first workflow and the limit test

**Files:** in `crates/modules/appointments`: the event `booking.reminder_queued` where the day-before reminder is queued, the read `appointment.reminder.due`, and the new reminder command with its dry run, its grant spec and its entry in `h0_safety.rs`; the subscription that starts a run; the `on_event` field of a workflow file in `crates/engine/src/workflow.rs`; the workflow file in the dental pack; `crates/server/tests/grant_limits.rs` (the cases of answer 9).

- [ ] The event. `booking.reminder_queued` is written once per booking, in the transaction that queues the day-before reminder. Test: an edit, a status change and a reschedule write no such event.
- [ ] The read that says "still unconfirmed". `appointment.reminder.due` answers `{"due": true}` only for a booking that is `booked`, still ahead, with reminders on and no extra reminder sent. Test each status and each of the other three conditions; test that the answer holds no name and no phone for any actor; test that the send command makes the same check itself and sends nothing for a booking confirmed between the two steps.
- [ ] The time, the time zone and quiet hours. Fix the subscription's delay in code and record why. Tests: with the default reminder hour the extra reminder falls outside the quiet hours the give screen proposes; a location with a later reminder hour gets a proposal with «در ساعت سکوت» (case 13); a location in another time zone than the site's is measured by the site's clock, and the give screen names that zone (decision B-12).
- [ ] A queued message stays queued. Test with a message in the send queue: ending the grant, switching the workflow off, pausing and the hold each leave it there; only the undo on its line removes it, and only while it is unsent.
- [ ] Tests first (the cases of answer 9), implement, run.
- [ ] Write the ADR (the nine answers as decided; what is stored about a person and how it is erased); `KERNEL.md` gains a row for the grant spec, its door and the door's check, with its one consumer and its review date (decision B-2); the measured kernel lines go in the claim file.
- [ ] Commit `feat(appointments): the extra reminder may run under a bounded grant (#393)`.

**Done when:** on a dental demo site with sample data, the cases of answer 9 pass, and the reminder runs for a week under a grant with the done list matching the messages queued. Switching a grant on for a real clinic is the founder's step (#393: "step 4 starts only on the founder's go").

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
| B-2 | What enters the kernel | **(a)** only the grant spec on a command and one door that runs a grantable command for a named person, with the check the door makes before it runs (the port the engine fills); the store, the limits and the counting stay in the engine. The door enters with one consumer (the engine), which the kernel's two-consumer rule does not allow without the founder's say; it carries a 60-day review date. (b) the whole grant store enters the kernel beside proposals. (c) nothing enters the kernel until a second consumer exists, and the plan waits | (a) |
| B-3 | When a grant may be offered | **(a)** after the workflow has earned it: at least 20 approvals in 30 days and at most one in ten rejected, counted per workflow and command; a grant that ran to its end date is renewed without a new count. (b) any time the owner asks. (c) only when the founder switches it on for that site | (a) |
| B-4 | Wording under a grant | **(a)** only wording the owner approved: a fixed template filled from records. (b) model-written wording is allowed inside a grant, checked against forbidden phrases | (a) |
| B-5 | Which limits are required | **(a)** a daily count always, plus per-subject and people a day wherever the command declares them, and an end date of at most 90 days; a money limit comes with the first grantable command that has a price. (b) a daily count and an end date only | (a) |
| B-6 | When the workflow's definition (its file, prompt or skill) changes | **(a)** the grant lapses and the owner gives it again, seeing the new text. (b) the grant stays if only the wording changed | (a) |
| B-7 | Undo for a message | **(a)** no delay: a sent message has no undo, and the line says so. (b) every message under a grant waits 10 minutes, in which the owner can cancel it | (a) |
| B-8 | At a limit | **(a)** the rest become requests to approve, with one notice a day. (b) the rest wait for the next day | (a) |
| B-9 | The first workflow | **(a)** the extra reminder for an unconfirmed appointment on a dental demo site (#393 step 4). (b) the appointment reminder that already exists, moved under a grant. (c) an acknowledgement to a new enquiry | (a) |
| B-10 | Who may give a grant | **(a)** the workflow's owner, if they hold the new permission `engine:grants` (the site's owner does on a new site), on the dashboard only. (b) the site's owner only, whoever switched the workflow on | (a) |
| B-11 | The stop-all button | **(a)** in the inbox, for a person who holds `engine:control`. (b) on the settings screen only | (a) |
| B-12 | Which clock a grant's quiet hours and its day use | **(a)** the site's time zone, named on the give screen; a location in another time zone is measured by the site's clock. (b) the time zone of the record's location, which each grantable command must then declare how to read | (a) |
| B-13 | When a limit is reached and the inbox is full | **(a)** the run waits and tries again every 5 minutes, as a run that cannot file its request does today, and the day's notice says so. (b) the run ends and the owner is alerted; the action is dropped | (a) |
