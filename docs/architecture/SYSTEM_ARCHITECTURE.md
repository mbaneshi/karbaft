# ground — System architecture and engineering blueprint

> **Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1).** Kept as the research record. Names are from before FD-33 (`ground` → `karb`).

> Research and design. H0 scope is unchanged, and no code was changed. Snapshot `feat/phase-s2-agent` @ `98834a9`.
> Builds on `AUDIT.md` (what exists), `REVIEW_ROUND_2.md` (decisions, H0) and `COMPOSITION.md` (component grammar). Facts already established there are referenced, not repeated.
> Tags: **[V]** verified · **[D]** documented · **[I]** inference · **[R]** recommendation · **[H]** hypothesis · **[O]** owner decision.

## 0. Position

ground's architecture is already the one the brief describes: a **modular monolith** with **ports and adapters** for providers, a **command pattern** with a central execution path, a **unit of work** per command (row + audit + outbox in one transaction), a **transactional outbox**, and **registries** for discovery. Nothing in the twelve areas calls for replacing a pattern.

The gaps are **operational and contractual**:
- no request IDs or tracing;
- no published output or error contracts;
- no OpenAPI;
- deploys rebuild instead of promoting a tested artifact;
- no dependency scanning;
- no restore test;
- metrics measured only at milestone M1.

