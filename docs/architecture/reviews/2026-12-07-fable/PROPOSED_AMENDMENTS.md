# Proposed amendments to the Architecture Baseline v1.0 candidate

All items are **proposed decisions** unless marked otherwise; none is approved. Exact text is given so the maintainer can apply it in the baseline consolidation PR after founder approval. Target: `../../ARCHITECTURE_BASELINE.md` and `../../../adr/`. Rationale and evidence: [`PASS_B.md`](PASS_B.md) §C–§F, [`COMPARISON_MATRIX.md`](COMPARISON_MATRIX.md).

## 1. Header

Add: "Verified against commit `1ef5c169`. Items tagged [I] that landed later (deploy gate, PR #14) are [T] at that commit."

**Reason (verified fact):** `deploy/deploy.sh` at the reviewed commit contains no gate.

## 2. §2 Invariants — add

> **K14** Entity type and operation identifiers are module-qualified (`<module>.<type>`, `<module>.<type>.<action>`); unqualified aliases resolve only while unambiguous. [T] H1
> **K15** Mutating `/v1` requests carrying a session cookie are accepted only from a same-site origin (`Origin` or `Sec-Fetch-Site`). [T] **H0-11**
> **K16** The `System` actor may run only an allow-listed command set. [T] H1

**Reason:** duplicate types are a boot error (verified fact, `module.rs`); a cross-origin JSON POST with a valid cookie is processed today (verified fact, experiment); `System` bypasses autonomy (verified fact, `command.rs`).

## 3. §7 Core and SDK boundary — add

> **[T] H1:** the built-in `site` module migrates to `crates/modules/site` through the logical SDK boundary in five steps: (1) public reads through `EntityStore` or the generated read operation; (2) module-contributed public routes (`pattern → read operation → template`, templates embedded in the module crate with the existing override directory); (3) module-contributed block types, `faq` contributing an FAQ block; (4) commands declare how they apply to a draft document (`simulatable`), replacing `SIMULATED_COMMANDS`; (5) crate move, with `theme` as the first module-owned settings group. `site` is the SDK's reference implementation; `faq` remains the minimal example. Exit tests per step are in [`IMPLEMENTATION_HANDOFF.md`](IMPLEMENTATION_HANDOFF.md).

**Reason (verified fact):** `crates/server/src/public.rs` reads `site_page`/`site_post` by SQL; `crates/core/src/agent/turn.rs` hard-codes four page commands as simulatable; `crates/core/src/module.rs` rejects module settings groups.

## 4. §9 Module and configuration lifecycle — add

"Modules may contribute public routes and block types. Contributions are append-only and rendered in module order, then declared priority (FINAL_REVIEW A10)."

## 5. §11 Engineering and operational standards

Replace the backup paragraph's "Today [I]" sentence with: "A backup command, an off-host encrypted copy inside Iran and an automated restore test are **H0-6**. `VACUUM INTO` was verified to produce a consistent copy that passes `integrity_check` and `audit verify` while eight writers run (13 ms on a 3 MB database; independent review 2026-12-07)."

Add:

> **Operating model [T] H0-13.** One process and one SQLite database per business instance. Several instances per Iranian VPS run as systemd template units (`ground@<instance>.service`) with `DynamicUser`, `StateDirectory`, `MemoryMax`, `MemoryHigh`, `CPUQuota` and `TasksMax`. Binaries are immutable per tag at `/usr/local/bin/ground-<tag>` with a per-instance symlink. Caddy terminates TLS from a Caddyfile generated from an inventory file (`deploy/instances.toml`: id, hostnames, port, tag, backup target). One script provides `provision`, `upgrade` (backup → switch symlink → restart → `/readyz` → rollback on failure), `backup`, `restore`, `move` and `remove` (export, then purge with an event). The container image remains the alternative for customer-owned hosts. Inventory-driven rolling upgrades, `/metrics` and on-demand TLS with an `ask` endpoint are **H1–H2** fleet tooling. The control plane as a `ground` instance and the host agent (platform spec §8) are **[D]** until self-service onboarding is required.
> **Capacity [T].** No per-host ceiling is stated without the measurement protocol in Pass B §E.6 (traffic model per instance class, N = 10/20/40/80, one abusive neighbour, p95 and OOM criteria, 30 % headroom). Initial ceiling: 40 instances per 4-core/8 GB VPS. Measured at the reviewed commit on a release build: 17.5 MB idle RSS per instance, 367 MB for 20 warm instances, ~850 writes/s per instance at 32 clients with p99 ≈ 150 ms, reads on one instance fall ~45 % while a neighbour writes at 32 clients on four shared cores.

Add to **Release [T] H1**: "deploy by tag moves to **H0-14**: `deploy.sh` refuses dirty or untagged trees for production."

