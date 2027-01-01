# K3: record types at run time. Implementation plan

**Goal:** The owner adds a record type in the dashboard, as data. Without a new binary it has a table, the generated commands, a form, a list, a menu entry, an intake form for a page and agent reads, under the same policy, log and proposals as a compiled type.

**Architecture:** A run-time type is a stored row (`RecordType`) that the kernel turns into the same erased `EntityDef` a compiled type produces. `EntityStore` already works on `EntityDef` and JSON values, so storage needs no second path. The one structural change is in `Commands`: a second, swappable layer of commands beside the fixed map, so a type's commands can appear after boot. The expression language lives in its own crate, outside the kernel.

**Tech stack:** Rust (sqlx on SQLite, serde_json, jsonschema), SvelteKit dashboard.

**Spec:** `docs/superpowers/specs/2026-12-22-cell-design.md` (K3) and `docs/adr/0809-record-types-at-run-time.md`. Issue #809. Founder's go to plan K1 and K3: chat, 2026-12-22.

**Status:** plan for the founder. Nothing is built. Tasks 1 to 3 are kernel changes: each needs the `core-change` label and a line-budget claim.

## Today (read from `dev` at `4bdbcc5`)

- `EntityStore` is not generic. Every method takes `&EntityDef` and a `serde_json::Value`. The Rust type survives only in `EntityDef::of::<E>()`, as plain function pointers (`canonical`, `check`, three hooks).
- `Definition` can be written as JSON but not read back, and it holds no title field, plural label, retention or intake list.
- `Commands` holds `HashMap<String, Box<dyn ErasedCommand>>` behind an `Arc` built once at boot. `/v1/commands` and `/v1/agent/tools` list it on each request; the engine's runner copies permissions and autonomy from it when it is built.
- A type name must match `^[a-z][a-z0-9_]*$` and is unique across all modules, because a command is `<type>.<verb>`. Module-qualified names with a dot (ADR 0022, the U1 spec) are not built.
- The table of a type is `<module>_<TYPE>`. Tables are made at boot by `ensure_table`.
- Indexes on a JSON field are expression indexes on `json_extract(data, '$.field')`. There is no generated column in the code.
- `x-ref` is already checked on save and guards a delete.
- The intake list is filled once and keeps a type's first declaration. The dashboard reads schemas from `GET /v1/modules` and draws the menu, the list and the form from them.
- `x-show-when` is an equality map read by the dashboard only. There is no expression evaluator.
- A permission matches exactly, by `group:*`, or by `*:*`.
- The kernel has about 5 free lines under its budget.

## Two corrections to ADR 0809 (made in this pull request)

1. **Names.** Until qualified names are built, a run-time type's stored name is `cell_<name>`, and that is also its table. Commands are `cell_<name>.create` and so on; permissions are `cell_<name>:read`. When the stable-names work lands, `cell.<name>` becomes the canonical form and `cell_<name>` stays as an alias.
2. **Indexes.** A field marked `x-index` gets an expression index, as the code does today, not a generated column.

## Global constraints

- One write path. Every write of a run-time record is a generated command; every change of a type is the command `cell_type.save`.
- A run-time type's write commands are `Ask`; its reads are `Auto` for an agent and refused for a visitor; intake is `Auto` for a visitor only on fields marked for intake. No stored field of a type can change that.
- The schema of a run-time type is closed: `additionalProperties: false`, checked `x-` keywords only, every visible field in `x-order`.
- A type or field marked personal needs a retention rule before the type can be saved, is left out of audit values, and is never offered to `x-agent`.
- A run-time type cannot take a name a module's type has, now or later: the `cell_` prefix is reserved for it, and no module id may be `cell`.
- An event about a run-time record carries the type, the id and changed field names; values only for fields the type lists as audit values, and never a personal field.
- All new SQL sits in one file per store, with `*_in` functions that join the caller's transaction.
- Dashboard copy is Persian, with Jalali dates.
- `CARGO_BUILD_JOBS=3` and a build folder of this branch's own.

