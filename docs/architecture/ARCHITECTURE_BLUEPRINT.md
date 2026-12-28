# ground — Architecture blueprint (consolidation)

> **Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1).** Kept as the research record. Names are from before FD-33 (`ground` → `karb`).

> Originally the entry point for ground's architecture; that role passed to `ARCHITECTURE_BASELINE.md`. It reconciled `AUDIT.md`, `REVIEW_ROUND_2.md`, `COMPOSITION.md`, `SYSTEM_ARCHITECTURE.md`, the ADRs, `KERNEL.md` and `VISION.md`. Where they disagreed, this file said which won.
> Research and design: H0 is unchanged; nothing here authorizes a refactor. Snapshot `feat/phase-s2-agent` @ `98834a9`.
> Tags: **[V]** verified · **[A]** accepted decision (owner/ADR) · **[P]** new proposal · **[Q]** open question.

---

## 1. The model in one table

| Unit | What it is | In ground today | Status |
|---|---|---|---|
| **Core** | The execution foundation: entity store, operations, events, policy, transactions, registries, identity, audit | `ground-core` (AGPL) | [V] |
| **SDK** | The extension contract modules compile against | **Doesn't exist:** modules import `ground-core` directly | [P] §3 |
| **Module** | A cohesive set of entities, operations and events | `crates/modules/{leads,faq}` + the built-in `site` module | [V] |
| **Adapter** | A provider implementing a port | `crates/providers/{bale,openai_compat}` | [V] |
| **Package** | A versioned distribution artifact of a module | Not yet: modules are workspace members | [P] §7 |
| **Pack** | Composition and configuration of modules for a business type | `packs/professional/pack.json` (content only) | [V] partial |
| **Instance** | One business: binary + DB + config | One `site.toml` + one data dir | [V] |
| **Host** | The composition root that picks modules and adapters | `ground-server` (`app.rs` `build_app`, `capabilities()`) | [V] |

The seven conceptual primitives (Entity, Query, Command, Event, Policy, Capability, Module) **[A]**, the composition grammar (`COMPOSITION.md` §6) **[P]** and the H0 privacy decisions **[A]** are inputs here, not re-decided.

---

## 2. Dependency graphs

### 2.1 Compile-time: current [V] (`cargo metadata`)
```
ground-server (AGPL) ──► ground-core
      │  └──────────────► ground-provider-bale (AGPL) ─────► ground-core
      │  └──────────────► ground-provider-openai-compat (AGPL) ► ground-core
      └─────────────────► ground-modules (AGPL, aggregator) ─► ground-core
                                 ├─► ground-module-leads (Apache-2.0) ─► ground-core (AGPL)
                                 └─► ground-module-faq   (Apache-2.0) ─► ground-core (AGPL)
providers dev-depend on ground-core[contract] (shared contract suites)
```
The graph is acyclic and the host is the only composition root ✓. **Finding:** the Apache-2.0 modules depend on the AGPL core. ADR 0013 **[A]** says "plugin SDK and plugin API: Apache-2.0", so the boundary the ADR assumes has no crate behind it. This is the strongest *non-aesthetic* reason for an SDK (§3).

### 2.2 What modules and providers actually use from core [V]
| Symbol | Used by | Leaks infrastructure? |
|---|---|---|
| `module::{Module, ModuleBuilder}` | faq, leads | `ModuleBuilder::store_commands` takes `fn(&EntityStore, &[Arc<EntityDef>])`: **core store internals** |
| `entity::Entity` | faq, leads | `on_created(&mut SqliteConnection, …) -> anyhow::Result`: **sqlx and anyhow in the contract** |
| `ctx::Ctx` | leads | carries `Arc<dyn Clock>`, `Arc<dyn IdGen>`, `Actor` (fine) |
| `notify::owner` | leads | **A module calling a core service directly** instead of a port |
| `capability::{AiProvider, MessengerProvider, CapabilityError, AiRequest, Message, Update}` | providers | No (clean ports) |
| `capability::contract` (feature) | providers' tests | No (proto test kit) |

**The public surface is about ten symbols.** Three of them leak (`SqliteConnection`, `EntityStore`, `notify`).

