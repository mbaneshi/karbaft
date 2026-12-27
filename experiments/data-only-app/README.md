# Experiment: one application described as data (not for `dev`)

Base: `dev` b812767b8. Invented data, a throwaway site. `loans.json` is the
whole application (an equipment-loan register). `run.py <karb> <work dir>`
repeats the API part.

## Answer

On `dev` as it is: **no new record type can be added without recompiling.**
With one small loader (about 120 lines, on this branch), compiled once, the
register then comes from the JSON file alone; changing the file and restarting
is enough. Worth one small step, not yet a general system.

**Free from today's Definition machinery** (seen working): the table (it is
already generic: id, one JSON column, version, search key, audit columns);
create, update, find, read commands; REST API; search; validation including
"required when returned" through JSON Schema `if`/`then`; permission names
`loan:read`/`loan:write` (the owner passed, a secretary got 403); event log
with an intact chain; agent read limited to the fields marked `x-agent` (the
borrower stayed out); dashboard menu entry, list and form with Jalali date
pickers (a record was saved through the form).

**Where code was needed, and why**

1. A definition can only be made from a Rust type: `EntityDef::of<E>`,
   `crates/core/src/entity/mod.rs:269`. Added `entity/data_def.rs`.
2. Modules are Rust values: `ModuleBuilder::entity`, `module.rs:154`. Added
   `entity_def` and a `DataApp` module in `crates/server/src/app.rs`.
3. Unknown keys are dropped by a struct round trip (`canonical`,
   `entity/mod.rs:222`); data has no struct, so the loader refuses them.
4. A role cannot be given the new permission: the ready roles are lists in
   code, `crates/server/src/colleagues.rs:18`.
5. Home export: a fixed list of types, `crates/server/src/home.rs:80`, and its
   command builds its own module list, `main.rs:1249` (as other commands do).
   So the register is in neither the export nor the commands run from a shell.
6. The list shows only the title and the last change; no column choice tried.

**Stopped at** (each needs a rule language or a change to stored data):

- "due back is not before out": JSON Schema cannot compare two fields. Such a
  record was accepted.
- Rename, below.

**Existing rows**

- Added optional field: old rows read and save as before.
- Added required field: old rows read, but cannot be saved until it is filled.
- Renamed field: the old value stays under the old name. In the dashboard the
  record **cannot be saved at all** ("فیلد ناشناخته", unknown field), with no
  way for the user to clear it. An API client that sends only the new fields
  saves, and the old value is gone without a word.

**Also seen**

- The JSON file is part of the site, but nothing keeps it: the nightly files
  archive carries only storage, engine, themes and apps (read in the docs, not
  run). Without the file the rows stay in the database and no screen shows
  them (by reading, not run).
- A data type has no retention and no erasure. A borrower's name is personal
  data, so this register is not fit for real people as it stands.

**Never definable by data**, because a mistake in a file must not be able to
grant or take: permissions and roles; money, wallet and payments; consent;
retention and erasure; what the public or a visitor may read or send; sign-in;
anything that sends a message or runs when a record changes; which fields an
assistant may read, once a field holds personal data.

**Smallest useful first step:** owner-only registers kept inside the site's
database (so backup and export carry the definition): optional fields, add
only; a rename or removal is refused at start, not applied. Before real use:
a retention and erasure choice made in code and only picked by the definition.
This overlaps ADR 0010 (added fields on existing types), which is the cheaper
half of the same step and could come first; #809 decides run-time types.

**Not checked:** delete, two types referring to each other, money or phone
fields, a large number of rows, the assistant itself, `karb contract export`
(it is built without the file). Dependencies between data and module code
(packs, pages, blocks) were not tried.

## Handover

For session 13: the answer is above; nothing here is meant for dev.
