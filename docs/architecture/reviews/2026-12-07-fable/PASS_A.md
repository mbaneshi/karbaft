# Ground / Karbaft — Independent Principal Architect Review, Pass A

> old definition: the text above is the definition of before 28 December 2026; see `VISION.md` for the definition now.

**Subject:** `mbaneshi/svelte-rust-stack`, commit `1ef5c169b73bdcdc477e10c427902432f99caebe`
**Review date:** 2026-12-07
**Mode:** read-only; builds, tests and isolated experiments on a temporary database only. No tracked file was modified, nothing was committed, pushed or deployed.

---

## 0. Scope, method and disclosures

### 0.1 What was reviewed, and how the commit was verified

- The review tag `arch-review-v1.0-rc.1` does **not exist** on the repository this session can reach (`zixelfreelance/svelte-rust-stack`, a fork). The upstream `mbaneshi/svelte-rust-stack` is outside this session's GitHub scope (HTTP 403). The expected commit `1ef5c169…` was fetched **by hash** from the fork and checked out into a detached worktree. Verification is therefore by commit hash, not by tag. The commit's message is "docs: architecture audit and Round 2 review (#12)"; its parent chain contains the fork's `dev` head.
- All Rust source in `crates/**`, all migrations, all deploy files, CI config, scripts, themes, the starter pack, the dashboard source and tests, `README.md`, `PRINCIPLES.md`, `docs/metrics.md` and `docs/roadmap/*` were read.
- The full CI-equivalent pipeline was run locally and passed (details in §M and §S).
- One isolated runtime experiment was run: `ground migrate`, `user add`, `pack apply`, `serve` against a temporary data directory, with HTTP probes (§S.3).

### 0.2 Excluded on purpose (Pass A protocol)

Not opened: `VISION.md`, `KERNEL.md`, `PARKING.md`, `docs/adr/*` (19 files), `docs/architecture/*` (7 files), `docs/superpowers/**`, `docs/PRIMITIVES.md`.

### 0.3 Exposure disclosure

The repository's `.claude/CLAUDE.md` was **auto-loaded** into this session before the review began. It contains prior architectural decisions: a three-phase plan (E engine → S thin slice → W widen) with exit tests; a "two consumers to enter the kernel, three to freeze it" rule; summaries of ADR 0018 and 0019 (site migration, platform-owned provider accounts); "plugins are compile-time crates (WASM parked)"; the Iranian-provider constraint list; "manifests seed, the dashboard owns"; the AGPL/Apache license split; RAM-per-site as a metric. `README.md` and `PRINCIPLES.md` also reference ADRs by number.

Where a finding below coincides with one of those statements, I mark it **[CLAUDE.md-exposed]** so you can discount it. Everything else is derived from the implementation. In several places the implementation **contradicts** CLAUDE.md; those are reported as findings, not as agreement.

### 0.4 Evidence labels

- **VERIFIED** — read in source, or observed in a build/test/experiment in this session.
- **INFERRED** — follows from verified facts but was not directly exercised.
- **HYPOTHESIS** — plausible, not checked.
- **RECOMMENDATION** — my judgement.

---

## A. Executive assessment

**One-paragraph verdict.** Ground is a small (≈7 k lines of Rust source, ≈2.8 k lines of Svelte/TS), unusually disciplined single-binary CMS kernel with a sound write path: every mutation is a named, permission-checked, autonomy-gated command; every write is inside a SQLite `BEGIN IMMEDIATE` transaction; every write appends to a hash-chained event log; agent writes are quarantined into human-approved changesets with a pure-replay preview. The engineering quality of what exists is high (zero clippy warnings, 317 Rust + 138 dashboard tests, contract suites for providers, exit tests per phase, careful secret hygiene). **What exists is a credible foundation for "an Iranian WordPress in one binary", and nothing more yet.** It is architecturally ready to grow; it is **not production-ready** for paying customers, and it is **far** from the ERP/professional-workspace vision. The gap is not in the kernel's shape but in missing fundamentals: backup/restore/export, user and role management, media, a real SMS and payment adapter, data-retention enforcement, a per-module settings story, a design system, multi-tenant operations, and observability.

**Architectural readiness:** good. The core/SDK/module split is real in code: `faq` is 40 lines plus one registration line and touches nothing in core or server (VERIFIED by reading and by its exit test). The command → policy → autonomy → transaction → event-log pipeline is the one mechanism that everything else (API, agent, forms, packs) goes through. That is the right spine.

**Production readiness:** not yet. Blockers in §F: no backup/restore story at all for the one SQLite file that *is* the customer's business; no way to add a user, change a password or assign a role except a CLI with shell access; no data export; retention declared but never enforced; sessions never rotate or expire on password change; a single `admin` role with `*:*`; health check is `SELECT 1`; no metrics; no migration safety net.

**Biggest structural tensions (§E):**
1. The "site" module (pages, posts, blocks, forms, theme) lives *inside* `ground-core`, and the public renderer bypasses the entity store with raw SQL. The engine exit test is satisfied by `faq`, but the only *rich* module did not go through the module boundary.
2. Entity types are globally unique and generate global command names (`lead.create`) — a module namespace collision is a startup error, not a resolution. This will bite the moment there are two independent module authors.
3. Settings are kernel-only; modules cannot declare settings groups (explicitly rejected at build). Capabilities (`sms`, `messenger`, `ai`) are a fixed struct, not a registry; the outbox knows one channel (`bale`).
4. The dashboard is a schema-driven admin form generator with five CSS variables. It is honest and small, but there is no design-system layer at all, and the UX ambitions (workspaces, motion, data visualization, Persian typography system) have no foothold in it yet.
5. "Hundreds of instances" is one OS process + one SQLite + one Caddy block *per site*, driven by a shell script. That is fine to ~20 sites and a liability past it.

**Recommendation in one line:** keep the kernel's spine exactly as it is, finish the missing fundamentals before widening, move `site` out of core through the same door `faq` used, and invest in the design-system substrate *before* building a second UI surface.

---

## B. Reconstructed current architecture

### B.1 Crate and package graph (VERIFIED)

```
                 ┌────────────────────────────────────────────────────────┐
                 │  web/dashboard  (SvelteKit 2 / Svelte 5, adapter-static)│
                 │  built → web/dashboard/build/  (embedded by rust-embed) │
                 └───────────────────────────┬────────────────────────────┘
                                             │ build.rs panics if missing
┌───────────────┐   ┌─────────────────┐      ▼
│ ground-provider│   │ ground-provider │  ┌──────────────────────────────┐
│ -bale (reqwest)│   │ -openai-compat  │  │ ground-server  (bin `ground`)│
│ MessengerSender│   │ AiSender        │  │ axum 0.8 routes, CLI (clap), │
└───────┬───────┘   └────────┬────────┘  │ public renderer, forms, packs│
        │                    │           └───────────┬──────────────────┘
        │                    │                       │
        │        ┌───────────┴──────┐   ┌────────────┴──────────────┐
        │        │ ground-modules   │◄──┤ modules::all() = [faq, leads]│
        │        │ (aggregator)     │   └────────────┬──────────────┘
        │        └───────┬──────────┘                │
        │                │ faq (40 loc) / leads (151 loc), Apache-2.0
        ▼                ▼
┌──────────────────────────────────────────────────────────────────────────┐
│ ground-core  (AGPL)  — no HTTP dependency                                 │
│ command · policy · auth · entity · settings · module · eventlog · events  │
│ changeset · agent{turn,tools,brain} · capability{sms,messenger,ai,redact} │
│ notify · outbox · site{page,post,blocks,theme,edit} · config · db · text   │
│ migrations/0001..0008  (sqlx::migrate!)                                   │
└──────────────────────────────────────────────────────────────────────────┘
```