### 2.3 Four graphs, four validators **[A from the brief / P]**
| Graph | Example | Validated by | Today |
|---|---|---|---|
| Compile-time | module → SDK | Cargo (acyclic) | ✓ (core instead of SDK) |
| Module | module requires capability / shared kernel noun | Module registry at boot | ✓ capabilities only (`module.rs:332`) |
| Binding | form → intake target, view → read op | Configuration validator at save/approve | Partial (form target only checked at submit, `COMPOSITION.md` §3-H) |
| Operational | messenger → Bale token | Startup + health | Partial (missing config → capability absent; no health of providers) |

### 2.4 Proposed compile-time graph [P]
```
host (ground-server, AGPL) ─► core (AGPL) ─► sdk (Apache-2.0)
   │                                           ▲          ▲
   ├─► modules/* (Apache-2.0) ─────────────────┘          │
   └─► adapters/* (AGPL or Apache per crate) ─────────────┘
testkit (Apache-2.0) ─► sdk, core   (dev-dependency of modules/adapters)
```
**Rules [P]:**
- D1: modules and adapters depend on `sdk` only, never on `core`, the host or each other.
- D2: `core` implements `sdk`.
- D3: only the host names concrete modules and adapters.
- D4: the testkit is the only crate besides the host allowed to pull in `core` for modules' tests.

**Fitness:** a CI check over `cargo metadata` fails on any edge outside these rules.

### 2.5 Module-to-module dependency: reconcile with ADR 0009 **[A wins]**
The brief's manifest has `sales` requiring `contacts ^1` and `inventory ^2`. **ADR 0009 [A] decides otherwise:**
- shared business nouns (Party, Item, Document + lines, RecRef) **enter the kernel** with the first business module;
- modules depend on the kernel and on **capabilities**, and connect through **events**.

That rule is what keeps the module graph flat and upgradeable. A diamond of module versions (`sales` → `contacts ^1`, `crm` → `contacts ^2`) can't happen.

**Position:** keep ADR 0009. Module→module dependencies are allowed only as *optional* event consumers. A module may "handle `sales.order.confirmed` if present", never "require sales".

---

## 3. Core vs SDK

### 3.1 Responsibility matrix [P]
| Concern | SDK (public, Apache, semver-stable) | Core (private, AGPL) |
|---|---|---|
| Types | `x-type` vocabulary names, `Money`/`Phone` helpers, ids | Semantic registry implementation, normalizers |
| Data | `Entity` trait (TYPE, labels, INTAKE_FIELDS, RETENTION_DAYS, AUDIT_VALUES, check) | `EntityStore`, tables, SQL, migrations of kernel tables |
| Hooks | `on_created(&mut Tx, &Ctx, id, data)` with an **opaque `Tx`** exposing `enqueue(capability, msg)` and `emit(event)` | The sqlx transaction behind `Tx` |
| Operations | `Command` trait, `Autonomy`, `CommandError`, `FieldErrors`, output schema | `Commands` registry, `run` pipeline |
| Governance | `PERMISSION` strings, `Actor` (read-only), `Ctx` | `Policy`, `RolePolicy`, sessions, password gate |
| Events | event names + payload schemas, `AUDIT_VALUES` | `eventlog` hashing, bus, outbox |
| Capabilities | provider traits (`SmsProvider`, `MessengerProvider`, `AiProvider`), `CapabilityError`, message types | `Capabilities`, failover senders, redaction |
| Modules | `Module`, `ModuleBuilder` **as a trait** (entity, command, settings, store-command registration via SDK types only) | `ModuleRegistry`, enablement, boot reconciliation |
| UI | schema annotations (`x-label`, `x-widget`, `x-type`, `x-ref`) | Dashboard implementation |
| Testing | **testkit**: temp DB, fake providers, ctx builders, contract suites, privacy scanner | — |