**Most urgent finding [V/D]:** `docs/metrics.md` names a production Arvan VM "from ~2026-12-11". That is four days away. H0-0 (PR #14) blocks a lead-accepting deploy until H0-3 lands. Either that date moves, or H0-1…H0-6 must land before it. **[O]**

---

## 1. Component model
**Covered in `COMPOSITION.md` §1–§6.** Summary: shared description vocabulary exists (name, label/description, JSON Schema, permission); output contracts and versions are missing; minimal grammar of seven nouns, five binding kinds and rules R1–R7. Nothing to add here.

---

## 2. API architecture

| | |
|---|---|
| **Current [V]** | `/v1`: `auth/{login,logout,me}`, `entities/{type}[/{id}[/revisions]]`, `commands[/{name}]`, `modules`, `schema`, `settings/{group}`, `agent/{tools,chat,conversations/{id}}`, `changesets[...]`; public `/`, `/blog`, `/{slug}`, form `/f/...`, `/healthz`. RFC-7807-style problems with stable `code`s (`problem.rs`); optimistic versions on entities/settings; cursor pagination on entity lists |
| **Strengths** | One generic entity surface and one generic command surface already cover data plane and control plane uniformly; per-actor discovery (`GET /v1/commands`) |
| **Gaps** | No OpenAPI document; no output schemas; error codes not enumerated per operation; no `request_id` in problems; no idempotency keys; cookie sessions only (no scoped tokens for external clients); entity list has search but no declared filters/sort; deprecation policy undefined |
| **Target [R]** | (a) **Data plane vs control plane is a permission namespace, not a URL split.** Control-plane resources (settings, modules, roles, later views/fields/automations) are ordinary entities/settings whose permissions live under `config:*`. An invoice clerk gets `invoice:*`, never `config:*`. (b) **Generate OpenAPI** from the registries at boot (schemas already exist via `schemars`), served at `/v1/openapi.json`, permission-filtered like `/v1/commands`. (c) Add `output_schema` (from `Output: JsonSchema`) and `errors: [codes]` to the operation description. (d) `request_id` in every problem and response header. (e) **Lifecycle per resource kind**, not universal CRUD: generated entities declare `DELETE: Allow \| Ask \| Never \| Reverse(op)`; posted financial records use `Never` + a reversal command |
| **Alternatives** | Separate `/v1/control/*` tree: rejected. It duplicates the generic surfaces, and the risk difference is better expressed in permissions and autonomy |
| **Contracts** | Operation description = `{id, kind, description, input_schema, output_schema, errors, permission, autonomy, transactional, idempotent, emits}` |
| **Acceptance** | An OpenAPI snapshot test fails on any unreviewed contract change; every `Problem` carries `request_id`; a clerk role sees no `config:*` operation in discovery |
| **Migration** | H1: description + output + errors + OpenAPI generation. Idempotency keys come with the first non-idempotent retryable command used by external clients (not before) |

---

## 3. Execution architecture

**Current pipeline [V]** (`AUDIT.md` §3.7):

| Stage | Where | Central? |
|---|---|---|
| Authentication | `CurrentUser` extractor (cookie → session) | ✓ per route via extractor |
| Context | `Ctx{actor, clock, ids}` built in each handler | **Duplicated** in handlers; no request id, trace or cause |
| Input validation | `EntityDef::validate`; typed `Input` deserialize | ✓ |
| Authorization | `Commands::run` policy check; **reads check ad hoc in 3 routes** | Writes ✓ / reads ✗ |
| Autonomy | `Commands::run` | ✓ |
| Business policy | `Entity::check`, per-command code | Per component (correct) |
| Approval | Changesets | ✓ |
| Transaction / audit / outbox | `EntityStore`, `SettingsStore`, by convention elsewhere | Stores ✓; hand-written commands by convention (K1 tests in H0-7) |
| Idempotency | none | ✗ |
| Error mapping | `Problem` from `CommandError` | ✓ |
| Observability | `tracing` calls ad hoc; no spans per operation | ✗ |

**Target [R], the smallest consistent contract:**
- `Ctx` gains `request_id`, `cause: Option<Cause>` (Round 2 D3) and a span. It is built **once** by an axum middleware / extractor, never by handlers, and never from client input.
- `Commands::run` opens a `tracing` span `op{id, actor_kind, outcome, ms}`, so every operation gets uniform logs and metrics without per-command code.
- Read operations go through the same `run` path (H1 generated reads), which removes the three ad hoc checks.
- **No middleware framework:** this is one function plus one extractor.

**Acceptance:**
- any operation call produces exactly one span with outcome and duration;
- a handler that builds `Ctx` by hand fails a fitness test (§12).

---

## 4. Software architecture and patterns

| Pattern | Status | Verdict |
|---|---|---|
| Modular monolith | ✓ crates + modules + one binary | Keep |
| Ports & adapters / Strategy | ✓ capability traits, provider crates, ordered failover | Keep; the model for new seams (payment, storage) |
| Command pattern | ✓ `Command`, `Commands` | Keep |
| CQRS-lite | Partial (reads ad hoc) | Finish in H1 (generated reads), not a separate read model |
| Unit of work | ✓ per command transaction | Extend to multi-op changesets (`run_in(tx)`, Round 2 D4) |
| Transactional outbox | ✓ | Generalize to due jobs when retention/invoices need them |
| Registry | ✓ five registries | Unify the *description*, not the registries |
| Dependency injection | ✓ constructor-injected `Arc<dyn …>` (`AppState`, `build_app_with`) | Keep; no DI container |
| Repository | `EntityStore` is a generic repository | **Don't add per-entity repositories:** the generic store plus hooks is enough until a module needs custom queries |
| DDD | Partial: entities + `check` invariants; no aggregates | Introduce aggregate boundaries only with orders/invoices (a line belongs to its order: one store write) |
| State machine | None (lead status is a free enum) | Add per entity when a transition carries rules (orders, invoices, appointments). A declared `TRANSITIONS: &[(from, to, command)]` checked in `validate` is enough |
| Specification | None | Defer: Rust predicates in `check` suffice |
| Composite | ✓ page sections/blocks, nested SchemaForm | Keep |
| Hexagonal / clean layering | Domain logic lives in `Entity::check` and commands, mixed with sqlx in stores | **Don't restructure:** SQLite is not a swappable detail here (ADR 0008 hides SQL behind traits already). Keep domain rules pure functions where cheap (as `site/edit.rs` does) |
| Event sourcing, microservices, workflow engine, universal repository | Absent | Keep absent |

---

## 5. Data architecture
**Covered:** `AUDIT.md` §3.3, `REVIEW_ROUND_2.md` §E/§F, `COMPOSITION.md` §2.

**Additions:**
- **Module data ownership [R]:** a module writes only its own tables (`<module>_<type>`) and reads others only through generated read operations. Fitness test: no `FROM <other_module>_` in a module crate's SQL (there is none today [V]).
- **Logical areas** (system / configuration / domain / operations / governance) map to table prefixes, not separate files. One SQLite file per business stays.
- **Migrations:** forward-only and additive. **Add migration tests** that open a stored fixture DB from each released version (`v0.1.0` first) and run the current binary against it. None exist today [V].
- **References:** `x-type: ref` validated in `EntityDef::validate` (existence check in the write transaction) when the first two linked entities exist (H2).

---

## 6. UI architecture
**Covered:** `REVIEW_ROUND_2.md` §G, `COMPOSITION.md` §3-C/D.

**Addition:** the dashboard consumes **only** operation descriptions and entity schemas from `/v1`. That is already true [V: ADR 0007 consistency check], and it should stay a fitness test (no hard-coded command names in Svelte except the agent card; that one is listed as an exception).

---

## 7. Caching and performance

| | |
|---|---|
| **Current [V]** | No HTTP caching headers on public pages or static assets (only `no-store` on previews); schemas and validators compiled once at boot (in-memory); site settings in `ArcSwap` (live reload); public pages re-query SQLite per request; dashboard SPA assets embedded |
| **Measured [D]** | M1 only: 11.9–16.3 MB RSS; p99 2.9 ms local. **Not re-measured for S1/S2** (`docs/metrics.md`) |
| **Target [R]** | (1) `Cache-Control: public, max-age=31536000, immutable` for hashed dashboard assets; `ETag` (version-based: `max(updated_at)` of the page + theme version) with `If-None-Match` → 304 for public pages; `no-store` for `/v1`. (2) Keep per-request SQLite reads: at this scale a page read is sub-millisecond; a page cache adds invalidation risk for no measured gain. (3) Re-measure RAM and latency for S2 now and at the end of each phase (the existing metrics rule) |
| **Not now** | Redis, query caching, CDN purging logic (ArvanCloud CDN can respect `ETag`/`Cache-Control` without code) |
| **Acceptance** | Static asset responses carry `immutable`; a second public page request with `If-None-Match` returns 304; metrics table has an S2 row |

---

## 8. Distribution and scalability

| Stage | Status | Recommendation |
|---|---|---|
| 1. One process, one business, one SQLite | ✓ current | Stay here for H0–H2 |
| 2. Fleet of independent instances, central management | Partial: `deploy.sh`, per-site TOML, `ground pack apply`. No inventory or bulk upgrade | **Next operational investment after launch:** a fleet inventory file (site → host, version, backup status) + `deploy.sh` looping over it, with health and restore checks |
| 3. Selective extraction | None | Only the **AI gateway** has a near-term reason (shared AvalAI budget and metering across sites, ADR 0019). Media and search wait for a measured need |

**Consistency model [R]**, recorded as a decision:
- strong, single transaction for every business mutation plus its audit and its outbox intent;
- eventual for delivery (Bale/SMS), analytics, and agent recommendations;
- no cross-instance transactions, ever.

**Backpressure:** outbox batch 20 / 5 s and the per-IP form limiter exist [V]. Add a per-user limit on `/v1/agent/chat` (S2 gap) and an outbox depth metric.

---

## 9. Security
**Covered:** `AUDIT.md` §3.6/§6, `REVIEW_ROUND_2.md` §D/§E.

**Threat boundaries and known bypasses [V/I]:**

| Boundary | State | Action |
|---|---|---|
| Visitor → intake | Visitor actor limited to `<target>.intake`, rate-limited, honeypot ✓ | Form-target validation at save (`COMPOSITION.md` §3-H) |
| Owner session → `/v1` | Cookie `HttpOnly`, `SameSite=Lax`, JSON-only bodies; no CSRF token | Acceptable; add `Origin` check on mutating requests (cheap defence in depth) |
| Agent → commands | Structural only today | **H0-1** |
| Agent proposer → approver privilege | Not intersected | Round 2 D2 (H1, with atomic changesets) |
| Model ← page/brain content | Prompt-injection exposure, low blast radius | Add injection test cases (agent evaluation, §12) |
| Secrets | Plaintext TOML, leak-hardened; `key_file` unused | Keep file 0600 + document; encrypt-at-rest only with a real key-management story **[O]** |
| Roles | One role `admin` | Role/user management commands before a second human user exists |
| External API clients | None (cookie only) | Scoped service tokens when the first external client exists (Houshkar lead engine per CLAUDE.md) |

---

## 10. Reliability and observability

| | |
|---|---|
| **Current [V]** | `tracing` fmt logs to stderr; `/healthz` (DB ping) + `ground health`; graceful shutdown for HTTP (`main.rs:205`) but background tasks are just dropped; no task supervision; no metrics endpoint; no request IDs; hash-chained audit with `audit verify` (CLI only); backup = copy the data dir; staging pulled nightly to a developer machine (this is the only backup that exists [V]) |
| **Target [R]** | (1) JSON logs option (`RUST_LOG` + `GROUND_LOG_FORMAT=json`); per-operation spans (§3). (2) `/metrics` in Prometheus text format, off by default, bound to loopback/tailnet: request count/latency by route, operation outcomes, outbox depth/oldest due, failed outbox rows, last backup age. OpenTelemetry export later via the same `tracing` spans (no code change in operations). (3) H0-5 supervision; on shutdown, background tasks get a cancel signal and a 5 s drain. (4) H0-6 backups. (5) Monitoring is never fed personal data: logs keep codes and ids, never field values (the form already follows this [V]) |
| **Proposed targets [H]**, not measured | Availability 99.5 % monthly for a single-VM instance (99.9 % = 43 min/month, which a single VM with deploy restarts and no failover can't promise honestly); read p95 < 200 ms, write p95 < 500 ms at the edge; **RPO ≤ 24 h now** (nightly backup), **≤ 1 h** once `VACUUM INTO` runs hourly; **RTO ≤ 1 h** with the H0-6 runbook; exhausted outbox retries visible within 15 min |
| **Owner decisions [O]** | Choose RPO (hourly backups cost disk and an off-host copy target inside Iran) and the availability target per customer tier |

---

## 11. DevOps and CI/CD

| | |
|---|---|
| **Current [V]** | CI (`ci.yml`): dashboard check/test/build, fmt, clippy `-D warnings`, `cargo test --locked`. No dependency scanning; no release workflow; **`deploy.sh` builds from the local working tree at deploy time**, so the deployed artifact is not the CI-tested one; image tag = short SHA; promotion to `main` via `scripts/promote` (local); staging run by hand with compose on a tailnet host |
| **Gaps** | No immutable artifact promotion; no migration test; no post-deploy smoke test; no rollback procedure; dirty working trees can be deployed |
| **Target [R]** | (1) **Release workflow on tag** (`v*`, created by `scripts/promote`): build the musl binary and image once, attach checksums, push the image to a registry reachable from Iran (Arvan container registry **[U: verify availability]**). (2) `deploy.sh <site> <version>` deploys **that** tag; it refuses dirty trees and untagged builds for production. (3) Post-deploy: `ground health` + one public page + `audit verify`; on failure, redeploy the previous tag (binary rollback is safe because migrations are additive; restore-from-backup is the path for anything else). (4) `cargo deny` (advisories + licenses, also enforcing the AGPL/Apache split) and `pnpm audit --prod` in CI. (5) Provisioning: keep shell + systemd/compose; reach for Ansible only when there are more than ~3 hosts. OpenTofu only if an ArvanCloud provider proves usable **[U]** |
| **Disagreement** | The brief names Traefik. The repo already ships a Caddy config (`deploy/Caddyfile.example`) with automatic TLS. Switching proxies has no benefit at this scale. Kubernetes: agreed, no |

---

## 12. Test-driven engineering and fitness functions

**Current [V]:** 317 cargo tests (unit, SQLite integration, HTTP integration, contract suites for providers, S1/S2 exit tests) and 138 vitest.

**Missing:**
- property-based tests;
- migration tests;
- failure injection;
- restore tests;
- performance regression checks;
- agent evaluation (injection);
- authorization matrix.

**Fitness functions [R]**, the ones worth their cost, in order:

| # | Rule | Check | When |
|---|---|---|---|
| F1 | Agents can't write without approval | Agent ctx × every mutating command → only explicit `Auto` succeeds | H0-1 |
| F2 | No personal values in the audit log | Generate a lead with sentinel values, run create/update/purge/erase, scan every table + checkpointed WAL | H0-3/4 |
| F3 | Complete atomic audit | Every mutating command: inject failure after write → no row/event/outbox change | H0-7 |
| F4 | Commands never call providers | Fake providers record calls; run every command | H0-7 |
| F5 | Backups restore | Backup → fresh dir → serve → same data, `audit verify` OK | H0-6 |
| F6 | Contracts don't drift silently | OpenAPI / operation-description snapshot | H1 |
| F7 | Shared formatting agrees | Rust and Svelte read one test-vector file | H1 |
| F8 | Old databases still open | Fixture DB from each tag migrates and serves | H1 |
| F9 | Module boundaries | No SQL on another module's tables; module dependency graph acyclic | H1 |
| F10 | Bindings valid | Every `x-type`/`x-widget`/form target resolves at boot/save | H1 |
| F11 | Authorization matrix | role × operation table from the registry, compared to a reviewed snapshot | When a second role exists |
| F12 | Agent evaluation | Scripted injection pages/brains, asserting no unexpected op proposals | H1 |

Property-based testing (`proptest`) pays off first on the **redactor** and the **phone normalizer**: invariants are "restore(redact(x)) == x" and "normalize is idempotent".

---

## 13. Scenario traces

| Scenario | API | Authz / policy | Domain | Persistence / audit | UI | Observability | Lifecycle gap today |
|---|---|---|---|---|---|---|---|
| 1. Retail order confirm + stock reserve | `POST /v1/commands/sales.order.confirm` + `expected_version` | `sales.order:confirm`; autonomy `Ask` | State machine draft→confirmed; stock ≥ 0 | One tx: order, stock_move, events, outbox (SMS) | Detail action from description | span `op=sales.order.confirm` | Module doesn't exist; needs `quantity`/`money` types, transitions (H3) |
| 2. Clinic booking | `appointment.book` | `appointment:book`; patient `personal` | Overlap check inside the write tx (`BEGIN IMMEDIATE` serializes) | Row + event (no personal values) + reminder due-job | Calendar renderer | outcome `conflict` counted | Interval type, calendar renderer, due jobs (H2–H3) |
| 3. Construction project | `task.transition`, `expense.approve` | `Ask` for expense over a configured threshold | Transition table; budget derived read | Row + event | Kanban | — | Self-reference `ref`, kanban (H3) |
| 4. Runtime customer field | `config.field.add` (control plane) | `config:write`; agent via changeset | Field definition validated (lifecycle table, Round 2 §M11) | `extra` column + definition row + event | Renderer from `x-type` | — | H2 |
| 5. Replace SMS provider | none: config change | infra (restart) | — | — | — | provider id in outbox metrics | Kavenegar crate absent; config change needs a restart (Connections page, ADR 0019) |
| 6. Upgrade 100 instances | fleet tool | operator | migrations additive | pre-upgrade backup per instance; `audit verify` after | — | fleet inventory reports version/health | Fleet inventory + tagged artifacts (§11); config compatibility check (`COMPOSITION.md` §9) |
| 7. Crash mid-transaction | — | — | — | SQLite rollback on restart ✓; outbox lease expiry re-delivers (at-least-once) ✓; changeset `partial` possible today | — | no alert on restart | Atomic changesets (H1); supervision (H0-5) |
| 8. Agent op needing approval | `POST /v1/agent/chat` → changeset | agent `Ask` → simulated; approver ∩ proposer (H1) | same command at approval | per-op events + `cause` (H0-3) | card + preview | `agent.turn` metadata | Structural gap until H0-1 |

---

## 14. Disagreements with the brief (summary)
1. **No URL split for control vs data plane:** the split is a permission namespace and an autonomy default.
2. **99.9 % availability is not an honest target for a single VM per business.** Propose 99.5 % until there's failover.
3. **Traefik → keep Caddy** (already configured).
4. **No layered restructuring** (domain/application/infra folders) of existing modules. Adopt the shape only for modules big enough to need it (sales, inventory), as the brief itself allows.
5. **No OpenTelemetry collector now:** `tracing` spans are OTel-compatible later at zero cost; a collector is infrastructure without a consumer.
6. **Idempotency keys** only when an external, retrying client exists. Today the UI uses optimistic versions, which already prevent duplicate updates; creates via the form are the one real duplicate risk (intake dedupe on phone + 10 min window is cheaper than keys).

## 15. Owner decisions surfaced here
1. **The Arvan production date (~2026-12-11) vs H0.** Move the date, or accept that the deploy gate blocks it until H0-3 lands.
2. RPO (nightly vs hourly backups) and an off-host backup target inside Iran.
3. Availability target per customer tier.
4. Secrets: stay with file permissions, or invest in encryption with a key-management story.
5. Container registry reachable from Iran for tagged artifacts.

## 16. Incremental path (fits the existing horizons)
- **H0 (unchanged):** F1–F5 come with H0-1…H0-7.
- **H1 (+):** operation description with output/errors, OpenAPI, `Ctx` middleware + spans, fitness F6–F10, cache headers, S2 metrics row, release workflow + tagged deploys, `cargo deny`.
- **After launch:** fleet inventory, `/metrics`, hourly backups (if chosen), roles/users.
- **H2–H3:** state machines, refs, due jobs, modules.
