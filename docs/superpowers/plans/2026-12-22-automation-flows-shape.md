# Automation: a flow as data, run by the engine. The shape, slice by slice

**Goal.** An owner, or the assistant on the owner's behalf, describes "when this happens, do these steps" once, as data, and the site runs it: a restart loses nothing, a budget can stop it, and anything that sends or spends waits for a person. Today each such loop is hand-written code in a module.

**Where this comes from.** The founder, 2026-12-22: "suppose we want combination of claude app wix and shopify, framer.com, figma, notion, but ai native, automation like n8n, what we missed on our stack". `docs/PRIMITIVES.md` row 11 ("Workflow: trigger → condition → action (or agent) → approval") is marked planned. The client loop (find, audit, file, draft) met the missing piece directly: a module has no way to read an outside address, so its schedule is a host timer.

**Box:** engine (`karb`) for the code, customer space for each site's flows. **Status:** a shape with defaults; nothing is built. The decisions in the last table are the founder's and the `ai` session's (the engine is its lane).

**Code read:** `dev` at `ef3008b`, reading only, nothing compiled. File and type names below are from that reading; a builder checks each before relying on it.

**Rule of this document.** A flow is an extension of what the engine already has (`WorkflowDef`, ADR 0051). Nothing here stands beside the engine, the command registry, the event log, proposals, the inbox, jobs or the wallet.

## Borders with open work

One row each, so the `ai` session can rule on all of them in one pass.

| Pull request | What it is | Where this shape touches it | Default border |
|---|---|---|---|
| #789 (bounded autonomy, plan) | A standing grant: one workflow may run one ask-first command without asking, within limits | A flow that sends needs a person each time until such a grant exists | This shape adds no way to skip approval. A flow's send step always parks; #789 alone decides when it need not |
| #785 (skills as data, plan) | Prompts and skills stored and versioned per site, edited on a screen | Slice 5 stores a flow's definition the same way | One store and one versioning rule for both. Whichever is built first defines it; the other uses it. This shape does not define prompt storage |
| #835 (the chat assistant as an engine run, plan) | One agent loop: chat becomes a kind of run | Slice 3 lets a flow hold more than one model step | Slice 3's model-step change waits for #835's runner seam (G1), so the runner is changed once |
| #822 (the MCP door for outside agents) | Outside agents call a site's opted-in tools through `POST /v1/mcp` | An outside agent could start or edit a flow | Not through this shape. Flow commands are not opted in to the door; a later decision may add `engine.run.start` for named flows |
| #813 (one engine for any entity, spec) | The home as a git repository of definitions; MCP both ways; a channel port | Where a flow's definition lives; the outbound door | Compatible: slice 5 keeps a flow exportable as the same TOML the engine reads today, so a home repository can hold it. The outbound door of slice 4 is the port #813's "edges" would use |
| #828 (the envelope spine) | Labels (trust, sensitivity) set at the door | The incoming call of slice 4b and what a flow may send out | Slice 4 works without it (a per-host ceiling and the redactor). When the envelope has its first consumer, an incoming call becomes an envelope and the ceiling reads its label |
| #820, #821 (shared contract crate, contract export) | One set of types for clients | The editor of slice 6 reads flow and trigger types | The types added in slices 1 to 5 are exported there; no second description |

## What stands on `dev`

