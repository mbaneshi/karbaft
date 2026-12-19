# 0022 — Module-qualified identifiers · one-way

**Decision (approved 2026-12-07, FD-2).** Entity types and operations are named `<module>.<type>` and `<module>.<type>.<action>` (`leads.lead`, `leads.lead.create`). Short unqualified names stay as aliases while they are unambiguous; a collision is a boot error naming both modules.
**Timing.** H1, **before** `/v1` is frozen.
**Why.** Today a duplicate entity type is a boot error and two modules cannot both define `item`. The rename is small with two modules and grows with every module after.
**Contract.** Aliases follow the compatibility table (add, migrate callers, remove over one major version). Snapshot test F6 guards the names.

**Amendment (2026-12-19, FD-58).** Status: amended 2026-12-19 (FD-58), proposed until merged. Replaces "Short unqualified names stay as aliases while they are unambiguous", the alias line of **Contract**, and **Timing**. Migration specification: `docs/superpowers/specs/2026-12-19-u1-stable-names-migration.md` (U1).

**Rule.**
1. **Stored names are permanent.** A name that has reached stored data is never removed and never reused for something else. Stored data means event-log rows, role rows, pack-seed rows, page content (a form's `target`), engine approvals, pending changesets, or an address given to a customer. It keeps resolving as an alias of its canonical name, with no expiry.
2. **Canonical form.**
   - An entity type is `<module>.<type>` (`leads.lead`, `appointments.booking`).
   - An operation is `<module>.<type>.<action>`. An operation that has no entity type of its own is `<module>.<noun>.<action>`.
   - A permission is `<module>.<type>:<action>`, or `<module>:<action>` for a module-wide permission.
   - The first segment is always the owning module's id, or a kernel namespace (`settings`, `changeset`, `wallet`, `outbox`, `modules`, `translation`, `plans`, `notify`, `engine`). A name whose first segment is already its module id is qualified and is not renamed (`crm.outreach.draft`, `shop.catalogue`).
3. **Aliases are declared, not inferred.** The owning module declares every alias. No bare short name resolves just because it happens to be unique, because installing an unrelated module would then break it. Aliases share one namespace with canonical names, and a duplicate is a boot error that names both owners.
4. **Reads and dispatch accept both; new writes use the canonical name.** The hash chain covers `command`, `entity_type` and `event` (`eventlog.rs`, `Canonical`), and triggers forbid UPDATE and DELETE on `event_log`. So rows already written are never rewritten. Each row hashes its own text, which means new rows in the canonical form do not break the chain. Code that looks up the log by name matches the canonical name and all of its aliases.
5. **Physical table names are storage, not contract.** A table that exists keeps its name (`crm_crm_business`). A type may pin its table, and new types derive `<module>_<type>`.
6. **API-only names** (never stored, only called) follow the compatibility table: add the new name, migrate callers, remove the old name over one major version.
7. **Snapshot F6.** A committed, append-only list of every shipped name: entity types, operations, permissions, event-log subjects and events, form targets and block types. CI fails when a listed name no longer resolves, as either a canonical name or an alias. Removing a line from the list is a reviewed ratchet edit, as with ADR 0024.

**Timing.** Before the first clinic goes live on `appointments`. Not H1.

**Consequences.** One rename, done once, with no data migration. The event log holds both forms across the upgrade boundary, and readers handle that. A legacy name stays reserved for good: a future module cannot use `booking` or `appointment.book` for anything else. The kernel grows by the alias table, so this needs a `core-change` and an F20 raise.

**Not changed by this amendment.** Module ids, URLs (`/b/…`, `/products/…`), settings group names, block type names, kernel command names, existing table names, existing event-log rows, and the pack format. No row is rewritten and no table is renamed.
