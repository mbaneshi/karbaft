# Karbaft (کاربافت) on Ground — Pass B: Comparative Architecture Review and Final Recommendations

**Subject:** `mbaneshi/svelte-rust-stack`, commit `1ef5c169b73bdcdc477e10c427902432f99caebe` (verified by hash; the tag `arch-review-v1.0-rc.1` is absent from the accessible fork)
**Date:** 2026-12-07
**Mode:** read-only. Builds, tests and experiments ran against temporary directories only. No tracked file was modified; nothing was committed, pushed, merged or deployed.
**Companion:** Pass A ([`PASS_A.md`](PASS_A.md)) is preserved unchanged and is the independent investigation this document compares against.

---

## 0. Scope, sources and evidence labels

### 0.1 What Pass B read that Pass A did not

All previously excluded documents at the review commit: `VISION.md`, `KERNEL.md`, `PARKING.md`, `PRINCIPLES.md`, `docs/PRIMITIVES.md`, all 19 ADRs and their index, `docs/roadmap/*`, `docs/architecture/{ARCHITECTURE_BASELINE,ARCHITECTURE_BLUEPRINT,AUDIT,COMPOSITION,FINAL_REVIEW,REVIEW_ROUND_2,SYSTEM_ARCHITECTURE}.md`, `docs/superpowers/specs/*` (platform design, wave-0 core CMS design) and the headers of `docs/superpowers/plans/*`. "API architecture" is §2 of `SYSTEM_ARCHITECTURE.md`; the "H0 plan" is `REVIEW_ROUND_2.md` §N as amended by §O and `ARCHITECTURE_BASELINE.md` §11/§14; the "candidate baseline" is `ARCHITECTURE_BASELINE.md`.

### 0.2 What could not be reached

