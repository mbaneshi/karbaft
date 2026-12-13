# ground — Final architecture research, stress test and review package

> **Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1).** Kept as the research record. Names are from before FD-33 (`ground` → `karb`).

> Last research round before **Architecture Baseline v1**. Research only: H0 is unchanged, and no code was changed. Snapshot `feat/phase-s2-agent` @ `98834a9`.
> Reads on top of `ARCHITECTURE_BLUEPRINT.md` (the entry point), which in turn reconciles `AUDIT.md`, `REVIEW_ROUND_2.md`, `COMPOSITION.md`, `SYSTEM_ARCHITECTURE.md`. This file **adds** what those lack and **classifies** every proposal. It does not restate them.
> Tags: **[V]** verified in the repo · **[A]** accepted (owner/ADR) · **[P]** proposal · **[K]** from prior knowledge of another system, **not re-verified against its sources this session** · **[Q]** open.
> Verdicts: **Accept · Preserve · Amend · Defer · Reject**.

---

## 0. New repository facts found in this round [V]

| # | Fact | Consequence |
|---|---|---|
| N1 | `pack::apply` (`server/src/pack.rs:104-`) is **add-only**: theme, brain, pages and posts are written only when absent (`version == 0`); otherwise reported `Kept`. No merge or upgrade path | Pack upgrades for customized instances don't exist (Part C #4). This is the right default and the seed of the layering model (§A4) |
| N2 | **`export manifest` does not exist.** CLAUDE.md says "`export manifest` writes state back"; there's no such command in `main.rs` | Docs-vs-code contradiction; portability (§A9) has no export path |
| N3 | Schema migrations are `sqlx::migrate!` over 8 numbered SQL files (kernel tables); **entity tables are created at boot** with `CREATE TABLE IF NOT EXISTS` (`entity/mod.rs:260`) and store JSON | Entity schema changes need no DDL; data evolution is a JSON concern (§A3) |
| N4 | Outbox: `MAX_ATTEMPTS = 6`, backoff, lease, terminal `failed` status (`outbox.rs:20-22, 92-153`) | A dead-letter state exists; it is invisible (no alert, no UI) |
| N5 | Jalali formatting is in the **dashboard** (`web/dashboard/src/lib/jalali.ts`, `Intl` `fa-IR-u-ca-persian`). Storage is UTC ISO-8601. Public-site date rendering wasn't found | Time model is sound (UTC store, Jalali present); public-theme dates are [Q] |
| N6 | No money, quantity or address type exists anywhere | §A6 starts from zero; first consumer is commerce (H3) |
| N7 | `LeadStatus` is a closed Rust enum (`new/contacted/won/lost`) with no transition rules | The first state machine has no guard today; acceptable for leads |

---

## Part A — Blind spots (15)

Each row gives the current state, the proposal and the verdict. "Now" = decide before Baseline v1; "Later" = decide with its first consumer.

### A1. Metamodel and self-description — **Critical**
- **Current [V]:** four levels already exist, though unnamed:
  - **metamodel** = the Rust traits `Entity`, `Command`, `SettingsGroup`, `Module` and capability traits;
  - **application model** = their impls (`Lead`, `Page`…);
  - **configuration** = settings groups, enabled modules, pages/blocks;
  - **instances** = rows.
  Self-description is per registry (`/v1/schema`, `/v1/commands`, `/v1/modules`, `/v1/agent/tools`).
- **Gap:** no single description; configuration isn't described by the metamodel (settings groups are, but pages/forms bindings aren't validated as a whole); no "validate before activate" for an application.
- **Proposal [P]:**
  - one `GET /v1/describe` (`COMPOSITION.md` §5), permission-filtered;
  - **static vs runtime rule:** the metamodel is **static** (Rust, release-only); application-model *extensions* (fields, views, automations) are **runtime** documents validated against the static metamodel;
  - configuration is changed **only** through governed operations (`settings.update`, future `config.*`), which already holds for settings [V].
- **Verdict:** **Accept** the four-level vocabulary and the static/runtime rule now; `/v1/describe` in H1.
- **Simpler alternative rejected:** a metamodel stored in the DB ("everything is a DocType", see Frappe in Part B). It would make Rust types second-class.