Cargo.lock: 328 crates, rustls only (no openssl), sqlx pulls MySQL/Postgres crates into the lock although only the `sqlite` feature is enabled (INFERRED: lockfile bloat, not binary bloat).

### B.2 Startup composition (`crates/server/src/app.rs::build_state`) — VERIFIED

```
Config (TOML, hand-deserialised, secrets never echoed)
  └─► db::open(data_dir/ground.db)  WAL, migrate!()
        └─► Settings registry: site, theme, brain, notify
              └─► ModuleRegistry::build([SiteModule] ++ ground_modules::all())
                    • validate manifests (id, version, kernel range, requires/provides)
                    • reject reserved tables, duplicate entity types (global)
                    • CREATE TABLE IF NOT EXISTS <module>_<type>  (+ unique indexes)
                    • reconcile site_modules (enable/disable; auto-disable if a
                      required capability is missing)
                    • wrap every module command in Guarded (ModuleDisabled when off)
                    • register modules.set_enabled (Ask)
                    └─► Commands registry (+ settings.update, notify.link_code,
                          changeset.approve/reject) ; changesets.bind(Weak<Commands>)
                          └─► Live (ArcSwap<SiteSettings> reloaded via Bus)
                                Renderer (minijinja, fuel 50k, override dir)
                                AgentDeps, PasswordGate, RateLimiter
build_app_with: spawns  settings-reloader · outbox worker (5 s, batch 20)
                        · Bale link poller (3 s, only while a live code exists)
                merges  /v1 API · /admin SPA · /healthz · public router
```

### B.3 The write pipeline (the architecture's spine) — VERIFIED

```
HTTP /v1/commands/{name}   HTTP /v1/entities/{type}   POST /f/{slug}/{block}   agent tool call   pack apply
        │                          │                          │                      │               │
        └──────────────────────────┴──────────────┬───────────┴──────────────────────┴───────────────┘
                                                  ▼
                                   Commands::run(ctx, name, input)
                                     1. by_name lookup            → NotFound
                                     2. Policy.check(actor, perm) → Forbidden
                                     3. actor-kind × Autonomy gate
                                          Human/System: pass
                                          Agent:  Auto pass · Ask→NeedsApproval · Never→Forbidden
                                          Visitor: Auto pass · else Forbidden
                                     4. deserialize typed Input (serde + JSON Schema)
                                     5. cmd.execute(ctx, input)
                                          └─ BEGIN IMMEDIATE
                                               validate (schema + canonical round-trip + E::check)
                                               UPDATE … WHERE id=? AND version=?   (optimistic lock)
                                               E::on_created hook (inside tx)
                                               eventlog::append (SHA-256 chain, triggers forbid UPDATE/DELETE)
                                             COMMIT
                                          └─ Bus::publish (in-process, post-commit)
```

Agent writes do **not** reach step 5 directly: `agent::turn` intercepts the `SIMULATED_COMMANDS` (`page.set_block/add_block/update/create`), records them as ops in **one changeset per turn**, and only `changeset.approve` (Autonomy `Never` for agents, permission `changeset:approve`) replays them through `Commands::run` as the approving human, after a stale-version check. Preview is a pure replay against stored pages with a banner and `noindex`/`no-store`.

### B.4 Data model (VERIFIED from migrations and `ensure_table`)

```
 kernel tables                         per-entity tables (generated)
 ─────────────                         ────────────────────────────
 users(id, username, pw_hash, …)       <module>_<type>(
 roles(name, perms JSON)                   id TEXT PK,
 user_roles                                data TEXT (JSON document),
 sessions(token_hash, user, exp)           version INTEGER,
 settings(group, value JSON, version)      search_key TEXT,
 revisions(settings history)               created_at, updated_at,
 event_log(seq, prev_hash, hash,           created_by, updated_by)
    event, entity_type, entity_id,      + UNIQUE INDEX <table>_<field>_uq
    actor, actor_kind, payload, at)       (→ "<field>.taken" error)
 site_modules(id, enabled, reason)
 outbox(channel, payload, attempts,     today: site_page, site_post,
    next_at, lease, status)                    leads_lead, faq_faq_item
 notify_link_codes
 changeset(ops, base, status, …)
 agent_message(conversation, role, …)
 audit  ← legacy from 0001, unused since 0003's event_log (audit_view maps over it)
```

Entity revisions are *derived* from `event_log`; settings have their own `revisions` table (two history mechanisms, see §E).

### B.5 Request surface (VERIFIED)

| Surface | Routes | Auth | Notes |
|---|---|---|---|
| API | `/v1/auth/{login,logout,me}`, `/v1/schema`, `/v1/settings/{g}`, `/v1/entities/{t}[/{id}[/revisions]]`, `/v1/modules`, `/v1/commands[/{name}]`, `/v1/changesets[/{id}[/approve|reject|preview/{page}]]`, `/v1/agent/{tools,chat,conversations/{id}}` | cookie `ground_session` (HttpOnly, SameSite=Lax, Secure iff https base_url), 30-day, SHA-256 token hash, Argon2 behind a semaphore | RFC 9457 `problem+json` with stable `code`s; JSON only (form-encoded → 415) |
| Dashboard | `/admin/*` SPA, embedded | same cookie | `X-Frame-Options: DENY`, `CSP frame-ancestors 'none'`, `nosniff` |
| Public | `/`, `/{slug}`, `/blog`, `/blog/{slug}`, `/static/*`, `POST /f/{slug}/{block_id}` | none; forms: honeypot + 5/10 min per IP (/64 for v6) + 16 KiB body | minijinja themes, override dir `data_dir/themes/active`, markdown sanitised |
| Ops | `/healthz` (`SELECT 1`), CLI `migrate`, `user add`, `audit verify`, `pack apply`, `health` | — | no metrics endpoint, no tracing export |

### B.6 Deployment topology (VERIFIED from `deploy/*`)

```
 cloud (ArvanCloud VM)                      onprem (mini PC)
 ────────────────────                       ────────────────
 Caddy ── one site block per site           systemd ground@<site>.service
   └─ docker run --read-only --cap-drop ALL   DynamicUser, StateDirectory, 256 MB
        ground:<ver> (FROM scratch, musl,     binary scp'd by deploy.sh
        uid 65532, /data volume)              Caddy or none
 one process + one SQLite file per site; deploy.sh does the orchestration by hand
```

