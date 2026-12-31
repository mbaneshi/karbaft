# Row "Tasks and colleagues' work": not movable whole yet

31 December 2026, on `train/b2` `d9f7a3ec9`. Branch `claude/row-work`. **Nothing of the row is moved.**
The row is one file, `server/work_rules.rs`: 244 lines, 6 doors, 3 calls (`leaves_map`, unchanged).
On this branch: this page and four tests that hold today's answers.

## Doors

| Door | Used for | What replaces it | There on this base |
|---|---|---|---|
| `SettingsGroup` | the group `task_rules` | `m.settings::<TaskRules>()` with `SettingsGroup` in the sdk | no: the kernel refuses a module's group |
| `SettingsStore` | reading the group | `read.settings::<TaskRules>()` | no |
| `booking_facts: unconfirmed_bookings` | a day's unconfirmed bookings | a named read of `appointments`: a day in, a count out | no; `ask` is there |
| `Commands` | running `work.ensure` / `work.close`, registering `work.rules` | `m.command_with`; one shared function per command, written with `db.write("work.ensure")` / `("work.close")` so the event log says the same | yes |
| `ModuleRegistry` | is `work`, `leads`, `appointments` on | `ask` answers `None` for the two others; for `work` itself see below | partly |
| `Config` | the site's time zone | `read.site().zone` | yes |

## Calls (all in `server/app.rs`)

| Call | What replaces it |
|---|---|
| `JOB` | `m.job`, same name and command |
| `TaskRules` | `m.settings` |
| `register_commands` | `m.command_with` |

## Also read, not counted as doors

| Today | What replaces it | There |
|---|---|---|
| `leads_lead`: requests that are new and at most 7 days old | a named read of `leads`: a moment in, ids of new requests out (no status means new) | no |
| `leads_lead`: is the request of an open task still there and new | a named read of `leads`: an id in, the status out, `null` when gone | no |
| the kernel's `proposal`: does a `lead.followup.send` wait | see below | no |
| `work_work_task` | the module's own records | yes |

`module.toml` of `work` gets `asks`, and not `reads`: an owner that is off then gives `None`, as `is_enabled` does today.

## The proposals question

A new request's task says whether a drafted follow-up waits for approval; that is a row of the kernel's `proposal`.
No name in `core::sdk` lets a module ask "is a proposal of command X with input id Y pending", and `ask` reaches modules only.
Without that answer the title cannot change, so the row cannot leave with the same answers; a kernel decision.

## A second decision: `work` switched off

Today the job is the kernel's, so with `work` off it runs, ends `ok` and answers `changed: 0`.
As a command of `work` it is refused (`module.disabled`); the job then ends `skipped`, with no failure and no answer.
The test `with_work_off_the_job_makes_nothing_and_ends_well` holds today's form and would be red after the move.
Either `skipped` is accepted, or the kernel needs a way for a module's command to answer while its module is off.

## Waited for, not pushed when this was written

- Settings of a module (branch `provision-fixes`, names in [`module-settings.md`](../leaves/module-settings.md)).
  Its third point, a group of a module that is off is not listed, read or written, would be new for `task_rules`.
- The named reads of `leads` and booking (branch `claude/work-asks`).

[`rows-through-the-builder.md`](../architecture/rows-through-the-builder.md) records another way for this row
("this waits for a person", gathered by the kernel). This page follows the named reads; only one of the two is needed.

## Numbers that will change with the move

Not edited now.

- `LEAVES.md`: the row 244 / 6 / 3 to 0 / 0 / 0.
- `crates/server/tests/boundary_ratchet.json`: the entry `work_rules.rs` (3) goes.
- `crates/server/tests/names.txt`: a job line under `work`.
- `crates/core/tests/debt_guard.rs`: new lines in `NAMED_READS`, and the count of sdk names.
- The job's module in the job list: `kernel` to `work`.

## Run

`cargo test -p karb-server --test work_rules`: 8 passed on the old code (4 as before, 4 new).
