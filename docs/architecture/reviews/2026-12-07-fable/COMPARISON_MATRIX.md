# Comparison matrix — Pass A versus the existing architectural research

Reviewed commit `1ef5c169`. Extracted from [`PASS_B.md`](PASS_B.md) §B and maintained here. Positions: **AGREE · AGREE WITH AMENDMENT · DISAGREE · MISSING FROM BASELINE · PREMATURE · REQUIRES EVIDENCE · FOUNDER DECISION**. Every row is a **recommendation** resting on the evidence column; a cell marked [V] or [M] is a **verified fact**, [D] an **inference** from repository documents, [S]/[K] external evidence not verified against a primary source in the reviewing session. "Pass A" rows refer to sections of [`PASS_A.md`](PASS_A.md); "Baseline" rows refer to `../../ARCHITECTURE_BASELINE.md`, `../../REVIEW_ROUND_2.md`, `../../FINAL_REVIEW.md`, `../../ARCHITECTURE_BLUEPRINT.md`, `../../SYSTEM_ARCHITECTURE.md`, `../../COMPOSITION.md`, `../../AUDIT.md`, the ADRs in `../../../adr/` and the platform spec in `../../../superpowers/specs/2026-12-06-platform-design.md`.

Rows marked "MISSING FROM PASS A" record where the existing research found something the independent pass did not; they are kept deliberately.
## Positions on every material decision

Columns: Pass A finding · what the baseline documents say · position · reasoning and evidence.

## 1. Kernel and execution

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

## 2. Boundaries, SDK, modules

| # | Topic | Pass A | Baseline | Position | Reasoning |
|---|---|---|---|---|---|
| 20 | SDK crate split (Apache) | Step 4 | Logical `core::sdk` in H1; crate at first outside contribution | **AGREE WITH AMENDMENT** | For a solo founder the logical boundary is enough. Amendment: the `site` module (not `faq`) is the conformance consumer that proves it (§C.3) |
| 21 | Three SDK leaks (`SqliteConnection` in hooks, `EntityStore` in `store_commands`, `notify::owner` direct call) | Not itemised | Blueprint §2.2 | **AGREE** (MISSING FROM PASS A) | Verified in `leads/src/lib.rs:on_created` [V] |
| 22 | No module→module dependencies; events only | Not raised | ADR 0009 + Blueprint §2.5 | **AGREE** | Keeps the graph flat; the right call for compile-time crates |
| 23 | Module public routes | I-2 | Not addressed | **MISSING FROM BASELINE** | Needed the moment `site` leaves core; see §C.3 step 2 |
| 24 | Module contract generated from registrations; `module.lock.json` | Not raised | Blueprint §5; lock deferred | **AGREE** | — |
| 25 | Testkit / conformance | M4 | Blueprint §9, H1 | **AGREE** | Most of it exists in `crates/server/tests` [V] |
| 26 | WASM, dynamic libraries, workflow engine, DSL, microservices | Defer/reject | Reject/defer | **AGREE** | — |

## 3. Operations and deployment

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

## 4. Product, UI, commercial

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

## 5. Contradictions between documentation, implementation and proposal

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
