# 0009 — Modules extend the kernel, never modify it · one-way

The kernel holds only shared entities; events connect modules. A module switched on late can rebuild the past from the event log.

1. Kernel tables are shared entities only; each module prefixes its own tables (`crm_`, `store_`…).
2. Extension tables, not ALTER: `store_item_ext(item_id PK → item)`.
3. Depend on capabilities (`payment`), not on modules (`zibal`).
4. Ledgers, not balances: money, stock and points are append-only movements; balances are derived.
5. Modules don't write the books. They emit financial events, and the finance module's posting rules turn them into entries, replayable from day one.
6. Documents snapshot price, tax rate, name and address at issue time.
7. Tax = rules as data (rate, start date, scope). Moadian export is a connector.
8. Generic modules attach via RecRef `(entity_type, entity_id)`, registered in a registry.
9. Reports are metric definitions over events, not module tables.
10. Disabling a module hides, never deletes; migrations are additive.

**Module manifest** (`module.toml`; not the same as a *site* manifest, which seeds data): id, version, kernel range, required and provided capabilities, tables, emitted and handled events, commands, UI routes and blocks, permissions. Archetype presets (A1–A7) become module bundles.
**Timing.** The rules are locked now. Party, Item, Document+Lines and RecRef tables enter the kernel with the first business module (KERNEL.md, rule of three). That milestone's exit test: enabling a `review` module and commenting on an Item changes **no kernel file**. If a second module forces a kernel table change, fix the kernel before a third module.
**Warning.** Don't build full double-entry accounting early: receipts, payments and invoices first. Rule 5 lets the ledger be built later with no data lost. The Iranian chart of accounts is template data, not code.

**Amendment (baseline v1, approved 2026-12-07, FD-1).** (a) Modules never declare hard dependencies on other modules; they may handle another module's events optionally. (b) Cross-module mutations go only through the owning module's published operations. (c) Extension = namespaced fields in the extender's own extension table plus append-only UI contributions; no module overrides another's fields, views or operations. Removing an owner with live extenders is refused. (d) The manifest's `kernel` range is replaced by an `sdk` range, checked at boot. (e) Mechanisms (c) wait for a second real consumer. (f) Entity type and operation identifiers are module-qualified ([ADR 0022](0022-module-qualified-identifiers.md)).
