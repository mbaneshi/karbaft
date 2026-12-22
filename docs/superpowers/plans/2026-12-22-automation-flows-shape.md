# Automation: a flow as data, run by the engine. The shape, slice by slice

**Goal.** An owner, or the assistant on the owner's behalf, describes "when this happens, do these steps" once, as data, and the site runs it: a restart loses nothing, a budget can stop it, and anything that sends or spends waits for a person. Today each such loop is hand-written code in a module.

**Where this comes from.** The founder, 2026-12-22: "suppose we want combination of claude app wix and shopify, framer.com, figma, notion, but ai native, automation like n8n, what we missed on our stack". `docs/PRIMITIVES.md` row 11 ("Workflow: trigger → condition → action (or agent) → approval") is marked planned.

**Box:** engine (`karb`) for the code, customer space for each site's flows. **Status:** a shape with defaults, reworked after the `ai` session's review (the engine is its lane). Nothing is built, and nothing is started from this document until the founder says so.

**Code read:** `dev` at `1fff263`, reading only, nothing compiled. File and type names below are from that reading; a builder checks each before relying on it.

**Rule of this document.** A flow is an extension of what the engine already has (`WorkflowDef`, ADR 0051). Nothing here stands beside the engine, the command registry, the event log, subscriptions, proposals, the inbox, jobs or the wallet. Where this shape and the entity architecture spec (#813) differ, this shape's choices stand for the engine: TOML files, and conditions by equality only.

## Borders with other work

| Work | What it is | Border |
|---|---|---|
| #789 (bounded autonomy, plan) | A standing grant: one workflow may run one ask-first command without asking, within limits | This shape adds no way to skip approval. A flow step that sends, spends or reaches outside is an ask-first command and parks on a proposal every time. #789 alone decides when it need not |
| #785 (skills as data, plan) | Prompts and skills stored and versioned per site | Stored, versioned flows (slice 4) use the storage #785 defines. Until it exists a flow is a file |
| #835 (package G: the chat assistant as an engine run, plan) | One agent loop; a seam in the runner (G1 to G3) | Slices 1 and 2 touch triggers only and may go before it. Slice 3 changes the same runner loop and waits for G1 to G3. G's seam allows one model step in a run; this shape assumes no more |
| Inbound event intake (`docs/superpowers/specs/2026-12-22-inbound-event-intake-design.md`, accepted; built in #839, #845, #848) | The one inbound door: a signed call from outside is verified, stored once, and handled by a job | This shape adds no inbound route. An outside call becomes an event through the intake's handler, and a flow's event trigger (slice 1) starts the run |
| Credentials RFC (`docs/superpowers/specs/2026-12-22-foreign-channels-credentials-and-relay-rfc.md`, accepted) | Per-site secrets in root-only files on the host | This shape defines no secret store |
| #822 (the MCP door for outside agents) | Outside agents call a site's opted-in tools | No overlap: flow commands are not opted in to that door |
| #828 (the envelope spine) | Labels set at the door | No dependency. When the envelope has a consumer, its admitted event is one more event a trigger can name |
| #820, #821 (shared contract crate, contract export) | One set of types for clients | The flow types of slices 1 to 4 are exported there for the screen of slice 5 |

## What stands on `dev`

| Piece | Where | What it gives a flow | What it lacks |
|---|---|---|---|
| A workflow as data | `crates/engine/src/workflow.rs`: `WorkflowDef {name, role, pack, max_turns, budget_usd, steps}`; `StepDef::Command {command, input, stop_unless}`, `StepDef::Model {prompt}`; files in `<data_dir>/engine/workflows/*.toml`, read at boot (`load_dir`) | Steps, a budget, a role that bounds its tools | No trigger. A step reads only `{{input.<key>}}`. No wait, no condition. A change needs a restart |
| Runs | `engine.run.start {workflow, input?, key?}`; a start key unique per workflow; `wake_at`; a lease per step; replay after a crash | Durable steps; "one run per key"; a run can sleep | Only code starts a run |
| On/off and owner | `engine.workflow.set`: the person who switches a workflow on becomes its owner, and every run acts for that owner (`owner_sub` on the run, checked by the runner) | A named person answers for each flow | |
| Approval | A run parks on a kernel proposal; the inbox shows it | "Ask a person" exists for any ask-first command | |
| Budgets | Per run, per role and day, global day and month; a wallet hold per model call | A budget stops a run | Only model calls are counted; a flow with no model step has no limit |
| Subscriptions | `crates/core/src/subscription.rs` (ADR 0049): a bookmark on the event log; one run-once job per matching event, written in the transaction that moves the bookmark; a new subscription starts at the log's tip; the command gets `{entity_type, entity_id, event, at}`, never a value of the record | "When this event is committed, run this command", exactly once, surviving a restart | Declared in Rust by a module, fixed at boot |
| Jobs | `JobDecl`: an interval; `Once`: a set time | Recurring work | No time of day; not data |
| The first loop written by hand | The lead follow-up (#825, merged): a subscription on `lead.created` with a 24-hour delay runs `lead.followup.due`, which starts the workflow `lead_follow_up` keyed by the lead | The pattern this shape generalises | Its trigger is Rust. **It stays as it is** (see slice 1) |

## The whole shape in one file

A flow is today's workflow file with a trigger and, later, step ids and two more step forms. A file without the additions means what it means today.

```toml
name = "order_note"
role = "order_note"
pack = "shop"
max_turns = 0
budget_usd = 0.0
max_runs_per_day = 50          # slice 1: every flow with a trigger has one

[trigger]                      # slice 1
kind = "event"                 # event | schedule | manual
event = "shop.order.created"
after = "10m"
input = { id = "{{event.entity_id}}" }

[[steps]]
id = "order"                   # slice 3: a step has a name
kind = "command"
command = "shop.order.read"
input = { id = "{{input.id}}" }
```

The flow, event and command names in this example are placeholders; the first real flow is decision A-2.

## Slice 1. An event trigger as data, on a new flow, and reloading without a restart

### What

A workflow file may carry `[trigger] kind = "event"`. When the named event is committed, one run of that workflow is created, asleep until `after` has passed. The engine's folder can be read again while the site runs.

The lead follow-up is not moved in this slice. It keeps its Rust subscription. It moves later, in a pull request of its own that states the starting point of the new reader (a subscription starts at the log's tip, so a silent change-over would either drop the leads of the last 24 hours or draft for old ones).

### Where it lives

- **A trigger is a subscription.** No second reader of the event log. At start-up the server appends, to the list of declarations it already builds from the modules (the `Subscriptions::new` call in `crates/server/src/app.rs`), one subscription per event name that **any** flow file in the folder names, whether that flow is on or off, so switching a flow on later never needs a restart. Each is named `engine.trigger.<event name>`, has no delay, and runs one new engine command, `engine.trigger.event` (system only). The engine makes these declarations once at start-up (one kept string per distinct event name, a bounded number, never on reload). That command finds the flows that are on and whose trigger names the event, and for each starts a run through the same path as `engine.run.start`, with `wake_at = the event's time + after`.
- `crates/engine`: `TriggerDef` and `max_runs_per_day` on `WorkflowDef`; `engine.trigger.event`; `engine.config.reload` (a person only), which reads the folder again, checks it whole, and swaps it in or refuses it whole.
- `crates/server`: the wiring above.
- **No kernel change.** The list of subscriptions is built once at start-up and held as a fixed list, each with its own reading position. So a reload picks up new and changed flows, steps and prompts, but a trigger on an event name that no flow file named at start-up works from the next restart: the reload's answer names each such trigger as "waiting for a restart", and the flow's own screen shows the same. Subscriptions that can be added while the site runs are a labelled kernel change and wait for a second consumer.
- **What the command is given.** A subscription hands its command four values only: the record's type, its id, the event's name and the time. Nothing is added to that: the lead follow-up's input refuses unknown fields, so a fifth value would be a kernel change and a change to a merged consumer.

### Fields

| Field | Values | Meaning |
|---|---|---|
| `kind` | `event` | |
| `event` | an event name, e.g. `lead.created` | Exact match; no pattern |
| `after` | `0s` to `366d` | The run sleeps this long from the event's time |
| the run's key | not a field: always the event's name, the record's id and the event's time | Unique per flow, so one event starts one run. The event's number is not available to the command, so it is not part of the key |
| `input` | a table; `{{event.entity_type}}`, `{{event.entity_id}}`, `{{event.event}}`, `{{event.at}}` | The run's input: names, an id and a time, as a subscription hands them. Never a value of the record |
| `max_runs_per_day` | 1 to 1,000, required with a trigger | Runs this flow may start in a day, with or without a model step |

A condition on the record ("only if still unanswered") is not a trigger field: the trigger never sees the record. It is a first step with `stop_unless`, as the lead follow-up does.

### Guarantees, each with a test

1. An event starts at most one run per flow, and none is lost across a restart: the subscription's own guarantee, plus the unique start key. Test: the command run twice for one event creates one run.
2. A flow that is off starts nothing and calls no model; events that pass while it is off are not replayed when it is switched on. Test.
3. A flow cannot be started by an event its own run caused. The command looks the event's row up in the event log by the four values it was given; the row holds the cause. Where more than one row matches, the safe side is taken: the event counts as the flow's own if any matching row leads back to a run of that flow. Test: a flow whose step writes the event its trigger names runs once, and the second event is recorded as "own event, not started"; and two rows with the same four values, one of them the flow's own, start nothing.
4. The daily cap holds for a flow with no model step. Test: the run after the cap is not created, the owner gets one alert, and the count starts again the next day.
5. A run started by a trigger acts for the flow's owner, as every run does. Test.
6. A reload is all or nothing: a folder with one bad file changes nothing and names the file. A run in flight finishes on the version it started with (the configuration hash it is pinned to). Test: both.
7. Every existing workflow file loads and runs unchanged, and the lead follow-up's suites pass untouched. Test.

### What stays out

A pattern in `event`; more than one trigger per flow; filtering on a record's values in the trigger; replaying past events on switch-on; moving the lead follow-up.

### Kernel change

None expected. No label.

### The back-out

Revert the pull request. Sleeping runs created by a trigger still wake and finish; no new ones are created.

## Slice 2. Triggers by schedule and by a person's click

### What

`kind = "schedule"`: a time of day on chosen days, in the site's time zone. `kind = "manual"`: the flow shows a "run now" button and nothing else starts it.

### Where it lives

`crates/engine`: the engine's tick works out which occurrences are due and starts their runs. The click is `engine.run.start`, which exists; the dashboard shows the button.

### Fields

| Field | Values | Meaning |
|---|---|---|
| `at` | `"08:30"`, or a list of times | Local time of the site (`timezone` in its config), shown in the dashboard with the Jalali date of the next run |
| `days` | `["sat", "sun", …]`, default every day | The week starts on Saturday |
| `every` | `"15m"` to `"24h"`, instead of `at` | A plain interval, counted from switch-on |
| `catch_up` | `"one"` (default), `"none"` | After downtime: run the latest missed occurrence once, or none. Never all of them |

### Who owns a clicked run

The run acts for the flow's owner (the person who switched it on), not for the person who clicked: that is what the code does today, and the runner stops a run whose owner differs from the flow's. So a click by another person, who must hold the permission to start runs, starts a run with the owner's reach and none of the clicker's, and the run's record names who clicked. A person who should not act with the owner's reach is not given that permission (decision A-3).

### Guarantees, each with a test

1. One run per occurrence: the key is the flow's name with the local date and time. Test: two ticks in the same minute create one run.
2. Downtime causes no burst. Test: three missed occurrences with `catch_up = "one"` create one run; with `"none"`, none.
3. A change of the site's time zone never runs an occurrence twice. Test.
4. A click on a flow that is off is refused with a plain message. A click by a person other than the owner starts a run that acts for the owner and records the clicker. Test: both.
5. The shortest interval is 15 minutes, a site holds at most 50 scheduled flows, and the daily cap of slice 1 applies. Test: a file outside the limits is refused at load.

### What stays out

Cron syntax; Jalali-calendar rules ("first day of the month") until an owner asks; schedules per customer record.

### Kernel change

None. No label.

### The back-out

Revert; scheduled flows stop creating runs. Runs already created finish.

## Slice 3. Steps: a wait, a condition, and reading an earlier step

Waits for package G's runner seam (G1 to G3), which changes the same loop. A run still has at most one model step.

### What

A step has an `id`. A later step's input may read an earlier step's result. A step may be skipped by a condition. A flow may pause for a set time.

### Where it lives

`crates/engine`: `StepDef` gains `id` and `when`, the kind `wait`, and `{{steps.<id>/<pointer>}}` in the input template.

### Fields

| Addition | Form | Meaning |
|---|---|---|
| `id` | `a-z`, `0-9`, `_`; unique in the file | Names the step's stored result |
| template | a string that is exactly `{{steps.<id>/<json pointer>}}` | Replaced by that value, typed as it is (no text splicing) |
| `when` | `{ "steps.check/waiting" = true }` | The step runs only if every pair equals; otherwise it is recorded as skipped |
| `kind = "wait"` | `for = "2d"` | The run sleeps (`wake_at`) and holds no lease |
| ask a person | no new kind: a command step whose command is ask-first | The run parks on a proposal, as today |

### Guarantees, each with a test

1. An earlier step's output reaches a later step only through agent-safe fields. Step results are not projected today, so the template may read only from a step whose command returns the agent-readable projection (the generated reads, `x-agent` fields) or declares its result agent-safe; a reference to any other step is refused at load. Test: a flow cannot carry a lead's name or number from one step into another.
2. A restart during a wait loses nothing and neither shortens nor lengthens it. Test.
3. A skipped step runs nothing and costs nothing, and the journal says why. Test.
4. A reference to a step that does not exist, comes later, or may have been skipped is refused at load, not at run time. Test.
5. A flow is bounded: at most 50 steps, at most 366 days asleep in total, no loops. Test: a file past a limit is refused.
6. Every existing workflow file loads and runs unchanged. Test.

### What stays out

Loops, parallel branches, sub-flows, expressions beyond "equals", code steps, more than one model step.

### Kernel change

None expected. No label.

### The back-out

Revert. A run asleep on a `wait` cannot be resumed by the older runner, so the pull request ships a command that cancels such runs by name, and no shipped flow uses `wait` until the release after.

## Slice 4. One description, same powers: stored flows, a dry run, approval

Waits for #785, whose storage and versioning it uses. Until then a flow is a file and is changed by editing the file and reloading (slice 1).

### What

A flow can be made and changed while the site runs, by a person in the dashboard and by the assistant through the same commands. A change is tried before it is saved, and a change that lets the flow do more goes through a person.

### Commands

| Command | Who | What |
|---|---|---|
| `engine.flow.put {name, definition, base_version}` | ask-first, with a dry run | Saves a new version. The dry run returns the report below and writes nothing |
| `engine.flow.test {name, sample}` | anyone who may read the flow | Walks the flow on a sample trigger without effects: each command step through its own dry run, the model step not called, nothing sent or queued. Returns the path taken |
| `engine.flow.revert {name, version}` | ask-first | Back to an earlier version or to the shipped one |
| `engine.flow.export {name}` | read | The TOML the engine reads today |

**The dry-run report** of `put`: what triggers the flow; each command it may run with that command's autonomy; which steps can send or spend; its daily cap and the most it can spend in a day; what changed from the stored version.

### Guarantees, each with a test

1. The same command saves a flow from the dashboard and from the assistant. The assistant's `put` is a proposal in the inbox showing the report; a person's `put` saves at once. Test.
2. A change widens a flow if it adds a step that can send or spend, raises `budget_usd`, `max_turns` or `max_runs_per_day`, adds or loosens a trigger, or **removes or weakens a guard step** (a step with `stop_unless`, or a `when`). A widening change is marked in the report and switches the flow off until a person switches it on. Test: each case.
3. A run uses the version it started with. Test.
4. A flow can name only commands its role may run. Editing a flow grants no permission. Test.
5. `test` has no effect outside itself: no event, no outbox row, no wallet hold, no run. Test: the tables compared before and after.
6. "Manifests seed, the dashboard owns": a shipped file adds a flow that is missing and never overwrites one a person changed. Test.
7. An exported flow, loaded as a file on a fresh site, is the same flow. Test.

### What stays out

Sharing a flow between sites; a flow that edits a flow; the storage itself (it is #785's).

### Kernel change

None expected.

### The back-out

Revert; the engine reads the files again. Changed flows can be exported to files first (guarantee 7).

## Slice 5. The editor screen

### What

A dashboard screen «خودکارسازی»: the list of flows with their state, owner, last run and next run (Jalali); one flow as a form (the trigger at the top, the steps as an ordered list of cards); "try it" (`engine.flow.test`) and "save" (the report first); the flow's run history with each step's outcome.

### Where it lives

`web/dashboard`, reading the flow types from the shared contract and calling only the commands above. Every part is a UI catalog entry (FD-27). Persian first, RTL, with the English twin.

### Guarantees, each with a test

1. The screen expresses what the file can and nothing else: a round trip through it leaves a flow unchanged. Test.
2. Saving always shows the report first; a widening change says the flow will be switched off. Test.
3. A person without the permission sees flows and runs but no edit control. Test.
4. The catalog's conformance suite passes.

### What stays out

A node canvas. Editing prompts (#785's screen; this one links to it).

### Kernel change, back-out

None. Remove the menu entry; flows keep running.

## Reaching outside: not a slice of this shape

- **Inward.** The inbound event intake is the one door. A generic signed caller is one adapter on it; its handler writes an event; a flow's event trigger starts the run.
- **Outward.** A flow reaches an outside system only through a module command that is ask-first, so the call parks on a proposal every time until a grant under #789 exists. This shape adds no step that makes a request by itself.
- **A general outbound port** (allowed hosts per site, a guard against private addresses, secrets under the accepted credentials RFC, a rule for what personal data may leave) is its own RFC, with the founder's go. It is not designed here.
- **The client loop's site audit** stays a timer on the host, as built, until that port exists.

## Left for later, and where each attaches

| Left out | Where it attaches |
|---|---|
| The lead follow-up as a flow | A pull request after slice 1 that states the new reader's starting point |
| A general outbound port | Its own RFC; then a step kind and a connection list |
| A visual node canvas | A second view of slice 5 over the same definition |
| A library of ready connections | A pack, after the outbound port |
| MCP | Inbound is #822's door; outbound comes with the outbound port |
| Loops, parallel branches, sub-flows, code steps, more than one model step | `StepDef`, after slice 3's limits have held in use |
| Flows across sites | The control room, through each site's `engine.run.start` |

## Order and labels

| Slice | Pull request | Waits for | `core-change` label | The founder can open |
|---|---|---|---|---|
| 1 | An event trigger on a new flow; reload without a restart | The founder's go | No | A flow that starts by itself from an event, and a file change taking effect without a restart |
| 2 | Schedule and click triggers | Slice 1 | No | A "run now" button and a next-run time |
| 3 | Step ids, `when`, `wait`, reading a step | Package G (G1 to G3) | No | A flow that checks, waits two days and checks again, written only as a file |
| 4 | Stored flows, dry run, approval | #785's storage | No | The assistant proposing a flow, with its report, in the inbox |
| 5 | The editor screen | Slice 4 | No | «خودکارسازی» |

## Decisions

| # | Question | Default | Other option | Whose |
|---|---|---|---|---|
| A-1 | A trigger naming an event that no flow file named at start-up | **Settled by the `ai` session:** it works from the next restart, and the reload and the flow's screen say "waiting for a restart". No kernel change | | |
| A-2 | The first flow shipped with slice 1 | None shipped: the slice lands the mechanism with a flow used by its tests, and the first real flow is chosen with the pack that needs it | Ship one small flow with no model step from an existing pack | `ai` session |
| A-3 | A "run now" click by a person who is not the flow's owner | Allowed with the start permission; the run acts for the owner and records the clicker | Only the owner may click | Founder |
| A-4 | The word in the product | Keep `workflow` in code and tables; say "flow" / «خودکارسازی» to people | Rename in code | Founder |
| A-5 | After a widening change, the flow is switched off until a person switches it on | Yes, whoever made the change | Stays on when a person (not the assistant) made it | Founder |
| A-6 | The default daily cap of a flow | 50 runs a day unless the file says otherwise, at most 1,000 | Another number | Founder |

## What this document did not check

- Nothing was compiled or run. Names come from reading `dev` at `1fff263` and from the descriptions of the pull requests named above, not from their full text.
- The size of each slice. A builder states it in the slice's own plan.