## Decisions for the founder

| # | Question | Options, default first |
|---|---|---|
| K3-1 | How a type's commands exist after boot | **(a)** a second, swappable layer in `Commands`, so `cell_contract.create` is a real command with its own schema in the agent's tool list. (b) fixed commands `record.create` and so on that take the type as input |
| K3-2 | Names until qualified names are built | **(a)** `cell_<name>`, as above. (b) wait for the stable-names work first |
| K3-3 | Who may add a type (spec C7) | **(a)** the owner; the assistant by proposal. (b) the owner only |
| K3-4 | Where the expression language is evaluated in the dashboard | **(a)** a small TypeScript evaluator checked against the Rust one by shared test vectors. (b) the Rust evaluator compiled to WebAssembly |
| K3-5 | Limits per cell | **(a)** 50 types, 60 fields per type, 8 indexed fields per type. (b) no limits |
| K3-6 | Removing a type that has rows | **(a)** refused; the owner archives it (hidden, read-only) and its rows stay. (b) allowed with a typed confirmation, after an export |
| K3-7 | The line budget | **(a)** one claim per kernel task, with its count measured on the branch (the estimate is 900 to 1,300 lines over Tasks 1 to 3). (b) move the generic record store out of the kernel first |

## Review focus

1. Two saves of the same type at once: one wins, the other gets a conflict with the current version; the command layer never shows a half-built type.
2. A type saved while a run is using its commands: the run's next call sees the new commands; a removed field is refused with a field error.
3. A type whose name a later module version wants: the boot refuses the module, never the stored data.
4. An agent asked to create a record of a run-time type: it gets a proposal, never a write, and the generated read returns only marked fields.
5. A visitor posting an intake form for a run-time type after the type's intake fields changed: the new list applies, and the old extra field is refused.
6. A personal field added to a type that already has rows: refused until a retention rule is set.

---

### Task 0: Spike, two days, no merge

Build the command layer of K3-1 (a) on a branch and count the kernel lines. Check what else reads the fixed map: `gate` and `authorize` (they return a borrowed command), `list_for`, the engine runner's two maps, `AgentDeps`. Report the measured line count and the list of touched files. The founder confirms K3-1 and K3-7 on that report.

### Task 1: The type store and the erased description

**Files:**
- Create: migration `<UTC time>_cell_type.sql` with its checksum; `crates/core/src/cell.rs` (types and public functions), `crates/core/src/cell/sqlite.rs`
- Modify: `crates/core/src/entity/mod.rs` (`EntityDef::from_data`), `crates/core/src/definition.rs` (keywords `x-index`, `x-unique`, `x-intake`, `x-personal`), `crates/core/src/module.rs` (reserve module id `cell`, table `cell_type`, prefix `cell_`), `crates/core/src/reserved.rs`
- Test: `crates/core/tests/cell_type.rs`

**Produces:**
- `pub struct RecordType { name, label, label_plural, title_field, schema: Value, retention_days: Option<u32>, version: u32, archived: bool }`
- `EntityDef::from_data(rt: &RecordType) -> Result<EntityDef, FieldErrors>`: checks the name, the closed schema, the keywords, the limits, that `x-ref` targets exist, and the personal-data rule. Its `canonical` is the identity and its hooks do nothing.
- `ensure_table` plus the expression and unique indexes for marked fields.

**Tests:** a stored type gives a table with the kernel's columns; a bad keyword, an open schema, a personal field with no retention, and a name outside `cell_` are refused with field errors.

### Task 2: The command layer