- **The deploy-gate PR (#14) and issue #13** live upstream (`mbaneshi/svelte-rust-stack`), which is outside this session's GitHub scope. The accessible fork has no pull requests, issues or tags. **At the review commit, `deploy/deploy.sh` contains no deploy gate** (grep for gate/privacy/H0/refuse: nothing). The baseline tags H0-0 as `[I] implemented`; that is true only of a later commit I could not inspect.
- **Primary external documentation** (caddyserver.com, sqlite.org, w3.org, bits-ui.com) is blocked by the session's network policy. Industry comparisons therefore rest on **search-result text** (marked **[S]**) or **prior knowledge** (marked **[K]**), never on a primary page read in this session. Nothing in the recommendations depends on an external claim that is not also supported by repository evidence or a local experiment.

### 0.3 Correction to Pass A's exposure disclosure

The `.claude/CLAUDE.md` auto-loaded into the session came from the working checkout at `0acdcad`, not from the review commit. At `1ef5c169` the file already carries the two corrections the baseline §19 describes (local model is "a target, H1"; export "is planned for H1 and does not exist yet"). Pass A's E22 ("CLAUDE.md states both apply and export") was true of the loaded copy and is **not** a contradiction at the review commit. Everything else in Pass A stands.

### 0.4 Labels

**[V]** verified in code or by an experiment this session · **[D]** documented in the repo · **[S]** external, search-result text only · **[K]** prior knowledge, unverified · **[M]** measured in this session · **[R]** recommendation. Positions: **AGREE · AGREE WITH AMENDMENT · DISAGREE · MISSING FROM BASELINE · PREMATURE · REQUIRES EVIDENCE · FOUNDER DECISION**.

### 0.5 New experiments run for Pass B (release build, glibc, 4 cores, temporary data dirs) [M]

| Experiment | Result |
|---|---|
| 20 instances, each seeded from the professional pack, idle | RSS 17.3–17.8 MB each, median 17.5 MB; sum 350 MB |
| Same 20 after 60 public requests each | RSS 18.2–18.5 MB each; sum 367 MB |
| Disk per seeded instance (DB + WAL + SHM) | 0.93 MB |
| Authenticated `POST /v1/entities/lead`, 1 / 8 / 32 concurrent clients, 600 each | 569 / 813 / 849 req/s; p50 1.7 / 2.6 / 28 ms; p99 3 / 106 / 155 ms; max 9 / 733 / 657 ms |
| Reads (16 clients) while writes (8 clients) on one instance | reads 1 598 req/s p95 17 ms; writes 606 req/s p99 106 ms |
| `VACUUM INTO` while 8 writers run | 13 ms; copy passes `integrity_check` and `ground audit verify` (2 510 events) |
| DB growth after ≈2 800 leads | 2.97 MB main file, 4.34 MB WAL not yet truncated |
| Noisy neighbour: instance B writes at 32 clients while instance A serves reads | A: 2 268 → 1 212 req/s, p95 5.7 → 12.3 ms |
| Cross-origin JSON POST with a valid cookie (Pass A) | processed (no Origin check) |

Interpretation is in §E. The headline: **memory is not the constraint; CPU sharing and SQLite write tails are**, and a single instance already serves two to three orders of magnitude more writes per second than any small business produces.

---

## A. Executive verdict

1. **The existing architectural research is good and largely right.** The seven documents converge on the same spine Pass A found independently (command → policy → autonomy → one transaction → hash-chained event; changesets; capability seams; outbox; one binary; SQLite per instance), and they already reject the same things (workflow engine, DSL, WASM now, microservices, Redis, Kubernetes). Pass A and the baseline agree on about 80 % of material decisions.
2. **The baseline is sharper than Pass A on privacy.** It found that `event_log.before/after` already stores full lead JSON (verified: `eventlog.rs` stores the exact text and hashes it), that the outbox body keeps the lead in plaintext, and that SQLite keeps freed pages without `secure_delete` (verified: `db.rs` sets only WAL, busy_timeout and temp_store). Pass A flagged erasure as "needs a design" but did not state that today's log already holds personal data. H0-2/3/4 as approved are the right fix, and they must land before the first real lead.
3. **The baseline is weaker than Pass A on four things**, and the founder's new context makes two of them urgent:
   - **the `site` module is still inside core** and the public renderer reads it with raw SQL; no document proposes moving it, yet it is the only rich module and the natural reference implementation of the SDK boundary;
   - **entity types and command names are global**, so two independent modules cannot both define `invoice`; no document addresses this;
   - **users, passwords and sessions** are "after launch" in the baseline; a paying customer who holds a password needs password change and session revocation on day one;
   - **the operating model** (several instances per VPS, scripted lifecycle) is deferred as "fleet tooling, third instance" in the baseline, but with the founder's model it is how customer one is served. Provision/backup/restore/remove scripts belong to the first-customer gate; inventory, rolling upgrade and roll-up can wait.
4. **Two parts of the approved platform spec are premature for the stated commercial objective** and should be explicitly deferred: the control plane as a `ground` instance with a host agent on each server, and self-service demos (SMS-code sign-up, `try-<id>` subdomains, 7-day expiry). The first paid websites are onboarded by the founder; a shell script and a Caddy block do it.
5. **The design system has no foundation yet** and Round 2 argued against sharing admin and public tokens. With the Karbaft identity brief, I disagree: share the token *structure* and the primitive components; keep *theme manifests* separate (Karbaft's brand is one manifest; each customer's brand is another). Adopt a headless, accessible primitive library rather than rebuilding dialogs, menus and comboboxes.
6. **Verdict on the baseline candidate:** approve it as v1.0 with the amendments in §L. They add no runtime service and no new abstraction; they move the `site` module, namespacing, password/session commands, an Origin check, `/readyz` and the instance lifecycle scripts into scope, and they replace the control-plane plan with scripts until evidence demands more.

---

## B. Pass A versus existing baseline: comparison matrix

Columns: Pass A finding · what the baseline documents say · position · reasoning and evidence.

### B.1 Kernel and execution

| # | Topic | Pass A | Baseline | Position | Evidence / reasoning |
|---|---|---|---|---|---|
| 1 | Command spine as the one write path | Preserve (D1) | Preserve; K3 [I] | **AGREE** | `command.rs::run` [V]; exit tests assert actor kinds [V] |
| 2 | Autonomy per command + actor kind | Preserve (D2) | K4 target via H0-1 default `Ask` | **AGREE WITH AMENDMENT** | Pass A I-1 proposed "every agent command is a proposal". The baseline's data-driven variant (default `Ask`, explicit `Auto` opt-in, K4 invariant tested by F1) is cheaper and keeps future `Auto` agent commands possible. Amendment: F1 must iterate **every** registered command, including module and settings commands; today `lead.create/update`, `faq_item.*`, `page.*` are `Auto` [V: `/v1/commands` output] |
| 3 | Changesets as replay | Preserve (D3); generalise to any command (I-1) | Preserve; atomic `run_in(tx)` H1; `partial` removed | **AGREE** | Pass A observed `partial` status [V]; Round 2 D4 is the right fix. Generalising preview per entity (Pass A) = "simulatable commands per kind" (Round 2 §4) |
| 4 | Proposer ∩ approver check | Not raised | Round 2 D2, K5 | **AGREE** (MISSING FROM PASS A) | Moot with one role; cheap; do with atomic changesets |
| 5 | Event log holds personal data | Erasure "needs a design" (O) | Launch blocker; allowlist `AUDIT_VALUES`; H0-2/3 | **AGREE**, baseline sharper | `eventlog.rs:109-142` stores `before/after` text and hashes it [V]; lead has no allowlist [V] |
| 6 | Retention enforcement | Declared, unenforced (E9) | H0-4 sweep + `lead.erase` + `secure_delete` + WAL truncate | **AGREE** | `RETENTION_DAYS` read by nothing [V]; `db.rs` has no `secure_delete` [V] |
| 7 | Background task supervision | Not raised | H0-5 | **AGREE** (MISSING FROM PASS A) | `app.rs:104,124` spawn and drop handles [V] |
| 8 | Two history mechanisms; `revisions`, `audit` tables | Simplify (E5, H1) | AUDIT S1/S2 same | **AGREE** | `revisions` written in `settings/mod.rs:217`, `notify.rs:226`, never read [V] |
| 9 | `notify::link` bypasses `SettingsStore` | Not raised | H0-7 fix | **AGREE** (MISSING FROM PASS A) | `notify.rs:204-226` raw settings write [V] |
| 10 | Query / read primitive | Missing capability (G) | Round 2 B option 1 + description struct, H1 | **AGREE** | Reads check permissions ad hoc in 3 routes [D, consistent with Pass A reading] |
| 11 | Semantic field types | `x-ref`, declared indexes, overlays (K) | `x-type` registry, `phone` first; `x-ref` H2; `x-privacy` | **AGREE** | Same mechanism, same "annotation is the contract, Rust newtype is sugar" reasoning |
| 12 | Custom fields | Per-site schema overlay (K4) | `extra` column + field-definition rows; not before CRM | **AGREE WITH AMENDMENT** | Round 2 F.2 proves overlays cannot live in `data` (typed round-trip strips unknown keys) [V: `entity/mod.rs` canonical round-trip]. Amendment: the merged schema must be what `/v1/modules` publishes, so dashboard and agent see custom fields without code |
| 13 | Entity JSON schema versioning | Blocker F8 | A3 policy accepted; `SCHEMA_VERSION` deferred to first break; F8 fixture DBs H1 | **AGREE WITH AMENDMENT** | Add the first fixture DB (from the first customer's initial release) **before** that customer's first upgrade; the baseline §11 rule already forbids upgrades without it |
| 14 | Capability struct is closed; outbox knows `bale` | E4; registry (I-6) | Not addressed; AUDIT §7 counts "~7 places" for a new seam | **AGREE WITH AMENDMENT** | Registry when the third seam lands (payment or storage); not before. Low cost, no urgency |
| 15 | Modules cannot own settings | E3 | Blueprint §5: must be enabled | **AGREE** | `module.rs` rejects module settings groups [V] |
| 16 | Global type and command namespace | E2; namespace before third module (I-3) | **Not addressed** (R7 only says identifiers are stable) | **MISSING FROM BASELINE · FOUNDER DECISION** | Duplicate types are a boot error [V]; renaming is API-visible, so decide before any outside module and before `/v1` is frozen |
| 17 | `site` inside core; raw SQL in renderer | E1; move out via SDK (I-2) | KERNEL.md: "built-in kernel module"; FINAL_REVIEW A12 uses `faq` as proof | **MISSING FROM BASELINE** | `public.rs` reads `site_page` by SQL [V]; changesets hard-code page ops [V]. §C.3 gives the migration path |
| 18 | `System` actor bypasses autonomy | H5 guard rail | Not addressed | **MISSING FROM BASELINE** (minor) | `command.rs` pass-through [V]; add an allow-list test |
| 19 | Idempotency | Not raised beyond form dupes | Intake dedupe (phone + 10 min) cheaper than keys | **AGREE** | Form resubmit creates duplicate lead + message [D] |

### B.2 Boundaries, SDK, modules

| # | Topic | Pass A | Baseline | Position | Reasoning |
|---|---|---|---|---|---|
| 20 | SDK crate split (Apache) | Step 4 | Logical `core::sdk` in H1; crate at first outside contribution | **AGREE WITH AMENDMENT** | For a solo founder the logical boundary is enough. Amendment: the `site` module (not `faq`) is the conformance consumer that proves it (§C.3) |
| 21 | Three SDK leaks (`SqliteConnection` in hooks, `EntityStore` in `store_commands`, `notify::owner` direct call) | Not itemised | Blueprint §2.2 | **AGREE** (MISSING FROM PASS A) | Verified in `leads/src/lib.rs:on_created` [V] |
| 22 | No module→module dependencies; events only | Not raised | ADR 0009 + Blueprint §2.5 | **AGREE** | Keeps the graph flat; the right call for compile-time crates |
| 23 | Module public routes | I-2 | Not addressed | **MISSING FROM BASELINE** | Needed the moment `site` leaves core; see §C.3 step 2 |
| 24 | Module contract generated from registrations; `module.lock.json` | Not raised | Blueprint §5; lock deferred | **AGREE** | — |
| 25 | Testkit / conformance | M4 | Blueprint §9, H1 | **AGREE** | Most of it exists in `crates/server/tests` [V] |
| 26 | WASM, dynamic libraries, workflow engine, DSL, microservices | Defer/reject | Reject/defer | **AGREE** | — |

### B.3 Operations and deployment

| # | Topic | Pass A | Baseline / spec | Position | Reasoning |
|---|---|---|---|---|---|
| 27 | Backup via `VACUUM INTO` + restore test | F1 | H0-6 | **AGREE** | Verified consistent under load, 13 ms, `audit verify` OK [M] |
| 28 | Off-server copy inside Iran, RPO 1 h / RTO 4 h | Not quantified | Baseline §11, founder decision 4 | **AGREE · FOUNDER DECISION** | — |
| 29 | Users, roles, password, session revocation | Blocker F2/F7 | "before a second human user" / "after launch" | **DISAGREE on timing → AGREE WITH AMENDMENT** | A customer who holds a password needs `user.set_password`, revoke-on-change and a CLI reset on day one (≈1 d). Role management UI can wait for the second human user |
| 30 | CSRF Origin check | Step 0 | SYSTEM_ARCHITECTURE §9 "cheap defence in depth", unscheduled | **AGREE WITH AMENDMENT** | Schedule it in H0 (0.5 d); the gap is live today [M] |
| 31 | `/readyz`, metrics | F6 | H0-9 failure list; `/metrics` deferred to second instance | **AGREE WITH AMENDMENT** | The founder's model has several instances on one VPS from the start, so "second instance" arrives with customer one. Add `/readyz` (DB writable, migrations current, outbox lag, failed count) in H0; Prometheus text later |
| 32 | Deploy builds from the working tree | Not raised | SYSTEM_ARCHITECTURE §11 target: deploy by tag, H1 | **AGREE WITH AMENDMENT** | `deploy.sh` tags by short SHA of HEAD and builds locally [V]. Pull "deploy only a tagged, CI-tested artifact" into the first-customer gate |
| 33 | One process per instance | I-9 | Spec: one process per site + **host agent + control plane** | **AGREE** on process model; **PREMATURE** on host agent/control plane | §E |
| 34 | Proxy | Caddy | Spec: Traefik; SYSTEM_ARCHITECTURE: keep Caddy | **AGREE with SYSTEM_ARCHITECTURE** | Repo ships Caddy [V]; no benefit in switching |
| 35 | Fleet tooling | Step 8 | Deferred to third instance | **AGREE WITH AMENDMENT** | Split: lifecycle scripts now; inventory/rolling upgrade/roll-up later |
| 36 | Self-service demos, SMS-code sign-up, `*.houshkar.ir` wildcard | Not in scope | Spec Phase S items 4–7 | **PREMATURE · FOUNDER DECISION** | Unbuilt at the commit [V]; timebox passed; first customers are founder-onboarded |
| 37 | Capacity from idle RSS ("12 MB → 100 sites in 1.2 GB") | Not extrapolated | Spec §8; FINAL_REVIEW A11 warns against it | **AGREE with A11; spec figure is stale** | Measured 17.5–18.4 MB release RSS [M]; CPU and write tails are the real limits |
| 38 | Secrets at rest / `key_file` | Delete or implement (H2) | Keep 0600 + document; founder decision | **AGREE** | — |

### B.4 Product, UI, commercial

| # | Topic | Pass A | Baseline / spec | Position | Reasoning |
|---|---|---|---|---|---|
| 39 | Shared admin/public design tokens | Share token layer (L) | Round 2 G: do **not** share yet | **DISAGREE with Round 2** | With a named identity (Rangnameh) and five surfaces, a shared token *structure* and primitive set is the cheapest coherent path. Theme *manifests* stay separate (§F) |
| 40 | Renderer registry, list columns, responsive shell | L | Round 2 G steps 1–3 | **AGREE** | First three steps of §F |
| 41 | Headless primitives library | Adopt | FINAL_REVIEW A14: only if dialogs/menus multiply | **AGREE WITH AMENDMENT** | They will multiply with the editor and workspaces; decide now, adopt when the first dialog is built (§F.6) |
| 42 | Views/saved filters as data | K3 | H2 configuration documents | **AGREE** | — |
| 43 | Agent proposes views/overlays as changesets | L5 | Round 2 §4 "configuration documents are changesets" | **AGREE** | — |
| 44 | OpenAPI | Not required | Deferred | **AGREE** | `/v1/describe` first |
| 45 | Brand: Houshkar → Karbaft | — | Spec, ADR 0018/0019, CLAUDE.md say Houshkar | **Documentation update required** | Rename in the Baseline v1 PR; keep "Ground" for the engine |
| 46 | ERP before customers | Not build row 2 before row 1 | VISION, baseline C0–C4 | **AGREE** | The baseline's commercial track already says C0 needs H0, not H4 |

**Totals:** AGREE 27 · AGREE WITH AMENDMENT 12 · DISAGREE 2 (29 timing, 39) · MISSING FROM BASELINE 5 (16, 17, 18, 23 + the operating-model split in 35) · PREMATURE 2 (33 control plane, 36 demos) · FOUNDER DECISION 5 · MISSING FROM PASS A 4 (4, 7, 9, 21), acknowledged.

### B.5 Contradictions between documentation, implementation and proposal

| # | Contradiction | Evidence | Resolution |
|---|---|---|---|
| X1 | Baseline tags deploy gate H0-0 `[I]`; `deploy.sh` at the review commit has no gate | grep [V] | Tag it `[T]` at this commit, or re-tag the baseline to the commit that includes PR #14 |
| X2 | Platform spec: Traefik, host agent, control plane as a `ground` instance, Phase S by 2026-12-08 | spec [D]; SYSTEM_ARCHITECTURE disagrees on Traefik; Phase S items 4–7 unbuilt [V] | Record the timebox outcome: items 4–7 moved to W; adopt Caddy; defer control plane (§E) |
| X3 | Spec capacity "12 MB per site, 100 sites ≈ 1.2 GB" | 17.5–18.4 MB measured [M] | Replace with the measurement method in §E.6 |
| X4 | ADR 0017 "Backup = copying the data directory" | WAL makes a naive copy inconsistent (Round 2 E; SQLite docs [S]) | Amend ADR 0017: backup = `VACUUM INTO` or the backup API |
| X5 | ADR 0008 "repository traits per module" vs one generic `EntityStore` | [V] | Accept baseline §17 amendment |
| X6 | KERNEL.md Admitted/Proposed tables empty while ≈19 candidates have two consumers | [D] | Promote in the Baseline v1 PR (AUDIT §11 already says so) |
| X7 | Wave-0 spec: encrypted secrets, `key_file`, `rotate-key`, `backup`, `import mdx`, `export md`, media, menus, sitemap | none built [V]; `key_file` parsed and unused [V] | Mark the wave-0 spec historical; delete or implement `key_file` |
| X8 | Brand Houshkar in spec/ADRs/CLAUDE.md vs Karbaft | [D] | Rename in docs; engine stays Ground |
| X9 | VISION Horizon 1 "media, auth, analytics and logging" | media and analytics absent [V] | Honest status in README/VISION |
| X10 | `RESERVED_TABLES` lacks `outbox`, `notify_link_codes` | `module.rs:24-36` [V] | Add; one-line fix (AUDIT §9 noted) |
| X11 | Lead `page` slug, form `target` type name: bindings by string, validated at use | COMPOSITION §3-H [D], `forms.rs` [V] | Validate at save/approve (issue #13 follow-up) |

---

## C. Recommended architecture amendments

Each: problem · recommendation · alternatives · cost · fit for a solo founder with coding agents.

### C.1 Make `site` the reference module (MISSING FROM BASELINE)

**Problem.** The module boundary is proven by a 40-line module. The 1 000-line module that exercises blocks, themes, public routes, store-backed commands and changeset simulation sits inside `ground-core`, and `ground-server::public` reads its tables by SQL. Every future rich module (booking, store) will copy whichever pattern is easiest, and today the easy one is "live in core".
**Recommendation.** Move `site` to `crates/modules/site` through the logical SDK boundary, in five reversible steps (§C.3). Each step keeps `public_site`, `s1_exit`, `s2_exit` green.
**Alternatives.** Leave it (zero cost now; the SDK stays untested by anything real). Write a second rich module first (booking) and learn from it (delays the honest boundary by months).
**Cost.** 1–2 weeks of agent-assisted refactoring against an existing test net.
**Fit.** Good: it is mechanical, test-guarded, and produces the SDK's first real consumer.

### C.2 Namespace types and commands before the third module (MISSING FROM BASELINE, FOUNDER DECISION)

**Problem.** `EntityDef::of::<E>(module)` prefixes tables but not types or commands (`lead.create`). Two modules defining `invoice` collide at boot.
**Recommendation.** Canonical names become `<module>.<type>` and `<module>.<type>.<action>`; the API accepts the short form while unambiguous; `/v1/describe` publishes both. Do it before `/v1` is declared frozen (ADR 0007, KERNEL.md "never break the ABI").
**Alternatives.** Keep global names and a registry of "well-known" types (works until the first outside module). Namespace tables only (status quo).
**Cost.** Small now (three modules, one dashboard); large later.

### C.3 Incremental migration of `site` out of core (runnable exit tests)

| Step | Change | Exit test |
|---|---|---|
| 1 | `public.rs` reads pages and posts through `EntityStore` (or the H1 read operation), not SQL | fitness: no `site_` table name in `crates/server/src` SQL; `public_site` tests green |
| 2 | SDK gains `PublicRoutes`: a module registers `(pattern, read-op, template)`; the server's public router becomes a generic table; templates ship inside the module crate (`include_dir`) with the existing override dir | `/`, `/{slug}`, `/blog/*`, `/f/*` served from registrations; `s1_exit` green |
| 3 | Blocks become module-contributed (`ModuleBuilder::block::<B>()`); `faq` contributes an FAQ block | blocks registry has two providers (the kernel rule's second consumer); render test for the FAQ block |
| 4 | `ModuleBuilder::simulatable::<C>()`: a command declares how to apply itself to a draft document; changesets drop `SIMULATED_COMMANDS` | `s2_exit` green; an agent `faq_item.create` yields a proposal with a generic before/after card |
| 5 | Move `crates/core/src/site/*` to `crates/modules/site`; `ThemeTokens` becomes the first module-owned settings group; host adds one line | `cargo metadata`: `ground-core` has no `site` symbols; module settings rejection branch removed; all tests green |

### C.4 Password and session commands in H0 (AMENDMENT to baseline §11)

`user.set_password` (Human only, `Ask` for agents, invalidates every other session of that user), `user.revoke_sessions`, CLI `ground user set-password` for recovery. Event-logged without values. ≈1 day. Role management: H1.

### C.5 Origin check and `/readyz` in H0

Reject mutating `/v1` requests whose `Origin` (or `Sec-Fetch-Site`) is cross-site when a session cookie is present; keep SameSite=Lax and JSON-only as the second layer. `/readyz` returns 503 unless: DB writable, migrations current, outbox oldest-due < 15 min, failed outbox rows = 0 (or a count), last `audit verify` time. ≈1 day for both.

### C.6 Everything else: adopt the baseline as written

H0-1…H0-9 as approved; H1 logical SDK + three leak fixes, `/v1/describe`, output and error contracts, `Ctx` middleware with request id and spans, `x-type`/renderer registries, testkit conformance, dead-letter visibility, config export, atomic changesets, deploy by tag, `cargo deny`; H2 configuration documents, `x-ref`, due jobs; H3 kernel nouns, Zibal with payment-intent rows, Kavenegar.

---

## D. Target architecture and dependency diagrams

### D.1 Compile-time dependency graph (target; today's differences in brackets)

```
                 ┌──────────────────────────────┐
                 │ web/ui  (Svelte 5 primitives, │   consumed by dashboard, editor,
                 │ tokens.css from tokens.json)  │   workspaces; marketing site uses
                 └──────────────┬───────────────┘   tokens.css only
                                │ build-time
┌─────────────┐   ┌─────────────▼──────────────┐
│ themes/*    │   │ web/dashboard (SvelteKit SPA,│
│ (manifests, │   │ embedded by rust-embed)      │
│ templates)  │   └─────────────┬───────────────┘
└──────┬──────┘                 │
       │ include_dir            ▼
┌──────▼─────────────────────────────────────────────────────────────┐
│ ground-server (host, AGPL): axum, auth, /v1, public router table,  │
│ CLI (serve, migrate, user, backup, restore, audit, pack, fleet?)   │
└──┬──────────────┬──────────────────────┬───────────────────────────┘
   │              │                      │
   ▼              ▼                      ▼
modules/*      adapters/*            ground-core (AGPL)
 site [today in core]  bale            command · policy · entity · settings ·
 leads               openai-compat     eventlog · outbox/jobs · changeset ·
 faq                 kavenegar [T]     capability senders · module registry ·
 booking [T]         zibal [T]         semantic registry [T] · data lifecycle [T]
 store [T]           storage [T]              │
   │              │                           ▼
   └──────┬───────┘                 ground_core::sdk  (logical now; Apache crate
          └────────────────────────► at first outside contribution)
testkit (dev-dep of modules/adapters) ─► sdk + core
```

Rules D1–D4 of the Blueprint apply; fitness F13/F14 enforce them in CI.

### D.2 Runtime: one business = one instance

```
 VPS (Iran)                                   onprem mini PC
 ┌──────────────────────────────────────┐     ┌──────────────────────────┐
 │ Caddy (generated Caddyfile, one block│     │ Caddy or none            │
 │ per hostname; HTTP-01)               │     │ ground@<biz>.service     │
 │  ├─ biz-a.karbaft.ir → :39001        │     │  /var/lib/ground/<biz>/  │
 │  ├─ shop.example.ir  → :39002        │     │   ground.db(+wal) themes/│
 │  └─ ...                              │     │   backups/ site.toml     │
 │ systemd ground@biz-a  (DynamicUser,  │     └──────────────────────────┘
 │   StateDirectory, MemoryMax, CPUQuota)│
 │ systemd ground@biz-b                  │     same binary, same unit, same
 │ ground-backup.timer → VACUUM INTO,    │     scripts; move = stop, copy
 │   encrypt, copy off-host (Iran)       │     data dir, start
 │ /usr/local/bin/ground-<version>       │
 │   (shared immutable binary, symlink)  │
 └──────────────────────────────────────┘
```

### D.3 Composition model (unchanged from baseline, with the two amendments)

Nouns: Type · Entity · Operation (read|write) · Event · Capability · Renderer · Module. Bindings R1–R7. Amendments: (a) operation and type identifiers are module-qualified; (b) modules may contribute public routes and blocks.

---

## E. Production deployment and fleet-management recommendation

### E.1 Assessment of the proposed operating model

| Proposal | Verdict | Notes |
|---|---|---|
| One independently provisioned instance per business | **Adopt** | Matches the code's single-site assumption (in-memory locks, rate limiter, one SQLite) [V]; blast radius per business; restore one business without touching others |
| Several instances on one Iranian VPS initially | **Adopt** | 20 instances ≈ 367 MB warm [M]; a 4 GB VPS holds ~100 idle instances by memory alone; CPU is the real budget (§E.4) |
| Separate DB, config, storage, credentials, backup lifecycle per instance | **Adopt** | Already the layout (`data_dir`, `site.toml`, `themes/active`) [V]; add `backups/` and a per-instance secrets file with 0600 |
| Scriptable provision / deploy / upgrade / rollback / backup / restore / remove | **Adopt, and pull into the first-customer gate** | Today only `deploy.sh cloud|onprem <site>` exists [V]; no provision, backup, restore, remove, rollback |
| Shared immutable binaries | **Adopt** | `/usr/local/bin/ground-<tag>` + per-instance symlink; rollback = re-point symlink + restore if a migration ran |
| Central reverse proxy, monitoring, fleet admin | **Adopt proxy now; monitoring minimal; fleet admin later** | Caddy with a generated Caddyfile; `/readyz` scraped by one cron; inventory file is the "fleet admin" until ≥ 20 instances |
| Custom domains and subdomains | **Adopt** | `<biz>.karbaft.ir` via DNS wildcard + per-host Caddy blocks; custom domain = one more block + HTTP-01 once DNS points at the VPS. Caddy's on-demand TLS with an `ask` endpoint is the scale-out path [S] but needs a highly available endpoint and abuse controls; not needed below ~50 domains |
| Move an instance to another server | **Adopt** | stop → `VACUUM INTO` → copy dir + config + secrets → start → DNS. Document and test it (baseline scenario 13 "unverified") |
| Customer-owned infrastructure later | **Adopt** | The same systemd unit is the `onprem` target already [V]; the docker image remains for customers who want containers |

### E.2 Alternatives

| Model | Isolation | Upgrades | Noisy neighbour | Ops complexity | Verdict |
|---|---|---|---|---|---|
| **Process + SQLite per instance (systemd template unit)** | Linux user per instance (DynamicUser), private tmp, read-only system, cgroup limits per unit [S: systemd.resource-control] | per instance, by symlink | bounded by `CPUQuota`/`MemoryMax` | one unit file, shell scripts | **Recommended** |
| Container per instance (current `cloud` path) | stronger fs/namespace isolation, cap-drop, scratch image [V] | per container | cgroups too | Docker daemon, registry reachable from Iran [U], image pulls | Keep as an option for customer-owned hosts that want it; not the default on the shared VPS |
| Shared multi-tenant process (one binary, many DBs) | none between tenants (in-process) | all-or-nothing | one hot tenant slows all | one process to watch | **Defer**: the code's single-site assumptions (in-memory locks, rate limiter, poller offsets) would need a tenant dimension; the gain (RAM) is small at 17 MB/instance |

### E.3 SQLite behaviour under this model (measured)

- A single instance sustains ~800 writes/s at p50 under 30 ms with 32 concurrent writers; the p99 tail (100–150 ms) and occasional 500–700 ms maximums are `BEGIN IMMEDIATE` contention plus checkpointing [M]. A small business generates perhaps tens of writes per minute. **Write throughput is not a constraint; tail latency under bursts is the thing to watch**, and the 5 s `busy_timeout` [V] means bursts degrade, not fail.
- Reads on one instance fall by ~45 % while a neighbour hammers writes at 32 clients on 4 shared cores [M]. That is CPU sharing, not SQLite: `CPUQuota=` per unit bounds it.
- `VACUUM INTO` produced a consistent, verifiable copy in 13 ms under write load [M]. The WAL file does not shrink on its own (4.3 MB after 2 800 leads [M]); the H0-4 `wal_checkpoint(TRUNCATE)` after purge, or a periodic checkpoint, keeps disk predictable. Backups must never be `cp` of a live WAL database (ADR 0017 needs amending; SQLite forum and docs agree [S]).
- Disk: ≈0.9 MB per seeded instance; ≈1 KB per lead plus its event; backups × retention window dominate disk, as FINAL_REVIEW A11 predicted.

### E.4 Resource limits and capacity rule

Per instance on the shared VPS: `MemoryMax=96M` (5× measured warm RSS, leaving headroom for the dashboard SPA embed and the AI turn), `MemoryHigh=64M`, `CPUQuota=50%`, `TasksMax=64`, `LimitNOFILE=1024`. Host: reserve 1 core and 1 GB for Caddy, backups and the OS. Initial ceiling per 4-core/8 GB VPS: **40 instances**, raised only by the methodology below.

### E.5 Minimal initial implementation (first customer)

1. `deploy/ground@.service` gains `MemoryMax`, `MemoryHigh`, `CPUQuota`, `TasksMax` (it already has `DynamicUser`, `StateDirectory` [V]).
2. `scripts/instance` (one shell script, subcommands): `provision <id> <hostname>` (dir, config, secrets file, user add via stdin, pack apply, unit enable, Caddy block, reload), `upgrade <id> <tag>` (backup → symlink → restart → `/readyz` → else rollback), `backup <id>`, `restore <id> <file>`, `move <id> <host>`, `remove <id>` (export first, then purge with an event), `status` (loops `/readyz`).
3. `ground backup|restore` subcommands in the binary (H0-6) so the script never touches SQLite directly.
4. `deploy/Caddyfile` generated from `deploy/instances.toml` (the inventory file: id, hostnames, port, tag, backup target).
5. A nightly `ground-backup.timer` that runs `backup` for every instance, encrypts (age or GPG, key off-host), copies to a second Iranian host or Arvan object storage, and verifies by restoring one random instance into a temp dir and running `audit verify`.
6. Release workflow on tag: musl binary + checksum; `deploy.sh` refuses untagged or dirty trees for production.

### E.6 Evidence-driven capacity methodology

Do not derive a number from RSS. Run this on the real VPS class before raising the per-host ceiling:
1. **Traffic model per instance class**: brochure site (≈2 000 public reads/day, 5 leads/day), active business (≈20 000 reads/day, 200 writes/day, 50 agent turns/day). Encode as a replayable script (the Pass B bench is a start).
2. **Scale N**: 10, 20, 40, 80 instances; 10 % "active", 90 % brochure; one "abusive" instance at 32 concurrent writers to model a bad neighbour.
3. **Measure**: per-instance p50/p95/p99 for public reads and dashboard writes; host CPU steal and load; RSS and `MemoryHigh` throttling events; WAL and backup sizes; backup window duration; `/readyz` flaps.
4. **Pass criteria**: brochure p95 < 100 ms, active p95 < 300 ms at the edge; no instance OOM-killed; nightly backup window < 30 min; restore of the largest instance < 10 min.
5. **Ceiling** = the largest N that passes with 30 % headroom; record it in `docs/metrics.md` with the VPS class and binary tag. Re-run at each release that changes the request path.

---

## F. Design-system architecture recommendation (Rangnameh — رنگ‌نامهٔ کاربافت)

### F.1 Position

A coherent visual system, not CSS files: one token source, one primitive set, several theme manifests, five surfaces that share foundations and differ in shells. Round 2 §G's "don't share admin and public tokens" is reversed for the *structure* and *primitives*; it stands for *brand values*: Karbaft's dashboard wears the Karbaft manifest, a customer's site wears the customer's manifest, both resolved through the same token names.

### F.2 Token architecture

| Layer | Content | Source of truth | Output |
|---|---|---|---|
| Primitive tokens | Rangnameh palettes (Orosi, Ronas, Zaferan, Khesht, Hirkan, Tazhib) as OKLCH ramps (e.g. 11 steps each), neutrals, type scale, space scale, radii, border widths, elevation levels, motion durations and easings, breakpoints | `web/design/tokens/primitives.json` in the **DTCG 2025.10 format** (first stable Design Tokens Format Module, Oct 2025 [S]; the companion Resolver module describes modes such as light/dark [S]) | generated: `tokens.css` (custom properties), a TS module, and a Rust `tokens.rs` consumed by minijinja filters |
| Semantic tokens | `surface.{base,raised,sunken,overlay}`, `text.{primary,secondary,muted,inverse,link}`, `accent.{primary,secondary}`, `state.{info,success,warning,danger}` × `{bg,fg,border}`, `focus.ring`, `border.{subtle,strong}`, `motion.{fast,base,slow}`, `radius.{control,card,sheet}` | `semantic.json`; each *theme manifest* maps semantic → primitive per mode | per-theme CSS: `[data-theme="orosi"][data-mode="dark"] { --surface-base: … }` |
| Component tokens | `button.primary.bg`, `field.border`, `card.shadow`, `nav.width` | `components.json`, mapping to semantic only | component CSS reads only component or semantic tokens; never primitives |
| Decorative tokens | gradients, materials (glass, grain), geometric pattern fills, hero light effects | `decor.json`; **never used for text, controls or state** | keeps "expressive without compromising usability": contrast rules apply to the functional layers; the Orosi stained-glass gradients live here |

Rules: every semantic pair passes WCAG AA (4.5:1 text, 3:1 UI) in both modes, checked by a script in CI; themes override at the semantic layer only; a theme manifest is `{id, version, label_fa, palettes[], modes{light,dark}, type{family,scale,features}, radius, motion, decor}` validated by JSON Schema and **versioned like a pack**. The existing `ThemeTokens` settings group (`primary, accent, radius, scale`) becomes a *projection*: a customer picks a palette and mode and may override a few semantic slots; the server renders the resolved CSS into the public page.

### F.3 Typography and Persian text

- Vazirmatn stays the base (vendored; consider the variable font to cut weights). Pair a display face only if licensed for offline vendoring; otherwise Vazirmatn at display sizes with tighter line-height.
- Tokens: `font.size.*` on a modular scale tuned for Persian x-height, `line-height` 1.7–1.9 for body (today 1.8 [V]), no letter-spacing on Persian, `font-feature-settings` for Persian digits where the font supports it, and a `digits` preference (Persian default) applied by **one formatting module** (Rust filters for minijinja and Bale messages, TS for Svelte) with shared test vectors (baseline F7).
- Jalali everywhere on screen (today dashboard only [V]; the public blog shows ISO [D]). The shared formatting module closes that.
- Mixed-direction rules: `dir="auto"` on user text, `dir="ltr"` on codes/URLs (already followed [V]); logical properties only; icons that imply direction are mirrored by a declared list.

### F.4 Layout, motion, accessibility

- Logical spacing and RTL: all primitives use `inset-inline-start`, `margin-inline`, `padding-block`; a lint forbids physical left/right in `web/ui`.
- Shells: `Simple` (single column, bottom nav, ≥320 px) for owners on phones; `Admin` (today's two-column, made responsive) for the dashboard; `Workspace` (resizable, dockable panels, persisted layout) for future professional surfaces. Shells are the only place layout logic lives.
- Motion tokens: durations 80/160/240/400 ms, three easings; micro-interactions only as feedback (save, approve, publish, error) and spatial continuity (sheet open, panel dock). `prefers-reduced-motion` collapses all durations to 0 except opacity.
- Accessibility is a gate: focus-visible rings from tokens, skip link, landmarks, `aria-live` for status (already used [V]), axe-core in Playwright, keyboard tests per primitive.

### F.5 Surfaces: shared versus independent

| Surface | Shares | Independent |
|---|---|---|
| 1. Karbaft marketing site (`karbaft.ir`, static) | tokens.css, Karbaft theme manifest, type system, icon set | its own page templates; may use decorative tokens freely; no SPA |
| 2. Business administration dashboard | tokens, primitives, Admin and Simple shells, formatting module, renderer registry | data-dense patterns (tables, forms, approval cards) |
| 3. Website and application editor | tokens, primitives, Workspace shell (first consumer), block schemas | canvas/preview frame, block palette, diff/preview UI |
| 4. Customer-facing websites | token *names*, formatting module, block templates | customer theme manifest and templates (minijinja, server-rendered, no JS required); never load the dashboard bundle |
| 5. Future professional workspaces | everything in 2 + Workspace shell + data-viz primitives | domain panels |

Public sites and the dashboard must stay **separately deliverable**: a customer site is a few KB of CSS from the resolved manifest, not the dashboard's bundle.

### F.6 Build versus adopt

| Area | Recommendation | Reasoning |
|---|---|---|
| Component primitives (dialog, menu, popover, tooltip, tabs, combobox, select, switch, slider, accordion, toast, date picker) | **Adopt a headless, unstyled Svelte 5 library (Bits UI; Melt UI builders as the alternative)** and style it with tokens | They are described as unstyled, accessible primitives built on Melt UI builders with Svelte 5 runes usage [S]; rebuilding focus traps, typeahead and ARIA patterns is where small teams lose months. **REQUIRES EVIDENCE:** RTL keyboard behaviour (arrow-key direction in menus/tabs/sliders), Persian calendar support in the date picker, and licence must be checked against the library's own docs (unreachable from this session) before adoption |
| Simple primitives (button, field wrapper, input, textarea, checkbox, badge, card, table shell) | **Build** on native elements | already exist in a thin form [V]; native semantics suffice |
| Accessibility behaviour | **Adopt** (from the library) + **test** (axe-core via Playwright, keyboard scripts) | per founder guidance: do not rebuild mature mechanisms |
| Styling | **Build**: plain CSS with custom properties generated from tokens; no utility framework | Tailwind would add a second token vocabulary; the generated `tokens.css` is the single vocabulary |
| Icons | **Adopt** an open set (e.g. Lucide, ISC [K]) vendored as SVG sprites with an RTL mirror list | no CDN at runtime [V constraint] |
| Animation | **Build** with CSS transitions and Svelte transitions bound to motion tokens; no animation framework | enough for feedback and spatial motion |
| Data visualization | **Build minimal** SVG primitives (bar, line, sparkline, KPI tile) on tokens, RTL axes, Jalali time axis, Persian digits | the first consumer is the lead funnel; an external chart library's RTL support is **REQUIRES EVIDENCE** |
| Jalali date picker | **Build on the adopted calendar primitive** if it supports the Persian calendar; otherwise build | REQUIRES EVIDENCE |
| Visual regression | **Adopt** Playwright `toHaveScreenshot` on component lab pages, run in a fixed Docker image for font stability [S] | baselines per theme × mode × direction |
| Theme packaging | **Build**: `themes/<id>/manifest.json` + templates, versioned, validated at boot, exported with the site | Shopify distributes Polaris tokens as a versioned package in several formats [S]; the idea transfers, the tooling does not |

### F.7 Order of work

1. Token source + generator + Karbaft manifest (Orosi light/dark) + contrast check in CI. 2. Renderer registry, list columns, responsive Admin shell (Round 2 G steps). 3. Adopt primitives; component lab route under `/admin/lab` (dev-only) with axe and screenshot tests. 4. Public theme consumes the resolved manifest; `ThemeTokens` becomes a projection. 5. Simple shell for mobile owners. 6. Workspace shell with the editor as first consumer. 7. Data-viz primitives with the lead funnel.

---

## G. Revised H0 production-readiness plan

### G.1 Reconciliation of Pass A's six blockers with H0

| Pass A blocker | H0 item | Status at the review commit | Change proposed |
|---|---|---|---|
| F1 backup/restore/export | H0-6 | not built [V] | keep; add off-host encrypted copy + automated restore test; export → H1 (config half first) |
| F2 users/roles/password/sessions | none | `user add` only [V] | **add H0-10**: `user.set_password`, revoke sessions, CLI reset (1 d); roles → H1 |
| F3 agent reach > changeset coverage | H0-1 | `lead.*`, `faq_item.*`, `page.*` are `Auto` [V] | keep; F1 iterates every command |
| F4 personal-data lifecycle | H0-2/3/4 + `lead.erase` | not built [V]; events hold full payloads [V] | keep as approved |
| F5 SMS/payments absent | not H0 | — | agree: not needed for a paid website with Bale notifications |
| F6 observability | H0-9 | `/healthz` = `SELECT 1` [V] | keep; **add `/readyz`** (0.5 d) |

### G.2 Missing H0 tasks (added)

| # | Task | Why now | Effort |
|---|---|---|---|
| H0-10 | Password change + session revocation + CLI reset | the customer holds a password | 1 d |
| H0-11 | Origin/`Sec-Fetch-Site` check on mutating `/v1` | live gap [M]; trivial | 0.5 d |
| H0-12 | `/readyz` with DB, migrations, outbox, failures | the lifecycle scripts need a truth signal | 0.5 d |
| H0-13 | Instance lifecycle scripts + inventory file + generated Caddyfile + unit limits (§E.5 items 1, 2, 4) | this is how customer one is operated | 2 d |
| H0-14 | Release by tag; `deploy.sh` refuses dirty/untagged for production | the deployed artifact must be the tested one | 1 d |
| H0-15 | First migration fixture DB (F8) captured at the first customer's release | required before that customer's first upgrade | 0.5 d |
| H0-16 | `RESERVED_TABLES` completed; `key_file` removed or implemented | declared-not-enforced hygiene | 0.5 d |

### G.3 Priorities to correct

- **H0-7 (K1–K5 invariant tests)**: K1–K3 are valuable; **K5 (proposer ∩ approver) is moot with one role** and can move to H1 with atomic changesets. Saves ~0.5 d.
- **H0-8 (Persian privacy notice)**: keep; it is a legal text, not engineering, and gates the first lead.
- **Platform spec Phase S items 4–7** (SMS-code login, provisioning host agent, demos, Connections + metering, wildcard cert, smsgate): **not H0, not H1**; founder decision to move to W explicitly.

### G.4 Unnecessary for the first customer

Control plane as a `ground` instance; host agent; self-service demos; metering and billing; OpenAPI; `/metrics` in Prometheus format; private registry; three-way pack upgrade; module lock files; roles UI.

### G.5 Dependencies

```
H0-2 (classification, phone) ─► H0-3 (safe payloads, cause) ─► H0-4 (sweep, erase, secure_delete)
H0-1 (default Ask) ──────────────────────────────────────────► F1 test
H0-6 (backup/restore) ─► H0-13 (scripts call it) ─► H0-14 (upgrade = backup → symlink → readyz → rollback)
H0-12 (/readyz) ─► H0-13
H0-5 (supervision) ─► H0-4 (sweep runs supervised)
H0-10, H0-11, H0-15, H0-16: independent
Deploy gate (H0-0) depends on the H0-3 privacy test existing
```

### G.6 Security invariants to hold at launch

K1–K6 (baseline) plus: S1 agents never approve (`Never`) [V]; S2 visitors run only `<type>.intake` [V]; S3 no personal value in logs, metrics or problem bodies; S4 secrets never enter the event log, exports or backups' manifest; S5 mutating `/v1` requests require same-site origin (H0-11); S6 cookie `Secure` whenever `base_url` is https [V] and production `base_url` is always https (script-enforced); S7 the agent reads no personal entity (`AGENT_READ = None` default, Round 2 B); S8 the System actor runs only an allow-listed command set (pack apply, sweeps).

### G.7 Measurable acceptance criteria (first customer)

1. `cargo test` includes F1 (agent × every mutating command → only explicit `Auto` succeeds), F2 (sentinel lead → create/update/erase/purge → no sentinel in any live table or checkpointed WAL), F3 (failure injection → no row/event/outbox change), F5 (backup → fresh dir → serve → same pages and leads, `audit verify` ok), F19 (terminal outbox failure listed and retryable).
2. `scripts/instance provision` creates a serving instance with TLS in under 5 minutes; `upgrade` to a bad tag rolls back automatically; `restore` of a nightly backup passes `audit verify`; `move` to a second host serves the same site.
3. `/readyz` returns 200 on all instances after a deploy; a forced outbox failure flips it to 503 within 15 min.
4. Cross-origin JSON POST with a cookie → 403.
5. Password change invalidates other sessions (test).
6. Privacy notice published in Persian; retention and backup windows stated.
7. RAM, p95 and disk per instance recorded in `docs/metrics.md` for the launch tag.

### G.8 First-customer versus fleet-scale

| First customer (H0 + additions) | Fleet scale (H1–H3) |
|---|---|
| default-deny agent; safe payloads; retention/erasure; backup + restore test; supervision; password/session; Origin check; `/readyz`; lifecycle scripts; deploy by tag; privacy notice | inventory-driven rolling upgrades; `/metrics` + alerts; on-demand TLS with `ask`; metering and billing; self-service onboarding; control plane (if ever); roles UI; export/import round-trip; `cargo deny`; fixture DB per release |

---

## H. Incremental implementation roadmap with runnable exit tests

| Step | Scope | Exit test (runnable) |
|---|---|---|
| 0 | Hygiene: Origin check, `/readyz`, `RESERVED_TABLES`, `key_file`, release workflow on tag | integration tests for 403 and 503; CI produces a checksummed musl binary on tag |
| 1 | H0-1, H0-2, H0-3, H0-4 (+ `lead.erase`), H0-5 | F1, F2, supervision panic test; `s1_exit`/`s2_exit` green |
| 2 | H0-6 backup/restore commands; H0-10 password/session | F5; "other sessions invalid after password change" |
| 3 | H0-13 lifecycle scripts + inventory + Caddyfile generation + unit limits; H0-14 | provision → serve → upgrade → bad tag rollback → restore → move, scripted end to end on a staging VPS; recorded in `docs/metrics.md` |
| 4 | **First paying customer live** (C0) | acceptance criteria §G.7 all green; one real lead; one real approved agent changeset |
| 5 | H1 kernel: logical SDK + three leaks; `site` migration steps 1–3 (§C.3); namespacing with aliases; module settings | no `site_` SQL in server; blocks have two providers; `faq` settings group appears in the dashboard |
| 6 | H1 contracts: `/v1/describe`, output/error schemas, `Ctx` middleware + request id + spans, generated reads + `AGENT_READ`, atomic changesets + proposer∩approver, `site` steps 4–5 | F6 snapshot; agent `faq_item.create` → proposal; `partial` gone; `ground-core` has no `site` |
| 7 | Design system 1–3 (§F.7): tokens + Karbaft manifest + contrast CI; renderer registry + list columns + responsive shell; primitives adopted + lab + axe + screenshots | contrast script green; axe zero violations on lab; screenshot baselines for orosi × {light,dark} |
| 8 | Dead-letter visibility; config export → `pack apply` round-trip (F18); `cargo deny`; fixture DB per tag (F8) | F18, F8 green |
| 9 | Design system 4–5: public themes consume manifests; Simple mobile shell | public home passes Lighthouse budget; mobile owner flow (login → leads → approve) passes on 360 px |
| 10 | H2: `x-ref`, filters + declared indexes, saved views, custom fields (`extra`), due jobs (retention sweep migrates onto them) | CRM-type customer runs on configuration only; a view saved by the agent via changeset |
| 11 | Adapters: Kavenegar + second SMS, Zibal with payment-intent rows, storage port (local + Arvan), local-LLM contract run | contract suites green per adapter; "payment succeeded, response lost" reconciled by polling test |
| 12 | Fleet: inventory-driven rolling upgrade, `/metrics`, nightly verify roll-up, on-demand TLS when domains > 50 | upgrade 10 staging instances with zero failed `/readyz`; one dashboard of instance health |
| 13 | Design system 6–7: Workspace shell with the editor; data-viz primitives | editor passes axe + screenshots; lead funnel chart renders RTL with Jalali axis |

Steps 5–7 can run in parallel with coding agents; 4 is the first commercial gate and nothing after it starts before it.

---

## I. Decisions requiring founder approval

1. **Approve Baseline v1.0 with the §L amendments** (or without specific ones).
2. **Namespacing** of entity types and command names (`leads.lead.create`) with short aliases, before `/v1` is frozen. API-visible.
3. **Move `site` out of core** as the SDK's reference module in H1 (1–2 weeks with no user-visible feature).
4. **Defer the control plane as a `ground` instance, the host agent and self-service demos** to after the fifth paying customer; operate customer one with scripts. Record Phase S items 4–7 as moved to W.
5. **Caddy, not Traefik**, as the shared proxy; generated Caddyfile now, on-demand TLS later.
6. **Per-instance limits and the first host ceiling** (§E.4: 40 instances per 4-core/8 GB VPS until measured otherwise).
7. **Backup policy**: RPO 1 h or 24 h; off-host target inside Iran; encryption key custody; retention window stated in the privacy notice (baseline decision 4, still open).
8. **H0 additions** H0-10…H0-16 and moving K5 to H1.
9. **Design system**: share token structure and primitives across surfaces (reversing Round 2 §G); adopt a headless primitive library pending the RTL/Persian-calendar evidence check; Orosi light and dark as the launch theme; Rangnameh palettes as versioned theme manifests.
10. **Erasure semantics**: baseline approach (payload omission, no chain rewrite) confirmed; agent-chat retention 90 d, changesets 365 d, backups 30 d (baseline D3 proposal).
11. **Brand/documentation**: rename Houshkar → Karbaft in docs; keep Ground as the engine name; which hostnames (`<biz>.karbaft.ir`) and whether `karbaft.ir` marketing is static on `gh-pages` or served by a Ground instance.
12. **Third-party native modules**: first-party only until a second maintainer exists (baseline decision 5).
13. **Toman vs rial display default** (FINAL_REVIEW E4.3) when commerce starts.

---

## J. Risks, unresolved questions and evidence gaps

| # | Risk / gap | Mitigation |
|---|---|---|
| R1 | Baseline `[I]` tags refer to a later commit (deploy gate) | re-tag against the commit under review or review the later commit |
| R2 | External documentation unreachable: Caddy on-demand TLS semantics, SQLite `VACUUM INTO` consistency statement, Bits UI Svelte 5/RTL/licence, DTCG details are **[S]/[K]** only | verify each before the adoption step that depends on it (F.6, E.1) |
| R3 | Experiments ran on glibc release builds on a 4-core container, not the musl/scratch image on an Iranian VPS | repeat §E.6 on the target VPS class |
| R4 | SQLite p99 tails (100–150 ms) and 0.5–0.7 s maxima under 8–32 concurrent writers [M] | irrelevant at small-business write rates; the agent and bulk imports are the only burst sources; keep `busy_timeout` 5 s; measure after atomic changesets |
| R5 | Noisy neighbour is CPU, not I/O [M] | `CPUQuota` per unit; measure steal on the real VPS |
| R6 | Privacy: the Bale copy of a lead is outside our control (Round 2 M4) | privacy notice; consider sending a link to the lead instead of the content (owner decision) |
| R7 | Agent prompt injection via page/brain content (AUDIT §6) | low blast radius with default `Ask`; add F12 injection tests in H1 |
| R8 | No real customer data yet (Round 2 O4) | keep it that way until H0-3 lands; the deploy gate enforces it |
| R9 | Solo founder bus factor: no second maintainer, unsigned tags | first-party modules only; document runbooks in `deploy/README.md`; nightly restore test is the safety net |
| R10 | Iranian registry/CDN availability for container images [U] | the systemd + binary path needs no registry; keep docker optional |
| R11 | Local LLM "first-class" remains a target [D] | H1 contract run against a local OpenAI-compatible server; until then onprem AI degrades honestly |
| R12 | Design-system work can expand without bound | the lab, the contrast script and the screenshot baselines are the gates; ship Orosi light/dark first |

Unresolved questions (not decidable from the repository): pricing per instance; whether customers will accept Bale-only notifications before SMS exists; which local model and machine for onprem AI; whether any customer needs media uploads before a store module (likely yes for a brochure site: logo and a few images).

---

## K. Preserve, amend, defer, reject

**Preserve** — command spine with autonomy; changesets as replay with preview; hash-chained event log in the write transaction; capability seams + contract suites + ordered failover; transactional outbox; one binary, SQLite per instance, embedded dashboard; compile-time module crates; "two consumers to enter, three to freeze"; JSON Schema with `x-*` as the shared type language; RFC 9457 problems with stable codes; Persian-first discipline; secret hygiene; Caddy; the H0 privacy design (allowlisted payloads, no chain rewrite, `secure_delete`, erasure command); the baseline's reject list.

**Amend** — H0 with H0-10…H0-16 and K5 → H1; baseline §7 to name `site` as the reference module and add public routes to the SDK; §9 to add module-qualified identifiers; §11 to split lifecycle scripts (now) from fleet tooling (later) and to adopt systemd template units with cgroup limits as the shared-VPS default; §13 with the §0.5 measurements; ADR 0008 and ADR 0009 as baseline §17; ADR 0017 (backup = `VACUUM INTO`, never a raw copy); ADR 0018/0019 and the spec for the Karbaft brand; Round 2 §G to share token structure and primitives; `ThemeTokens` to become a projection of a theme manifest; capacity statements to reference §E.6.

**Defer** — control plane as a `ground` instance and host agent; self-service demos and SMS-code sign-up; Connections page + metering + billing; on-demand TLS with `ask`; `/metrics` Prometheus endpoint and OTel; `ground-sdk` crate split (first outside contribution); capability/outbox registries (third seam); OpenAPI; private registry; three-way pack upgrade; `module.lock.json`; separate revision store; roles UI; WASM; multi-tenant process; Workspace shell until the editor needs it; data-viz until the lead funnel.

**Reject** — Traefik switch; Kubernetes, Nix, Redis; workflow engine, DSL, node graphs; WordPress-style filters and Odoo-style overrides; DB-defined metamodel; dynamic native libraries; letting modules ship UI code; encrypting SQLite in-process without a key-management story; deriving capacity from idle RSS; any foreign CDN, font or analytics in user-facing output.

---

## L. Proposed amendments to the Architecture Baseline v1.0 candidate (exact text)

**§0 header, add:** "Verified against commit `1ef5c169`. Items tagged [I] that landed later (deploy gate, PR #14) are [T] at that commit."

**§2 Invariants, add:**
> **K14** Entity type and operation identifiers are module-qualified (`<module>.<type>`, `<module>.<type>.<action>`); unqualified aliases resolve only while unambiguous. [T] H1
> **K15** Mutating `/v1` requests with a session cookie are accepted only from a same-site origin. [T] **H0-11**
> **K16** The `System` actor may run only an allow-listed command set. [T] H1

**§7 Core and SDK boundary, add:**
> **[T] H1:** the built-in `site` module migrates to `crates/modules/site` through the logical SDK boundary in five steps (public reads through the store; module-contributed public routes; module-contributed blocks; declared simulatable commands; crate move with `theme` as the first module settings group). It is the SDK's reference implementation; `faq` remains the minimal example.

**§9 Module lifecycle, add:** "Modules may contribute public routes and block types; contributions are append-only and rendered in module order."

**§11 Engineering and operational standards, replace the backup paragraph's "Today [I]" with** "backup command, off-host encrypted copy and an automated restore test are **H0-6**; `VACUUM INTO` was verified consistent under concurrent writes (Pass B)", **and add:**
> **Operating model [T] H0-13:** one process and one SQLite per business instance; several instances per Iranian VPS as systemd template units (`DynamicUser`, `StateDirectory`, `MemoryMax`, `MemoryHigh`, `CPUQuota`, `TasksMax`); shared immutable binaries per tag with a per-instance symlink; Caddy with a generated Caddyfile from an inventory file; scripted provision, upgrade (backup → switch → `/readyz` → rollback), backup, restore, move and remove. The docker image remains the alternative for customer-owned hosts. Inventory-driven rolling upgrades, `/metrics` and on-demand TLS are **H1–H2** fleet tooling. The control plane as a `ground` instance and the host agent are **[D]** until self-service onboarding is needed.
> **Capacity [T]:** no per-host ceiling is stated without the measurement protocol in Pass B §E.6; the initial ceiling is 40 instances per 4-core/8 GB VPS.

**§14 H0 row, add:** "H0-10 password change and session revocation; H0-11 same-site origin check; H0-12 `/readyz`; H0-13 instance lifecycle scripts and inventory; H0-14 deploy by tag; H0-15 first migration fixture; H0-16 reserved tables and `key_file`. K5 moves to H1."

**§15, add to Deferred:** "control plane as a `ground` instance; host agent; self-service demos; Connections + metering until the first customer on our provider accounts."

**New §20 Design system [T]:**
> Rangnameh is one DTCG-format token source (primitive → semantic → component; decorative tokens separate), compiled to CSS, TS and Rust; theme manifests (Orosi first, then Ronas, Zaferan, Khesht, Hirkan, Tazhib) map semantic tokens per mode and are versioned like packs; `ThemeTokens` is a projection of the active manifest. Primitives are a headless accessible library styled by tokens, pending an RTL and Persian-calendar check; shells (`Simple`, `Admin`, `Workspace`) own layout; axe, contrast and screenshot tests gate changes. Supersedes `REVIEW_ROUND_2.md` §G's "no shared tokens".

**§17 Proposed ADR amendments, add:**
> **ADR 0017 (append):** Backup is a transactionally consistent copy (`VACUUM INTO` or the backup API), encrypted and copied off-host inside Iran, with an automated restore test; copying a live WAL database directory is not a backup.
> **New ADR 0020 — Deployment model** (text of §11 above). **New ADR 0021 — Design system Rangnameh** (text of §20). **New ADR 0022 — Module-qualified identifiers** (K14).

**§19 Corrections, add:** "Brand: Karbaft (کاربافت, `karbaft.ir`) replaces Houshkar in the platform spec, ADR 0018/0019 and CLAUDE.md; Ground remains the engine."

---

## M. Handoff for the local implementation agent

**Read first:** `ARCHITECTURE_BASELINE.md` (with §L amendments), `REVIEW_ROUND_2.md` §N/§O, this report §G–§H, `.claude/CLAUDE.md`. Do not start anything in §K "Defer".

**Order of PRs (each independently reviewable, each with the named test):**
1. `H0-11` Origin check + `H0-12` `/readyz` + `H0-16` reserved tables/`key_file` — tests: cross-origin 403, readiness 503 on forced outbox failure.
2. `H0-1` default `Ask` for generated create/update and `page.*`; F1 test over every registered command.
3. `H0-2` `AUDIT_VALUES` allowlist + `x-type: phone` registry with one normalizer (delete `is_normal_mobile` and the form's own call).
4. `H0-3` safe payloads + `cause` column (hash-compatible) — `audit verify` green on old rows.
5. `H0-4` retention sweep + `lead.erase` + `secure_delete=ON` + `wal_checkpoint(TRUNCATE)`; `H0-5` supervised tasks — F2.
6. `H0-6` `ground backup|restore` via `VACUUM INTO` — F5.
7. `H0-10` `user.set_password`, revoke sessions, CLI reset.
8. `H0-13` `scripts/instance`, `deploy/instances.toml`, Caddyfile generator, unit limits; `H0-14` release-by-tag; `H0-15` fixture DB — staging run recorded in `docs/metrics.md`.
9. `H0-7` K1–K3 tests + `notify::link` through `SettingsStore` + user/role events; `H0-8` privacy notice (text from the founder).
Then H1 per §H steps 5–8.

**Invariants to keep green in every PR:** all 317 + 138 tests; clippy `-D warnings`; no `site_` SQL outside the site module after step 5; no personal value in any event payload after step 4; no foreign URL in rendered output.

**Measurement duty:** append a row to `docs/metrics.md` at each tagged release: RSS idle/warm, p95 read/write, disk per instance, backup time, instance count per host.

**Do not:** build the control plane, demos, metering, OpenAPI, `/metrics`, a workflow engine, or any UI framework migration; do not touch `/v1` names except via the approved namespacing PR with aliases.

---

## N. Deliverables

- [`PASS_A.md`](PASS_A.md) — Pass A, preserved unchanged (also delivered at the end of Pass A as `pass-a-review.md`).
- `PASS_B.md` — this document.
Both are delivered as downloadable Markdown files in this session and published together as a private artifact page with copy-to-clipboard access to each Markdown source, so neither depends on a scratchpad path.

### Sources consulted outside the repository (search-result level only; primary pages were unreachable)

- Odoo deployment documentation on `dbfilter` and database-per-tenant hosting: https://www.odoo.com/documentation/20.0/administration/on_premise/deploy.html
- Frappe DocType overview: https://docs.frappe.io/framework-git/doctypes/overview
- Drupal configuration management: https://www.drupal.org/node/1823576 and https://www.drupal.org/docs/administering-a-drupal-site/configuration-management/list-of-configuration-management-modules
- VS Code contribution points and activation events: https://code.visualstudio.com/api/references/contribution-points, https://code.visualstudio.com/api/references/activation-events
- Design Tokens Format Module 2025.10 and Resolver Module: https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/, https://www.w3.org/community/reports/design-tokens/CG-FINAL-resolver-20251028/
- Bits UI and Melt UI: https://github.com/huntabyte/bits, https://npmjs.com/package/bits-ui
- SQLite backup and `VACUUM INTO`: https://sqlite.org/backup.html, https://www.sqlite.org/lang_vacuum.html, https://sqlite.org/howtocorrupt.html
- systemd resource control: https://www.freedesktop.org/software/systemd/man/248/systemd.resource-control.html
- Caddy on-demand TLS: https://caddyserver.com/on-demand-tls, https://caddyserver.com/docs/caddyfile/directives/tls
- Shopify Polaris tokens: https://github.com/shopify/polaris-tokens, https://polaris-react.shopify.com/design/colors/color-tokens
- WordPress multisite versus separate installs (vendor blogs, weaker evidence): https://kinsta.com/blog/wordpress-multisite-vs-multiple-installations/, https://pagely.com/blog/wordpress-multisite-vs-managing-separate-installations/
- Playwright visual regression and axe-core in CI: https://argos-ci.com/blog/playwright-visual-regression-testing-ci, https://dev.to/subito/how-we-automate-accessibility-testing-with-playwright-and-axe-3ok5

*End of Pass B.*