### 3.2 Is an SDK crate justified now? [P]
- **For:** ADR 0013's license boundary; three concrete leaks to close (§2.2); a surface of about ten symbols.
- **Against:** it's churn before launch, and there are no outside module developers yet.
- **Decision proposal:**
  1. **H1:** a *logical* boundary. Create `ground_core::sdk`, a module that re-exports exactly the SDK surface. Modules and providers import only from it, and a CI grep enforces that. Fix the three leaks: an opaque `Tx` handle; `store_commands` takes an SDK `EntityWriter` port instead of `EntityStore`; `notify::owner` becomes `Tx::enqueue("owner_notify", …)`.
  2. **Before the first outside contribution or published module** (the same trigger as ADR 0013's CLA): move `sdk` into its own Apache-2.0 crate. The move is mechanical once step 1 holds.
- **Not an SDK concern:** persistence portability. ADR 0008 says "repository traits per module"; the code uses one generic concrete `EntityStore` [V]. **Reconcile:** the generic store *is* the repository; a trait appears only with a second backend (Postgres), which ADR 0008 itself frames as optional. Amend ADR 0008's wording. **[Q owner]**

---

## 4. Hexagonal view [V/P]

| | Ports | Adapters today |
|---|---|---|
| **Driving** (inbound) | `Commands::run` (writes); read ops (H1); `run_turn` (agent); `Changesets::approve`; `pack apply` | axum `/v1` routes; public form handler; CLI (`main.rs`); dashboard via `/v1`; agent loop |
| **Driven** (outbound) | `AiProvider`, `MessengerProvider`, `SmsProvider`, `Clock`, `IdGen`, `Policy` | `openai_compat`, `bale`, `FakeSms`/`FakeAi`, `SystemClock`, `UuidV7`, `RolePolicy` |
| **Not a port, deliberately** | Persistence (SQLite via sqlx in core) | — |

**Where business logic touches infrastructure directly [V]:**
1. Module hooks receive `SqliteConnection`. **Invert** (opaque `Tx`), since it's part of the SDK contract.
2. `leads` calls `notify::owner`. **Invert** (capability enqueue).
3. Stores mix validation and SQL. **Leave:** pure rules live in `check` / `site/edit.rs`-style functions already, and splitting stores into domain + repository layers buys nothing with one backend.
4. Command registration needs `EntityStore`. **Invert** through `EntityWriter` (point 1 of §3.2).

**No new trait exists for appearance.** Each inversion above removes a concrete leak from the public contract.

---

## 5. Module contract [P]

**Minimum, generated from Rust registrations, published as `/v1/modules/{id}` and as `module.lock.json` in the package:**

| Field | Source | Validated |
|---|---|---|
| `id`, `version`, `label` | `module.toml` | boot |
| `sdk` range (replaces the unused `kernel`) | `module.toml` | **boot: refuse an incompatible module** |
| `requires.capabilities` | `module.toml` | boot (exists) |
| `requires.kernel_nouns` (Party, Item…) | `module.toml` | boot |
| `handles.events` (optional consumers) | registration | boot (event names exist or are optional) |
| `provides.entities` + schemas, `AUDIT_VALUES`, retention | `Entity` impls | boot |
| `provides.operations` + description (input/output/errors/permission/autonomy) | `Command` impls + generated reads | boot |
| `provides.events` + payload schemas | registration | boot |
| `provides.permissions` | derived from operations | boot |
| `configuration` schema | `SettingsGroup` impls (currently rejected for modules at boot, `module.rs:243-249` [V], so this must be enabled) | boot |
| `views` / `blocks` | H2 configuration documents / block defs | save/approve |
| `migrations` | `migrations/` dir, additive only | install/upgrade |
| `tests` | testkit conformance suite must pass | CI |
| `lifecycle` | enable / disable (hides, never deletes, ADR 0009 rule 10) / remove (explicit data decision) | command + event |

**Reconcile:** ADR 0009 already lists most of these fields **[A]**. This table is its implementation spec; `module.toml` stays the hand-written part (identity, requirements), and everything else is generated, so it can't drift.

---

## 6. Composition and API contracts
**Accepted shape [P]:** `COMPOSITION.md` §6 (seven nouns, five binding kinds, rules R1–R7) plus `SYSTEM_ARCHITECTURE.md` §2 (one operation description; OpenAPI generated from registries; control plane = `config:*` permissions, not URLs; problems carry `request_id`).

**Validation points:**
- compile-time (Cargo, D1–D4);
- boot (module contract, `x-type`/`x-widget` registered, capabilities present);
- save/approve (configuration bindings);
- execution (policy + autonomy for the executing actor).

**Internal vs external:** modules call each other **never directly**. Cross-module effects travel as events (ADR 0009); in-process callers (CLI, jobs, agent) use `Commands::run`, never HTTP **[A]**.

---

## 7. Publication and distribution [P]

| Artifact | Mechanism (stage 1) | Later |
|---|---|---|
| Rust module | **Git tag in its own repo or a path in this workspace**; built into the binary by the host's `Cargo.toml`; `Cargo.lock` pins it | A private Cargo registry (e.g. Kellnr) reachable inside Iran, only when outside modules exist |
| UI package | Not separate: renderers ship inside the embedded dashboard | npm-compatible package only if third parties ship renderers |
| Configuration pack | JSON in `packs/`, versioned with the binary; `pack apply --dry-run` | Packs loaded from a file path (no recompile), validated against module contracts |
| Instance build | **Host manifest** (list of modules + versions) → reproducible binary per pack (`--locked`) | Build service producing per-pack images |

**Publish ≠ install ≠ activate [A from the brief]:**
- *publish* = tag + conformance tests green;
- *install* = the host includes it, migrations run at boot;
- *activate* = `modules.set_enabled` (exists [V]).

**Execution models:** compile-time crates + configuration packs now **[A]**. WASM is parked (CLAUDE.md) **[A]**; external-service modules only for the AI gateway case (`SYSTEM_ARCHITECTURE.md` §8). Native dynamic libraries: **no** (no stable Rust ABI).

---

## 8. Cross-cutting guarantees

| Guarantee | Enforced centrally by | Module responsibility |
|---|---|---|
| Authentication, context | host extractor → `Ctx` (H1 middleware) | none |
| Authorization | `Commands::run` (reads too after H1) | declare `PERMISSION` |
| Autonomy | `Commands::run`; writes default `Ask` (H0-1) | opt into `Auto` explicitly |
| Validation | `EntityDef::validate` + semantic registry | `check` for domain invariants |
| Transactions + audit + outbox | stores, `Tx` | none (can't bypass without SQL access, which the SDK doesn't give) |
| Privacy in audit | `AUDIT_VALUES` allowlist (H0-3) | list non-personal fields |
| Retention / erasure | sweep + `erase` (H0-4) | declare `RETENTION_DAYS` |
| Concurrency | optimistic versions in stores | none |
| Errors | `CommandError` → `Problem` | use SDK error codes |
| Observability | span per operation (H1) | none |
| Idempotency | intake dedupe; keys later | declare `idempotent` if natural |

**The SDK's main safety property:** a module can't write SQL. Everything it persists goes through validated, audited, privacy-filtered paths. That makes the central guarantees real rather than conventions. Today's leak (`SqliteConnection` in hooks) is the one hole, and it's closed by §3.2.

---

## 9. Testkit [P]
Extracted from what exists [V]:
- the `capability::contract` suites;
- `build_app_with` (injected modules and capabilities);
- `FakeAi` / `FakeSms`, temp-dir databases in every integration test.

| Facility | Exists as | Add |
|---|---|---|
| Temp SQLite instance | per-test `tempdir` + `db::open` | `TestInstance::new().with_module(M)` |
| Fake providers + contract suites | `capability::contract`, fakes | fake messenger recorder (F4) |
| Context builders | ad hoc in tests | `ctx::human/agent/visitor(perms)` |
| Module conformance | — | `conformance::run::<M>()`: schemas valid, operations described, permissions declared, F1 (agent default-deny), F2 (privacy scanner with sentinel values), F3 (failure injection), retention declared for `x-privacy: personal` |
| Migration harness | — | open fixture DBs from each tag (F8) |
| Shared test vectors | — | formatting vectors for Rust and Svelte (F7) |

---

## 10. Engineering and operational standards
**Adopted from `SYSTEM_ARCHITECTURE.md` [P], with no change:**
- §7 caching: HTTP headers, no Redis.
- §8 distribution: fleet of single-SQLite instances; extract only the AI gateway, when metering needs it.
- §10 SLO proposals: 99.5 %, RPO 24 h → 1 h, RTO 1 h.
- §11 CI/CD: tagged immutable artifacts, deploy by tag, `cargo deny`, post-deploy smoke.

Additional standards:
- Every crate states its license; CI fails if a module or SDK crate depends on an AGPL crate other than through the host (license fitness, F13).
- Release notes list SDK changes; an SDK-breaking change bumps its major version.

---

## 11. Fitness functions (consolidated)
F1–F12 as in `SYSTEM_ARCHITECTURE.md` §12, plus:

| # | Rule | Check |
|---|---|---|
| F13 | Dependency rules D1–D4 and license boundary | `cargo metadata` script in CI |
| F14 | Modules import only `sdk` | grep / `cargo metadata` after extraction |
| F15 | Module conformance | testkit `conformance::run` for every module in the workspace |
| F16 | Module contract snapshot | generated `module.lock.json` diffed in CI |

---

## 12. Reference module: `contacts` lifecycle (hypothetical)
`contacts` here is a module that *uses* the kernel's Party noun (ADR 0009), adding contact-specific fields and operations.

| Stage | What happens | Who/what participates |
|---|---|---|
| Definition | `module.toml`: id, version, `sdk = "^1"`, `requires.kernel_nouns = ["party"]`, `requires.capabilities = []` | developer or coding agent |
| Development | `Entity` impl `contact_note` with `x-type: phone`, `x-ref: party`, `AUDIT_VALUES = ["kind"]`, `RETENTION_DAYS`; `Command` `contacts.merge` (`Ask`) | SDK only |
| Testing | `conformance::run::<Contacts>()` + its own invariants (merge keeps both histories) on `TestInstance` with fakes | testkit |
| Packaging | tag `contacts-v1.0.0`; `module.lock.json` generated; CI: F13–F16 green | CI |
| Publication | tag pushed (stage 1: same workspace or a git repo) | git |
| Installation | host `Cargo.toml` adds it; one line in the modules aggregator; tagged binary built; additive migrations run at boot | host, release workflow |
| Configuration | pack enables it; settings group sets parameters; view documents (H2) bind `contacts.list` to a collection | owner / agent via changeset |
| Operation | `/v1/commands/contacts.merge`; dashboard renders from descriptions; agent sees `contacts__merge` as a proposal-only tool | core pipeline |
| Observation | spans `op=contacts.merge`, error codes, audit events without personal values | core |
| Upgrade | `1.1.0`: additive migration; conformance + migration fixtures green; pre-upgrade backup; deploy by tag | fleet tooling |
| Removal | disable = hide (ADR 0009); remove = explicit data decision (export, then purge with event) | operator, command |

---

## 13. Document precedence and reconciliation
| Topic | Authoritative source |
|---|---|
| What exists | `AUDIT.md` (snapshot) |
| H0 scope and privacy decisions | `REVIEW_ROUND_2.md` §M–§O |
| Component grammar | `COMPOSITION.md` §6 |
| Engineering standards | `SYSTEM_ARCHITECTURE.md` |
| Module rules | ADR 0009 (wins over the brief's module→module dependencies) |
| License boundary | ADR 0013 (motivates the SDK) |
| Persistence | ADR 0008, **wording to amend** (generic store instead of per-module traits) [Q] |
| Kernel admission | `KERNEL.md` (needed for the destination, and a guarantee is lost outside; one line each) |
| **Everything else** | this blueprint |

**Stale sources to fix in the H1 docs PR:** `PRIMITIVES.md` statuses, the waves ↔ phases mapping, and ADR 0008's wording.

---

## 14. Roadmap (fits the agreed horizons)

| Horizon | Architecture work | Gate |
|---|---|---|
| **H0** (now) | Unchanged: H0-0…H0-8 | Before the first real lead / production deploy |
| **H1** | Logical SDK boundary (`ground_core::sdk`) + close the three leaks; operation descriptions with output/errors; OpenAPI; `Ctx` middleware + spans; generated reads; semantic + renderer registries; F6–F10, F13, F15; testkit v0 (conformance, privacy scanner); tagged releases; S2 metrics | All existing modules pass conformance; no module imports outside `sdk` |
| **H2** | Configuration documents (fields, views, automations) under R1–R7; `x-ref`; due jobs; module `configuration` schemas; F16 | First CRM-type consumer |
| **H3** | Kernel nouns Party/Item/Document (ADR 0009), first business modules; extract `ground-sdk` crate (Apache) + CLA, at the first outside contribution; fleet tooling | Second real business |
| **Not planned** | Marketplace, dynamic plugins, WASM, module→module hard dependencies, microservices | Parked |

---

## 15. Open questions [Q]
1. Accept ADR 0009's "no hard module→module dependencies" over the brief's manifest? (Recommended: yes.)
2. Amend ADR 0008 to "one generic store; traits only with a second backend"?
3. Does the logical SDK boundary in H1 justify its churn before go-live, or should it wait until after launch? (Recommended: after H0, before the second module.)
4. Should adapters (providers) be Apache-2.0 like modules, so third parties can publish providers? ADR 0013 is silent.
5. The production date and H0 (`SYSTEM_ARCHITECTURE.md` §15) **still outranks everything in this file.**