### A2. Ownership and bounded contexts — **Critical**
- **Accepted [A]:** ADR 0009:
  - kernel holds shared nouns (Party, Item, Document, RecRef);
  - modules own prefixed tables;
  - extension tables, not ALTER;
  - modules depend on capabilities, not modules;
  - disabling hides, never deletes.
- **Missing contract:** who may *extend* an entity, and what removal does to extensions.
- **Proposal [P]:**
  - **Owner** = the module (or kernel) that defines the type; only it writes the base row and its invariants.
  - **Extenders** add *namespaced* fields in their own extension table (`crm_party_ext`), written only through their own operations, validated by their own `check`. They may add constraints **only on their own fields**.
  - **Reads across modules** go through generated read operations, never SQL (fitness F9).
  - **Removing an owner** with live extenders is refused at boot/disable (the dependency is known from the extension declaration).
  - **Removing an extender** hides its fields; data is kept until an explicit purge.
- **Verdict:** **Accept** now (it's ADR 0009 made precise); implement with the first kernel noun (H3).

### A3. Schema evolution and compatibility — **Critical**
- **Current [V]:** kernel SQL migrations are forward-only; entity data is JSON validated on write; old rows are **not** re-validated on read [I: reads deserialize via `canonical`, so a removed required field would fail to read].
- **Proposal [P]: compatibility policy, one row per contract:**

| Contract | Compatible (minor) | Breaking (major) | Mechanism |
|---|---|---|---|
| Kernel SQL | Add table/column/index | Drop/rename/retype | Forward-only migrations; never edit a released file; F8 fixture DBs |
| Entity schema | Add optional field; widen enum; relax constraint | Remove/rename field; make optional required; narrow enum | `#[serde(default)]` for new fields; **rename = add new + `upgrade(data)` hook + keep reading old for one major**; per-type `SCHEMA_VERSION` stored per row |
| Operation input | Add optional input | Remove/rename/require | Versioned names for breaks: `contacts.merge` → `contacts.merge.v2`, old kept one major |
| Operation output | Add field | Remove/rename | Same |
| Events | Add payload field | Anything else | Event `v` field; consumers ignore unknown fields |
| SDK | Additive | Signature change | semver on the SDK crate; `sdk = "^1"` checked at boot |
| HTTP API | Additive | Removal | `/v1` frozen; deprecation header + one major |
| UI bindings | — | Referenced field removed | R5 (`COMPOSITION.md`): validation at activation lists every binding to a removed name |
| Configuration | New optional parameter | Removed parameter | Pack/config documents carry the module version they target; the upgrade check reports orphans |

The `contacts v2.0` example (`name` → `first_name` + `last_name`) is a **major** with an `upgrade(data)` that splits on first space. Forms and views bound to `name` are reported at upgrade time, and nothing silently breaks.
- **Verdict:** **Accept** the policy now (it's documentation plus F6/F8); `SCHEMA_VERSION` + `upgrade` hook **Defer** to the first breaking entity change.

### A4. Configuration layering — **Critical**
- **Current [V]:** two effective layers: compiled defaults (`SettingsGroup` defaults) and the instance's stored settings; packs seed add-only (N1).
- **Proposal [P]: four layers, one rule:** `platform default < module default < pack < instance override`; user preferences are separate (presentation only, never business behaviour).
  - **Stored as:** each instance keeps only its **overrides** plus the **pack version** it was seeded from, *not* a resolved copy. Resolution happens at read time and is cached.
  - **Upgrade** = a three-way diff per stable key (old pack, new pack, instance override):
    - unchanged by the business → takes the new pack value;
    - overridden → kept, and a **conflict is reported** when the pack also changed it;
    - the result is shown as a changeset preview (the existing approve flow).
  - **Stable identifiers:** every pack item has a slug/key. Pages already do [V].
- **Simpler alternative:** today's add-only seeding plus a manual diff report. **That is enough until the second pack version ships.**
- **Verdict:** **Accept** the layering rule and the "store overrides, not resolved values" principle now; the three-way upgrade is **Defer** (first pack v2). Note: settings today store *whole groups*, not per-key overrides [V]. Moving to per-key overrides is an **Amend** to schedule before pack v2.

### A5. State machines and invariants — **Critical**
- **Current [V]:** invariants live in `Entity::check` (pure) and in commands; no transitions (N7).
- **Proposal [P]:** `const TRANSITIONS: &[(&str from, &str to, &str command)]` on the entity. `validate` rejects a status change not in the table **unless it comes from the named command**. Guards stay Rust inside that command. Side effects travel as outbox or events within the same transaction. Approvals = command autonomy `Ask`.
- **Configurable:** labels, which transitions a role may run, and *thresholds* used by guards (e.g. an approval above X). **Never configurable:** the transition graph of financial documents, and guards.
- **Verdict:** **Accept** the shape; **Defer** the implementation to the first entity with a guarded transition (orders/invoices). A generic workflow engine: **Reject**.

### A6. Semantic foundations — **High**

| Concept | Proposal [P] | Verdict |
|---|---|---|
| Money | Integer **rials** (`i64`) in storage and API; toman is **display only** (`÷10`, a per-site setting); no floats anywhere; rounding policy per tax rule (Moadian), half-up at the document line | Accept now (cheap to state, very costly to change later) |
| Time | UTC ISO-8601 stored [V]; Jalali in presentation [V]; `Asia/Tehran` the default site timezone for scheduling and date-only business fields; **date-only fields stored as `YYYY-MM-DD` Gregorian**, displayed Jalali | Accept |
| Identity | UUIDv7 internal ids [V]; **business identifiers** (invoice numbers, national id) are separate fields with per-type uniqueness and gap rules; external ids in a `(system, id)` map per entity | Accept rule; build with commerce |
| Phone | One normalizer (H0-2) | Accept (in H0) |
| Quantity | `{value: decimal-string, unit}` with a unit registry; arithmetic only between the same dimension | Defer (first inventory consumer) |
| Address | Structured Iranian address (province, city, …, postal code 10 digits) + free text | Defer (first delivery or invoice consumer) |
| Geometry | — | Defer (no consumer) |
| Documents/files | Storage port (ArvanCloud object storage / local dir onprem), content-addressed, owned by a record | Defer (first upload consumer) |

### A7. Extension trust and isolation — **Critical**
**The honest boundary [P/V]:** a native Rust module runs in the process with full authority. The SDK prevents *mistakes*, not *malice*. Therefore:

| Tier | Trust | Boundary | Status |
|---|---|---|---|
| Native modules | **Reviewed code only**: first-party, or third-party merged after code review and the CLA | Code review + `cargo deny` (advisories, licences, allowed sources) + `Cargo.lock` + reproducible tagged build | Accept |
| Declarative extensions (fields, views, automations, packs) | Untrusted input | Schema validation against the static metamodel; R1–R7; can only name registered operations, which run under policy | Accept |
| Sandboxed (WASM) | — | Parked [A] | Defer |
| External integrations | Untrusted network clients | Scoped service tokens + same policy + rate limits | Defer to first client |

**Supply chain [P]:**
- `cargo deny` with `[sources] allow-git = []` plus explicit allowlists;
- `pnpm audit --prod`;
- vendored dashboard assets (already [V]);
- signed tags for releases (`git tag -s`), with deploy refusing unsigned tags in production (deferred until there's a second maintainer).

**Verdict:** **Accept** the tier table now. It also answers "who may publish executable code": **nobody outside review**.

### A8. Failure semantics — **Critical**
- **Current [V]:**
  - business mutation + audit + outbox intent are one transaction;
  - delivery is async and at-least-once with 6 attempts, backoff and a lease, ending in terminal `failed` (N4);
  - provider errors are typed (`CapabilityError`: transient vs permanent) and drive failover;
  - agent provider timeouts exist (`timeout_secs`).
- **Accepted rule [P]:** **a side effect never fails a committed business operation.** In the brief's example, the order stays confirmed, the SMS row retries, and after exhaustion it goes `failed` → visible.
- **Missing contracts [P]:**
  - **Dead letters:** `failed` outbox rows surface in the dashboard plus a metric (`SYSTEM_ARCHITECTURE.md` §10), with a "retry" command.
  - **Idempotent delivery:** messages carry the outbox id as a dedupe key where the provider supports it.
  - **Inbound uncertainty** (payments, Part C #9): every external call that moves money records a **pending intent row first**, in its own transaction, then calls out; the outcome is reconciled by the callback **or** by a polling job that queries the provider by our reference. The provider's idempotency key = our intent id. This is the one place a new mechanism is required (with Zibal).
  - **Cancellation:** request-scoped. A dropped HTTP request doesn't roll back a committed transaction; that's standard and documented.
  - **Backpressure:** bounded outbox batch [V]; per-user chat limit (S2 gap).
- **Verdict:** **Accept** the rule and the intent-row pattern now (documented); implement dead-letter visibility in H1, payment intents with Zibal (H3). Durable workflow engine (Temporal-style): **Reject** for now. The outbox plus intent rows cover every listed scenario.

### A9. Portability and exit — **High**
- **Current [V]:** one data dir = DB + config. Moving instances (cloud ↔ onprem) = copy that dir (same binary, both targets [A]). **No export** (N2).
- **Proposal [P]:** `ground export <dir>`, four parts:
  1. `definition.json`, generated from `/v1/describe`;
  2. `config.json`: settings, enabled modules, pages/blocks, the same shape as a pack, so **export → apply round-trips** and fulfils CLAUDE.md's "export manifest";
  3. `data/`: one NDJSON file per entity type, plus a sanitized `events.ndjson`, plus `audit verify` output;
  4. `assets/`.

  Secrets are excluded, with a list of the names that need re-entering. Export of personal data is itself an audited event [A: CLAUDE.md].
- **Verdict:** **Accept**; build it in H1 *as the config half first*, since it closes the CLAUDE.md contradiction and gives backups a human-readable form.

### A10. Extension conflicts — **High**
- **Proposal [P]** (follows from A2):
  - fields are namespaced by extender (`crm.classification`, `finance.credit_limit`), so **no two modules can claim the same key**;
  - UI contributions are declared slots (detail-page sections, list columns, actions) rendered in a deterministic order (module order, then declared priority);
  - two modules adding a section to the same slot both appear; nothing overrides another module's contribution. Overriding is **not offered** (the main source of conflicts in WordPress/Odoo-style ecosystems [K]).
- **Verdict:** **Accept** namespacing and "append-only contributions, no overrides"; **Defer** the slot mechanism to the first extender (H3).

### A11. Resources and capacity — **High**
- **Measured [V/D]:** M1 only: 11.9–16.3 MB RSS; 19 MB image. **Nothing for S1/S2**.
- **Proposal [P]:**
  - re-measure S2 now (the CLAUDE.md rule);
  - add disk-per-instance (DB, WAL and backups) and SQLite write throughput (`oha` on the form endpoint);
  - an AI token and latency budget per site from `agent.turn` metadata [V: stored].
  - **Capacity rule of thumb [H]:** at ~20–50 MB RSS, RAM isn't the constraint for hundreds of instances on one VM. **Disk for backups and the AI budget are.**
  - Plan from measured numbers, not the brief's calculator.
- **Verdict:** **Accept** the measurement list; no distribution decision until those numbers exist.

### A12. Developer and agent experience — **High**
- **Current [V]:**
  - the `faq` module is the proof that a module touches no core file (Phase E exit);
  - `just` tasks, `build_app_with`, fakes and contract suites exist;
  - no "new module" template or guide.
- **Proposal [P]:**
  - `examples/module-template/`, a copy of `faq` reduced to one entity and one command with its conformance test;
  - `docs/guides/first-module.md`, about one page;
  - the testkit conformance (`ARCHITECTURE_BLUEPRINT.md` §9).

  For agents, the generated `/v1/describe` plus `CLAUDE.md` plus the template is the whole context. **Success test:** a fresh coding agent, given only those three, adds a module that passes conformance without touching core. Run it as an experiment, not a promise.
- **Verdict:** **Accept**; H1, after the SDK boundary.

### A13. Documentation authority — **High**

| Level | Files | Rule |
|---|---|---|
| Constitution | `PRINCIPLES.md`, `CLAUDE.md` hard constraints, kernel invariants K1–K6 | Changes need an ADR |
| Decisions | `docs/adr/*` | Immutable once accepted; amend by a new ADR |
| Architecture | `ARCHITECTURE_BLUEPRINT.md` + this file → **merged into one `ARCHITECTURE.md` at Baseline v1**; `AUDIT.md`, `REVIEW_ROUND_2.md`, `COMPOSITION.md`, `SYSTEM_ARCHITECTURE.md` become `docs/architecture/history/` | One current source |
| Specs/plans | `docs/superpowers/specs|plans` | Per phase |
| Generated reference | `/v1/describe`, OpenAPI, `module.lock.json` | Never hand-written |
| Guides | `docs/guides/` | Examples, checked by CI where possible |

**Verdict:** **Accept**. The move into `history/` happens in the Baseline v1 PR.

### A14. Build vs adopt [V/P]

| Area | Today | Verdict |
|---|---|---|
| Governance, execution, composition, semantic contracts | Ground | Preserve |
| HTTP (axum), DB (SQLite + sqlx), JSON Schema (`jsonschema`, `schemars`), crypto (`argon2`, `sha2`), logs (`tracing`) | Adopted [V] | Preserve |
| Telemetry export | — | Adopt `tracing-opentelemetry` when there's a collector | Defer |
| Package resolution | Cargo | Preserve; no own resolver (Reject) |
| Jalali | `Intl` in the browser [V] | Preserve; server-side Jalali (public theme) adopt a crate when needed |
| Background jobs | Own outbox [V] | Preserve: it's ~200 lines and transactional with our DB, which no external queue gives |
| Infra automation | shell + compose [V] | Preserve until >3 hosts |
| UI accessibility primitives | Own Svelte components | Amend: adopt a headless primitives library only if dialogs/menus multiply [Q] |

### A15. Comparative research → Part B.

---

## Part B — Comparative mechanisms [K]

**Source caveat:** these come from prior knowledge, **not** from a fresh source-level read this session. Before any "Adopt" becomes a decision, verify the claim against the project's own docs.

| System | Mechanism | Problem it solves | Cost | ground has it? | Verdict |
|---|---|---|---|---|---|
| Odoo | Module `depends` + model `_inherit` (any module can extend/override any model and view via XPath) | Deep customization | Fragile upgrades; override order bugs; tightly coupled modules | Partly (extension need) | **Reject overrides; adapt** extension as namespaced fields (A2/A10) |
| Frappe | DocTypes: metadata in the DB drives tables, forms, permissions, REST | Fast CRUD apps without code | Business logic in hooks/strings; types weak | Yes (runtime fields) | **Adapt**: runtime *extensions* to Rust types, never a DB-defined core (A1) |
| Drupal | Config management: export config to YAML, import with diff, config entities with stable UUIDs | Moving configuration between environments | Large surface | Yes (packs) | **Adopt** the idea: export/apply round-trip + stable keys (A4, A9) |
| WordPress | Hooks (actions/filters) | Extension without core edits | Global mutable pipeline; order-dependent; untyped | Yes | **Reject** filters; ground's typed events + capabilities cover it |
| VS Code | Manifest *contribution points* + activation events | Declarative, inspectable extension surface; lazy loading | Points must be designed up front | Yes (UI slots) | **Adopt** contribution points for UI slots (A10); activation events: Reject (compiled in) |
| Cargo | Lockfile, semver resolution, features | Reproducible builds | — | Yes | **Preserve** (use it as the package system) |
| Kubernetes | Desired state + reconcile loop | Converging real state to declared state | Controller complexity | Partly (boot reconciliation of modules [V]) | **Adapt** narrowly: `pack apply` = reconcile with preview; no controllers |
| Terraform | `plan` then `apply`, a dependency graph, provider plugins | Safe, previewable change | State-file management | Yes | **Preserve**: already `--dry-run` + changeset preview [V] |
| Nix | Hermetic builds | Reproducibility | Learning curve | Partly | **Reject**; `--locked` + pinned toolchain [V: `rust-toolchain.toml`] + tagged image is enough |
| n8n | Typed nodes wired into graphs | User-built workflows | A programming language for end users | — | **Reject** (`COMPOSITION.md`: fixed automation shape) |
| Backstage | Software catalog + templates | Discoverability across many services | A whole portal | Partly (fleet inventory) | **Defer**: a fleet inventory file covers it |
| Temporal | Durable execution, replay | Long-running multi-step processes with failures | A separate cluster | Not yet | **Reject** now; outbox + intent rows (A8). Revisit if a process spans days with many external steps |

---

## Part C — Stress tests

Legend: ✅ supported · 🟡 partially · ❌ unsupported · ⬜ not yet designed (only if this round didn't design it).

| # | Scenario | Trace (abridged) | Status | Gap → where it's closed |
|---|---|---|---|---|
| 1 | Independent module dev | Crate outside the repo depends on `ground-core` via git; host adds it; `faq` proves no core edits [V] | 🟡 | Depends on the AGPL core (licence), leaky surface → SDK boundary (H1), template (A12) |
| 2 | Publish + install | Tag → host `Cargo.toml` → tagged build → migrations at boot → `modules.set_enabled` [V] | 🟡 | `sdk` range check at boot; module lock (H1) |
| 3 | Runtime custom field | — | ⬜→designed | `extra` column + field docs + `x-type` (Round 2 §F, `COMPOSITION.md`) — H2 |
| 4 | Upgrade 100 customized instances | Pack is add-only (N1), so upgrades never clobber, but also never deliver | 🟡 | Per-key overrides + three-way diff preview (A4), fleet loop (`SYSTEM_ARCHITECTURE.md` §8) |
| 5 | Remove a field used by views and agents | Bindings by name (R1); activation re-validation lists dependents | ⬜→designed | `/v1/describe` reverse index + R5 (H1/H2) |
| 6 | Replace SMS provider | Capability trait + contract suite + ordered failover [V]; config change, restart | 🟡 | Kavenegar crate missing; live reload via Connections page (ADR 0019) |
| 7 | Last item, two buyers | `BEGIN IMMEDIATE` serializes writers [V]; stock check inside the tx; ledger rows (ADR 0009 rule 4) | ✅ by construction | Needs the inventory module (H3) and an F3-style concurrency test |
| 8 | Crash mid-confirm | SQLite atomic rollback [V]; outbox lease re-delivery [V]; changeset `partial` possible | 🟡 | Atomic changesets `run_in(tx)` (Round 2 D4, H1) |
| 9 | Payment succeeded, response lost | — | ⬜→designed | Intent row + reconcile by reference (A8), with Zibal (H3) |
| 10 | Unauthorized agent op | Policy ✓; structural autonomy gap [V] | 🟡 | **H0-1** |
| 11 | Erasure request | Purge exists; values persist in events/outbox/WAL [V] | ❌ today | **H0-3 + H0-4** (approved) |
| 12 | Incompatible module version | Cargo fails the build for SDK-incompatible code; no runtime check | 🟡 | `sdk` range in the module contract (H1); boot refusal |
| 13 | Cloud → onprem | Same binary [A]; copy the data dir [V] | ✅ manual | `ground backup` (H0-6) makes it one command; export (A9) |
| 14 | Broken migration released | Forward-only; no fixture tests; no pre-deploy backup | ❌ | F8 fixtures (H1); pre-deploy `VACUUM INTO` + redeploy previous tag (H0-6 + `SYSTEM_ARCHITECTURE.md` §11) |
| 15 | 500 instances | Per-instance RSS ~15 MB at M1 [V]; no fleet tooling | 🟡 | Measure S2 (A11); fleet inventory loop |
| 16 | Two modules extend one entity | Rules designed (A2/A10); no kernel noun yet | ⬜→designed | H3 with Party |
| 17 | Internet outage | onprem target [A]; local LLM is first-class in CLAUDE.md, **not built** [V: only `openai_compat`, though it can point at a local OpenAI-compatible server [I]]; outbox retries 6× then `failed` | 🟡 | Local model config + longer retry horizon for onprem (setting); dead-letter retry (A8) |
| 18 | New coding agent joins | CLAUDE.md + docs; many overlapping architecture docs | 🟡 | Doc consolidation (A13), template + describe (A12) |
| 19 | Total server loss | Only the nightly pull of staging to a dev machine [V] | ❌ | H0-6 + off-host copy inside Iran [Q owner] + restore test F5 |
| 20 | Process change without code | Settings, pages, brain, autonomy configurable [V]; no fields/views/automations | 🟡 | H2 configuration documents under R1–R7 |

**Totals:** ✅ 2 · 🟡 11 · ❌ 3 (all three already scheduled: H0-3/4, H0-6, F8) · ⬜→designed 4.

**No scenario required a new framework.** The only genuinely new mechanism is the **payment intent row** (#9).

---

## Part D — Simplification audit

Every abstraction proposed across all five documents is listed here.

| Proposal | Problem it solves | Consumer | Existing alternative? | If deferred | Necessity test | Verdict |
|---|---|---|---|---|---|---|
| `ground-sdk` crate | Licence boundary; leaks | Outside module authors | Logical `core::sdk` re-export | Nothing breaks until outside code | First outside PR | **Amend → logical boundary H1; crate Defer** |
| Opaque `Tx` for hooks | Modules writing raw SQL | leads | — | Privacy/audit bypass stays possible | F2/F3 conformance on hooks | **Accept (H1)** |
| `/v1/describe` | One self-description | agent, dashboard, export, binding validation | Five endpoints | Bindings unvalidated | Form-target defect reproduces | **Accept (H1)** |
| OpenAPI generation | External clients | None today | `/v1/describe` | Nothing | First external client | **Defer** (overrides `SYSTEM_ARCHITECTURE.md` §2, which put it in H1) |
| Output schemas + error codes on ops | Contract tests, agent | agent, snapshot test | — | Drift is silent | F6 | **Accept (H1)** |
| `Ctx` middleware + spans | Uniform context/tracing | every request | Per-handler code | No request ids | One test | **Accept (H1)** |
| `/metrics` endpoint | Fleet monitoring | operator | Logs | Blind fleet | Second production instance | **Defer** to the second instance |
| Semantic type registry (`x-type`) | Validation and rendering drift | validate, dashboard, redactor | 4 phone copies | Duplication grows | H0-2 phone | **Accept** (starts in H0-2 with one type) |
| Renderer registry (dashboard) | Unknown widgets fall back silently | dashboard | `SchemaForm` switch | Silent text box | F10 | **Accept (H1)**, a map, not a framework |
| Configuration documents (fields/views/automations) | No-code change | owners, agent | Settings groups | Code per business | First CRM consumer | **Defer → H2** |
| Per-key settings overrides | Pack upgrades | packs | Whole-group settings | No pack v2 | Pack v2 | **Defer** |
| State-machine `TRANSITIONS` const | Guarded lifecycles | orders/invoices | `check` | — | First guarded entity | **Defer** |
| Payment intent rows | Uncertain outcomes | payments | — | Lost payments | Zibal integration | **Accept (with Zibal)** |
| Testkit conformance | Uniform verification | every module | Ad hoc tests | Inconsistent modules | Second module author | **Accept (H1), small** |
| Module contract `module.lock.json` | Contract drift | CI | `/v1/modules` | — | F16 | **Defer** until modules are published outside |
| Fleet inventory | Many instances | operator | Manual | — | Third instance | **Defer** |
| AI gateway service | Shared budgets | ADR 0019 metering | In-process provider | Per-site keys | Metered billing starts | **Defer** |
| Private Cargo registry | Distribution | outside authors | Git tags | — | First outside module | **Defer** |
| WASM, dynamic libs, microservices, workflow engine, DSL, graph DB, Redis, OTel collector, Kubernetes, Nix | — | — | — | — | — | **Reject** |

**Net change to earlier documents:** OpenAPI moves H1 → Defer; `/metrics` H1-adjacent → Defer; `module.lock.json` → Defer. **H1 becomes smaller.**

---

## Part E — Review package

### E1. Current architecture
- **What exists:** `AUDIT.md` + §0 above.
- **Graphs:** `ARCHITECTURE_BLUEPRINT.md` §2.

### E2. Target architecture
Six systems, the brief's grouping, accepted as a *reading order*, not as packages:

| System | Contents | Primary document section |
|---|---|---|
| Foundation | Metamodel levels, semantic types, ids, money/time | A1, A6 |
| Execution | Command pipeline, transaction + audit + outbox, policy, autonomy | `SYSTEM_ARCHITECTURE.md` §3 |
| Extension | SDK boundary, modules, capabilities, ownership | Blueprint §3–§5, A2, A7 |
| Composition | Grammar R1–R7, configuration layering, packs | `COMPOSITION.md` §6, A4 |
| Engineering | Testkit, fitness F1–F16, compatibility, docs | A3, A13, Blueprint §11 |
| Operations | Backup, deploy by tag, measurement, fleet | `SYSTEM_ARCHITECTURE.md` §10–§11, A11 |

### E3. Invariants for Baseline v1 (Accept)
1. **K1–K6** (Round 2) plus the **privacy allowlist** for audit payloads.
2. Every mutation goes through `Commands::run`; agents default to `Ask`.
3. A side effect never fails a committed business operation; external effects go via the outbox or intent rows.
4. Configuration only binds registered names (R1–R7); the metamodel is static, extensions are runtime.
5. Modules depend on the SDK/kernel and capabilities, never on other modules' code or tables; extensions are namespaced and append-only.
6. Money is integer rials; time is stored UTC and shown Jalali.
7. Forward-only, additive migrations; breaking changes follow the compatibility table (A3).
8. Native code is trusted only after review; declarative extensions are untrusted input.
9. One binary, two targets; no foreign runtime dependencies.
10. Generated references are never hand-written.

### E4. Open decisions for the founder
1. **Production date (~2026-12-11) vs H0.** Still the most urgent item; unchanged from the previous two rounds.
2. PR #11: merge into `dev`, or stack H0-1 on it.
3. Toman vs rial **display** default per site (storage is rials regardless).
4. Off-host backup target inside Iran and RPO.
5. ADR 0009 over module→module dependencies; amend ADR 0008 (`ARCHITECTURE_BLUEPRINT.md` §15).
6. Whether third-party native modules are accepted at all before a second maintainer exists (A7).
7. Local LLM: which runtime counts as "first-class" for onprem (scenario #17).

### E5–E9. Boundaries, rules, lifecycle, compatibility, trust
- **E5–E7:** Blueprint §3, §2.4/§2.5 + A2, Blueprint §7 + §12.
- **E8:** A3.
- **E9:** A7.

### E10. Challenge matrix
Part C.

### E11. Fitness functions
F1–F16 (`SYSTEM_ARCHITECTURE.md` §12, Blueprint §11), plus:
- **F17:** compatibility check. The entity schema diff versus the last tag must be additive, unless the major version was bumped.
- **F18:** export → apply into an empty instance reproduces the configuration.

### E12. Roadmap (net of Part D)
- **H0:** unchanged.
- **H1, after launch:**
  - logical SDK boundary + opaque `Tx`;
  - `/v1/describe`;
  - output schemas and error codes on operations;
  - `Ctx` middleware + spans;
  - `x-type` + renderer registries;
  - testkit conformance;
  - dead-letter visibility;
  - config export;
  - atomic changesets;
  - F6–F10, F13, F17, F18;
  - S2 metrics;
  - deploy by tag;
  - doc consolidation into `ARCHITECTURE.md`.
- **H2:** configuration documents (fields/views/automations), `x-ref`, due jobs.
- **H3:** kernel nouns, extension slots, state machines, money in documents, Zibal with intent rows, Kavenegar, fleet inventory.

### E13. Non-goals (Reject / Defer)
- **Reject:** WASM (parked); dynamic libraries; microservices; workflow engine; end-user DSL or node graphs; graph database; Redis; Kubernetes; Nix; WordPress-style filters; Odoo-style overrides; a DB-defined core metamodel; a custom package resolver.
- **Defer:**
  - OpenAPI;
  - `/metrics`;
  - private registry;
  - AI gateway service;
  - fleet tooling;
  - three-way pack upgrade;
  - quantities, addresses, geometry, files;
  - module lock files.

### Contradictions found and how they resolve
| Contradiction | Resolution |
|---|---|
| CLAUDE.md "`export manifest` writes state back" vs no such command (N2) | Build config export in H1 (A9); until then, the CLAUDE.md line is aspirational |
| CLAUDE.md "local model first-class" vs only an OpenAI-compatible client | Treat a local OpenAI-compatible server as the local model [Q: verify with a real local runtime] |
| ADR 0008 per-module repository traits vs one generic store | Amend ADR 0008 |
| `SYSTEM_ARCHITECTURE.md` OpenAPI in H1 vs this Part D | This file wins: Defer |
| The brief's module→module dependencies vs ADR 0009 | ADR 0009 wins |

---

## Closing
The architecture answers the brief's ten questions with existing mechanisms plus the H1 list; nothing here needs a new runtime. **Recommendation: freeze Baseline v1 from §E3 + §E12 after the founder answers §E4, and stop architecture research until H0 has shipped and H1 has a real second consumer.**