---

## C. Verified repository and dependency map

| Area | Location | Size | Status |
|---|---|---|---|
| Kernel | `crates/core/src` | 4 400 loc + 3 491 test loc | mature for its scope |
| Server/CLI | `crates/server/src` | 2 438 loc + 3 154 test loc | mature for its scope |
| Modules | `crates/modules/{faq,leads,all}` | 40 / 151 / 10 loc | proof-of-boundary |
| Providers | `crates/providers/{bale,openai_compat}` | 200 / ~200 loc (+ contract tests) | only two real adapters exist |
| Dashboard | `web/dashboard/src` | 2 834 loc, 11 test files | admin form generator |
| Themes | `themes/default/*.html` + vendored Vazirmatn | — | one theme, server-rendered |
| Packs | `packs/professional/pack.json` | 1 pack | seed only |
| Migrations | `crates/core/migrations/0001..0008` | 8 | additive, forward-only |
| Deploy | `deploy/{Dockerfile,deploy.sh,ground.service,Caddyfile.example,*.example}` | — | manual per-site |
| CI | `.github/workflows/ci.yml` | 1 workflow on `dev` | pnpm check/test/build; cargo fmt/clippy -D warnings/test --locked |
| Toolchain | Rust 1.99 (edition 2024), Node 26 (CI/Docker), pnpm 9.15.4 | — | pinned |

Key runtime dependencies (VERIFIED in Cargo.toml/lock): axum 0.8.9, tokio, sqlx 0.9.1 (sqlite, macros, migrate), minijinja 3.1, rust-embed 8.14, schemars 1.2, jsonschema 0.64, argon2 0.6, reqwest 0.12 (rustls), clap 4.6, tracing, arc-swap, pulldown-cmark 0.13, chrono + chrono-tz. Frontend: svelte 5, @sveltejs/kit 2, vite, vitest 5, @testing-library/svelte, jsdom.

**No foreign runtime asset is loaded by users** (VERIFIED: the font is vendored at `/static/vazirmatn.woff2`; no external `<script>`/`<link>` in themes or `app.html`). **[CLAUDE.md-exposed]** as a stated constraint; independently confirmed as a fact.

---

## D. Strengths (VERIFIED unless noted)

1. **One write path.** API, forms, agent, packs and CLI all go through `Commands::run`. There is no second door. This is the single most valuable property of the codebase and it is tested (exit tests assert `actor_kind` per event).
2. **Autonomy is a first-class, typed property of each command** (`Auto|Ask|Never`) combined with actor kind. The agent cannot approve its own changes (`Never`), cannot touch changesets at all (`Actor::agent_for` strips `changeset:*`), and visitors can only run `Auto` commands with `<type>:intake`.
3. **Changesets are pure replay, not stored diffs.** Preview renders from ops + base versions; approval re-runs ops as the human; stale detection compares base versions. Partial failure yields `partial` status rather than a silent half-apply.
4. **Tamper-evident event log** with DB triggers that forbid UPDATE/DELETE and a CLI verifier (`audit verify` → observed `ok: 14 events … hash …`).
5. **Optimistic concurrency works end to end.** Four concurrent `PUT`s with the same base version produced 1×200 and 3×409 with `current_version` in the problem body (experiment §S.3).
6. **Secret hygiene is deliberate**: config is hand-deserialised so tokens are never `Debug`-printed; AI provider calls pass through a `Redactor` (phone/email/card placeholders restored after the call); the S2 exit test asserts the owner's phone never reached the provider.
7. **Provider failover and contract suites.** `SmsSender/MessengerSender/AiSender` fall through on `Unavailable/Quota/Auth`, stop on `InvalidRecipient/Other`; each provider crate has a `contract` feature test suite and a `Fake*`.
8. **Transactional outbox** with lease, backoff schedule and `Auth`-hold semantics; delivery is decoupled from the request.
9. **Public site is boring in the right way**: server-rendered minijinja with a fuel limit, sanitised markdown, `safe_url` filter, honeypot + per-IP rate limit (observed 5 pass / 6th → 429), no JS required for forms, a `trust_proxy` footgun warning logged at boot.
10. **Modules really are a crate plus one line.** `faq` has no core/server edits; its entity, commands, agent tools and table appear automatically.
11. **Test discipline**: 317 Rust tests + 138 dashboard tests, exit tests named after phase goals, contract suites, CLI tests with `assert_cmd`, zero clippy warnings under `-D warnings`.
12. **Footprint**: `docs/metrics.md` claims a 17.7–19.1 MB image and 12–16 MB idle RSS. Independently measured here on a glibc release build (not musl, with debug info not stripped): 26.7 MB binary, 17.2 MB RSS idle, 19.8 MB after 200 requests. Same order of magnitude; the claim is credible.
13. **Persian-first is real, not a label**: `lang="fa" dir="rtl"`, ZWNJ preserved, Jalali via `Intl` with `fa-IR-u-ca-persian`, phone normalisation to `09…`, Persian problem-code copy in the dashboard, Persian labels on entities.

---

## E. Weaknesses and contradictions

### E.1 Boundary contradictions

- **E1. `site` lives inside core.** `crates/core/src/site/{page,post,blocks,theme,edit}` is a module in every respect (manifest, entities, commands) but compiled into the kernel, and `ground-server::public` reads it with raw SQL (`SELECT data FROM site_page WHERE json_extract(data,'$.slug')=?`), bypassing `EntityStore`. The engine exit criterion ("faq touches no core file") is met by the trivial module while the only rich module did not take the door. Consequences: core's public API has `site`-shaped types (`PageDoc`, `Block`), the agent's `SIMULATED_COMMANDS` list is hard-coded to page ops, changesets are page-only.
- **E2. Global entity-type namespace.** `EntityDef::of::<E>(module)` prefixes the *table* with the module id but the *type* and command names (`lead.create`) are global; duplicates are a build error. Two independent modules cannot both define `invoice`. **[contradicts "independent module development"]**
- **E3. Modules cannot own settings** (rejected at `ModuleRegistry::build` with "not supported until the settings API enforces module enablement"). Every module today is settings-less; a real module (payments, SMS) cannot be.
- **E4. Capabilities are a closed struct.** `Capabilities { sms, messenger, ai }`; the outbox `channel` is matched against the literal `"bale"`. Adding "email" or "webhook" is a kernel edit.
- **E5. Two history mechanisms.** Entity revisions are derived from `event_log`; settings have a separate `revisions` table; the legacy `audit` table (migration 0001) is still created, reserved, and unused except via `audit_view`.

### E.2 Security and data-protection gaps

