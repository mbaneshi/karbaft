# Architecture decision records

> **Name:** ADRs 0001–0023 predate FD-33 (2026-12-10), which renamed the engine `ground` → `karb`. They keep the old name as written.
>
> **Statuses checked against the code on 2026-12-14.** "Amended" points at the founder decision (FD) that changed a record; the FDs live in `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`.

One page per decision. **one-way** = it lives in stored data or the public API contract and can't be undone cheaply; lock it before it's needed. **two-way** = reversible behind an interface; decide late on purpose.

| # | Decision | Kind | Status |
|---|---|---|---|
| [0001](0001-ids-uuidv7.md) | UUIDv7 for every record id | one-way | accepted, in M1 |
| [0002](0002-time.md) | UTC instants, ISO dates, Jalali only on screen, per-site timezone | one-way | accepted |
| [0003](0003-money.md) | Money = integer rial (i64) + currency code; toman only on screen | one-way | accepted; partly built (wallet, plans, payments, shop prices in rial). Known gaps: no currency column yet (IRR is implicit), and the CRM stores `estimated_value_toman` against this record |
| [0004](0004-persian-text.md) | Persian text: fix ي/ك on save, keep digits/ZWNJ, separate search key | one-way | accepted |
| [0005](0005-event-log.md) | One append-only, hash-chained event log (before/after, actor, command) | one-way | accepted |
| [0006](0006-commands.md) | Every action is a typed Command through Policy; agents are actors with autonomy levels | one-way | accepted, in M1 |
| [0007](0007-api-contract.md) | `/v1` API, problem+json with stable codes; the dashboard uses only this API | one-way | accepted, in M1 |
| [0008](0008-sql-behind-traits.md) | SQLite via sqlx; one generic store in the kernel, a repository trait only with a second backend (amended) | two-way | accepted, amended; modules now run their own SQL through `sdk::Db`/`Tx` (#165, ADR 0026), which this record does not yet describe |
| [0009](0009-modules-extend-kernel.md) | Modules extend the kernel, never modify it (ten rules) | one-way | accepted, amended (no hard module dependencies; namespaced extensions); modules own their tables (crm, knowledge, fleet, shop) |
| [0010](0010-custom-fields.md) | Module types = real tables; user custom fields = JSON column + generated columns | one-way | accepted, not built |
| [0011](0011-immutable-documents.md) | Posted documents are immutable; reversal only; gapless numbering | one-way | accepted, not built |
| [0012](0012-migrations-and-versions.md) | Forward-only additive migrations, offline upgrades, module semver | one-way | accepted |
| [0013](0013-license-and-cla.md) | AGPL kernel, Apache SDK/themes, contributors sign a CLA | one-way | accepted |
| [0014](0014-identity.md) | Users are per instance; cross-business identity later via SSO | two-way | accepted |
| [0015](0015-sync.md) | Server is authoritative; HLC/CRDT deferred | two-way | accepted |
| [0016](0016-agent-operator.md) | The agent is a primary operator: changesets, business brain, skills, MCP | one-way (the path) | direction; changesets and the business brain built (Phase S2, #11); engine approvals are a second path (ADR 0025); MCP server and skills not built |
| [0017](0017-export.md) | Every site is fully exportable; backup is a consistent encrypted off-host copy (amended) | one-way | accepted, amended |
| [0018](0018-own-infra-cost.md) | The owner's infra cost is solved by server migration outside ground; own sites join ground as proof consumers when their modules fit; all own sites move one at a time (FD-17); server roles | two-way | accepted, amended (FD-17, FD-17a); server roles superseded by FD-38 (arvan-box hosts customer sites; the dedicated server hosts karbaft.ir) |
| [0019](0019-platform-services-and-provider-accounts.md) | Platform services (data, SMS, AI, payments, Bale, social) built on ground; provider accounts ours by default, bring-your-own optional; metered and capped | two-way | accepted, amended (FD-30, FD-31); partly built (wallet metering, payments, SMS, AI usage, the shared Bale hub); the Connections page and a central gateway are not built |
| [0020](0020-deployment-model.md) | One process and one SQLite per business; systemd template units with limits behind a generated Caddyfile | two-way | accepted, built as `deploy/karb-ctl` (H0-13) with Traefik routes; Caddyfile generation and a `move` verb are not built (moves follow a manual runbook, FD-35); host agent per FD-38 |
| [0021](0021-design-system.md) | One token structure, separate theme manifests; headless primitives after an RTL check | two-way | accepted, amended (FD-18, FD-25, FD-27, FD-28); R1 tokens and R2 blocks built; R3 composer open (#95) |
| [0022](0022-module-qualified-identifiers.md) | Module-qualified entity and operation names, short aliases while unambiguous | one-way | accepted, not built; modules use prefixed global names meanwhile (`crm_business`, `shop_category`) |
| [0023](0023-integration-taxonomy.md) | Five kinds of external integration (capability, channel, source, display, userland), each with one home; vendor registry in `docs/roadmap/integrations.csv` | two-way | accepted (FD-19) |
| [0024](0024-architecture-guardrails.md) | Fitness ratchets F20–F22, a generated system map, the one-way-door list, *organization* defined | two-way | accepted, incl. F23 (founder-applied `core-change` label) |
| [0025](0025-engine-approvals-approver-executes.md) | Engine approvals: the approver executes; kernel autonomy is a floor under the engine's risk tiers | one-way (the path) | accepted, built in #227 |
| [0026](0026-module-public-pages.md) | A module serves its own public pages: read-only loaders, its templates, sitemap entries, visitor intake; boot-checked, pinned in `h0_safety` | two-way | accepted; shop built, booking next |
| [0027](0027-app-mounts.md) | A module can mount a built browser app, served to signed-in end users | two-way | accepted, being built |
| [0028](0028-language-layer.md) | Text is saved by its language: closed list `fa`/`ar`/`en`, a `languages` setting, a record keeps its language; ADR 0004's rule applies to Persian only | one-way | accepted; slice 1 (the save rule) built, translations and public URLs next |
| [0029](0029-foreign-lane.md) | The foreign lane: a host abroad runs KarBaft sites for clients outside Iran; every site is in the `iran` or the `foreign` lane; foreign-lane providers and consent-gated page tags are per client; data is never shared across lanes | two-way | accepted 2026-12-18; nothing built yet (RFC `2026-12-17-foreign-lane-on-ger-rfc.md`, slice S1 next) |
| [0030](0030-journeys-module.md) | Journeys: a pure roadmap builder over catalogue items, nothing dropped, only marked; licences as the first source (one recorded module edge); two public pages, answers in the address | two-way | accepted; builder and pages built, dev features only |
| [0031](0031-jobs.md) | Jobs: a schedule plus a command, declared in code; one state row per job; runs as the system with its declared permissions and the cause `job:<name>`; one dispatcher runs due jobs one after another | two-way | accepted; recurring jobs built (appointments, crm); run-once, retries and a dashboard screen not built (#656) |
| [0032](0032-definition-vocabulary.md) | Definition: one closed table of `x-` keywords checked at boot; blocks and records described by one `Definition` with a version; translatable block text is the keyword `x-translatable` | two-way | accepted with the UI primitives program (#670); stage 1 built, needs the `core-change` label |
| [0033](0033-node.md) | Node: one envelope for anything visible, walked one way; a page stays stored as sections holding blocks, a section has an id (own or derived), limits checked; the header and footer slots are nodes | two-way | accepted with the UI primitives program (#670); stage 2a built, needs the `core-change` label |
| [0034](0034-change.md) | Change: one list of operations on a page (add, remove, move, set, style, variant), applied in order and checked once on the server; `page.change` for the editor and the assistant; `set_block` and `add_block` aliases for one release | two-way | accepted with the UI primitives program (#670); stage 2b built, needs the `core-change` label |
| [0035](0035-scale.md) | Scale: the design values a site is drawn with are named steps held as data (`design/tokens/site-scales.json`, `looks.json`); the theme enums are presets over them; a look is values plus a motif; screens, widths and the heading size are template values | two-way | accepted with the UI primitives program (#670); stage 3a built, needs the `core-change` label |
| [0036](0036-binding.md) | Binding: a public page block reads business data only through a named public source declared in code, over a record without personal data, with declared fields, filters and a maximum; the kernel projects and limits every read; `bind` on a block replaces its default, checked at save; no visitor value reaches a source | two-way | accepted with the UI primitives program (#670); stage 4a built, needs the `core-change` label |