## 6. §13 Stress-test status — add

"Pass B measurements (§0.5) convert 'concurrent writers' from 'supported by design, unverified' to measured for the entity store; the reservation scenario still needs its own acceptance test with the inventory module."

## 7. §14 Roadmaps — H0 row, add

"H0-10 password change and session revocation (`user.set_password`, revoke sessions, CLI reset); H0-11 same-site origin check; H0-12 `/readyz` (DB writable, migrations current, outbox lag and failed count, last verify); H0-13 instance lifecycle scripts, inventory file, generated Caddyfile, unit limits; H0-14 deploy by tag; H0-15 first migration fixture database captured at the first customer's release; H0-16 `RESERVED_TABLES` completed (`outbox`, `notify_link_codes`) and `key_file` removed or implemented. K5 (proposer ∩ approver) moves to H1 with atomic changesets."

## 8. §15 Deferred — add

"control plane as a `ground` instance; host agent; self-service demos and SMS-code sign-up; Connections page, metering and billing until the first customer uses our provider accounts; on-demand TLS with `ask`; Workspace shell until the editor needs it; data-visualisation primitives until the lead funnel."

## 9. New §20 Design system [T]

> **Rangnameh (رنگ‌نامهٔ کاربافت).** One token source in the Design Tokens Community Group format (2025.10): primitive tokens (the six palettes Orosi, Ronas, Zaferan, Khesht, Hirkan, Tazhib as OKLCH ramps, neutrals, type, space, radius, elevation, motion, breakpoints), semantic tokens (surface, text, accent, state, focus, border, motion, radius), component tokens, and a separate decorative layer (gradients, materials, geometry) that is never used for text, controls or state. Compiled to CSS custom properties, a TypeScript module and a Rust module for minijinja filters. **Theme manifests** map semantic tokens per mode (light, dark) and are versioned like packs; Karbaft's own manifest dresses the marketing site and dashboard, each customer's manifest dresses its public site; `ThemeTokens` becomes a projection of the active manifest. **Primitives**: a headless, accessible Svelte 5 library styled by tokens for dialogs, menus, popovers, tabs, comboboxes and date pickers, adopted after an RTL keyboard and Persian-calendar check; native-element primitives built in-house. **Shells** (`Simple` mobile, `Admin`, `Workspace`) own layout; logical properties only. **Gates**: WCAG AA contrast script over every semantic pair in both modes, axe-core and Playwright screenshots on a component lab, Lighthouse budget on the public home page. Supersedes `REVIEW_ROUND_2.md` §G "do not unify admin and public design tokens".

## 10. §16 Comparative research status — amend

"The 2026-12-07 independent review consulted search-result text for Odoo (database per tenant, `dbfilter`), Frappe (DocType metadata in the database), Drupal (configuration export/import), VS Code (contribution points), the Design Tokens format 2025.10, SQLite backup methods, systemd resource control and Caddy on-demand TLS. Primary pages were unreachable from that session; these remain secondary evidence. No baseline decision depends on them."

## 11. §17 Proposed ADR amendments — add

> **ADR 0017 (append).** Backup is a transactionally consistent copy (`VACUUM INTO` or the SQLite backup API), encrypted and copied off the server inside Iran, with an automated restore test. Copying a live WAL-mode data directory is not a backup. `export manifest` is replaced by `ground export` (configuration first, then data and assets), planned for H1.
> **New ADR 0020 — Deployment model.** Text of §5 above (operating model and capacity).
> **New ADR 0021 — Design system (Rangnameh).** Text of §9 above.
> **New ADR 0022 — Module-qualified identifiers.** Text of K14, with the alias rule and the migration plan (aliases kept for one major).

ADR 0008 and ADR 0009 amendments as already proposed in the baseline §17: **agree**.

## 12. §19 Corrections — add

"Brand: Karbaft (کاربافت, `karbaft.ir`) replaces Houshkar in `docs/superpowers/specs/2026-12-06-platform-design.md`, ADR 0018, ADR 0019 and `.claude/CLAUDE.md`; Ground remains the engine name. Phase S items 4–7 are recorded as moved to Phase W under the spec's timebox rule. `KERNEL.md` Admitted/Proposed tables are populated from the candidates with two consumers (AUDIT §11). `docs/PRIMITIVES.md` statuses are refreshed. The wave-0 spec is marked historical."

## 13. Not proposed

No change to: the seven primitives, the composition grammar R1–R7, the four model levels, the static-metamodel rule, the H0 privacy design (allowlisted payloads, no chain rewrite, erasure command, `secure_delete`), the reject list, the two-consumers rule, Caddy, SQLite, compile-time modules.