- **E6. No CSRF token or Origin check.** Defence is SameSite=Lax + "JSON only" (form-encoded → 415, so a classic HTML-form CSRF cannot reach a command). This is acceptable *today* because browsers preflight `application/json` cross-origin and the server sends no CORS headers (INFERRED), but it is implicit and undocumented; a future `multipart` upload or `text/plain` acceptance would silently open it. Observed: a cross-origin JSON POST carrying the cookie is processed (422 on validation, not 403).
- **E7. Sessions: 30-day, no rotation, no revoke-on-password-change, no "log out everywhere"; no password change API at all.**
- **E8. Single role.** `roles` is seeded with `admin = *:*`; there is no role or user management API, only `ground user add` over a shell. A business with an owner and two staff cannot be modelled from the dashboard.
- **E9. Retention declared, never enforced.** `Lead::RETENTION_DAYS = Some(730)` is carried into `EntityDef.retention_days` and then read by nothing (grep: no purge job, no command). **[contradicts the "retention rule" constraint; CLAUDE.md-exposed as a goal, independently found absent]**
- **E10. No export, no erasure.** No `export` CLI/API, no "erase this person" command, no audit of exports. Personal data leaves only via `GET /v1/entities`. **[contradicts "audit on export"]**
- **E11. Agent inherits all user permissions** (minus `changeset:*`). A `*:*` admin's agent can run every `Auto` command on every module, including `lead.update` and `faq_item.create`, *outside* the changeset mechanism (only the four page ops are simulated; everything else, if the model is given the tool, executes immediately). VERIFIED: `/v1/agent/tools` lists `faq_item__create`, `lead__*` etc.; only `SIMULATED_COMMANDS` are queued. This is the largest governance hole: the changeset story covers pages, the agent's reach covers everything `Auto`.
- **E12. `key_file` in config is parsed and unused.** Nothing at rest is encrypted; provider tokens live in plaintext TOML (fine for on-prem, needs a statement for cloud).

### E.3 Operational gaps

- **E13. Health is `SELECT 1`.** No readiness vs liveness, no outbox depth, no WAL size, no provider status.
- **E14. No metrics, no tracing export, no structured request log fields beyond `tracing` defaults.**
- **E15. Migrations are forward-only sqlx; no backup-before-migrate, no `--check`, no rollback. `ensure_table` runs `CREATE TABLE IF NOT EXISTS` at startup for every entity — schema evolution of a module's *JSON* is unversioned (there is no `data` schema version on the row).**
- **E16. One process per site, orchestrated by `deploy.sh` and hand-written Caddy blocks.** No inventory, no fleet upgrade, no per-site resource accounting beyond the 256 MB container cap.
- **E17. In-memory state that is lost on restart**: Bale poller offset; rate-limiter buckets; link codes are in DB but the poller cursor is not.
- **E18. Theme settings are read from DB on every public request** while only `site` is `ArcSwap`-cached (minor; SQLite makes this cheap).

### E.4 Product-surface gaps

- **E19. The dashboard is a form generator.** Five CSS variables, one font, fixed `14rem` nav + `40rem` main, no responsive breakpoints, no dark mode, no component library, labels hard-coded in Rust consts (`LABEL`, `x-label`) with no i18n layer, no English.
- **E20. No media/uploads**, no image pipeline, no file storage adapter (ArvanCloud storage is a stated target).
- **E21. No SMS or payment adapter exists** — only traits and fakes. **[CLAUDE.md names Kavenegar/Zibal; independently: absent]**
- **E22. "apply manifest / export manifest" does not exist.** Only `pack apply` (seed, never overwrite) exists; there is no `export`. **[CLAUDE.md states both; the implementation has half of one]**

---

## F. Critical production blockers (ordered)

| # | Blocker | Why it blocks | Evidence |
|---|---|---|---|
| F1 | **No backup / restore / export** | The SQLite file *is* the business. A disk loss on a mini PC, or a bad migration, is unrecoverable by the product. Nothing in CLI, API, cron, docs. | `crates/server/src/main.rs` subcommands; grep for backup/VACUUM/export: none |
| F2 | **No user, role or password management** beyond `ground user add` | Owner cannot add staff, rotate a password, or recover an account without shell access; single `*:*` role | `crates/core/src/auth.rs`, `migrations/0001_init.sql` roles seed |
| F3 | **Agent reach exceeds changeset coverage** | Any `Auto` command on any enabled module runs immediately when called by the model; only four page ops are proposal-gated | `crates/core/src/agent/turn.rs::SIMULATED_COMMANDS`, `/v1/agent/tools` output |
| F4 | **Personal-data lifecycle not implemented** | Retention declared, not enforced; no erasure; no export audit; leads are personal data by the project's own definition | §E9–E10 |
| F5 | **No SMS, no payments** | Two of the three stated commercial pillars are traits with fakes | `crates/core/src/capability/sms.rs`, no provider crate |
| F6 | **Operational blindness** | `SELECT 1` health, no metrics, no alerting on outbox failures or chain breaks | `crates/server/src/health.rs`, `outbox.rs` |
| F7 | **Session lifecycle** | 30-day tokens never rotate; no revocation list; password change absent | `crates/server/src/api/auth.rs` |
| F8 | **Schema evolution of entity JSON is unversioned** | A module that changes a field has no migration hook for existing rows; validation is against the *current* schema, so old rows may become unreadable/un-updatable | `crates/core/src/entity/mod.rs` |

F1–F3 are the ones I would not launch a paying customer without.

---

## G. Missing fundamental capabilities (not blockers, but foundational)

- Media/file storage abstraction (local dir on-prem; object storage on cloud) and an image pipeline.
- Background job framework beyond the outbox (retention purge, backups, scheduled publishing). The outbox is 80 % of one.
- Module-owned settings, module-owned background jobs, module-owned public routes (today public routes are server-owned and site-specific).
- Entity relations (a lead → a customer → an invoice). The JSON-document entity has no reference type, no referential integrity, no join in list queries; `search_key` is one string.
- Query layer: list is `q` substring over `search_key` + cursor on `updated_at`. No filters, sorts, projections, aggregates. An ERP cannot be built on this; a brochure site can.
- Customer-specific fields/views: schemas are Rust `JsonSchema` consts; a site cannot add a field without a recompile.
- i18n/l10n layer for both server labels and dashboard copy (Persian is hard-coded on both sides).
- Notifications beyond Bale (SMS stub exists; email absent; in-app absent).
- Multi-tenant operations: inventory, fleet upgrade, per-site metrics, backup scheduling.
- Design tokens, component primitives, layout system (see §L).
- API versioning policy and OpenAPI/JSON-Schema publication for third-party tooling (schemas exist per command/entity; there is no aggregated contract document).

---

## H. Unnecessary or premature abstractions

Short list — the codebase is admirably free of speculative structure.

- **H1. Legacy `audit` table + `audit_view`.** Dead weight since 0003; still reserved and created. Low cost, but a drop migration would be cleaner than a reserved name.
- **H2. `key_file` config knob** with no implementation. Remove or implement; a parsed-but-ignored security option is worse than none.
- **H3. Manifest `requires`/`provides` capability strings** are checked for presence but nothing in the tree *requires* anything yet; the auto-disable path is tested but has no real consumer. Keep it small; do not grow it into a dependency solver until a second module needs it.
- **H4. The `Guarded` wrapper + `site_modules` reconciliation** is correct but adds a layer for a world with two modules, both always on. Fine to keep; do not add more layers (hooks, lifecycle events) until a module needs them.
- **H5. `ActorKind::System` runs with full bypass of autonomy.** Convenient for packs; a tempting back door for future "maintenance" code. Not premature, but worth a guard rail (allow-list of commands System may run).