**Files:**
- Modify: `crates/core/src/command.rs` (the second layer; lookups check the fixed map first), `crates/core/src/module.rs` (retained entities and intake permissions include run-time types), `crates/core/src/site/action.rs` (the intake list can replace a `cell_` type's entry), `crates/engine/src/runner.rs` (read permissions and autonomy at call time for names with the `cell_` prefix)
- Test: `crates/core/tests/cell_commands.rs`; `crates/server/tests/kernel_invariants.rs` gains a case that makes a type at run time and runs the same per-command checks on its commands; `crates/server/tests/h0_safety.rs` gains "an agent is refused every write of a run-time type" and "a visitor reaches only its intake"

**Produces:** `Commands::swap_dynamic(Vec<Box<dyn ErasedCommand>>)`, called at boot after the stored types load and after each `cell_type.save`.

**Done when:** a type saved in a test has working `create`, `update`, `delete`, `read`, `find` and `intake`, with dry runs for the three writes.

### Task 3: The commands that change a type

**Files:**
- Modify: `crates/core/src/cell.rs` (`cell_type.save`, `cell_type.archive`, `cell_type.list`; permission `cell_type:write`, `Ask` for an agent, with a dry run that returns the old and the new description), `crates/core/src/document.rs` (kind `cell_type`, so a type has history and revert)
- Test: `crates/core/tests/cell_type_commands.rs`

**Rules in `save`:** adding an optional field is accepted; a rename is `{from, to}` and keeps `from` as an alias that reads and writes still accept; removing a field, changing a field's JSON type or adding a required field is refused in this stage with a message that names the field (Task 6 lifts it).

**Done when:** the assistant's `cell_type.save` arrives as a proposal with a readable preview; approving it makes the type usable at once.

### Task 4: The dashboard and the public form

**Files:**
- Modify: `crates/server/src/api/modules.rs` (run-time types listed under a `cell` entry, filtered by `cell_<name>:read`), `crates/server/src/api/entities.rs` (lookup includes run-time types)
- Create: `web/dashboard/src/routes/types/` (list of types; a field editor: name, label, kind, required, reference, intake, index, order; a live preview of the form through `SchemaForm`)
- Modify: `web/dashboard/src/routes/e/menu.ts` (a section «پرونده‌های من»)
- Test: dashboard browser tests for making a type and adding a row; a public form posting to a run-time type's intake

**Done when:** the spec's test passes on a demo site: a type "contract" with four fields and a reference to a contact has a form, a list, a menu entry, an intake form on a page and an agent read.

### Task 5: The expression language

**Files:**
- Create: `crates/expr/` (parser, evaluator, step limit; no dependency on the kernel), `crates/expr/vectors.json`, `web/dashboard/src/lib/expr.ts`
- Modify: `crates/core/src/definition.rs` (keywords `x-compute`, `x-check`; `x-show-when` also accepts an expression string), the validation step in `EntityDef::validate`
- Test: both evaluators against `vectors.json`; property tests for the step limit

**Language:** field paths, literals, `== != < <= > >=`, `+ - * /`, `and or not`, `in`, and a fixed list of functions (`len`, `lower`, `contains`, `today`, `days_between`, `coalesce`). No loops, no assignment, no calls out. A fixed step limit; over it the save is refused.

**Done when:** a computed total and a rule "end date is after start date" work in the form and are enforced by the server.

### Task 6: Versions and migration steps

**Files:** `crates/core/src/cell.rs` (a type version with steps: `rename`, `set_default`, `drop`, `cast`), a run-once job that applies the steps in batches, a dry run that reports how many rows each step touches and which rows would fail.

**Done when:** a field is removed and another changes type on a type with rows; a failing row stops the change before any row is written, and the old version stays in force.

### Task 7: Record and limit

- ADR 0809 moves from Proposed to Accepted with what was built.
- `KERNEL.md`: the row for run-time record types, with its consumers.
- `docs/guides/`: "adding a record type", for an owner and for a pack author.
- Packs: a pack may carry run-time types (`types/` in the layout of K1's plan).
- Full test runs of the kernel and the server; the line-budget test.

## What this plan leaves out

Scope per record (the roles spec owns it). Views made at run time. Moving a type from `cell` into a module. Relations beyond one reference per field. Search across types. A second storage engine.
