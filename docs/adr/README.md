# Architecture decision records

> **Name:** these records predate FD-33 (2026-12-10), which renamed the engine `ground` → `karb`. They keep the old name as written.

One page per decision. **one-way** = it lives in stored data or the public API contract and can't be undone cheaply; lock it before it's needed. **two-way** = reversible behind an interface; decide late on purpose.

| # | Decision | Kind | Status |
|---|---|---|---|
| [0001](0001-ids-uuidv7.md) | UUIDv7 for every record id | one-way | accepted, in M1 |
| [0002](0002-time.md) | UTC instants, ISO dates, Jalali only on screen, per-site timezone | one-way | accepted |
| [0003](0003-money.md) | Money = integer rial (i64) + currency code; toman only on screen | one-way | accepted, no code yet |
| [0004](0004-persian-text.md) | Persian text: fix ي/ك on save, keep digits/ZWNJ, separate search key | one-way | accepted |
| [0005](0005-event-log.md) | One append-only, hash-chained event log (before/after, actor, command) | one-way | accepted |
| [0006](0006-commands.md) | Every action is a typed Command through Policy; agents are actors with autonomy levels | one-way | accepted, in M1 |
| [0007](0007-api-contract.md) | `/v1` API, problem+json with stable codes; the dashboard uses only this API | one-way | accepted, in M1 |
| [0008](0008-sql-behind-traits.md) | SQLite via sqlx; one generic store in the kernel, a repository trait only with a second backend (amended) | two-way | accepted, amended |
| [0009](0009-modules-extend-kernel.md) | Modules extend the kernel, never modify it (ten rules) | one-way | accepted, amended (no hard module dependencies; namespaced extensions); tables arrive with first business module |
| [0010](0010-custom-fields.md) | Module types = real tables; user custom fields = JSON column + generated columns | one-way | accepted, not built |
| [0011](0011-immutable-documents.md) | Posted documents are immutable; reversal only; gapless numbering | one-way | accepted, not built |
| [0012](0012-migrations-and-versions.md) | Forward-only additive migrations, offline upgrades, module semver | one-way | accepted |
| [0013](0013-license-and-cla.md) | AGPL kernel, Apache SDK/themes, contributors sign a CLA | one-way | accepted |
| [0014](0014-identity.md) | Users are per instance; cross-business identity later via SSO | two-way | accepted |
| [0015](0015-sync.md) | Server is authoritative; HLC/CRDT deferred | two-way | accepted |
| [0016](0016-agent-operator.md) | The agent is a primary operator: changesets, business brain, skills, MCP | one-way (the path) | direction; built in wave 1 |
| [0017](0017-export.md) | Every site is fully exportable; backup is a consistent encrypted off-host copy (amended) | one-way | accepted, amended |
| [0018](0018-own-infra-cost.md) | The owner's infra cost is solved by server migration outside ground; own sites join ground as proof consumers when their modules fit; all own sites move one at a time (FD-17); server roles | two-way | accepted, amended |
| [0019](0019-platform-services-and-provider-accounts.md) | Platform services (data, SMS, AI, payments, Bale, social) built on ground; provider accounts ours by default, bring-your-own optional; metered and capped | two-way | accepted, not built |
| [0020](0020-deployment-model.md) | One process and one SQLite per business; systemd template units with limits behind a generated Caddyfile | two-way | accepted, not built (H0-13) |
| [0021](0021-design-system.md) | One token structure, separate theme manifests; headless primitives after an RTL check | two-way | accepted; built after H0-4 (FD-18) |
| [0022](0022-module-qualified-identifiers.md) | Module-qualified entity and operation names, short aliases while unambiguous | one-way | accepted, H1 |
| [0023](0023-integration-taxonomy.md) | Five kinds of external integration (capability, channel, source, display, userland), each with one home; vendor registry in `docs/roadmap/integrations.csv` | two-way | accepted (FD-19) |
| [0024](0024-architecture-guardrails.md) | Fitness ratchets F20–F22, a generated system map, the one-way-door list, *organization* defined | two-way | accepted, incl. F23 (founder-applied `core-change` label) |
| [0025](0025-engine-approvals-approver-executes.md) | Engine approvals: the approver executes; kernel autonomy is a floor under the engine's risk tiers | one-way (the path) | accepted, built in #227 |
| [0026](0026-module-public-pages.md) | A module serves its own public pages: read-only loaders, its templates, sitemap entries, visitor intake; boot-checked, pinned in `h0_safety` | two-way | accepted; shop built, booking next |
