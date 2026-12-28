# karb — Architecture Baseline v1.0

> **Status: v1.0, approved by the founder on 2026-12-07** (FD-1). Tagged `arch-baseline-v1.0` when this file merges. It is frozen: changes need a concrete requirement, implementation evidence or a new ADR.
> **Verified against commit `1ef5c169`** (review tag `arch-review-v1.0-rc.1`). Items that landed later are tagged by their state at that commit; the deploy gate (H0-0, PR #14) is therefore [T].
> This file is the **single current architecture source**. Detail lives in the files it references (`docs/architecture/*.md`, `docs/architecture/reviews/2026-12-07-fable/`, `docs/adr/*`, `KERNEL.md`, `PRINCIPLES.md`); where they disagree, this file wins.
> Founder decisions: `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md` (FD-1 to FD-16, and the later decisions listed there). Accepted corrections: `…/ERRATA.md`.
>
> **Reference for the interface engine (FD-81, 28 December 2026):** `docs/architecture/UI_ENGINE.md`, written by F and approved by the founder. Designs about pages, style, layers and motion refer to it; where this text differs, that document counts.
>
> **Changed since (2026-12-27).** The tags below are as of the verified commit unless a line says otherwise. Read these with care:
> - **K3** is narrower in the code than "every mutation": wallet, storage, payments, plans, sign-in and `karb data put` change state outside the command registry (#600).
> - **Fitness checks** F6, F7, F11 to F13 and F15 to F18 were not found as tests by the audit in #600 (its commit: `b82e30b`). An API contract snapshot exists today: `crates/server/tests/api_contract.rs`.
> - **K11 and §5 Money:** partly built; [ADR 0609](../adr/0609-money-per-site-currency.md) (2026-12-26) is the current record.
> - **§10 "one `admin` role":** colleagues with limited roles exist (`crates/core/src/staff.rs`).
> - **§9 Export:** `karb home export` writes the definition; data and assets are not built.
> - **§14** is not today's order of work: the founder decisions are.
>
> **Every statement carries one tag:**
> - **[I] implemented:** in the code at the verified commit and covered by tests;
> - **[T] accepted target:** decided, not built;
> - **[D] deferred:** revisit on the stated evidence.

---

## 1. Constitution (12 principles) [T]

1. **Simplicity:** the smallest mechanism that satisfies a demonstrated requirement.
2. **Contract-first:** every public capability has an explicit, discoverable contract.
3. **API-first:** humans, agents and external applications use the same governed interfaces. In-process callers use the operation interface, never HTTP.
4. **Composition:** applications are assembled from registered building blocks connected by name.
5. **Ownership:** every authoritative resource has exactly one owner.
6. **Separation of concerns:** data, behaviour, presentation, infrastructure and configuration have distinct homes.
7. **Governance by construction:** authorization, policy, validation and audit sit on the execution path, not beside it.
8. **Deterministic integrity:** AI proposes and orchestrates; deterministic Rust enforces invariants.
9. **Evolution:** schemas, operations, modules and configuration follow a written compatibility policy.
10. **Verifiability:** guarantees are executable tests wherever possible.
11. **Operational reliability:** failures are visible, inspectable and recoverable, never silent.
12. **Portability:** a business can take its data and configuration and leave, or move between cloud and on-premises.

They sit alongside `PRINCIPLES.md` and the `CLAUDE.md` hard constraints (Iranian providers only, no foreign runtime assets, Persian-first, one binary with two targets, licences). Those constraints remain in force unchanged.

### Three boxes and the data rule (FD-24, FD-33)

Every feature, issue and PR names the box it lives in.

| Box | What | Who uses it | Brand | Data |
|---|---|---|---|---|
| **1. Engine (`karb`)** | The open-source program | Anyone who runs it | Karbaft-branded (FD-33, 2026-12-10; it was the neutral `ground` under FD-24) | None of its own |
| **2. Control room (Karbaft operator)** | All customer sites, versions and updates, prices, manual credit, provider accounts, health across sites | Karbaft staff only | Karbaft, internal | Central; **Postgres** when built, with **row-level security** once staff or resellers need partial views |
| **3. Customer space** | Each business's public site and its dashboard. karbaft.ir is one of these | The business and its visitors | Site: the customer's brand. Dashboard: Karbaft | **Its own SQLite file**, as today (FD-6) |

**The rule:** box 2 never opens a customer's database. It talks to each site through that site's API (version, health, usage, credit). In the engine, the operator is configuration (`[operator]`), and a customer's own pack is applied by path (`karb pack apply --pack <dir>`), never built in. Spec: `docs/superpowers/specs/2026-12-08-three-boxes-dashboard-kit-design.md`, Part 0.

---

## 2. Invariants

| # | Invariant | Status | Enforced by |
|---|---|---|---|
| K1 | Every mutation and its audit event commit in one transaction | [I] stores, every registered command, user creation and password changes (**H0-7**) | F3 (`crates/server/tests/kernel_invariants.rs`) |
| K2 | The audit log is append-only and hash-chained | [I] | DB triggers, `audit verify` |
| K3 | Every mutation runs through `Commands::run` (policy, then autonomy) | [I] HTTP/CLI/agent · [T] read path | F1, F11 |
| K4 | Agents cannot write without approval unless a command opts into `Auto`; the rule lives in the engine, not in one call site | [I] in the engine (H0-1, #20): generated create/update/delete and `page.*` are `Ask`; only `*.intake` is `Auto` | F1 (`crates/server/tests/h0_safety.rs`) |
| K5 | Commands never call external providers; effects go through the outbox | [I] **H0-7**, one reviewed exception: `wallet.topup_request` calls the gateway after its intent commits | F4 (`crates/server/tests/kernel_invariants.rs`) |
| K6 | Audit payloads carry no personal values (allowlist) | [I] **H0-2/H0-3** (`Entity::AUDIT_VALUES`, `SettingsGroup::AUDIT_VALUES`, `changed` names, `cause`; test `crates/core/tests/event_privacy.rs`); physical cleanup [I] **H0-4** (`retention::sweep` daily, `<type>.erase`, `secure_delete`, WAL truncate; test `crates/core/tests/retention.rs`); backup rotation [T] **H0-6** | F2; deploy gate [T] H0-0 (PR #14) |
| K7 | A failed side effect never reverses a committed business operation; terminal failures are visible and retryable | [I] first half · [I] **H0-9**: `GET /v1/outbox/failures` (metadata only, recipient masked, error redacted), dashboard «پیام‌های ناموفق», `outbox.retry` (audited, owner only, `Never` for agents), count in `karb status`; failed text kept `outbox::RETRY_DAYS` (7) for retry | Outbox test + F19; `crates/server/tests/outbox_failures.rs` |
| K8 | Only the owning module mutates its entities; others use its operations or approved extension points | [I] trivially (no cross-module writes exist) · [T] rule | F9 |
| K9 | Configuration binds only registered names, validated at activation and re-checked at execution (R1–R7) | [I] capabilities, blocks · [T] form target, widgets | F10 |
| K10 | Kernel migrations are forward-only and additive; breaking changes follow §8 | [I] practice · [T] tests | F8, F17 |
| K11 | Money is stored as integer rials with explicit currency and unit | [T] | Type tests (first consumer) |
| K12 | Instants are stored UTC; other temporal kinds keep their own semantic type (§5) | [I] instants · [T] the rest | Shared test vectors F7 |
| K13 | Native modules are trusted code; the SDK is an engineering boundary, not a sandbox | [T] | Review + `cargo deny` |
| K14 | Entity type and operation identifiers are module-qualified (`<module>.<type>`, `<module>.<type>.<action>`); unqualified aliases resolve only while unambiguous | [T] H1 (FD-2), before `/v1` freezes | Boot check; snapshot F6 |
| K15 | Mutating `/v1` requests carrying a session cookie are accepted only from the same origin (`Origin` or `Sec-Fetch-Site`), including body-less routes | [I] **H0-11** (#20): `Sec-Fetch-Site`, else `Origin` vs `Host`; header-less clients pass. Required before hosting two customers under one parent domain (ERRATA E2) | 403 tests, including from a sibling subdomain |
| K16 | The `System` actor may run only an allow-listed command set | [T] H1 | Boot/registry test |
| K17 | A changeset's approver must hold every permission its operations need (proposer ∩ approver) | [T] H1, with atomic changesets (FD-9; numbered K5 in `REVIEW_ROUND_2.md`) | Approval test |

---

## 3. Building blocks
**Seven primitives** [I/T]: Entity, Query, Command, Event, Policy, Capability, Module. **Four model levels** [T]:
1. **metamodel:** Rust traits; static; changes only by release;
2. **application model:** trait implementations plus, later, runtime extensions;
3. **configuration:** settings, packs, bindings;
4. **instances:** rows.

The metamodel is static; extensions are runtime documents validated against it. A metamodel stored in the DB is rejected (`FINAL_REVIEW.md` A1).

## 4. Composition rules
**Grammar:** `COMPOSITION.md` §6, five binding kinds and rules R1–R7 [T]. Chaining operations happens only inside changesets or the fixed automation shape (query, then a command for each result) [T].

**Rejected for the foreseeable future:**
- a custom scripting language or DSL;
- unrestricted hooks (WordPress filters);
- unrestricted overrides (Odoo `_inherit`/XPath).

## 5. Semantic foundations
| Type | Rule | Status |
|---|---|---|
| Money | Integer **rials**, `{amount: i64, currency: "IRR"}` in API payloads, so the unit is never implicit. Display default (toman or rial) per site is decided with the first commerce consumer (FD-14) | [T] storage · [D] display default |
| Instant | UTC ISO-8601 | [I] |
| Local date | `YYYY-MM-DD` (Gregorian, no zone) | [T] |
| Local time | `HH:MM` | [T] |
| Duration | ISO-8601 duration or integer minutes | [T] |
| Recurring schedule | Weekday/time rules in the site timezone | [D] first booking consumer |
| Timezone | IANA name; site default `Asia/Tehran` | [T] |
| Calendar | Presentation only; **Jalali is the default Persian presentation** [I dashboard: `web/dashboard/src/lib/jalali.ts`]; never the storage format | [I]/[T] |
| Phone | One normalizer and one semantic type | [I] **H0-2** (`core::types::phone`, `x-type: phone`) |
| Identity | UUIDv7 internal [I]; business identifiers and external ids separate | [T] |
| Quantity, address, geometry, files | — | [D] first consumer |

## 6. Ownership and dependencies
**[T], from ADR 0009 (amended) and `ARCHITECTURE_BLUEPRINT.md` §2.4:**
- **Compile-time rules D1–D4:** modules and adapters depend on the SDK boundary only; the host is the only composition root.
- **No hard module→module dependencies.** Cross-module reactions travel as events; cross-module mutations use the owner's published operations.
- **Extensions:** namespaced fields in the extender's own table, and append-only UI contributions with no overrides. [D] until a second real consumer.
- **Removing an owner with live extenders is refused; removing an extender hides its fields** (ADR 0009 rule 10).
- **Identifiers are module-qualified** (K14, ADR 0022).

## 7. Core and SDK boundary
- **Matrix:** `ARCHITECTURE_BLUEPRINT.md` §3.1.
- **[I]:** modules use about ten core symbols.
- **[I] (built #159, #165; FD-37):** a logical `karb_core::sdk` boundary, enforced in CI by `crates/core/tests/sdk_boundary.rs`, closing three leaks: hooks receive a raw database connection, command registration needs `EntityStore`, and `leads` calls `notify::owner` directly.
- **[T] H1, after the first paying customer (FD-3):** the built-in `site` module moves to `crates/modules/site` through the SDK boundary, as the SDK's reference implementation (`faq` remains the minimal example). Five steps, each with an exit test in `reviews/2026-12-07-fable/IMPLEMENTATION_HANDOFF.md`:
  1. public reads go through `EntityStore` or the generated read operation, not SQL;
  2. module-contributed public routes (`pattern → read operation → template`), templates embedded in the module crate, with the existing override directory;
  3. module-contributed block types, with `faq` contributing an FAQ block;
  4. commands declare how they apply to a draft document (`simulatable`), replacing `SIMULATED_COMMANDS`;
  5. the crate move, with `theme` as the first module-owned settings group.
- **[D]:** a separate Apache-2.0 `karb-sdk` crate, at the first outside contribution, together with the CLA (ADR 0013).

## 8. Public API contracts and compatibility
- **[I]:** `/v1` generic entity and command surfaces, RFC-7807-style problems with stable codes, optimistic versions, cursor pagination.
- **[T] H1:**
  - module-qualified identifiers with aliases (K14) **before** `/v1` freezes;
  - one `GET /v1/describe`, permission-filtered;
  - output schemas and error codes on every operation;
  - `request_id` on every problem;
  - control plane vs data plane = a `config:*` permission namespace, not a separate URL tree.
- **Contract discipline [T]:** compatibility table `FINAL_REVIEW.md` A3 (additive = minor; renames by add, upgrade, then remove over one major; `/v1` frozen); snapshot tests F6/F17.
- **[D]:** OpenAPI generation (first external client); idempotency keys (first retrying external client).

## 9. Module and configuration lifecycle
- **Module lifecycle [I partly]:** publish (tag + conformance) → install (host includes it, migrations at boot) [I] → activate (`modules.set_enabled`) [I] → disable = hide [I] → remove = explicit data decision [T]. The module contract is generated from the Rust registrations (`ARCHITECTURE_BLUEPRINT.md` §5) [T].
- **Contributions [T]:** modules may contribute public routes and block types. Contributions are append-only and rendered in module order, then declared priority (`FINAL_REVIEW.md` A10).
- **Configuration [T]:** three things, two of them authoritative:
  1. **an immutable, versioned pack definition**, kept in the binary and referenced by version;
  2. **business overrides** (per key);
  3. **resolved configuration**: derived, validated, cached; never authoritative.

  Today packs only add what's missing [I], so customer changes are never overwritten. A three-way upgrade (original pack, customized instance, new pack) with conflict reporting via the changeset preview is [D], at pack v2. Per-key overrides replacing whole-group settings is [D], before pack v2.
- **Export [T] H1:** `karb export`, definition + configuration first, then data and assets. Secrets are excluded. Export → apply must round-trip (F18). Replaces `export manifest` (ADR 0017, amended).

## 10. Security, privacy and trust
- **[I]:**
  - sessions (`HttpOnly`, `SameSite=Lax`);
  - argon2 passwords;
  - role policy (one `admin` role with `*:*`);
  - visitor limited to intake, rate-limited;
  - redaction before AI calls;
  - secrets kept out of logs and `Debug` output;
  - hash-chained audit.
- **[T] H0** (order in §14):
  - same-origin check on mutating requests (H0-11, K15); consider `__Host-` cookies and HTTPS-only cookies;
  - agents default to `Ask` in the engine (H0-1);
  - privacy allowlist + phone type (H0-2);
  - safe event payloads + `cause` (H0-3);
  - retention sweep, `secure_delete`, WAL checkpoint, outbox body nulling, **erasure on request** (H0-4); retention: agent chats 90 days, changesets 365 days, backups 30 days (FD-11);
  - password change, session revocation, CLI reset: **[I] H0-10** (`/v1/auth/password`, `/v1/auth/sessions/revoke`, `karb user set-password`, dashboard Account page; minimum 8 characters);
  - deploy gate (H0-0, PR #14): no lead-accepting build reaches a public host before H0-3;
  - Persian privacy notice (H0-8);
  - `key_file` removed; secrets are plaintext on disk with mode 0600 and OS protection (H0-16, FD-15).
- **Trust tiers [T]:**
  - native modules **first-party only** until a second maintainer exists (FD-13);
  - declarative extensions are untrusted input, validated;
  - external clients get scoped tokens [D];
  - WASM sandbox [D] until untrusted runtime extensions are required.
- **Supply chain [T] H1:** `cargo deny` (advisories, licences, sources), `pnpm audit --prod`, vendored assets [I].

## 11. Engineering and operational standards
- **Tests [I]:** 317 cargo tests and 138 vitest; provider contract suites; CI (fmt, clippy `-D warnings`, tests, dashboard check).
- **Release [T] H0-14:** tagged immutable artifact; deploy by tag, `deploy.sh` refusing dirty or untagged trees for production; post-deploy smoke (`karb health`, one public page, `audit verify`); redeploy the previous tag on failure.
- **Backup and recovery [I/T] H0-6** (FD-8):
  - **[I] (H0-6):** `karb backup --dir` via `VACUUM INTO`, 30-day rotation, daily `karb-backup@<site>.timer` running as the site's named dynamic user (`User=karb-%i`), restore runbook in `deploy/README.md`; round-trip test `backup_restores_into_a_fresh_directory` (fresh directory → same pages, leads, users, green `audit verify`). **Still [T]:** encryption and the off-host copy (destination unresolved, FD-8).
  - `karb backup` / `karb restore` via `VACUUM INTO` (or the SQLite backup API), **encrypted, copied off the server, inside Iran**, with an automated restore test. Copying a live WAL-mode data directory is not a backup (ADR 0017, amended).
  - **Frequency:** nightly at launch (RPO 24 h); hourly once a customer with daily leads arrives. RTO target 4 h, proposed until the restore test measures it.
  - **Encryption key:** held off-host by the founder. **Off-host destination: unresolved** (FD-8); the command takes a pluggable target.
  - **Evidence [I]:** `VACUUM INTO` produced a consistent copy passing `integrity_check` and `audit verify` while eight writers ran (13 ms on a 3 MB database; independent review, 2026-12-07).
  - **Before H0-6 [I]:** the only backup was a nightly pull of staging to a developer machine.
- **Upgrades of real customer databases [T]:** forbidden without a migration fixture test (F8; first fixture at the first customer's release, H0-15) and a verified pre-upgrade backup.
- **Operating model [T] H0-13** (FD-6, ADR 0020): one process and one SQLite database per business instance. Several instances per Iranian VPS run as systemd template units (`karb@<instance>.service`) with `DynamicUser`, `StateDirectory`, `MemoryMax=96M`, `MemoryHigh=64M`, `CPUQuota=50%`, `TasksMax=64` (FD-7). Binaries are immutable per tag under `/usr/local/lib/karb/` with a per-instance symlink; the inventory is `/etc/karb/instances`. *(Updated 2026-12-14: built as `deploy/karb-ctl`; TLS is terminated by Traefik from generated routes, not a Caddyfile; there is no `move` verb, moves follow a manual runbook (FD-35).)* One script: `provision`, `upgrade` (backup → switch symlink → restart → `/readyz` → roll back on failure), `backup`, `restore`, `remove`, `status`, `smoke`, `rollback`, `deploy`, `hub-status`, `hub-upgrade`. The container image remains for customer-owned hosts. Until K15 lands, each customer gets its own domain rather than a shared `*.karbaft.ir` subdomain.
- **Capacity [T]:** initial ceiling 40 instances per 4-core/8 GB VPS until measured on the target VPS with the protocol in `reviews/2026-12-07-fable/PASS_B.md` §E.6. **Measured [I]** at the verified commit (glibc release build, 4 shared cores): 17.5 MB idle RSS per instance; 367 MB for 20 warm instances; ~850 writes/s per instance at 32 clients with p99 ≈ 150 ms; a neighbour writing at 32 clients cuts another instance's reads by ~45 %. CPU and write-tail latency, not memory, are the limits.
- **Observability [I/T]:**
  - [I]: `tracing` logs, `/healthz` (`select 1`);
  - [I] **H0-12**: `/readyz` (database writable via a heartbeat write, migrations current, oldest due outbox message < 15 min and no terminal failure in 24 h, audit chain verified at start-up and daily); `karb health --ready`; corrected by #58 (D2): `/readyz` is loopback-only with a background write probe and no outbox input; outbox detail moved to `karb status`;
  - [I] **H0-9**: terminal failures listed (`GET /v1/outbox/failures`, dashboard, `karb status`) and retryable (`outbox.retry`);
  - [T] H1: per-operation spans + `request_id`;
  - [D]: `/metrics`, OTel export, inventory-driven rolling upgrades, on-demand TLS with `ask` (fleet tooling, after five customers).
- **Measurement [T]:** RAM, latency and disk per instance re-measured at each release and phase end (`docs/metrics.md`), including the release tag of the first customer.

## 12. Fitness functions
F1–F18: `SYSTEM_ARCHITECTURE.md` §12, `ARCHITECTURE_BLUEPRINT.md` §11, `FINAL_REVIEW.md` E11.

- **H0 subset [T]:**
  - F1 agent default-deny (every command, through the engine);
  - F2 privacy scan;
  - F3 atomic audit;
  - F4 no provider calls in commands;
  - F5 restore;
  - **F19:** a terminal outbox failure appears in the failures list and can be retried.
- **Guardrails (ADR 0024):**
  - **F20 [I]** kernel line budget, ratchet (`crates/core/tests/architecture.rs`);
  - **F21 [I]** no industry terms in kernel code, ratchet;
  - **F22 [I]** module-to-module dependencies only from an allow-list;
  - **F23 [I]** a kernel change is run by a second session before it merges, and the pull request says so (ADR 0024, FD-63; until 2026-12-23 a founder-applied label);
  - the generated system map `docs/architecture/SYSTEM_MAP.md` **[I]**, failing when stale;
  - one-way doors and the definition of *organization*: ADR 0024.

## 13. Stress-test status
`FINAL_REVIEW.md` Part C, corrected: **nothing counts as "supported" without an executable acceptance test.**

- Scenario 7 (concurrent reservation) and scenario 13 (cloud → on-premises) are **"supported by design, unverified"**. Concurrent writers on the entity store are now **measured** (§11); the reservation scenario still needs its own acceptance test with the inventory module.
- The three ❌ scenarios (erasure, broken migration, total loss) are covered by H0-3/4, F8/H0-15 and H0-6.

## 14. Roadmaps

**Engineering**

| Horizon | Contents | Exit |
|---|---|---|
| **H0: safe production** | In order (FD-9): ① H0-11 origin check · ② H0-1 agents `Ask` in the engine · ③ H0-2 → H0-3 → H0-4 privacy chain · ④ H0-5 task supervision · ⑤ H0-6 backup/restore · ⑥ H0-10 password and sessions · ⑦ H0-12 `/readyz` · ⑧ H0-13 lifecycle scripts, inventory, Caddyfile, unit limits · ⑨ H0-14 deploy by tag · ⑩ H0-7 invariant tests + `notify::link` fix + user events, H0-8 privacy notice (text from the founder) · ⑪ H0-15 first fixture DB, H0-16 reserved tables + `key_file`. Plus H0-0 deploy gate (PR #14) and H0-9 failure visibility. Items ①–⑥ are the security track; ⑦–⑨ may run in parallel but are required before the first customer | **First customer ready:** F1, F2, F3, F5, F19 green; `provision` builds a TLS instance in under 5 minutes; `upgrade` to a broken tag rolls back; `restore` from the nightly backup passes `audit verify`; `move` to a second server serves the same site and leads (FD-35: manual runbook for the first customer, scripted before the second); a cross-origin request with a valid cookie gets 403, including from a sibling subdomain; a password change revokes other sessions; `/readyz` is 200 after deploy and a terminal outbox failure shows in `karb status` within 15 minutes (FD-36); the Persian privacy notice is published; a `docs/metrics.md` row exists for the release tag. **H0 readiness sets the launch date** |
| **H1: self-describing platform** (after the first customer) | SDK boundary + three leaks; `site` migration (§7); module-qualified names (K14; **moved before the first clinic on `appointments` by FD-58 and the ADR 0022 amendment of 2026-12-19**); module settings; `/v1/describe`; output/error contracts; `Ctx` + spans; generated reads; `x-type` and renderer registries; testkit conformance; atomic changesets + K17; dead-letter view; config export; `cargo deny`; fixture per tag; local-AI compatibility (below) | No SQL on `site_` tables in the server; blocks have two providers; an agent proposal for `faq_item.create`; `partial` changeset state removed; F6–F10, F13, F17, F18 green |
| **Design system** (after the first customer; §20) | Token source, Orosi manifest, contrast script → renderer registry, list columns, responsive shell → headless primitives after the RTL and Persian-calendar check, component lab → public theme consumes the manifest → Simple shell → Workspace shell → charts with the lead funnel | Contrast, axe and screenshot gates green; Lighthouse budget met |
| **H2: configurable CRM** | Configuration documents (fields, views, automations) under R1–R7, `x-ref`, filters, saved views, due jobs, per-key overrides | First CRM-type customer runs on configuration only |
| **H3: composable business runtime** | Kernel nouns (Party, Item, Document), extension slots, state machines, money in documents, Zibal with payment intent rows, Kavenegar + second SMS gateway, storage adapter | Second real business type; every adapter's contract suite green |
| **H4: module ecosystem** | `karb-sdk` crate + CLA, third-party modules after review, private registry if needed | First outside module merged |

**H0 status (2026-12-11):** the exit test passed in the drills recorded on #93 and the founder approved it (FD-39). Two follow-ups stay open on #93 and block nothing: mapping F2, F4 and F5 to their tests, and the drill for a terminal outbox failure showing in `karb status` within 15 minutes.

**Local AI [T] H1:**
- **Contract:** a provider-neutral OpenAI-compatible client [I].
- **"First-class" means:**
  - a contract-suite run against a real local server (**Ollama as the first candidate, not a dependency**);
  - documented configuration;
  - failover order (local ↔ AvalAI) with predictable errors;
  - the same redaction rules.
- **Until then, the claim is a target.**

**Commercial (owner's track, not engineering)**
- **C0:** first paying customer, onboarded by the founder with the lifecycle scripts (FD-4);
- **C1:** website services;
- **C2:** customer management;
- **C3:** business automation;
- **C4:** industry solutions.

Customer requirements set engineering priority. C0 needs H0, not H4. Whether a brochure site needs media uploads before anything else is an open product question; if yes, media goes before the design-system work. (FD-18 answers it: media is part of the design system's second step.)

## 15. Deferred and rejected
- **Deferred until evidence:**
  - ~~control plane as a `karb` instance, host agent, self-service demos and SMS-code sign-up: until five paying customers (FD-4)~~ — *superseded 2026-12-10/13:* the host agent and control-room status are built (FD-38, #206), end-user SMS sign-in is built (#91), self-serve trial sites are approved (FD-43, FD-44);
  - Connections page: until the first customer uses our provider accounts (metering and billing are built: the prepaid wallet, FD-20);
  - fleet tooling: rolling upgrades, `/metrics`, on-demand TLS with `ask` (past ~50 domains);
  - Workspace shell until the editor needs it; data-visualisation primitives until the lead funnel;
  - Redis (measured need);
  - Kubernetes (operational scale);
  - WASM plugins (untrusted runtime extensions required);
  - workflow engine (several durable multi-step use cases);
  - microservices and distributed execution (independently measurable requirements);
  - OpenAPI (first external client);
  - private registry;
  - AI gateway service;
  - three-way pack upgrade;
  - quantities, addresses, geometry, files;
  - `module.lock.json`;
  - extension slots.
- **Optional tooling, not a platform dependency:** Nix.
- **Rejected for the foreseeable future:**
  - a custom scripting language or DSL;
  - unrestricted hooks;
  - unrestricted overrides;
  - a DB-defined core metamodel;
  - a custom package resolver;
  - dynamic native libraries;
  - a shared multi-tenant process (instances keep one process and one database each);
  - letting modules ship UI code.

This list governs over the reject lists in `FINAL_REVIEW.md` E13/Part D and `reviews/2026-12-07-fable/PASS_B.md` §K (ERRATA E5).

## 16. Comparative research status
`FINAL_REVIEW.md` Part B is prior knowledge, not verified external evidence. The 2026-12-07 independent review consulted search-result text for Odoo (database per tenant, `dbfilter`), Frappe (DocType metadata in the database), Drupal (configuration export/import), VS Code (contribution points), the Design Tokens format 2025.10, SQLite backup methods, systemd resource control and Caddy on-demand TLS. Primary pages were unreachable from that session; these remain secondary evidence. No baseline decision depends on them. Any future "adopt X from Y" must cite Y's primary documentation.

## 17. ADR changes in this baseline
- **ADR 0008** amended: one generic store; a repository trait only with a second backend.
- **ADR 0009** amended: no hard module→module dependencies; cross-module mutations via the owner's operations; namespaced, append-only extensions; `sdk` range in the manifest.
- **ADR 0017** amended: backup is a consistent, encrypted, off-host copy with a restore test; `karb export` replaces `export manifest`.
- **ADR 0020** (new): deployment model.
- **ADR 0021** (new): design system (Rangnameh).
- **ADR 0022** (new): module-qualified identifiers.

## 18. Founder decisions
All sixteen items were decided on 2026-12-07 (`reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). **Still open:**
1. **Off-host backup destination inside Iran** (FD-8): ArvanCloud object storage or a second VPS. *Interim answer (FD-39):* each nightly backup is posted, encrypted, to a private Bale group by `karb-offsite` (#186). The long-term destination stays open.
2. **Toman or rial display default** (FD-14): with the first commerce consumer.
3. **Not decidable from the repository:** pricing; whether Bale-only notifications are acceptable before SMS; which local model and machine serve on-premises AI during cutoffs; whether brochure sites need media uploads first; the candidate primitive library's RTL keyboard behaviour, Persian-calendar support and licence.

## 19. Corrections applied with this baseline
- **Brand (FD-12):** Karbaft (`karbaft.ir`) replaces Houshkar **as the product brand** in the platform spec. The Houshkar lead engine, the existing `houshkar.ir` app and the ADR 0018/0019 mentions of them are unchanged. The engine was named `ground` until FD-33 (2026-12-10) renamed it `karb`.
- **Phase S timebox (FD-16):** platform spec Phase S items 4–7 (SMS-code login, provisioning host agent, demos, Connections and metering, wildcard certificate, smsgate failover) are recorded as moved to Phase W.
- **`KERNEL.md`:** primitives with two real consumers move from Candidates to Proposed, with review dates.
- **`docs/PRIMITIVES.md`:** statuses refreshed to the verified commit.
- **Wave-0 spec:** marked historical; the platform spec and this baseline supersede it.

## 20. Design system: Rangnameh [T] (FD-10, ADR 0021; timing amended by FD-18: built after H0-4)

**Amendment (FD-18, 2026-12-07).** The owner-facing model is specified in `docs/superpowers/specs/2026-12-07-rangnameh-composer-design.md`: three layers of control (platform, site admin, visitor); owners pick a palette and the platform derives contrast-checked colour themes that section bands choose; block contract v2 with variants whose look never changes once shipped; drafts that cover pages and site-wide settings; visitor appearance preferences in the browser only. The structure below is unchanged.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*
- **One token source** in the Design Tokens Community Group format (2025.10):
  - primitive tokens: the six palettes Orosi, Ronas, Zaferan, Khesht, Hirkan and Tazhib as OKLCH ramps, plus neutrals, type, space, radius, elevation, motion and breakpoints;
  - semantic tokens: surface, text, accent, state, focus, border, motion, radius;
  - component tokens;
  - a separate decorative layer (gradients, materials, geometry) never used for text, controls or state.

  Compiled to CSS custom properties, a TypeScript module and a Rust module for minijinja filters.
- **Theme manifests** map semantic tokens per mode (light, dark) and are versioned like packs. Karbaft's manifest dresses the marketing site and the dashboard; each customer's manifest dresses its public site. `ThemeTokens` becomes a projection of the active manifest. **Orosi light and dark first.**
- **Primitives:** a headless, accessible Svelte 5 library styled by tokens, for dialogs, menus, popovers, tabs, comboboxes and date pickers. It is adopted only after an RTL keyboard and Persian-calendar check. Native-element primitives are built in-house.
- **Shells** (`Simple` mobile, `Admin`, `Workspace`) own layout; logical properties only.
- **Gates:** WCAG AA contrast script over every semantic pair in both modes; axe-core and Playwright screenshots on a component lab; a Lighthouse budget on the public home page; `prefers-reduced-motion`.
- **Supersedes** `REVIEW_ROUND_2.md` §G ("do not unify admin and public design tokens"): the token *structure* and primitives are shared, theme manifests stay separate.