| Piece | Where | What it gives a flow | What it lacks |
|---|---|---|---|
| A workflow as data | `crates/engine/src/workflow.rs`: `WorkflowDef {name, role, pack, max_turns, budget_usd, steps}`; `StepDef::Command {command, input, stop_unless}`, `StepDef::Model {prompt}`; files in `<data_dir>/engine/workflows/*.toml`, read at boot | Steps, a budget, a role that bounds its tools | No trigger. One model step, last. A step cannot read an earlier step's result (only `{{input.<key>}}`). No wait, no branch. A change needs a restart |
| Runs | `engine_run`, `engine_step`; `engine.run.start {workflow, input?, key?}` (a person or the system; `key` is unique per workflow); `wake_at`, `parked_on`; a lease per step, replay after a crash | Durable steps; "one run per key"; a run can sleep until a time | Only code starts a run |
| On/off per site | `engine_workflow {name, enabled, owner_sub}`; `engine.workflow.set`, `.list` | A person switches a workflow on and becomes its owner | |
| Approval | A run parks on a kernel proposal (`parked_on = approval:<id>`); the inbox shows it; the approver's decision runs the command | "Ask a person" exists for any ask-first command | The engine files proposals without the command's dry run |
| Budgets | `Budgets`, `BudgetGuard::preflight` (run, role-day, global day and month); a wallet hold per model call | A budget stops a run | Only model calls are metered |
| Event trigger, in code | `SubscriptionDecl {name, event, command, delay, perms}`; one run-once job per event; declared at compile time, no filter | "When this event is committed, after a delay" | Not data |
| Schedule, in code | `JobDecl {name, command, every, perms, lane}`: an interval, input always `{}`; `Once` for a set time | Recurring work | No time of day; not data |
| The first flow written by hand | The lead follow-up (#825, merged): subscription on `lead.created` + 24 h → `lead.followup.due` → `engine.run.start` keyed `lead:<id>` → workflow `lead_follow_up` (`lead.followup.check` with `stop_unless`, `lead.read`, one model step that calls ask-first `lead.followup.send`) | The pattern this shape generalises | Its trigger is Rust |
| Outbound network | Provider crates only (AI, SMS, Bale, payments, storage). Outbox channels: `bale`, `sms` | | No generic outbound request, no host allow-list, no private-address guard, no per-site secret store (credentials sit in the site's config file) |
| Redaction | `crates/core/src/capability/redact.rs`: phones, emails, card numbers | Applied before a model call | Not names or addresses |

## The whole shape in one file

A flow is today's workflow file with three additions: a trigger, step ids, and three new step kinds. Everything else in the file is unchanged, and a file without the additions means what it means today.

```toml
name = "lead_follow_up"
role = "lead_follow_up"
pack = "leads"
max_turns = 3
budget_usd = 0.05

[trigger]                      # slice 1
kind = "event"                 # event | schedule | manual | hook
event = "lead.created"
after = "24h"
key = "lead:{{event.entity_id}}"
input = { id = "{{event.entity_id}}" }

[[steps]]
id = "check"                   # slice 3: a step has a name
kind = "command"
command = "lead.followup.check"
input = { id = "{{input.id}}" }
stop_unless = "/waiting"

[[steps]]
id = "lead"
kind = "command"
command = "lead.read"
input = { id = "{{input.id}}" }

[[steps]]
kind = "model"
prompt = "lead_follow_up"
```

## Slice 1. An event trigger as data: the lead follow-up as a flow

### What

A workflow file may carry `[trigger] kind = "event"`. When the named event is committed, the engine creates one run of that workflow, asleep until `after` has passed. The lead follow-up's trigger moves from Rust into its file; what the owner sees does not change.

### Where it lives

- `crates/engine`: `TriggerDef` on `WorkflowDef`; a scanner in the engine's tick that reads `event_log` from its own bookmark (`engine_trigger_bookmark`, one row) and, for each new event that matches an enabled workflow's trigger, creates a run with `wake_at = event time + after` and the trigger's `key`.
- `crates/modules/leads`: the `[trigger]` block in `engine/workflows/lead_follow_up.toml`; `SUBSCRIPTION` and `lead.followup.due` are removed in the same pull request.
- **No kernel change.** The engine already reads `event_log` (to skip a step whose cause is recorded), and a sleeping run already exists (`wake_at`).

### Fields

| Field | Values | Meaning |
|---|---|---|
| `kind` | `event` | |
| `event` | an event name, e.g. `lead.created` | Exact match; no pattern |
| `where` | a table of JSON pointer → value, e.g. `{ "/after/status" = "new" }` | Every pair must equal. It reads only what the event log holds, so it can never match on a masked (personal) value |
| `after` | `0s` to `366d` | The run sleeps this long from the event's time |
| `key` | text with `{{event.entity_id}}`, `{{event.id}}` | The run's start key. Default `"<workflow>:{{event.id}}"` |
| `input` | a table; `{{event.entity_type}}`, `{{event.entity_id}}`, `{{event.event}}`, `{{event.at}}` | The run's input. Never the event's `before` or `after` |

### Guarantees, each with a test

1. An event is turned into at most one run per workflow: the bookmark moves in the transaction that creates the runs, and the start key is unique. Test: the scanner stopped between two events and started again creates no second run.
2. No event is skipped, including events committed while the server was down. Test: events written with the engine stopped get their runs on the next tick, with `wake_at` counted from the event's time, not from the tick.
3. A workflow that is off creates no run and calls no model, and events that pass while it is off are not replayed when it is switched on. Test.
4. The follow-up behaves as #825 does: the suites `crates/modules/leads/tests/follow_up.rs` and `crates/server/tests/lead_follow_up.rs` pass with only their set-up changed. A lead answered within the day, or one whose form had no consent tick, ends the run at `lead.followup.check` with no model call: that command and `lead.followup.due` apply the same rule (`settled` in `crates/modules/leads/src/follow_up.rs`).
5. During the change-over a lead gets one follow-up, not two: the trigger's key is `lead:<id>`, the key the code path used. Test: a lead whose run-once job from the old path is still waiting when the new binary boots gets one run.
6. The trigger gives a run nothing personal: `input` cannot name `before` or `after`. Test: a file that tries is refused at load.

### What stays out

A pattern in `event`; more than one trigger per workflow; a trigger on another site's events; replaying past events on switch-on.

### One difference to accept

Today a run row is created only for a lead that is still waiting after a day. As a flow, the run row is created when the lead arrives and sleeps for the day, then ends at its first step if the lead was answered. The owner sees the same thing; the run list holds one short ended run per answered lead. If that is unwanted, `where` plus a "check before creating" option is the alternative (decision A-2).

### Kernel change

None. No label.

### The back-out

Revert the pull request: the subscription and `lead.followup.due` return. Sleeping runs created by the trigger still wake and finish, and the shared key keeps the two paths from doubling.

## Slice 2. Triggers by schedule and by a person's click

### What

`kind = "schedule"`: a time of day on chosen days, in the site's time zone. `kind = "manual"`: the workflow appears with a "run now" button; nothing else starts it.

### Where it lives

`crates/engine` only: the tick works out which occurrences are due. Jobs are not used, because a job has an interval and no time of day. The click is `engine.run.start`, which exists; the dashboard shows it for workflows whose trigger is `manual` (or any trigger, as "run once now").

### Fields

| Field | Values | Meaning |
|---|---|---|
| `at` | `"08:30"`, or a list of times | Local time of the site (`timezone` in its config), shown in the dashboard with the Jalali date of the next run |
| `days` | `["sat", "sun", …]`, default every day | Week starts on Saturday |
| `every` | `"15m"` to `"24h"`, instead of `at` | A plain interval, counted from switch-on |
| `catch_up` | `"one"` (default), `"none"` | After downtime: run the latest missed occurrence once, or none. Never all of them |
| `input` | a table; `{{run.date}}`, `{{run.at}}` | |

### Guarantees, each with a test

1. One run per occurrence: the key is `<workflow>:<local date>T<time>`. Test: two ticks in the same minute create one run.
2. Downtime does not cause a burst. Test: three missed occurrences with `catch_up = "one"` create one run; with `"none"`, none.
3. The clock changing (the site's time zone edited) never runs an occurrence twice. Test.
4. A person's click on a workflow that is off is refused with a plain message; on one that is on it starts a run owned by that person. Test.
5. The shortest interval is 15 minutes and a site holds at most 50 scheduled workflows (both in engine config). Test: a file outside the limits is refused at load.

### What stays out

Cron syntax; Jalali-calendar rules ("first day of the month") until an owner asks; schedules per customer record.

### Kernel change

None. No label.

### The back-out

Revert; scheduled workflows stop creating runs. Runs already created finish.

## Slice 3. Steps: a wait, a condition, and reading an earlier step

### What

A step has an `id`. A later step's input may read an earlier step's result. A step may be skipped by a condition. A flow may pause for a set time. With these, "check, wait two days, check again, then draft" is one file.

### Where it lives

`crates/engine`: `StepDef` gains `id` and `when` on every kind, the kind `wait`, and `{{steps.<id><pointer>}}` in the input template. `StepKind::Wait` exists in the journal and is used only by tests today; this slice gives it a definition and the runner's handling.

### Fields

| Addition | Form | Meaning |
|---|---|---|
| `id` | `a-z`, `0-9`, `_`; unique in the file | Names the step's stored result |
| template | a string that is exactly `{{steps.<id>/<json pointer>}}` | Replaced by that value of that step's result, typed as it is (no text splicing) |
| `when` | `{ "steps.check/waiting" = true }` | The step runs only if every pair equals; otherwise it is recorded as skipped |
| `kind = "wait"` | `for = "2d"`, or `until = "{{steps.x/at}}"` | The run sleeps (`wake_at`) and holds no lease |
| ask a person | no new kind: a `command` step whose command is ask-first | The run parks on a proposal, as today |
| model steps | more than one, anywhere | Each counts against `max_turns` and the budget. Waits for #835's runner seam |

### Guarantees, each with a test

1. A step can read only what an earlier step returned through its command, which is already the agent-readable projection for reads (`<type>.read` returns `x-agent` fields only). Test: a flow cannot obtain a lead's name or number through `{{steps…}}` from `lead.read`.
2. A restart during a wait loses nothing and does not shorten or lengthen it. Test: the runner stopped across `wake_at` resumes the next step once.
3. A skipped step runs nothing and costs nothing, and the journal says why. Test.
4. A reference to a step that does not exist, comes later, or may have been skipped without a default is refused at load, not at run time. Test.
5. A whole flow is bounded: at most 50 steps, at most 366 days asleep in total. No loops. Test: a file past either limit is refused.
6. Every existing workflow file loads and runs unchanged. Test: the shipped files and #825's suites.

### What stays out

Loops, parallel branches, sub-flows, expressions beyond "equals", code steps (WASM is parked). A flow that needs one of these is a module command, called as a step.

### Kernel change

None. No label.

### The back-out

Revert. A run that was asleep on a `wait` cannot be resumed by the older runner: the pull request ships a migration note and a command that cancels such runs by name, and no shipped workflow uses `wait` until the slice after it.

## Slice 4. The outside door

Two pull requests: 4a outbound (the kernel port), 4b inbound (an incoming call as a trigger).

### What (4a)

A flow step, and a module, can make an HTTPS request to an address outside the site. The door is closed by default: a site can reach only hosts its owner has allowed, with credentials the owner stored once and that are never shown again.

### Where it lives (4a)

- `crates/core`: a new port, `core::egress`, offered to modules as `sdk::egress`. It owns the allow-list, the secret store, the address guard, and the single HTTP client used for these calls. **Kernel change.**
- `crates/engine`: the step kinds `fetch` and `send`.
- The outbox gains the channel `http` for `send` (delivery with retries, as for SMS and Bale).
- Two consumers on the day it merges, as `KERNEL.md` asks: flows, and the client loop's site audit (which then runs as a job inside the site instead of on a host timer).

### Fields (4a)

**A connection** (one allowed host), table `egress_connection`, edited on the Connections page:

| Field | Meaning |
|---|---|
| `name` | What flows call it, e.g. `accounting` |
| `host` | One exact host name. HTTPS, port 443. No pattern, no IP address |
| `lane` | `iran` or `foreign`, chosen by the owner and shown beside the host |
| `ceiling` | The most private data it may receive: `public`, `business` (default), `personal` |
| `secret` | Write-only. Stored sealed with a key file in the site's data directory; the dashboard shows only that one is set and when |
| `auth` | How the secret is sent: `bearer`, a named header, or `basic` |
| `daily_cap`, `price` | Calls a day, and what one call costs the site's wallet (0 for the owner's own systems) |

**The steps:**

| Step | Fields | Meaning |
|---|---|---|
| `fetch` | `connection`, `path`, `query` | A GET. The answer (JSON, at most 64 KiB) is the step's result |
| `send` | `connection`, `method` (`POST`, `PUT`), `path`, `body`, `on_failure` (`stop`, `continue`) | Queued in the outbox with an idempotency key (`<run>:<step>`), retried, never repeated after success. Its answer is not read |

### Guarantees, each with a test (4a)

1. A site with no connection reaches nothing. Test: a `fetch` on a fresh site is refused before any name is resolved.
2. Only the allowed host is reached. The name is resolved once and the request goes to that address; an address that is private, loopback, link-local, carrier-grade NAT or a cloud metadata address is refused; a redirect is followed only to the same host. Test: each address class, a redirect elsewhere, and a name that resolves to a private address.
3. A secret is never shown again and never written to the event log, a run's journal, an error or a log line. Test: the journal and the logs of a failing call hold no secret (as `booking_logs.rs` does for personal values).
4. Personal data leaves only where the owner said it may. A body or query goes through the redactor unless the connection's ceiling is `personal`; setting that ceiling is a person's act on the dashboard and is recorded with a reason. Test: a phone number in a body reaches a `business` connection redacted and a `personal` one whole.
5. A flow cannot name a host, only a connection, and cannot create one. Adding a connection or a secret is `Never` for an agent: a person does it. Test.
6. Iranian providers stay the critical path. A `foreign` connection is optional by construction: a flow whose `send` or `fetch` to a foreign connection has no `on_failure = "continue"` or `when`-guarded alternative is refused at load on an `iran`-lane site (ADR 0029, FD-21). Test: such a file is refused; with the fallback it loads, and with the foreign host down the run completes.
7. Outbound calls are metered and capped: a wallet hold per call at the connection's price, and the daily cap. Test: the call after the cap is refused and costs nothing.
8. `send` is delivered once per step however often the run is replayed. Test: a crash after the outbox row is written does not write a second.

### What (4b)

`[trigger] kind = "hook"`: an outside system calls an address on the site and a run starts.

### Where it lives, fields, guarantees (4b)

- `crates/server`: `POST /v1/hooks/<id>`; `crates/engine`: the hook table and the trigger. No kernel change.
- A hook has an unguessable id and a secret shown once. The caller signs the body (HMAC-SHA256 header) or sends the secret in a header.
- The body (JSON, at most 8 KiB, the run-input limit) becomes the run's input under `hook`. It is treated as outside text: trust `external`, and a model step sees it marked as such.
- Guarantees, each with a test: a wrong or missing signature gets 401 and creates nothing; the same delivery id twice creates one run; a hook is rate-limited (default 60 a minute) and the limit is answered with 429; a hook's body never appears in the event log (only its hash and size); switching the workflow off makes the address answer 404.

### What stays out (4)

Wildcard hosts; plain HTTP; non-JSON bodies and file transfer (they come with the envelope and storage); OAuth sign-in flows for third-party services; a library of ready-made connections (see "Left for later"); outbound MCP.

### Kernel change

4a: **yes.** The `core-change` label, a claim file under `crates/core/line-budget/`, an ADR, and a `KERNEL.md` row naming its two consumers. 4b: none.

### The back-out

4a: the port ships with no connection on any site, so reverting it before an owner adds one changes nothing. After that, switching off is deleting the site's connections (flows that use them stop at that step with a plain reason); the tables stay. 4b: revert; hook addresses answer 404.

## Slice 5. One description, same powers: stored flows, a dry run, approval

### What

A flow can be made and changed while the site runs, by a person in the dashboard and by the assistant through the same commands. A change is tried before it is saved, and a change that lets the flow send or spend more goes through a person.

### Where it lives

`crates/engine`: flow definitions as versioned rows (the engine already pins a run to its configuration by hash, `engine_config_version`), seeded from the shipped files. "Manifests seed, the dashboard owns": a file adds a flow that is missing and never overwrites one a person changed.

### Commands

| Command | Who | What |
|---|---|---|
| `engine.flow.put {name, definition, base_version}` | ask-first, with a dry run | Saves a new version. The dry run returns the report below and writes nothing |
| `engine.flow.test {name, sample}` | anyone who may read the flow | Runs the flow on a sample trigger without effects: each command step through its own dry run, model steps not called (their place is marked), nothing sent, nothing queued. Returns the path taken |
| `engine.flow.revert {name, version}` | ask-first | Back to an earlier version or to the shipped one |
| `engine.flow.export {name}` | read | The TOML the engine reads today |
| `engine.workflow.set` | a person only, as today | On and off |

**The dry-run report** of `put`: what triggers it; each command it may run with that command's autonomy; which steps can send (SMS, Bale, `send`) or spend (model steps, priced connections); the most it can spend in a day at its limits; what changed from the stored version.

### Guarantees, each with a test

1. The same command saves a flow from the dashboard and from the assistant. An agent's `put` is a proposal in the inbox showing the dry-run report; a person's `put` saves at once. Test: both paths, one stored result.
2. A change that adds a step that can send or spend, raises `budget_usd` or `max_turns`, adds a trigger, or adds a connection use is marked "widens" in the report, and switches the flow **off** until a person switches it on again. Test: each of the five.
3. A run uses the version it started with; a change never alters a run in flight. Test: a run asleep across a `put` finishes on its own version.
4. A flow can only name commands its role may run; `put` refuses others. Editing a flow grants no permission. Test.
5. `test` has no effect outside itself: no event, no outbox row, no wallet hold, no run. Test: the tables are compared before and after.
6. A flow a person changed survives an upgrade that ships a newer file; the dashboard offers the shipped version as a choice. Test.
7. An exported flow, loaded as a file on a fresh site, is the same flow. Test: round trip.

### What stays out

Sharing a flow between sites (the control room's job, through each site's API); a flow editing itself or another flow from a step; draft versions shared between people.

### Kernel change

None expected: the commands are the engine's. If the engine must start filing proposals through `Proposals::submit` (which requires the dry run) and that needs a change in `crates/core`, that part alone takes the label; the builder says so before starting.

### The back-out

Revert; the engine reads the files again. Stored versions stay in their table, unused. Because of guarantee 7, a site's changed flows can be exported to files first.

## Slice 6. The editor screen

### What

A dashboard screen «خودکارسازی»: the list of flows with their state, last run and next run (Jalali); one flow as a form (the trigger at the top, the steps as an ordered list, each step a card with its fields); the buttons "try it" (`engine.flow.test`, showing the path on a sample) and "save" (showing the dry-run report first); the run history of the flow with each step's outcome.

### Where it lives

`web/dashboard`. It reads the flow types from the shared contract and calls only the commands of slice 5. Every part is a UI catalog entry (FD-27). Persian first, RTL, with the English twin.

### Guarantees, each with a test

1. The screen can express everything the file can and nothing else: it is generated from the contract's types, and a round trip through the screen leaves a flow unchanged. Test.
2. Saving always shows the report first; a widening change says the flow will be switched off until switched on. Test (end to end).
3. A person without the permission sees flows and runs but no edit control. Test.
4. The conformance suite of the catalog passes (brands, modes, widths, motion).

### What stays out

A node canvas (see below). Editing prompts (that is #785's screen; this one links to it).

### Kernel change

None. No label.

### The back-out

Remove the menu entry; flows keep running and stay editable through the commands.

## Left for later, and where each attaches

| Left out | Why now | Where it attaches |
|---|---|---|
| A visual node canvas | A list is enough for steps without loops or parallel branches, and it is testable | A second view of slice 6 over the same definition; it needs nothing from the engine |
| A marketplace of ready connections | Each needs its terms read and its lane decided; the door must exist first | A pack: it proposes connections (the owner still approves each host and enters each secret) and ships flows, through `karb pack apply` |
| MCP | Inbound is #822's door; outbound is one more protocol on the outside door | Inbound: opt named flows in to the door. Outbound: a connection type of slice 4a |
| Code steps (WASM) | Parked (`PARKING.md`) | A step kind, later |
| Loops, parallel branches, sub-flows | They make the dry-run report and the bounds hard to state | `StepDef`, after the limits of slice 3 have held in use |
| Flows across sites | The control room talks to sites only through their API (FD-24) | The fleet module starts runs through `engine.run.start` on each site |
| Other senses as triggers (a file, a voice note) | They arrive as envelopes | A `kind = "event"` trigger on the envelope's admitted event |

## Order and labels

| Slice | Pull request | `core-change` label | The founder can open |
|---|---|---|---|
| 1 | The event trigger; the lead follow-up as a flow | No | The inbox: the same follow-up draft as today, now from a file |
| 2 | Schedule and click triggers | No | A "run now" button and a next-run time on a workflow |
| 3 | Step ids, `when`, `wait`, reading a step | No (model-step part after #835 G1) | A two-touch follow-up written only as a file |
| 4a | The outbound door | **Yes** | The Connections page: add a host, store a secret, see it refuse everything else |
| 4b | The incoming call | No | A hook address that starts a flow from another system |
| 5 | Stored flows, dry run, approval | No (see the note in slice 5) | The assistant proposing a flow, with its report, in the inbox |
| 6 | The editor screen | No | «خودکارسازی» |

The client loop's second slice (sources as plug-ins) does not wait for any of these. Its site audit moves inside the site when 4a exists.

## Decisions

| # | Question | Default | Other option | Whose |
|---|---|---|---|---|
| A-1 | Does the engine read the event log with its own bookmark (slice 1), or does the kernel's subscription store learn to hold rows made from data? | The engine's own bookmark: no kernel change, and the engine already reads the log | A kernel change to subscriptions, so there is one bookmark | `ai` session |
| A-2 | Slice 1: a sleeping run per lead, or check before creating | A sleeping run per lead | A `check` command named in the trigger, run when `after` has passed, before any run exists | `ai` session |
| A-3 | The word in the product: «خودکارسازی» and "flow", over the engine's "workflow" in code | Keep `workflow` in code and tables; say "flow" / «خودکارسازی» to people | Rename in code | Founder |
| A-4 | Slice 4a: may a connection's ceiling be `personal` at all on an `iran`-lane site for a `foreign` host? | No: refused | Allowed with a recorded reason | Founder |
| A-5 | Slice 4a: where secrets are sealed | A key file in the site's data directory, outside the database and its backups | The operating system's keyring on the host | Founder |
| A-6 | Slice 5: after a widening change, the flow is switched off until a person switches it on | Yes | Stay on when a person (not the assistant) made the change | Founder |
| A-7 | One store for flows and for #785's skills | One | Two | `ai` session |
| A-8 | Order of 4 and 5 | 4 before 5, as asked: the door is what the client loop needs | 5 first, so flows are editable before they can reach outside | Founder |

## What this document did not check

- Nothing was compiled or run. Names come from reading `dev` at `ef3008b` and from the descriptions of the open pull requests named above, not from their full text.
- Whether the engine's tick (60 s today) is often enough for hooks and short intervals; slice 4b may need the run created in the request and woken at once.
- The size of each slice. A builder states it in the slice's own plan.
