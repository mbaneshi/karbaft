# ground — Architecture Audit (context transfer)

> old definition: the text above is the definition of before 28 December 2026; see `VISION.md` for the definition now.

> **Historical (2026-12-07).** Superseded where it conflicts by `ARCHITECTURE_BASELINE.md` (v1.0, approved FD-1); statements about gaps describe the code at that snapshot, many since closed. Names are from before FD-33 (`ground` → `karb`).

> Self-contained report for an architect with no repository access.
> Snapshot: branch `feat/phase-s2-agent` @ `98834a9` (PR #11, open), on top of `dev` = `main` = `v0.1.0` @ `0acdcad`.
> Date: 2026-12-07. Read-only audit: no code was changed.
>
> **Evidence tags** used on every significant claim:
> **[V]** verified by reading code · **[D]** documented intention only · **[I]** inference · **[R]** recommendation · **[U]** unknown.
> Paths are relative to the repo root. Line numbers are approximate (±5) where marked `~`.

---

## 1. Executive summary

**What it is.** `ground` is a Persian-first website/CMS platform for Iranian small businesses, shipped as **one Rust binary** (axum + sqlx + SQLite) with an embedded **SvelteKit admin dashboard** and server-rendered public site (minijinja themes). Horizon 1 is "an Iranian WordPress in one binary"; business ERP comes later [D: `VISION.md`]. It deploys to a cloud VM (ArvanCloud) or an on-prem mini PC from the same binary [V: `deploy/`].

**What is actually built (Phases E, S1, S2)** [V]:
- A small kernel: **Entity → Command → Policy → Autonomy gate → one SQLite transaction (validated row + hash-chained event) → in-process bus**.
- Modules as compile-time crates (`site`, `leads`, `faq`) that register entities and commands.
- Public site from **block-based pages**, a contact form → **lead** → owner notified on **Bale** (Iranian messenger) via a durable **outbox**.
- An **AI agent** (OpenAI-compatible provider, e.g. AvalAI) that reads pages + a "business brain", and **proposes changesets** (simulated page edits) that a human **previews and approves**. PII is redacted before every model call.
- ~10.5k lines Rust src, ~9.1k lines Rust tests, ~2.7k lines Svelte/TS; **317 cargo + 138 vitest tests green**, fmt/clippy/svelte-check clean [V: `just check` at this commit].

**Headline judgement** [I/R]:
1. The **Command spine is the system's best decision** and already gives the "one execution path for humans, agents and automations" the vision wants. Preserve it.
2. The system is **code-driven with schema-driven surfaces**: structure is Rust; UI, API, validation and agent tools are *derived* from JSON Schema at boot. It is **not** metadata-driven at runtime, and not event-driven (events are an audit log, not a reactive backbone).
3. The biggest gaps against the stated objectives are **Query** (no generic read abstraction), **semantic field types**, **relations**, **reactions/workflows**, and **runtime configurability of structure** (ADR 0010 custom fields accepted but unbuilt).
4. Several **hard constraints are declared but unenforced**: lead retention purge, export, real SMS provider, payment seam. These matter more for go-live (2027-01-03) than any new abstraction.
5. Docs have **status rot** (27 inconsistencies; two phase vocabularies).

---

## 2. Repository overview

### 2.1 Structure [V]
```
crates/
  core/            kernel: entity, command, policy, eventlog, events(bus), settings,
                   module registry, capability seams, outbox, notify, changeset,
                   agent (turn, tools, brain), site (page/post/blocks/theme), auth
  server/          axum app: /v1 API, /admin (embedded SPA), public site, forms,
                   live reload, CLI (clap), pack apply
  modules/{leads,faq,all}     compile-time business modules (+ aggregator)
  providers/{bale,openai_compat}   capability implementations
web/dashboard/     SvelteKit 2 / Svelte 5 SPA, embedded via rust-embed
themes/default/    minijinja templates + block templates + vendored Vazirmatn font
packs/professional/pack.json   starter content (theme, brain, pages, posts)
deploy/            Dockerfile (scratch, musl), deploy.sh cloud|onprem, systemd unit, Caddy example
docs/              VISION, KERNEL ledger, PRIMITIVES, 19 ADRs, specs, plans, metrics
```

### 2.2 Build, run, deploy [V]
- `just check` = dashboard check+test, `cargo fmt`, `clippy -D warnings`, `cargo test --workspace`. CI runs the same on PRs to `dev` (`.github/workflows/ci.yml`).
- Dashboard must be built first: `crates/server/build.rs` fails the build if `web/dashboard/build/index.html` is missing; the SPA is embedded (`server/src/admin.rs` `RustEmbed`).
- CLI (`server/src/main.rs`): `serve`, `migrate`, `audit verify`, `health`, `user add`, `pack apply [--dry-run]`. One site per process, all config from one TOML.
- Migrations run on every DB open (`sqlx::migrate!`, `core/src/db.rs`); WAL, busy_timeout 5 s, 8 connections.
- Deploy: 3-stage Docker → `FROM scratch`, uid 65532, `--read-only --cap-drop ALL --memory 256m` behind Caddy; or musl binary + hardened systemd unit (`deploy/deploy.sh`).

### 2.3 Status by layer

| Area | Status | Evidence |
|---|---|---|
| Entity store, generated CRUD, revisions-from-event-log | Built | [V] `core/src/entity/` |
| Command registry, policy, autonomy | Built | [V] `core/src/command.rs`, `policy.rs` |
| Hash-chained event log + verify CLI | Built | [V] `core/src/eventlog.rs` |
| Settings groups (versioned, schema-validated) | Built | [V] `core/src/settings/` |
| Module registry + per-site enable/disable | Built | [V] `core/src/module.rs` |
| Public site: pages, posts, 4 block types, theme tokens | Built | [V] `core/src/site/`, `themes/default` |
| Form intake → lead → Bale via outbox | Built | [V] `server/src/forms.rs`, `core/src/outbox.rs`, `notify.rs` |
| AI capability + redaction + OpenAI-compat provider | Built | [V] `core/src/capability/{ai,redact}.rs` |
| Agent turn, changesets, preview/approve, chat UI | Built (PR #11) | [V] `core/src/agent/`, `changeset.rs`, `web/dashboard/src/routes/agent` |
| SMS seam | Trait + fake only; no Kavenegar | [V] `capability/sms.rs` |
| Payments (Zibal), storage/media, sitemap, menus | Absent | [V] grep |
| Export/backup (ADR 0017), retention purge | Absent | [V] grep; [D] ADR 0017, CLAUDE.md |
| Custom fields (ADR 0010), relations, workflows, scheduler | Absent | [V]; [D] ADR 0010 "accepted, not built" |
| SMS-code login, provisioning, Connections page, metering | Absent (Phase S cut list → W) | [V]; [D] platform spec |

---

## 3. Architectural map

### 3.1 Dependency diagram [V]
```mermaid
graph TD
  SPA[web/dashboard SPA] -->|/v1 JSON, cookie session| API[server: api/*]
  Visitor[Browser visitor] -->|GET pages, POST /f/...| Public[server: public.rs, forms.rs]
  API --> Cmds[core: Commands registry]
  Public -->|visitor actor, <type>.intake| Cmds
  API -->|reads, ad hoc perm checks| Stores
  Agent[core: agent::run_turn] -->|read tools| Stores
  Agent -->|simulate + propose| CS[core: Changesets]
  CS -->|approve: replay as approver| Cmds
  Cmds --> Policy[RolePolicy + Autonomy]
  Cmds --> Guarded[module enable guard]
  Guarded --> Stores[EntityStore / SettingsStore]
  Stores -->|BEGIN IMMEDIATE| DB[(SQLite: rows + event_log + outbox)]
  Stores -->|after commit| Bus[in-proc Bus]
  Bus --> Live[live.rs: site settings reload]
  Outbox[outbox worker 5s] --> DB
  Outbox --> Caps[Capabilities: messenger/ai/sms]
  Agent --> AiSender[AiSender: redact → provider → restore]
  AiSender --> Caps
  Caps --> Bale[providers/bale] & OAI[providers/openai_compat]
```

### 3.2 Execution model [V]
- Single tokio process. Three background tasks spawned in `server/src/app.rs:147-168`: site-settings live reloader (bus-driven), outbox worker (5 s), Bale link poller (3 s, only while a link code is live). JoinHandles are dropped: **no supervision/restart** [V], no general scheduler [V].
- Public rendering re-queries SQLite per request (no cache), so "live" means "always fresh" [V: `server/src/public.rs:~87`].

### 3.3 Persistence [V]
| Migration | Objects |
|---|---|
| 0001_init | users, roles (seed `admin` = `["*:*"]`), user_roles, sessions, settings(group,value,version), revisions, audit |
| 0002 | `users.kind` human/agent |
| 0003_event_log | event_log(seq, hash, prev_hash, actor, entity, before/after…), triggers forbid UPDATE/DELETE; old `audit` deprecated |
| 0004 | site_modules (enabled flags) |
| 0005_site | site_page, site_post + UNIQUE expression index on `json_extract(data,'$.slug')` |
| 0006 | outbox |
| 0007 | notify_link_codes |
| 0008_agent | changeset, agent_message(owner) |

Entity tables are **created at boot**, not by migrations: `EntityStore::ensure_table` (`core/src/entity/mod.rs:257-273`) runs `CREATE TABLE IF NOT EXISTS <module>_<type>(id, data JSON, version, search_key, created_at, updated_at, created_by, updated_by)`. All entity fields live in the JSON `data` column; schema evolution of that JSON is unmanaged (validated only on write) [V/I].

### 3.4 API contract [V]
- `/v1/...` JSON, RFC-7807-style `Problem` with stable dotted codes (`entity.conflict`, `validation.failed` with JSON-pointer errors, `command.needs_approval`, `changeset.stale`, …) — `server/src/problem.rs`; ADR 0007.
- Generic: `GET/POST/PUT/DELETE /v1/entities/{type}[/{id}]`, `/revisions`; `POST /v1/commands/{name}`; `GET /v1/commands` (per actor); `GET /v1/modules` (with entity JSON Schemas); `GET /v1/schema` (settings groups); `/v1/settings/{group}`.
- Agent: `GET /v1/agent/tools`, `POST /v1/agent/chat`, `GET /v1/agent/conversations`, `GET /v1/agent/conversations/{id}`, `/v1/changesets[/{id}[/approve|/reject|/preview/{page_id}]]`.

### 3.5 Configuration — three layers [V]
| Layer | Holds | Versioned | Live | Restore |
|---|---|---|---|---|
| Site TOML (`core/src/config.rs`) — infra | data_dir, bind, base_url, timezone, `[bale]` token, `[[ai]]` providers (failover order), trust_proxy | No | Restart | n/a |
| Settings groups (DB) — business | site, theme tokens, brain (business facts for the agent), notify chat id | Yes (int version, optimistic lock, event log) | Only `site` hot-reloads | No rollback command; history in event log |
| Packs (`packs/*/pack.json`) — seed | theme, brain, pages, posts | `version` parsed, never compared | `pack apply` CLI, add-only, `--dry-run` | No `export manifest` |

Secrets: plaintext in TOML; hand-written `Deserialize`/`Debug` guarantee tokens never appear in errors or logs [V: `config.rs:36-192`]. `key_file` is parsed but unused [V].

### 3.6 AuthN/AuthZ [V]
- Cookie session (`HttpOnly; SameSite=Lax; Secure` on https), token hash stored, 30-day TTL, Argon2 behind a concurrency gate. No CSRF token (relies on SameSite + JSON-only bodies) [V/I].
- `Actor{sub, perms, kind: Human|Agent|System|Visitor}`. Permissions are strings `collection:action` with `*:*` / `group:*` wildcards; one check `RolePolicy` (`core/src/policy.rs`, 27 lines).
- **Only one seeded role, `admin` = `*:*`**; no API to manage roles/users [V]. Finer roles exist only in tests.
- `Actor::agent_for(user)` = user's perms minus `changeset:*`, kind Agent (`core/src/auth.rs:~74-88`).

### 3.7 End-to-end trace: dashboard saves a page edit [V]
1. SPA `PUT /v1/entities/page/{id}` `{data, version}` → `server/src/api/entities.rs:137-151` (`CurrentUser` extractor resolves cookie → Actor).
2. `Commands::run(ctx, "page.update", input)` — `core/src/command.rs:204-234`: lookup → `policy.check(actor, "page:write")` → autonomy switch on `actor.kind` → `cmd.run`.
3. `Guarded::run` (`module.rs:161-166`) → `ModuleDisabled` if the site module is off.
4. `EntityStore::update` (`entity/mod.rs:373-425`): normalize Persian text → JSON-Schema validate → typed round-trip → `Page::check` (slug, block ids, block props) → `BEGIN IMMEDIATE` → `UPDATE … WHERE id=? AND version=?` (0 rows → `entity.conflict` with current) → `eventlog::append` (sha256 chain) → `COMMIT`.
5. After commit: `Bus::emit(EntityChanged)` — **no subscriber** [V]. Public site reflects it on next request because it reads SQLite directly.

### 3.8 Agent turn [V]
`agent::run_turn` (`core/src/agent/turn.rs`): per-conversation mutex → load owner-scoped history → system prompt with brain → loop ≤ 6 model calls through `AiSender::complete(req, &mut Redactor)` → tools: `read__pages`, `read__page`, `read__brain` (hand-written) + write tools = the 4 simulatable commands (`page.set_block`, `page.add_block`, `page.update`, `page.create`) → each write is **simulated** against a draft, not executed → `Changesets::propose` → `agent.turn` event (metadata only, no chat text). Human approves → each op replayed through `Commands::run` **as the approver**; stale base versions → `changeset.stale`.

---

## 4. Building-block inventory

| Concept | Exists? | Code name / files | Runtime-configurable | Human / Agent / Automation | Key limitation |
|---|---|---|---|---|---|
| **Entity** | Explicit | `trait Entity`, `EntityDef`, `EntityStore` — `core/src/entity/mod.rs:22-458` | No (Rust struct per type) | ✓ / read via tools only for pages / — | One table per type, JSON blob, no runtime types |
| **Field & semantic type** | Partial | JSON Schema via schemars + `x-label`, `x-widget`, `x-blocks`, `x-labels` annotations (e.g. `core/src/site/page.rs:53-63`) | No | UI reads schema | No Money/Phone/NationalID types; phone = `String` + regex in `Lead::check`; widget vocabulary unregistered; `x-labels` emitted but ignored by dashboard [V] |
| **Relation** | Absent | Lead→page is a slug string (`modules/leads/src/lib.rs:37-39`) | — | — | No FKs on entity tables, no integrity |
| **Query** | Partial, ad hoc | `EntityStore::list/get`, `SettingsStore::get`, raw SQL in `public.rs`, `pack.rs` | No | REST GET for humans; 3 hand-written agent tools | Reads bypass `Commands`; 3 hand-rolled permission checks; no filter/sort/projection |
| **Action / Command** | Explicit — strongest | `trait Command`, `ErasedCommand`, `Commands` — `core/src/command.rs:113-237`; generated CRUD `entity/commands.rs` | Set fixed at boot | ✓ / ✓ (as tools, via changesets) / pack apply, intake | Name-keyed; no idempotency keys |
| **Event** | Explicit, two mechanisms | durable `event_log` (`eventlog.rs`) + lossy in-proc `Bus` (`events.rs`, cap 256) | No | audit / revisions only | No subscriptions by modules; `EntityChanged` has 0 consumers; no HTTP read/stream |
| **Rule / Policy** | Thin | `RolePolicy`, `Autonomy{Auto,Ask,Never}`, `Entity::check`, schema validation | Perms in DB; rules in code | all | No conditional/row/field rules; no role management |
| **Workflow** | Absent | Nearest: changeset (one hard-coded approval flow), `Entity::on_created` hook, outbox retry | — | — | — |
| **Agent** | Explicit (S2) | `agent::run_turn`, `AgentDeps`, `Brain` settings group | Brain text only | owner chats | Single built-in agent; no goals/triggers/budget/memory |
| **Tool** | Derived | Tools = commands (`agent/tools.rs:26-36`) + 3 reads | Follows commands | agent | `/agent/tools` lists commands the chat loop never offers (Ask commands) |
| **Connector** | Explicit | Capability seams `capability/{ai,messenger,sms}.rs` + provider crates + shared contract suites | Provider list in TOML (restart) | via commands/outbox | No payment/storage seams; no real SMS |
| **Component** | Partial | Dashboard: `SchemaForm` + 8 widgets; public: 4 block types (`site/blocks.rs`) | Theme templates overridable on disk | human; agent composes blocks | No table/kanban/chart; widget dispatch hard-coded |
| **View** | Implicit | Generic `/e/[type]` list (title + Jalali date) + form; public pages | Pages yes; dashboard no | agent: public pages only | No view/layout schema |
| **Module** | Explicit | `trait Module`, `ModuleBuilder`, `module.toml` manifest — `core/src/module.rs` | Enable/disable at runtime; set compile-time | human; agent via Ask | `provides`, `kernel` parsed, never read |
| **Registry** | 5 separate | settings `Registry`, `Commands`, `ModuleRegistry` (incl. entities), `builtin_blocks()`, `Capabilities` | Populated at boot | discoverable over `/v1` | Not unified; no single "describe the system" endpoint |

**Abstractions the codebase has that the 12-block proposal lacks, and which seem better** [I]:
- **Autonomy (Auto/Ask/Never) on every command** — a compact policy for agent actions that the proposal spreads across Policy + Agent constraints.
- **Changeset = simulate → preview → approve → replay as approver** — a concrete, reusable "human-in-the-loop transaction" primitive; the proposal's approval workflow step can be built on it.
- **Capability seam + contract suite** — "Connector" with a test-enforced contract and ordered failover.
- **Settings group** — a typed singleton document; covers much of what "configuration metadata" means without a metadata engine.

---

## 5. Representative excerpts [V]

```rust
// core/src/command.rs:204-234 — the one path (paraphrased, not verbatim)
pub async fn run(&self, ctx: &Ctx, name: &str, input: Value) -> Result<Value, CommandError> {
    let cmd = self.map.get(name).ok_or(CommandError::NotFound)?;
    if let Decision::Deny{..} = self.policy.check(&ctx.actor, cmd.permission()) { return Err(Forbidden) }
    match (ctx.actor.kind, cmd.autonomy()) {
        (Human | System, _)        => {}
        (Agent, Autonomy::Auto)    => {}
        (Agent, Autonomy::Ask)     => return Err(NeedsApproval),
        (Agent, Autonomy::Never)   => return Err(Forbidden),
        (Visitor, Autonomy::Auto)  => {}
        (Visitor, _)               => return Err(Forbidden),
    }
    cmd.run(ctx, input).await
}
```

```rust
// core/src/site/page.rs:51-113 — an entity is a Rust struct + JSON Schema annotations (abridged)
#[derive(Serialize, Deserialize, JsonSchema)]
pub struct Page {
    #[schemars(extend("x-label" = "نشانی", "x-widget" = "text"))] pub slug: String,
    #[schemars(length(min = 1, max = 200), extend("x-label" = "عنوان"))] pub title: String,
    #[schemars(schema_with = "doc_schema")] pub doc: PageDoc,   // sections[blocks{id,type,props}]
    pub published: bool,
}
impl Entity for Page { const TYPE: &str = "page"; /* … */ fn check(data:&Value)->Vec<(String,String)> { /* slug, block ids, props */ } }
```

```rust
// a whole module (modules/faq, ~40 lines): register an entity; CRUD, API, dashboard, agent tools appear automatically
impl Module for Faq { fn register(&self, m: &mut ModuleBuilder) { m.entity::<Question>(); } }
```

---

## 6. Agent-first audit

| Can an agent… | Answer | Evidence |
|---|---|---|
| Discover entities + schemas | Over HTTP yes (`/v1/modules`), **not inside the chat agent** | [V] `api/modules.rs`; `turn.rs` toolbox |
| Understand relations | No (none exist) | [V] |
| Discover operations | Yes, schema-first `/v1/agent/tools` | [V] `api/agent.rs:26-41` |
| Query business state | Only pages + brain (3 hand-written tools); no leads/posts/FAQ | [V] `turn.rs:196-328` |
| Execute authorized ops | Only as queued, simulated page ops | [V] `turn.rs:331-368`, `changeset.rs:31-36` |
| Observe events | No (no stream, no event_log API) | [V] |
| Understand results | Yes: structured tool errors with JSON-pointer codes | [V] |
| Recover from failures | Bounded: bad calls return errors, 6-call cap, provider failover; storage error aborts the turn | [V] |
| Request approval | Yes: changesets with preview | [V] |
| Compose capabilities | Multi-op changesets with chained versions; nothing more | [V] |
| Modify configuration | No (`settings.update` is Ask and not simulatable) | [V] |
| Create views / workflows | No (concepts absent) | [V] |
| Use arbitrary SQL / shell / UI / codegen | **None** | [V] |

**Humans and agents share one execution path** (`Commands::run`); approval replays agent ops as the approving human [V].

**Security notes:**
- **Approval is enforced structurally, not by the autonomy flag** [V/I]: `page.*` and entity create/update are `Autonomy::Auto`, so an Agent actor passed to `Commands::run` would write directly. Today only `run_turn` builds Agent contexts and it never calls `run`. [R] add a guard or a test that pins this.
- Prompt-injection blast radius is low [I]: the model sees only page JSON and brain; leads/users never reach it; writes are 4 schema-validated page ops behind human approval; no network/exfil tool. Residual: approver fatigue, no cap on ops per changeset, no injection tests.
- Redaction: phone (Persian/Arabic digits, separators, +98), email, 16-digit card. **Not** names, addresses, national ID, IBAN/Sheba [V: `capability/redact.rs`].
- No per-user rate limit or budget on `/agent/chat` [V].

---

## 7. Extensibility — what each change costs [V]

| Add… | Steps | Recompile? |
|---|---|---|
| Entity | Rust struct + `impl Entity` + `m.entity::<T>()`; table, CRUD, REST, dashboard list/form, agent tool appear automatically (proved by the `faq` exit test) | Yes |
| Field | Edit struct (JSON blob → no SQL migration). Runtime custom fields: **impossible** (ADR 0010 unbuilt) | Yes |
| Business operation | `impl Command` + register; auto-exposed as REST + tool; grant permission | Yes |
| Module | New crate (Cargo.toml, module.toml, lib.rs) + 1 line in `modules/all` | Yes |
| Integration (existing seam) | Provider crate + pass contract suite + config section + wiring in `server/src/app.rs::capabilities()` | Yes |
| New seam (e.g. Zibal payments) | New trait/sender/fake/contract in core, `Capabilities` field, config, provider crate, wiring, maybe outbox channel + migration (~7 places) | Yes |
| Workflow | Not possible | — |
| Agent tool | Automatic for commands, but the agent can only *use* simulatable page ops; reads are hand-written | Yes |
| Block type | Props struct in `builtin_blocks()` + template | Yes (template alone: no) |
| Dashboard widget | `.svelte` + if-chain in `SchemaForm.svelte` + SPA rebuild | Yes |
| Business app (starter pack) | `packs/<id>/pack.json` + `include_str!` in `pack.rs`; seeds only theme/brain/pages/posts | Yes |

**Conclusion** [I]: runtime extensibility is limited to *content* (settings, pages, blocks, theme files). Everything *structural* is compile-time — a deliberate decision (CLAUDE.md: "Plugins are compile-time crates", WASM parked).

---

## 8. Design system [V]
- **Tokens:** public theme has 4 (primary, accent, radius, scale) as a settings group → CSS vars; dashboard has 5 separate hard-coded vars. Not shared.
- **Components:** form-only (SchemaForm + Text, Number, Boolean, Select, Markdown, Items, Blocks, BaleLink) + Revisions + ChangesetCard. No table, kanban, chart, modal, toast, pagination components.
- **Generated UI:** nav from `/v1/schema` + `/v1/modules`; list/form from entity JSON Schema. List shows only title + Jalali date.
- **RTL/Persian:** `dir="rtl"`, logical CSS properties, centralized Persian copy and problem-code mapping (`lib/messages.ts`), vendored Vazirmatn, no CDNs ✓.
- **Jalali:** client-only (`Intl` persian calendar), list dates only; public site dates are not Jalali; no date picker.
- **Money/number formatting:** none (no rial/toman, no Persian digits).
- **Responsive:** **zero `@media` queries** in dashboard and public theme.
- **Agent UI composition:** public pages yes (4 blocks); dashboard views no.

---

## 9. Reliability & operations [V unless marked]

| Topic | State |
|---|---|
| Transactions | Every logged write = row + event in one `BEGIN IMMEDIATE`; bus after commit. Exception: user creation is not event-logged |
| Concurrency | Optimistic versions on entities/settings; changeset decide guarded by status + in-proc mutex; per-conversation mutex. All locks in-process (single-process assumption) |
| Integrity | Hash chain + `ground audit verify`; triggers block UPDATE/DELETE. No scheduled verify, no external anchoring of the head |
| Migrations | Forward-only sqlx; entity tables via `CREATE IF NOT EXISTS` at boot; `RESERVED_TABLES` hand-synced and missing `outbox`, `notify_link_codes` |
| Idempotency | Form intake not idempotent (resubmit → duplicate lead + message); outbox at-least-once; multi-op approval not atomic (`partial`) |
| Retry | Outbox backoff 30 s→6 h, 6 attempts, auth errors hold; AI = provider failover only |
| Backup/export | **Not implemented** (ADR 0017). Backup = copy data dir; naive copy of a live WAL DB can be inconsistent [I] |
| Retention | `Lead::RETENTION_DAYS = 730` declared, **never enforced** — no purge job |
| Observability | `tracing` fmt to stderr; no request IDs, access log, metrics; `/healthz` is liveness only |
| Secrets | Plaintext TOML, strong leak-hardening in Debug/errors |
| Tests | 317 cargo (unit, HTTP integration, contract suites, S1/S2 exit tests) + 138 vitest. Gaps: injection scenarios, background loops end-to-end, chat abuse |

---

## 10. Simplicity audit

| # | Finding | Verdict |
|---|---|---|
| S1 | Settings store and entity store duplicate validate → lock → log → emit (`settings/mod.rs:135-254` vs `entity/mod.rs:324-458`) | **Simplify** later: a settings group is a singleton entity [R] |
| S2 | `revisions` table is written (settings, notify) but **never read**; entity history comes from `event_log` | **Remove** or use [R] |
| S3 | `notify::link` writes the settings row by raw SQL, bypassing `SettingsStore` validation (needed for same-tx outbox enqueue) | **Amend**: `SettingsStore::put_in_tx` [I] H0-7 |
| S4 | In-proc `Bus`: `EntityChanged` has zero consumers | Keep only if reactions are coming; else delete [R] |
| S5 | Parsed-but-unused: `module.provides`, `module.kernel`, pack `version`, config `key_file`, entity `RETENTION_DAYS` | Either enforce or remove — declared-not-enforced is worse than absent |
| S6 | 5 registries with no unified self-description | **Amend**: one `GET /v1/describe` composing them, not a new registry [R] |
| S7 | Read permission checks hand-rolled in 3 routes | Fold into a Query primitive [R] |
| S8 | `Weak<Commands>` late binding for `changeset.approve` | Acceptable smell |
| S9 | Dependencies: all used; no obvious bloat | Preserve |
| S10 | Tiny crates (`faq` 40 LOC, `all` 10 LOC) | Justified by compile-time plugin model and the two-consumer rule |

**What would break if half the abstractions were removed?** [I] Removable with little loss: `revisions` table, deprecated `audit` table, `EntityChanged`, unused manifest fields, the `SettingsError` mapping layer. Load-bearing: Command/Policy/Autonomy, EntityStore, event_log, Module, Capabilities, Changeset, outbox.

---

## 11. Docs vs implementation (selected of 27) [V]
- `docs/PRIMITIVES.md` status column is stale for rows 4 (revisions/changesets), 5 (content), 8 (intake), 9 (outbox), 12 (agent) and the adapters table — all built.
- **Two phase vocabularies** coexist and are never mapped: waves/rows/M1–M5 (VISION, KERNEL, PRIMITIVES, roadmap) vs phases E/S/W (platform spec, plans).
- Go-live scope (row 1a) lists media, menus, sitemap — none exist.
- Platform spec Phase S items (export, Kavenegar SMS, SMS-code login, provisioning, Connections, metering) are unbuilt; by the spec's own timebox rule they move to W, but that move is not recorded.
- `KERNEL.md` Admitted/Proposed tables are empty while ~19 candidates have 2+ consumers.
- CLAUDE.md hard constraints unmet: retention rule, export audit, SMS failover, payments.

---

## 12. Answers to the reviewer's questions

| Question | Answer |
|---|---|
| Smallest meaningful unit of functionality? | The **Command** (typed input schema, permission, autonomy, description) [V] |
| Single execution path for humans, agents, automations? | **Yes** for writes: `Commands::run`. Reads are not unified [V] |
| Code-, schema-, metadata- or event-driven? | **Code-defined, schema-derived.** Rust types define structure; JSON Schema drives validation, UI, API and tools. Events are audit, not control flow [V/I] |
| Can it describe itself? | Partly: commands, entity schemas, settings schemas and modules are exposed; relations, events, views and policies are not; no single describe endpoint [V] |
| Can an agent extend the system? | **No.** It can edit content (pages) via approved changesets only [V] |
| Where does business logic live? | In Rust: `Entity::check`, `on_created` hooks, command impls, capability senders [V] |
| Config vs implementation separated? | Yes for infra (TOML) vs business (settings groups) vs seed (packs); provider choice is infra config, so changing AI provider needs a restart [V] |
| Universal vs over-generalized? | Universal: Command, Entity store, event log, capability seams. Possibly over-general now: 5 registries, two versioned stores, a bus with one consumer [I] |
| What would I retain if starting again? | Command spine + autonomy, JSON-blob entities with schema derivation, hash-chained log in the same tx, capability seams with contract suites, changeset approval, single binary + SQLite [R] |

---

## 13. Critique and classification [R]

**Preserve**
- Command → Policy → Autonomy → one transaction → hash-chained event. It is the agent-first foundation the vision asks for, and it already works.
- Changesets (simulate/preview/approve/replay-as-approver). Generalize later, don't replace.
- Capability seams + contract suites + outbox. The right "Connector" shape for Iranian providers and failover.
- Single binary + SQLite + embedded SPA; the two deploy targets are cheap because of it.
- The "two consumers to enter the kernel" rule. It is what keeps this small.

**Simplify**
- Merge settings into entity storage (singleton entities), drop `revisions` and `audit` tables.
- Delete or use `EntityChanged`; remove unused manifest/config fields.

**Amend (small, high-value)**
1. **Query primitive:** a generic, permission-checked, redaction-aware `read` (list/get with simple filters) per entity, used by REST *and* agent tools. Replaces the 3 hand-written reads and the 3 ad hoc permission checks. Cheapest, most leverage.
2. **Semantic field types** as schema annotations first (`x-type: phone|money|national_id|date`), not new Rust types: drives redaction by field (safer than regex), formatting (toman, Jalali, Persian digits) and widgets.
3. **Agent guard:** make "agents never write directly" a check in `Commands::run`, not a property of one caller.
4. **Enforce declared constraints:** retention purge, export (ADR 0017), online backup (`VACUUM INTO`), supervised background tasks.
5. **Self-description:** one `/v1/describe` aggregating the existing registries.

**Replace** — nothing. No decision found that is fundamentally unsuitable.

**Defer** (needs a second real consumer per project rule)
- Runtime-defined entities/fields (ADR 0010) — the largest fork; see §14.
- Relations, conditional policies, workflow engine, configurable agents (goals/triggers/budget), view/layout schema, WASM extensions.

**Do not build (now or possibly ever)**
- A visual programming language, a YAML/JSON DSL for logic, full event sourcing, microservices, a separate graph DB.

**Challenges to the stated objectives**
- "Runtime configurability" conflicts with "compile-time plugins" and with type safety. Recommended middle path: runtime *fields* (ADR 0010, generated columns) before runtime *entity types*; logic stays in Rust.
- "Agents can configure the system itself" multiplies the approval surface. The changeset model scales only if every config change is simulatable and previewable; build that per command, not generically.
- "12 building blocks" vs this codebase: Action/Tool/Command/workflow step are already **one thing** here (Command), and Policy is partly Autonomy. The evidence favours **~7 primitives**: Entity (+ field types), Command, Query, Event, Policy (incl. autonomy), Capability (connector), Module — with Changeset and View as compositions on top.

---

## 14. Scenario costs (current system) [I from §7]

| Scenario | Today | Recompile | New abstractions needed |
|---|---|---|---|
| Simple CRM (contacts, notes) | 1 module crate, 2 entities, ~100 LOC; dashboard free | Yes | Relations (contact ↔ note) |
| Add a custom customer field | Edit struct, redeploy | Yes | ADR 0010 to avoid redeploy |
| Connect Kavenegar SMS | Provider crate on existing seam + config + wiring + outbox channel | Yes | None |
| Overdue invoice reminders | Not possible | — | Money type, scheduler, reactions/workflow |
| Agent manages follow-ups | Not possible (agent can't read leads or write non-page ops) | Yes | Query, simulatable lead commands |
| Agent builds a dashboard | Not possible | — | View schema + table/chart components |
| Install appointments module | New crate + enable per site | Yes | Calendar/date-time types, relations |

---

## 15. Open questions
1. Is runtime-defined *structure* (fields, then entities) a real requirement for the first paying businesses, or is redeploy-per-change acceptable while one operator serves them?
2. Should agents ever act without per-change human approval (e.g. Auto commands within a budget)? This decides whether Autonomy needs conditions.
3. Is "events as a reactive backbone" wanted, or are explicit hooks + outbox enough? This decides whether to invest in the Bus or delete it.
4. Single-process forever? All locks and rate limits are in-memory.
5. Which business is consumer #2 for leads/CRM, and what does it need first?
6. Go-live 2027-01-03 scope: media, menus, sitemap, retention, export — which are must-have?

## 16. Recommended next investigations
- Measure RAM per site and cold-start time (`docs/metrics.md` asks for it) [U today].
- Prototype the Query primitive + one `x-type: phone` annotation and measure the diff size: this tests the "minimum primitives" hypothesis cheaply.
- Spike ADR 0010 generated columns on one entity to price runtime fields.
- Write prompt-injection tests against page and brain content.
- Reconcile PRIMITIVES.md / roadmap vocabulary with phases E/S/W.