Nothing here should be ripped out now; H1–H2 are cheap cleanups.

---

## I. Recommended target architecture (RECOMMENDATION)

Principle: **keep the spine, add the missing organs, do not add a new skeleton.**

```
┌─────────────────────────── one binary, one SQLite per site ───────────────────────────┐
│                                                                                       │
│  ground-core (kernel)                                                                 │
│   ├─ commands · policy · actors · autonomy · changesets (generalised to any command)   │
│   ├─ entity engine: typed JSON docs + schema *versions* + references + query DSL      │
│   ├─ event log (as is) · outbox (channel registry) · jobs (cron-ish, built on outbox)  │
│   ├─ settings (kernel + module-scoped groups)                                         │
│   ├─ capability registry: trait-object slots keyed by name, not a fixed struct        │
│   └─ data lifecycle: export · erase · retention purge · backup hooks                  │
│                                                                                       │
│  ground-sdk (Apache-2.0; what module authors compile against)                         │
│   ├─ Module, Entity, Command, SettingsGroup, Job, PublicRoute, Capability traits       │
│   └─ test kit: in-memory site, fake capabilities, contract suites                      │
│                                                                                       │
│  modules (compile-time crates; today: site*, leads, faq; next: media, users-admin…)    │
│   * site moves OUT of core through the SDK; public routes become a module concern     │
│                                                                                       │
│  adapters (providers): bale · openai-compat · local-llm · kavenegar · second-sms      │
│                        · zibal · arvan-storage · local-fs                             │
│                                                                                       │
│  ground-server: axum, auth, API, static dashboard, public router, CLI, ops endpoints   │
│                                                                                       │
│  ground-fleet (new, small): inventory of sites, upgrade, backup schedule, health roll-up│
└───────────────────────────────────────────────────────────────────────────────────────┘
```

Major recommendations, each with problem / alternatives / trade-offs / cost / fit:

**I-1. Generalise changesets from "page ops" to "any command the agent proposes".**
Problem: F3. Alternatives: (a) make *every* agent-initiated command go through a changeset (default `Ask` for agents regardless of command autonomy); (b) keep per-command autonomy and only queue `Ask`. Trade-off: (a) is simplest and safest; it removes the `SIMULATED_COMMANDS` special case and the agent never writes directly. Cost: small (ops already generic; preview needs a per-entity "before/after" renderer; the page preview becomes one implementation of it). Fit for a small team: excellent — it deletes code.

**I-2. Move `site` out of core via the SDK; give modules public routes.**
Problem: E1. Alternatives: leave it (cheapest, but the module boundary is then a fiction for anything rich). Trade-offs: the renderer and public router need a module-provided route/handler trait; this is the one genuinely new SDK concept. Cost: medium (≈1–2 weeks). Fit: good; it is a refactor against existing tests (public_site, s1/s2 exit tests become the safety net).

**I-3. Namespace entity types and commands by module (`leads.lead.create`) while keeping short aliases when unambiguous.**
Problem: E2. Alternative: keep global names and a registry of "well-known" types. Trade-off: longer names in the API; aliases keep today's ergonomics. Cost: small now, large later. Do it before a third module.

**I-4. Add a data-lifecycle module in the kernel: export (JSON lines per table + event log + settings), erase (per-subject, event-logged, cascades via a `subject` field convention), retention purge job, backup via SQLite online backup API to `data_dir/backups/` + optional object-storage adapter.**
Problem: F1, F4. Alternatives: rely on host snapshots (not available on a mini PC). Cost: medium. Fit: essential and well-bounded.

**I-5. Users/roles/sessions as a kernel module with commands (`user.create`, `user.set_password`, `role.grant`) and session revocation on password change; keep RolePolicy, add a few seeded roles (owner, staff, viewer).**
Problem: F2, F7. Cost: small-medium.

**I-6. Capability registry + outbox channel registry.** Problem: E4. Replace the fixed struct with a `HashMap<&'static str, Arc<dyn Capability>>` behind typed accessors; outbox dispatches on channel name to a registered sender. Cost: small.

**I-7. Module-scoped settings groups** (`<module>.<group>`), gated by enablement. Problem: E3. Cost: small; the rejection branch already marks the spot.

**I-8. Entity schema versions + per-module JSON migration hooks** (`fn migrate(from: u32, data: &mut Value)`), stored as `schema_version` column. Problem: F8. Cost: small now; impossible to retrofit cheaply later.

**I-9. Fleet tooling, not a control plane.** Problem: E16. A `ground fleet` subcommand (or tiny separate binary) that reads an inventory file, renders Caddy blocks, runs upgrades/backups per site, and rolls up `/healthz`. Avoid Kubernetes, avoid a multi-tenant process; one-process-per-site is a *feature* for on-prem parity and blast-radius isolation up to low hundreds of sites.

**I-10. Design-system substrate before any new UI surface** (§L).

---

## J. Core / SDK / module / adapter boundaries (RECOMMENDATION, anchored in what exists)

| Layer | Owns | Must not know | Today | Target |
|---|---|---|---|---|
| **Core** | commands, policy, actors, autonomy, changesets, entity engine, event log, outbox/jobs, settings, capability registry, data lifecycle, migrations of kernel tables | any specific module, any provider SDK, HTTP | also owns `site`, page-shaped changesets, `bale` channel literal | pure |
| **SDK** | the traits modules implement + a test kit; stable, Apache-2.0 | storage layout, server internals | traits live in `ground-core` (AGPL) — license boundary is by crate `license` field, not by crate split | split `ground-sdk` crate re-exporting the traits so module authors never link AGPL code |
| **Modules** | entities, commands, settings groups, jobs, public routes, agent tools (derived) | other modules' tables; raw SQL | `faq`, `leads` are clean; `site` is not | all modules through SDK |
| **Adapters** | one external system each, behind a capability trait, with a contract suite | business logic | `bale`, `openai-compat` | + local LLM, SMS ×2, payments, storage |
| **Server** | transport, auth, API shape, static dashboard, CLI, ops | module semantics | also owns public rendering for `site` | thin |

Rule worth stating explicitly in code: **a module may only touch its own `<module>_*` tables, and only through `EntityStore`.** Today this is a convention; a lint (deny raw `sqlx::query` in `crates/modules/**`) would make it a fitness function.

---

## K. Data / logic / presentation composition model

**Current (VERIFIED):** data = JSON document per row validated by a Rust-derived JSON Schema; logic = generated CRUD commands + optional `on_created`/`check` hooks + hand-written commands; presentation = (admin) schema-driven form with `x-widget`/`x-label` hints; (public) minijinja theme reading pages' block documents, with block types `hero/text/cards/form` hard-coded in `site::blocks`.

