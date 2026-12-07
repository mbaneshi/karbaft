# 0022 — Module-qualified identifiers · one-way

**Decision (approved 2026-12-07, FD-2).** Entity types and operations are named `<module>.<type>` and `<module>.<type>.<action>` (`leads.lead`, `leads.lead.create`). Short unqualified names stay as aliases while they are unambiguous; a collision is a boot error naming both modules.
**Timing.** H1, **before** `/v1` is frozen.
**Why.** Today a duplicate entity type is a boot error and two modules cannot both define `item`. The rename is small with two modules and grows with every module after.
**Contract.** Aliases follow the compatibility table (add, migrate callers, remove over one major version). Snapshot test F6 guards the names.
