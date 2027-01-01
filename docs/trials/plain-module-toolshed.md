# Trial: one plain module through the SDK alone

A branch that is never joined. Base: train/12 `56cb5f732`. The module is `crates/modules/toolshed`
(tools lent to neighbours): three records (tool, loan, visitor's request), `loan.give_back`, a
reminder that only writes in the log, one named read with a screen, a visitor's form. Made-up data;
nothing is sent.

## 1. Doors missed, and the way round

| # | Wanted | Where | Done instead |
|---|---|---|---|
| 1 | One dashboard page shipped by the module, from a document | pages live in `web/dashboard/src/lib/screens/*.json`, `screens/index.ts` and a route; `ModuleBuilder` has no door for one | nothing: the dashboard has the generic list of each record, and the read with `screen` is served at `/v1/reads/toolshed.out` with no page |
| 2 | Cancel the reminder inside the command's own write | `Tx` has no `cancel_key` (`RecordHook` has one) | `sdk::cancel_key(tx.conn(), ..)`; a guard then counts the connection taken |
| 3 | Keep only finished loans past a year | `Entity::RETENTION_WHERE` takes SQL; the guide's own example uses `json_extract`, which a guard counts as SQLite-only SQL | left out: every loan is swept after a year, open ones too |
| 4 | A role of the module's own (a keeper of the shed) | the ready roles are a fixed three (`core/ready_roles.rs`) | two of them, secretary and writer, each given part of the rights |
| 5 | A test that the reminder is scheduled and runs | `testkit` gives no way to run what is due at a later time | ran `loan.remind` by hand; that the job is queued is not tested |
| 6 | An optional phone | `x-type = phone` refuses an empty string | `Option<String>` |
| 7 | A form page with nothing to read | `PublicPage.load` is required | a loader that returns `{}` |

## 2. Lines outside the module's own folder

Touched (the one place allowed): `crates/modules/all/Cargo.toml` and `src/lib.rs`, and `Cargo.lock`.

The guide says those two lines are the only edits outside. They are not: the module builds and
its own tests pass, but 12 test targets fail until these are written. None was written here.

| Wants a line | Guard that says so |
|---|---|
| `crates/server/tests/kernel_invariants.rs`: sample data for each type, a fixture for each command | `kernel_invariants` |
| `crates/server/tests/names.txt` | `command_list` |
| `web/dashboard/src/lib/messages/en/server-names.json` | `english_names` |
| `crates/server/tests/h0_safety.rs`: `PUBLIC_ROWS`, `REVIEWED_PUBLIC_PAGES` | `h0_safety` |
| `docs/architecture/TABLES.md` | `h0_safety` |
| `docs/architecture/SYSTEM_MAP.md` | `system_map` |
| `crates/server`, `home::RECORD_TYPES` or `WITHHELD_TYPES` | `home_export` |
| the ready-roles list, and the tests of what a secretary, a writer and a colleague hold | `ready_roles`, `roles`, `staff` |
| the showcase pack (rows for every business module) | `pack_demo` |
| the block catalogue's golden file | `catalogue_snapshots` |
| `crates/core/tests/debt_guard.rs`: `NAMED_READS` | `debt_guard` |

## Corrections, 1 January

- The module is **not** in `karb` as built from this branch: it is optional in `modules/all`, and
  the server takes each module through its own feature in `crates/server/Cargo.toml`. A full test
  run had it only because testing `karb-modules` with the server switched it on. No guard says so.
- `roles` and `staff` want `ready_roles.txt` only; `roles` also holds a copy of it for the
  dashboard, `web/dashboard/src/lib/roles.json`, which the first table missed.
- `catalogue.json` changes because of the public form: `tool_request.intake` joins the actions a
  page block may use.

## 3. What took longest to understand

- Which of `sdk::at`, `RecordHook::at`, `Tx` and `conn()` is the way to schedule and to cancel.
- `Records` reads with `find(type, &Find::all())`; the guide shows `db.list`, not this.
- What "a dashboard page from a document" can mean for a module: the answer is that it cannot yet.
- The guards: they are found by running the whole suite, not named in the guide.

## 4. Which guard stopped me

- Rightly: the review of a new public page, a table with no line, a record type with no decision on
  export or on what a visitor sees, a command with no fixture. Each asks a question a maker should answer.
- Rightly, but the maker cannot answer from their own folder: names in English, the names list,
  the roles a module's manifest hands out, sample data for the invariants. These could be read from
  the module itself.
- Doubtful: "modules no build can leave out" (answered inside `modules/all`: a feature); the
  connection count, when the SDK has no other way to cancel a job (door 2); the SQLite-only count,
  when the guide's own example is the SQL it counts (door 3).
- Not looked into: why the block catalogue's golden file changes for a module with no block.

## 5. Lines written

| Kind | Lines |
|---|---|
| records and module declaration (`lib.rs`) | 141 |
| commands (`give_back.rs`) | 85 |
| named read (`reads.rs`) | 37 |
| public template | 15 |
| tests | 42 |
| manifest and Cargo | 37 |