**Assessment:** The schema-as-contract idea is the right one — the same `JsonSchema` drives validation, the agent's tool definitions, and the dashboard form. It is the project's composition engine and it should be protected and extended, not replaced.

**Gaps and recommendations:**
1. **References.** Add a schema extension (`x-ref: "<module>.<type>"`) so a field is a typed reference; the entity engine validates existence inside the transaction; the dashboard renders a picker; list queries can `expand`. This is the minimum for any business object graph.
2. **Query.** Replace `q`-over-`search_key` with a small typed filter grammar over `json_extract` with declared indexable fields (`x-index`). SQLite expression indexes make this cheap.
3. **Views.** A "view" = saved filter + column set + widget overrides, stored as an entity itself (`ui.view`), per site, editable in the dashboard. This gives customer-specific views without code.
4. **Custom fields.** A per-site *schema overlay* (additional properties with `x-label`/`x-widget`) merged onto the module schema at registration time and stored in settings. Keep module-defined fields authoritative; overlays may only add optional fields. This gives customer-specific fields without recompiling, while keeping "modules are compile-time crates".
5. **Blocks** should become module-contributed (a module registers block types with schema + template), so `site` stops being special and `faq` can contribute an "FAQ" block.
6. **Presentation model for the dashboard**: today widgets are chosen by `x-widget`; keep that, but let modules ship widget *descriptors* (not Svelte code) and let the dashboard map descriptors to a primitive set (§L). Avoid shipping compiled UI from modules; the compile-time-crate decision makes that impossible anyway.

---

## L. UI engineering and design-system architecture

**Current state (VERIFIED):** `app.css` defines `--ink, --line, --bg, --bad, --good`; one font; a two-column grid shell; eight widgets; Persian copy in `messages.ts`; `dir="auto"` used thoughtfully on user text and `dir="ltr"` on codes/slugs; `role="alert"`/`role="status"` on messages; labels wired via `for`/`aria-labelledby`. It is small, accessible-by-default, and testable (138 tests). It is **not** a design system and has no path to the stated ambitions (workspaces, motion, visualization, cinematic quality).

**Recommendation (an architecture, not a redesign):**

1. **Token layer (JSON source of truth → CSS variables → Rust theme settings).** Tiers: primitive (color scales in OKLCH, type scale, space, radius, motion durations/easings, elevation), semantic (`--surface-*, --text-*, --accent-*, --state-*`), component. Generate CSS for both the dashboard and the public theme from the same source so `ThemeTokens` (today `primary/accent/radius/scale`) becomes a *projection* of the token set, not a parallel system. Persian-specific tokens: Vazirmatn metrics, ZWNJ-aware line-height, digit style (`font-variant-numeric` + Persian digits toggle), mirrored iconography.
2. **Primitive components** (Svelte 5, headless-first): Button, Field, Input/Textarea/Select/Switch, Combobox/Picker (for references), Dialog/Sheet, Menu, Tabs, Toast, Table (virtualised), Card, Panel, Splitter, Toolbar, Tree. Each with keyboard model, focus management, RTL-correct geometry, reduced-motion variants, and a story/lab page. This is the "component lab" ambition made concrete and it is prerequisite for everything below.
3. **Layout system**: a `Workspace` shell (resizable panels, dockable, persisted per user) for the professional surface, and a `Simple` shell (single column, bottom nav) for mobile. Both consume the same primitives and the same schema-driven forms. The DaVinci-Resolve ambition is the `Workspace` shell plus domain panels; build the shell once.
4. **Data visualization**: one chart primitive set (bar/line/area/sparkline/KPI tile) driven by the same tokens, RTL axes, Persian number formatting, Jalali time axes. Vendor everything; no external CDN.
5. **Semantic UI generation**: the schema + view + overlay model (§K) *is* the semantic layer; the agent proposes views/overlays as changesets (I-1), never raw UI code. This keeps "AI as assistant" and keeps the design system in control of rendering.
6. **Public themes**: keep minijinja server rendering; let themes consume the generated token CSS; progressive enhancement only.
7. **Accessibility and performance as gates**: axe-core in vitest for primitives; a Lighthouse budget on the public home page in CI; `prefers-reduced-motion` honoured in every motion token.

Cost: the token layer and the first dozen primitives are ~4–6 weeks for one strong front-end engineer; they pay for themselves on the second surface.

---

## M. Developer experience and testing strategy

**What the pipeline did in this session (VERIFIED):**

| Step | Result |
|---|---|
| `pnpm install --frozen-lockfile` | ok |
| `pnpm check` (svelte-check) | 276 files, 0 errors, 0 warnings |
| `pnpm test` (vitest) | 11 files, 138 tests passed |
| `pnpm build` | ok (adapter-static, fallback index.html) |
| `cargo build --workspace --all-targets --locked` | ok |
| `cargo test --workspace --locked --no-fail-fast` | 317 passed, 0 failed across 42 test binaries |
| `cargo clippy --all-targets --locked -- -D warnings` | clean |
| `cargo fmt --all --check` | clean |

