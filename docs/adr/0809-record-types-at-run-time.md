# 0809 — Record types at run time: a stored description creates the table, the commands and the forms, under the reserved name `cell` · one-way

**Status.** Proposed 2026-12-22 with the cell design (`docs/superpowers/specs/2026-12-22-cell-design.md`, #807); waits for the founder's answer C7 there. Nothing is built. Issue #809.

**Context.** A record type today is a Rust struct that implements `Entity`; the registry builds its table (`id`, `data` as JSON, `version`, `search_key`, stamps), its commands and its schema at boot. ADR 0010 accepted fields added at run time in a JSON column, with a generated column and an index for the ones queried often, and no entity-attribute-value tables; it is not built. ADR 0032 made a record's description a Definition with a version. ADR 0022 made identifiers module-qualified. FD-58 made every name that reaches stored data valid for ever. Read projection (ADR 0050) and intake already generate commands from marks on fields. A new kind of business therefore needs a new binary for each new type, which a person or the assistant cannot make.

**Decision.**

1. **A run-time type is a Definition of kind record, stored as data.** It is a Document, so it has history, revert and keep (ADR 0043).
2. **Storage is the shape compiled types use.** One table per type with the same columns. A field marked `x-index` gets an expression index on its JSON path, as reference fields have today. No entity-attribute-value tables (ADR 0010). `x-index`, `x-intake` and the personal-data mark are new keywords in the checked table of ADR 0032; `x-agent` and `x-ref` exist.
3. **One reserved name, `cell`.** No module may take the id `cell`, and no module's type may start with `cell_`, so a run-time type cannot collide with a compiled one. Until module-qualified names are built (ADR 0022), a run-time type's stored name and table are both `cell_<name>`, and its commands are `cell_<name>.<verb>`. When qualified names land, `cell.<name>` becomes the canonical form and `cell_<name>` stays as an alias for ever (FD-58).
4. **The generated surface is the compiled one.** `<type>.create`, `.update`, `.delete`; `.read` and `.find` from `x-agent` fields; `.intake` from `x-intake` fields; a form and a list from the `x-` keywords. For an agent a write is `Ask`. A run-time type can never be marked so that an agent writes it without a person.
5. **Personal data is a mark on the type and on the field.** A type or field that holds it is never exported to the repository (ADR 0808), is redacted before a model call, and gets a retention rule before it can be saved.
6. **Evolution.** Adding an optional field needs nothing. A rename keeps the old name as an alias. Any other change is a new Definition version carrying a list of migration steps, checked by a dry run and run as a job; a failed step leaves the old version in force.
7. **Relations.** `x-ref` keeps today's check on save and guard on delete, and gains a reverse lookup.
8. **Expressions.** One pure language with a step limit, no loops and no input or output, for computed fields, validation, `x-show-when`, view filters and workflow conditions. One evaluator, in Rust.
9. **Compiled types stay.** A module's types remain structs. A type may move from `cell` to a module later: its old name stays as an alias.

**Why.** The store, the commands and the forms are already generated from a description; only the source of the description is fixed at build time. Making it data lets a cell grow its own model while every guarantee (policy, log, proposals, redaction) stays where it is.

**Rejected.** Entity-attribute-value tables (ADR 0010 gives the reason). One shared table for all run-time types: no per-type index, and a retention sweep or an erase would have to filter by type. Letting run-time types live in any module's namespace: a later compiled type of the same name would collide.

**What is checked.** Nothing yet. The plan must bring: the kernel invariants test for every generated command, a test that an agent cannot write a run-time type without a proposal, a migration dry-run test, an alias test, and the never-exported test of ADR 0808 for personal fields.

**Back-out.** A cell with no run-time type is unchanged. Tables created for run-time types carry the `cell_` prefix, so they can be listed and exported before the feature is removed.

**What waits.** Per-record scope (the roles spec). Views made at run time. A type promoted from `cell` into a module. A second storage engine behind the storage port.
