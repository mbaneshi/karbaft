# 0012 — Migrations and versions · one-way

**Decision.** Migrations are forward-only and additive: tables and columns are added, never dropped or renamed; old fields are deprecated. Migrations are embedded in the binary, so an on-prem install upgrades **offline** by replacing one file. Every module has a semver version and a kernel compatibility range.
**Why.** Customer servers in Iran may have no international internet and no operator on hand.