**Strengths:** `justfile` mirrors CI; exit tests encode phase goals; contract suites make provider swaps safe; CLI tests use `assert_cmd`; dashboard tests cover widgets with a tiny `reactive/bound` helper; errors carry stable codes that the dashboard maps to Persian copy (so UI tests don't depend on English strings).

**Gaps and recommendations:**
1. **Fitness functions as tests**: (a) "no module crate uses raw sqlx" (grep test); (b) "every command has a Persian label and a schema"; (c) "every public response has no external URL"; (d) "every migration has a down or a documented irreversibility"; (e) RAM budget test on release binary (the metric exists in docs; make it a CI number).
2. **Property tests** for the entity engine (round-trip, version monotonicity, event-log chain under random op sequences) with `proptest`.
3. **Browser-level smoke** with Playwright against the embedded dashboard (login → create lead → approve changeset), once per PR; today only jsdom.
4. **Module author kit**: `cargo generate` template + an in-memory `TestSite` helper (most of it already exists inside `crates/server/tests`; promote it into the SDK).
5. **Agent-assisted development**: the codebase is unusually legible for LLM agents (one write path, typed commands, stable error codes). Protect that with the fitness functions above; add an `ARCHITECTURE-FOR-AGENTS.md`-style map *generated* from the registries (`/v1/schema`, `/v1/commands`) rather than hand-written.
6. **Release build in CI** (today only `dev` profile is tested) and a `cargo deny`/`cargo audit` step given 328 locked crates.

---

## N. Operational architecture

**Current (VERIFIED):** scratch image, read-only root, cap-drop, non-root, `/data` volume; systemd hardening on-prem; Caddy for TLS; `ground health` probe for shell-less containers; WAL mode; one process per site; `deploy.sh` for both targets; metrics measured by hand and recorded in `docs/metrics.md`.

**Recommendations:**
1. **Backups**: SQLite online backup (`VACUUM INTO` or backup API) on a schedule into `data_dir/backups/` with retention, plus optional push to object storage (adapter). `ground backup now|list|restore <file>`. Verify by restoring in CI.
2. **Migrations**: `ground migrate --check` (dry run), automatic backup before applying, startup refuses to run if pending migrations fail, and a documented "pin the previous binary" rollback.
3. **Health**: `/healthz` (liveness) stays trivial; add `/readyz` with DB writable, migrations current, outbox lag, last chain verify time, provider auth status (cached).
4. **Metrics**: Prometheus text endpoint behind auth or on a separate bind: request latency, outbox depth/failures, event-log head, RSS, per-command counts. Keep it in the binary; no agent sidecar.
5. **Logs**: structured JSON option; include site id, request id, actor kind, command name; never payloads.
6. **Fleet**: inventory file → generated Caddyfile + systemd/docker units; `ground fleet upgrade` rolling; nightly `audit verify` + backup across the fleet; a one-page status roll-up. Still no control plane.
7. **Cloud → on-prem migration**: it is already "copy `ground.db` + `themes/active` + `site.toml`"; make it a documented, tested command (`ground export-site` / `import-site`) and keep secrets out of the archive.
8. **Secrets**: implement or delete `key_file`; document that provider tokens are plaintext on disk and rely on OS permissions (acceptable on-prem; on cloud use the host's secret store via env).

---

## O. Stress-scenario assessment

Legend: ✅ supported today (verified) · ◐ partially · ✗ not supported · ⚠ supported but unsafe

| Scenario | Today | Notes |
|---|---|---|
| Small retail (products, orders, payments, invoices) | ✗ | no relations, no payments, no e-invoicing, no media |
| Professional services (site + leads + FAQ + agent edits) | ✅ | exactly the north-star slice; passes exit tests |
| Engineering office (projects, documents, clients) | ✗ | needs relations, files, roles |
| Manufacturing (BOM, inventory, work orders) | ✗ | needs relations, numeric queries, jobs, reporting |
| Rental business (assets, bookings, calendar) | ✗ | needs relations, time queries, notifications beyond Bale |
| Hundreds of independently configured instances | ◐/⚠ | one process + SQLite each is fine technically; operations are manual shell scripts; no fleet upgrade, backup or roll-up |
| Independent module development | ◐ | crate + one line works; but SDK traits are in the AGPL crate, types/commands are global, no module settings/routes/jobs, no public test kit |
| Module dependency conflicts | ◐ | manifest `requires/provides` + duplicate-type rejection at startup; no version resolution, no namespacing |
| Customer-specific fields and views | ✗ | schemas are compiled Rust consts; no overlays, no saved views |
| Safe upgrades | ◐/⚠ | additive sqlx migrations, `--locked` builds, pinned toolchain; no backup-before-migrate, no entity JSON versioning, no rollback |
| Concurrent operations | ✅ | optimistic locking verified (1×200/3×409); `BEGIN IMMEDIATE` serialises writers; 50 concurrent reads fine |
| Uncertain payment outcomes | ✗ | no payment adapter; outbox pattern is the right base for idempotent callbacks |
| AI-proposed mutations | ◐ | pages: excellent (changeset, preview, stale check, approve/reject, `Never` for agents); everything else `Auto`: runs immediately (F3) |
| Privacy erasure | ✗ | no erase command; event log is append-only, so erasure needs a design (payload redaction with hash preservation, or crypto-shredding) |
| Broken migrations | ⚠ | startup fails loudly (good); no automatic backup, no repair path |
| Total server loss | ✗ | no backup product; survival depends on host snapshots |
| Cloud → on-prem migration | ◐ | same binary, same files; undocumented, untested as a procedure, secrets in TOML |
| Persian + English UIs | ✗ | Persian-only, hard-coded both sides; RTL correctness is good |
| Simple mobile UI | ✗ | fixed two-column shell, no breakpoints |
| Advanced professional workspaces | ✗ | no layout system, no primitives |
| Reusable visual/interaction primitives | ✗ | eight form widgets, five CSS vars |

---

## P. Incremental roadmap (RECOMMENDATION)

Each step ends in a test you can run; nothing depends on a rewrite.

**Step 0 — Hygiene (days).** Drop `audit` table/view; implement or delete `key_file`; add `Origin` check on mutating API requests; add release-profile RAM check and `cargo audit` to CI.

**Step 1 — Survive (2–3 weeks).** Backup/restore CLI + scheduled job; `migrate --check` + backup-before-migrate; `/readyz`; Prometheus endpoint; users/roles/password commands + session revocation. *Exit test:* restore a backup into a fresh data dir and pass `audit verify`; a staff user cannot approve a changeset.

**Step 2 — Govern the agent (1–2 weeks).** Every agent command → changeset; generic before/after preview; per-entity preview renderer trait; remove `SIMULATED_COMMANDS`. *Exit test:* an agent `lead.update` produces a proposal, not a write.

**Step 3 — Personal data (1–2 weeks).** Retention purge job; `subject.erase` with event-log payload redaction preserving the chain; export with audit event. *Exit test:* erase a lead, verify chain, confirm no PII in any table.

**Step 4 — Open the module door fully (3–4 weeks).** `ground-sdk` crate (Apache); module-scoped settings; capability/outbox registries; namespaced types with aliases; entity schema versions + migrate hook; module public routes; move `site` out of core; promote the test kit. *Exit test:* `site` is a module crate; `faq` contributes a block type; a new module declares a settings group.

**Step 5 — Data model for business (3–4 weeks).** References (`x-ref`), typed filters + declared indexes, saved views, per-site field overlays. *Exit test:* a "customer" module with leads referencing customers, a filtered saved view, and a site-added optional field, all without recompiling for the field.

**Step 6 — Adapters (parallel, 1 week each).** Kavenegar + second SMS; Zibal with idempotent callback via outbox; local-LLM `AiSender`; storage adapter (local fs / Arvan). Each with a contract suite.

**Step 7 — Design-system substrate (4–6 weeks, can start at Step 2).** Tokens → CSS; primitives with lab pages; `Simple` and `Workspace` shells; axe + Lighthouse gates; Persian typography tokens.

**Step 8 — Fleet (2 weeks).** Inventory, generated Caddy/systemd, rolling upgrade, nightly verify+backup, roll-up.

Only after Step 5 does an ERP-class module (invoicing with e-invoicing) become a sane thing to start.

---

## Q. Adopt / defer / reject

**Adopt now**
- Keep the command/policy/autonomy/event-log spine unchanged.
- Backup/restore/export; users/roles; agent-wide changesets; retention+erasure; `/readyz` + metrics.
- Namespaced types and schema versions before a third module.
- `ground-sdk` crate split (license boundary made real).
- Design tokens + primitives before any new UI surface.

**Defer**
- Multi-process or multi-tenant process model; keep one process per site.
- WASM or dynamic plugins (compile-time crates are correct for this team size). **[CLAUDE.md-exposed; independently I reach the same conclusion from the SDK's shape]**
- Full workflow engine / BPM; the outbox + jobs cover near-term needs.
- Postgres; SQLite per site is the right call for both targets until a single site exceeds what one writer can do.
- Agent autonomy beyond proposals.

**Reject**
- Letting modules ship UI code (keep descriptor-driven UI).
- A control plane service for the fleet (tooling, not a service).
- Encrypting SQLite at rest in-process (SQLCipher-style) — rely on OS/disk encryption and secret handling; implement `key_file` only if a concrete threat model demands it.
- Any foreign CDN/font/analytics in user-facing output (already true; make it a test).

---

## R. Decisions requiring founder approval

1. **Agent model:** make *all* agent-initiated mutations proposals (recommended), accepting slower "do it for me" flows, versus keeping `Auto` commands immediate.
2. **Namespace break:** rename command/type names to module-prefixed form (API-visible change) now, with aliases, versus living with global names.
3. **`site` leaves core:** accept a 1–2 week refactor with no user-visible feature to make the module boundary honest.
4. **License boundary:** create `ground-sdk` (Apache) and move the module/entity/command traits there; confirm that module authors must never link `ground-core` (AGPL).
5. **Erasure vs immutability:** choose payload redaction (chain preserved, payload replaced with a tombstone + hash) or crypto-shredding for personal data in the event log.
6. **Fleet shape:** commit to one-process-per-site + tooling (no control plane) up to a stated ceiling (I suggest 200 sites per host class), revisit beyond it.
7. **Design-system investment:** fund the token/primitive substrate before the next product surface, or accept that each new surface will be another form generator.
8. **Secrets at rest:** delete `key_file` and document plaintext-on-disk + OS protections, or scope a real at-rest story for cloud.
9. **Payment outcome semantics:** adopt the outbox for payment callbacks with idempotency keys and a `pending_verification` state, versus synchronous confirmation.

---

## S. Evidence and file references

### S.1 Source (all VERIFIED by reading)

- Spine: `crates/core/src/command.rs` (run pipeline), `policy.rs`, `auth.rs` (`Actor`, `agent_for`, `visitor`), `eventlog.rs` (chain, verify), `entity/mod.rs` (`ensure_table`, `EntityDef`, validation), `entity/commands.rs` (generated CRUD, optimistic lock), `changeset.rs` (simulate/replay/propose/approve/reject, `Weak<Commands>` bind), `agent/turn.rs` (`MAX_MODEL_CALLS 6`, `SIMULATED_COMMANDS`), `agent/tools.rs`, `capability/{mod,sms,messenger,ai,redact,contract}.rs`, `outbox.rs` (backoff, lease, `"bale"`), `notify.rs`, `module.rs` (`RESERVED_TABLES`, manifest validation, settings rejection, `Guarded`), `settings/*.rs`, `site/*.rs`, `config.rs`, `db.rs`.
- Server: `crates/server/src/{app,main,lib,health,live,admin,problem,public,render,forms,markdown,pack}.rs`, `api/{auth,settings,entities,modules,commands,changesets,agent}.rs`, `build.rs`.
- Modules/providers: `crates/modules/{faq,leads,all}/src/lib.rs`, `*/module.toml`, `crates/providers/{bale,openai_compat}/src/lib.rs` + `tests/contract.rs`.
- Migrations: `crates/core/migrations/0001_init.sql` (incl. legacy `audit`), `0003_event_log.sql` (`audit_view`), `0004_modules.sql`, `0005_site.sql`, `0006_outbox.sql`, `0007_notify.sql`, `0008_agent.sql`.
- Dashboard: `web/dashboard/src/lib/{api,types,entityPayload,jalali,messages,pointers}.ts`, `SchemaForm.svelte`, `ChangesetCard.svelte`, `Revisions.svelte`, `widgets/*.svelte`, `routes/**`, `app.css`, `svelte.config.js`.
- Ops: `deploy/{Dockerfile,deploy.sh,ground.service,Caddyfile.example,site.toml.example,site.env.example,README.md}`, `.github/workflows/ci.yml`, `justfile`, `scripts/*`, `docs/metrics.md`.
- Exit tests: `crates/server/tests/{s1_exit,s2_exit,faq_module}.rs`.

### S.2 Build and test evidence
Log: `<session-scratchpad>/build.log` (ends `EXIT 0`). Summary in §M.

### S.3 Runtime experiment (temporary data dir, debug binary)

```
ground migrate            → "migrations applied"
ground user add           → created user admin (uuid v7)
ground pack apply         → + theme, + brain, + page home/about/contact, + post welcome
GET /healthz              → 200 "ok"
GET /                     → 200, 4 336 bytes, lang=fa dir=rtl, vendored font, ~2 ms
GET /admin/               → 200 + nosniff + X-Frame-Options DENY + CSP frame-ancestors 'none'
GET /v1/settings/site     → 401 problem+json code auth.unauthenticated
POST /v1/auth/login       → 204, Set-Cookie ground_session; HttpOnly; SameSite=Lax (no Secure on http)
GET /v1/commands          → 20 commands (see §B.3 list in session notes)
POST form-encoded to /v1/commands/* with cookie       → 415
POST JSON, Origin: evil, with cookie                   → 422 (processed; no Origin check)
POST /f/home/contact ×6 from one IP                    → 303 ×5, 429 ×1
4 concurrent PUT same version                          → 200, 409, 409, 409 (current_version returned)
50 concurrent GET /                                    → 50 × 200
RSS (debug build)         → 32.6 MB idle → 36.2 MB after load
RSS (release, glibc)      → 17.2 MB idle → 19.8 MB after 200 reads; binary 26.7 MB
ground audit verify       → ok: 14 events, head seq 14
tables created            → site_page, site_post, leads_lead, faq_faq_item + kernel tables; audit = 0 rows
```

---

## T. Uncertainties and verification limits

1. **Tag not verified.** Only the commit hash was; the tag `arch-review-v1.0-rc.1` was absent from the reachable repository.
2. **Release-profile memory** was measured on a native glibc release build (17.2 MB idle, 19.8 MB under light load), not on the musl/scratch image the docs measured; the numbers are consistent but not identical conditions.
3. **No real provider was contacted** (Bale, OpenAI-compatible). Behaviour under real network conditions (Iranian filtering, latency) is untested here.
4. **No browser was driven.** Dashboard behaviour was assessed from source and jsdom tests; CSRF reasoning about preflight behaviour is INFERRED from standard browser semantics, not observed.
5. **musl/scratch image** was not built here (Docker build not run); the Dockerfile was read.
6. **Prior architecture documents were not read**, so I cannot say whether any gap above is already planned. `.claude/CLAUDE.md` exposure is disclosed in §0.3; findings that coincide with it are marked.
7. **Load beyond 50 concurrent requests**, long-running SQLite growth, WAL checkpointing under write pressure, and outbox behaviour under provider outages were not stress-tested.
8. **Cross-module conflict** (two modules declaring the same type) is asserted from `ModuleRegistry::build` code and its unit tests, not from a constructed third module.

---

*End of Pass A. Pass B has not been started and awaits instruction.*
