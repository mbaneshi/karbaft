# ground — Architecture Baseline v1.0 (candidate)

> **Status: candidate.** It becomes v1.0 after the independent review and founder approval. After that it's frozen: changes need a concrete requirement, implementation evidence or a new ADR.
> This file is the **single current architecture source**. Detail lives in the files it references (`docs/architecture/*.md`, `docs/adr/*`, `KERNEL.md`, `PRINCIPLES.md`); where they disagree, this file wins.
> Snapshot `feat/phase-s2-agent` @ `98834a9` (PR #11; CI green, mergeable, not yet reviewed).
>
> **Every statement carries one tag:**
> - **[I] implemented:** in the code and covered by tests;
> - **[T] accepted target:** decided, not built;
> - **[P] proposed:** awaiting founder approval;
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

---

## 2. Invariants

| # | Invariant | Status | Enforced by |
|---|---|---|---|
| K1 | Every mutation and its audit event commit in one transaction | [I] stores · [T] all hand-written commands | Tests F3 (H0-7) |
| K2 | The audit log is append-only and hash-chained | [I] | DB triggers, `audit verify` |
| K3 | Every mutation runs through `Commands::run` (policy, then autonomy) | [I] HTTP/CLI/agent · [T] read path | F1, F11 |
| K4 | Agents cannot write without approval unless a command opts into `Auto` | [T] **H0-1** | F1 |
| K5 | Commands never call external providers; effects go through the outbox | [I] by convention · [T] tested | F4 (H0-7) |
| K6 | Audit payloads carry no personal values (allowlist) | [T] **H0-2/H0-3** | F2; deploy gate (PR #14) [I] |
| K7 | A failed side effect never reverses a committed business operation; terminal failures are visible and retryable | [I] first half · [T] visibility **H0-9** | Outbox test + dead-letter test |
| K8 | Only the owning module mutates its entities; others use its operations or approved extension points | [I] trivially (no cross-module writes exist) · [T] rule | F9 |
| K9 | Configuration binds only registered names, validated at activation and re-checked at execution (R1–R7) | [I] capabilities, blocks · [T] form target, widgets | F10 |
| K10 | Kernel migrations are forward-only and additive; breaking changes follow §8 | [I] practice · [T] tests | F8, F17 |
| K11 | Money is stored as integer rials with explicit currency and unit | [T] | Type tests (first consumer) |
| K12 | Instants are stored UTC; other temporal kinds keep their own semantic type (§5) | [I] instants · [T] the rest | Shared test vectors F7 |
| K13 | Native modules are trusted code; the SDK is an engineering boundary, not a sandbox | [T] | Review + `cargo deny` |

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
| Money | Integer **rials**, `{amount: i64, currency: "IRR"}` in API payloads, so the unit is never implicit. UI defaults to **toman** (÷10); rial display is available for accounting and official documents (per-site and per-view setting) | [T] (first consumer: commerce) |
| Instant | UTC ISO-8601 | [I] |
| Local date | `YYYY-MM-DD` (Gregorian, no zone) | [T] |
| Local time | `HH:MM` | [T] |
| Duration | ISO-8601 duration or integer minutes | [T] |
| Recurring schedule | Weekday/time rules in the site timezone | [D] first booking consumer |
| Timezone | IANA name; site default `Asia/Tehran` | [T] |
| Calendar | Presentation only; **Jalali is the default Persian presentation** [I dashboard: `web/dashboard/src/lib/jalali.ts`]; never the storage format | [I]/[T] |
| Phone | One normalizer and one semantic type | [T] **H0-2** |
| Identity | UUIDv7 internal [I]; business identifiers and external ids separate | [T] |
| Quantity, address, geometry, files | — | [D] first consumer |

## 6. Ownership and dependencies
**[T], from ADR 0009 and `ARCHITECTURE_BLUEPRINT.md` §2.4:**
- **Compile-time rules D1–D4:** modules and adapters depend on the SDK boundary only; the host is the only composition root.
- **No hard module→module dependencies.** Cross-module reactions travel as events; cross-module mutations use the owner's published operations.
- **Extensions:** namespaced fields in the extender's own table, and append-only UI contributions with no overrides. [D] until a second real consumer.
- **Removing an owner with live extenders is refused; removing an extender hides its fields** (ADR 0009 rule 10).

## 7. Core and SDK boundary
- **Matrix:** `ARCHITECTURE_BLUEPRINT.md` §3.1.
- **[I]:** modules use about ten core symbols.
- **[T] H1:** a logical `ground_core::sdk` boundary, enforced in CI, closing three leaks: hooks receive a raw database connection, command registration needs `EntityStore`, and `leads` calls `notify::owner` directly.
- **[D]:** a separate Apache-2.0 `ground-sdk` crate, at the first outside contribution, together with the CLA (ADR 0013).

## 8. Public API contracts and compatibility
- **[I]:** `/v1` generic entity and command surfaces, RFC-7807-style problems with stable codes, optimistic versions, cursor pagination.
- **[T] H1:**
  - one `GET /v1/describe`, permission-filtered;
  - output schemas and error codes on every operation;
  - `request_id` on every problem;
  - control plane vs data plane = a `config:*` permission namespace, not a separate URL tree.
- **Contract discipline [T]:** compatibility table `FINAL_REVIEW.md` A3 (additive = minor; renames by add, upgrade, then remove over one major; `/v1` frozen); snapshot tests F6/F17.
- **[D]:** OpenAPI generation (first external client); idempotency keys (first retrying external client).

## 9. Module and configuration lifecycle
- **Module lifecycle [I partly]:** publish (tag + conformance) → install (host includes it, migrations at boot) [I] → activate (`modules.set_enabled`) [I] → disable = hide [I] → remove = explicit data decision [T]. The module contract is generated from the Rust registrations (`ARCHITECTURE_BLUEPRINT.md` §5) [T].
- **Configuration [T]:** three things, two of them authoritative:
  1. **an immutable, versioned pack definition**, kept in the binary and referenced by version;
  2. **business overrides** (per key);
  3. **resolved configuration**: derived, validated, cached; never authoritative.

  Today packs only add what's missing [I], so customer changes are never overwritten. A three-way upgrade (original pack, customized instance, new pack) with conflict reporting via the changeset preview is [D], at pack v2. Per-key overrides replacing whole-group settings is [D], before pack v2.
- **Export [T] H1:** `ground export`, definition + configuration first, then data and assets. Secrets are excluded. Export → apply must round-trip (F18).

## 10. Security, privacy and trust
- **[I]:**
  - sessions (`HttpOnly`, `SameSite=Lax`);
  - argon2 passwords;
  - role policy;
  - visitor limited to intake, rate-limited;
  - redaction before AI calls;
  - secrets kept out of logs and `Debug` output;
  - hash-chained audit;
  - deploy gate H0-0 (PR #14).
- **[T] H0:**
  - agent default-deny (H0-1);
  - privacy allowlist + phone type (H0-2);
  - safe event payloads + `cause` (H0-3);
  - retention sweep, `secure_delete`, WAL checkpoint, outbox body nulling, **erasure on request** (H0-4);
  - Persian privacy notice (H0-8).
- **Trust tiers [T]:**
  - native modules **first-party only** for now [P: founder decision 1];
  - declarative extensions are untrusted input, validated;
  - external clients get scoped tokens [D];
  - WASM sandbox [D] until untrusted runtime extensions are required.
- **Supply chain [T] H1:** `cargo deny` (advisories, licences, sources), `pnpm audit --prod`, vendored assets [I].

## 11. Engineering and operational standards
- **Tests [I]:** 317 cargo tests and 138 vitest; provider contract suites; CI (fmt, clippy `-D warnings`, tests, dashboard check).
- **Release [T] H1:**
  - tagged immutable artifact;
  - deploy by tag, refusing dirty trees in production;
  - post-deploy smoke (`ground health`, one public page, `audit verify`);
  - redeploy the previous tag on failure.
- **Backup and recovery [T] H0-6:**
  - `ground backup` via `VACUUM INTO`, **encrypted, copied off the server, inside Iran**, with an automated restore test;
  - **proposed targets: RPO 1 h, RTO 4 h** (proposed, not measured; subject to infrastructure feasibility and the restore test).
  - **Today [I]:** the only backup is a nightly pull of staging to a developer machine.
- **Upgrades of real customer databases [T]:** forbidden without a migration fixture test (F8) and a verified pre-upgrade backup.
- **Observability [I/T]:**
  - [I]: `tracing` logs, `/healthz`;
  - [T] H1: per-operation spans + `request_id`;
  - [T] **H0-9**: terminal failures listed and retryable.
  - [D]: `/metrics` (second production instance), OTel export.
- **Measurement [T]:** RAM, latency and disk per instance re-measured for S2 now, then at each phase end (`docs/metrics.md`). No capacity or distribution decision is made without those numbers.

## 12. Fitness functions
F1–F18: `SYSTEM_ARCHITECTURE.md` §12, `ARCHITECTURE_BLUEPRINT.md` §11, `FINAL_REVIEW.md` E11.

- **H0 subset [T]:**
  - F1 agent default-deny;
  - F2 privacy scan;
  - F3 atomic audit;
  - F4 no provider calls in commands;
  - F5 restore;
  - **F19 (new):** a terminal outbox failure appears in the failures list and can be retried.

## 13. Stress-test status (corrected)
`FINAL_REVIEW.md` Part C, with one correction: **nothing counts as "supported" without an executable acceptance test.**

- Scenario 7 (concurrent reservation) and scenario 13 (cloud → on-premises) move from ✅ to **"supported by design, unverified"**. Each gets an acceptance test before it's claimed: two concurrent writers on the last unit; a backup taken on cloud and restored and served on-premises.
- The three ❌ scenarios (erasure, broken migration, total loss) are covered by H0-3/4, F8 and H0-6.

## 14. Roadmaps

**Engineering**

| Horizon | Contents | Exit |
|---|---|---|
| **H0: safe production** | H0-0 [I] … H0-8, **plus H0-9** (minimal failure visibility, added by this baseline [P]) | Deploy gate opens (F2 green), F1–F5 + F19 green, restore test passed. **H0 readiness sets the launch date** [P] |
| **H1: self-describing platform** | SDK boundary, `/v1/describe`, output/error contracts, `Ctx` + spans, `x-type` and renderer registries, testkit conformance, export, atomic changesets, deploy by tag, `cargo deny`, local-AI compatibility (below), doc consolidation | All modules pass conformance; F6–F10, F13, F17, F18 green |
| **H2: configurable CRM** | Configuration documents (fields, views, automations) under R1–R7, `x-ref`, due jobs, per-key overrides | First CRM-type customer runs on configuration only |
| **H3: composable business runtime** | Kernel nouns (Party, Item, Document), extension slots, state machines, money in documents, Zibal with payment intent rows, Kavenegar, fleet inventory | Second real business type |
| **H4: module ecosystem** | `ground-sdk` crate + CLA, third-party modules after review, private registry if needed | First outside module merged |

**Local AI [T] H1:**
- **Contract:** a provider-neutral OpenAI-compatible client [I].
- **"First-class" means:**
  - a contract-suite run against a real local server (**Ollama as the first candidate, not a dependency**);
  - documented configuration;
  - failover order (local ↔ AvalAI) with predictable errors;
  - the same redaction rules.
- **Until then, the claim is a target** (see the `CLAUDE.md` correction).

**Commercial (owner's track, not engineering)**
- **C0:** first paying customer;
- **C1:** website services;
- **C2:** customer management;
- **C3:** business automation;
- **C4:** industry solutions.

Customer requirements set engineering priority. C0 needs H0, not H4.

## 15. Deferred and rejected
- **Deferred until evidence:**
  - Redis (measured need);
  - Kubernetes (operational scale);
  - WASM plugins (untrusted runtime extensions required);
  - workflow engine (several durable multi-step use cases);
  - microservices and distributed execution (independently measurable requirements);
  - OpenAPI (first external client);
  - `/metrics` + OTel;
  - private registry;
  - AI gateway service;
  - fleet tooling;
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
  - dynamic native libraries.

**This supersedes the blanket "Reject" lists in `FINAL_REVIEW.md` E13 and Part D.**

## 16. Comparative research status
`FINAL_REVIEW.md` Part B is **prior knowledge, not verified external evidence**. No baseline decision depends on it. The decisions above stand on repository evidence and ADRs. Any future "adopt X from Y" must cite Y's primary documentation.

## 17. Proposed ADR amendments [P] (exact text, for founder approval)

**ADR 0008: append:**
> **Amendment (baseline v1).** In practice SQL lives in the kernel: one generic `EntityStore` plus kernel stores, all sqlx. Modules write no SQL; they persist through the SDK boundary. A repository *trait* is introduced only when a second backend is actually built; until then the store's integration tests are the contract any second implementation must pass. The original "repository traits per module" is withdrawn.

**ADR 0009: append:**
> **Amendment (baseline v1).** (a) Modules never declare hard dependencies on other modules; they may handle another module's events optionally. (b) Cross-module mutations go only through the owning module's published operations. (c) Extension = namespaced fields in the extender's own extension table plus append-only UI contributions; no module overrides another's fields, views or operations. Removing an owner with live extenders is refused. (d) The manifest's `kernel` range is replaced by an `sdk` range, checked at boot. (e) Mechanisms (c) wait for a second real consumer.

## 18. Remaining founder decisions
1. **Approve, amend or reject** this candidate as Baseline v1.0, after the independent review.
2. **ADR 0008/0009 amendments** (§17).
3. **H0-9** as an H0 addition (minimal failure list + retry, no monitoring platform).
4. **RPO 1 h / RTO 4 h** as initial targets, and the off-server backup location inside Iran (provider, encryption-key custody).
5. **Merging PR #11** (CI green, mergeable; awaiting your review).
6. **First-party-only native modules** until H4.
7. **The `CLAUDE.md` corrections** below (applied in the docs PR for review; revert if you disagree).

## 19. Corrections applied with this candidate
`.claude/CLAUDE.md` (docs branch, reviewable in PR #12):
- **Local model:** "first-class" becomes a target with its H1 definition.
- **Manifests:** "`export manifest` writes state back" becomes "planned for H1". The apply command is named as it exists: `ground pack apply --dry-run`.
