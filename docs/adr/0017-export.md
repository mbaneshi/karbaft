# 0017 — Every site is exportable · one-way

**Decision.** A site exports completely (JSON + files), and `export manifest` writes its configuration back to YAML. Backup = copying the data directory.
**Why.** The data belongs to the customer; trust and backups depend on it.

**Amendment (baseline v1, approved 2026-12-07, FD-1/FD-8).** Backup is **not** copying the data directory: a live WAL-mode directory copy can be inconsistent. Backup = `ground backup` via `VACUUM INTO` (or the SQLite backup API), encrypted, copied off the server to a destination inside Iran, with an automated restore test (H0-6). Nightly at launch, hourly once a customer with daily leads arrives; backups kept 30 days; key held off-host by the founder. Export = `ground export` (definition and configuration first, then data and assets; secrets excluded; must round-trip through `ground pack apply`), planned for H1. It replaces `export manifest`.
