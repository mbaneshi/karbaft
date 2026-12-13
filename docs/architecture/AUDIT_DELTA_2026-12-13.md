# Audit delta, 2026-12-13

The earlier reviews in this folder (`AUDIT.md` of 2026-12-08, `REVIEW_ROUND_2.md` and `FINAL_REVIEW.md` of 2026-12-07, `reviews/2026-12-07-fable/`, `reviews/2026-12-10-engineering-handover/`) were written before the shop, CRM, knowledge and fleet modules and before the engine crate. This note checks their findings against the code at `dev` = `018b0bd` (after #232, #245, #247, #248; tagged v0.16.x). Every status comes from the code, not from other documents. Nothing was changed while gathering it.

It answers one question: **before any refactoring, what is actually worth refactoring?**

## 1. Short answer

- The structure is healthy. `karb-core` depends on nothing; modules depend only on core; providers are wired only in `server`; capability traits are small (1–4 methods) and every provider runs a shared contract suite (`crates/core/src/capability/contract.rs`).
- Adding a **module** touches no kernel file (shop #230, CRM #160 and knowledge #163 touched none). Adding a new **capability seam** is the expensive change (section 4).
- Most of the old go-live gaps are closed (section 3).
- Five kernel primitives meet the "three to freeze" bar and `KERNEL.md` does not record it (section 5).
- Table ownership is clean (section 6).
- Two facts checked by hand: an approved changeset can still half-apply (`crates/core/src/changeset.rs:875-883` sets `partial`), and nothing outside tests starts an engine run (`RunStore::create`, `crates/engine/src/run.rs:164`, has no production caller).

## 2. Refactoring shortlist

Ranked by how much each costs more the longer it waits.

| # | Change | Why now | Kind |
|---|---|---|---|
| 1 | **Atomic changesets**: an approval applies every operation or none; remove the `partial` status | Since ADR 0025 the approver executes, so a half-applied approval leaves wrong data. `run_in` and module `Tx` already exist | Correctness |
| 2 | **Module-qualified ids** (ADR 0022): `<module>.<type>` with aliases; `lead` and `faq_item` get a prefix | ADR 0022 says "before `/v1` is frozen"; seven modules now use ad-hoc prefixes (`shop_shop_product`) | Rename; needs an RFC (stored data) |
| 3 | **Open capability registry** in place of one `Capabilities` field per seam | A seam costs ~18 Rust/deploy files + 6 dashboard files today; Connections (#199) adds several | Extension point |
| 4 | **F24 fitness rule** (F23 is taken: the `core-change` label check): a module's runtime SQL touches only its own tables | Passes today; `reserved::check_module_ddl` checks setup SQL only | Guardrail |
| 5 | **Generated `/v1/describe`** and fix docs status rot | `docs/PRIMITIVES.md` is already wrong about menus, sitemap and CRM | Docs and tooling |

Suggested order: 4 (F24) → 1 → 2 (RFC first) → 3 together with #199.

Not worth refactoring now:
- `server/src/app.rs`: 15 recent edits added 117 lines in total, all from kernel features; module PRs did not touch it.
- The 1000-line files (`storage/mod.rs`, `plans.rs`, `config.rs`, `wallet.rs`): no evidence they mix responsibilities.
- Moving `site` out of core: large and risky, unclear payoff.

## 3. Findings from earlier reviews, checked today

### Open

| Finding | Source | Evidence |
|---|---|---|
| Generic `/v1/describe` | AUDIT §13.5, FINAL D/E12, R2 PR9 | No `describe` route in `crates/server/src` |
| Atomic changesets, drop `partial` | R2 PR7, FINAL E12, Fable step 6 | `crates/core/src/changeset.rs:865-883` runs ops one by one, sets `partial` |
| Runtime custom fields | AUDIT §1, ADR 0010 | ADR 0010 "not built yet"; no custom-field column |
| Module-qualified ids with aliases | ADR 0022, Fable | Prefixes by convention only; `lead`, `faq_item` unprefixed; no alias code |
| `site` out of core | Fable amendments | `crates/core/src/site/` still in core |
| Renderer registry in the dashboard | FINAL D, R2 PR10 | `web/dashboard/src/lib/SchemaForm.svelte` picks widgets in a 14-branch if/else |
| Request ids, `Ctx` middleware with spans | FINAL D/E12 | No request-id or trace layer in `crates/server/src` |
| Output and error schemas on commands | FINAL D, handover §24 | `command.rs:135` has a typed `Output`; no schema exposed |
| Redaction of names, national id, IBAN | AUDIT §6 | `capability/redact.rs` covers mobile, email, card only |
| Agent can observe events | AUDIT §6 | No event-log read API for agents; `daftar/history` is owner-only |
| Docs status rot | AUDIT §1.5/§11, R2 PR11 | `docs/PRIMITIVES.md:26` "no menus or sitemap" vs `site/chrome.rs`, module sitemaps; Party "planned" vs `modules/crm` |
| `module.provides` / `kernel` parsed, never read | AUDIT S5 | No reads outside `module.rs:58-62` |

### Partly closed

| Finding | Source | Evidence |
|---|---|---|
| Query / generic read primitive | AUDIT §1.3/§13.1, R2 B/PR9 | Module read commands exist (`shop.catalogue`, `knowledge.search`); daftar browses for owners; the chat agent still uses hand-written `read__pages/page/brain` (`agent/turn.rs:250-267`) |
| Semantic field types | AUDIT §1.3, R2 C | Only `phone` (`types/mod.rs:10`); money is integer rials by convention |
| Reactions / workflows | AUDIT §1.3, PRIMITIVES 10/11 | Engine (#220) has durable runs and a supervised tick; no production caller starts a run |
| Export (ADR 0017) | AUDIT §1.4 | Owner CSV (`api/daftar.rs:19`) and end-user export (`end_user.rs:444`); no `karb export`, no round-trip with `pack apply` |
| Real SMS provider and failover | AUDIT §1.4 | Kavenegar built (#63); second gateway not built |
| Agent may change configuration | AUDIT §6 | `theme` group only (`changeset.rs:43`) |
| Budget and limits on agent chat | AUDIT §6 | Wallet hold per model call; no per-user rate limit in `api/agent.rs` |
| Prompt-injection tests | AUDIT §16 | Only `knowledge/src/store.rs:284` |
| Release on tag | Fable H0-14 | `deploy.sh:39-46` refuses dirty or untagged trees; no release workflow |

### Closed or obsolete

Lead retention purge (`core/src/retention.rs`, supervised sweep, `secure_delete`); payment seam (`capability/payments.rs`, Zibal #67, `payment_intent`, reconcile task); basic relations (`x-ref` #159, reference-blocked deletes); agent default-deny (`entity/commands.rs:124`, gate at `command.rs:229`); safe event payloads and `cause` column (migration 0009); backup via `VACUUM INTO` (`backup.rs:39`); supervised background tasks (`server/src/supervise.rs`); same-site origin check, `/readyz`, password and session commands; `RESERVED_TABLES` and `key_file`; failed-outbox visibility (`api/outbox.rs`); responsive layout (13 `@media` rules, quality unchecked); upgrade fixture (`core/tests/upgrade_fixture.rs`). Obsolete: "`revisions` never read" (now read by `daftar/history.rs:38`).

## 4. Cost of a new capability seam

Last seam: payments/Zibal (#67, `79164f7`). Files touched, tests excluded:

- core (8): `capability/payments.rs`, `capability/mod.rs`, `capability/contract.rs`, `config.rs`, `command.rs`, `lib.rs`, `payment.rs`, `migrations/0012_payment_intent.sql`
- provider crate (2): `providers/zibal/{Cargo.toml, src/lib.rs}` plus tests and fixtures
- server (6): `Cargo.toml`, `app.rs`, `pay.rs`, `api/mod.rs`, `problem.rs`, `lib.rs`
- deploy (2): `README.md`, `site.toml.example`
- dashboard (6): `api.ts`, `messages.ts`, `wallet.ts`, `+layout.svelte`, the wallet route and its test

AUDIT §7 said "~7 places" because it counted core, provider and server only. The old spread into ~17 server tests is gone (tests now use `..Default::default()`), but `Capabilities` is still a closed struct with one field per seam.

## 5. Kernel primitives: consumers today

Rule (`KERNEL.md`): admitted (frozen) when a third consumer uses it without changing the interface. Since CRM landed, `crates/core/src` changed only `module.rs`, `module_db.rs`, `sdk.rs` (#245), `capability/ai.rs` and `capability/contract.rs` (#219), and one line of `agent/turn.rs`.

| Primitive | Consumers today | Interface changed since CRM etc.? | Verdict |
|---|---|---|---|
| Event log | settings, entity store, changeset, daftar; engine appends directly | No (last #37) | Meets freeze bar |
| Commands + Policy | crm, knowledge, shop, engine (17 commands) | No | Meets freeze bar |
| Ctx, Clock, IdGen | leads, crm, knowledge, shop, engine, server | No | Meets freeze bar |
| Entity store | site, leads, faq, crm, knowledge, shop, fleet | No (last #165, before CRM) | Meets freeze bar |
| Erased commands | `/v1/commands`, agent tools, changeset approval, engine runner | No | Meets freeze bar |
| Module registry | 7 modules | Additive only (#245) | Founder decides whether additions block freezing |
| Module public pages | shop | New (#245) | Under 3 consumers |
| Settings registry, capability seams, changeset, redactor, `store_commands`, `ai_invocation`, `bot_turn`/chat link | 1–2 each | ai changed in #219 | Under 3 consumers |

`KERNEL.md` still lists site, leads and faq as the only consumers.

## 6. Table ownership

Entity tables are named `<module>_<type>` (`entity/mod.rs:197`). Kernel tables come from core migrations; `site_page` and `site_post` are created by kernel migration 0005; the engine crate owns `engine_*`; the hub has its own database.

Accesses across a boundary:
- `server` reads `site_page` and `site_post` with raw SQL (`public.rs`, `seo.rs`, `api/onboarding.rs`, `pack.rs`); deliberate, read-only.
- `engine` reads `event_log` with raw SQL (`journal.rs:309`, `approval.rs:303`); read-only.
- `server` writes `fleet_host_report` only through the fleet module's `FleetStore`.
- Generic kernel code writes module tables by design (entity store, `daftar put`, retention sweep).
- Every raw SQL statement in shop, crm, knowledge and fleet targets that module's own tables.

Existing rules: F20–F22 (`crates/core/tests/architecture.rs`), `sdk_boundary.rs` and K1–K3 do not cover table ownership. `reserved::check_module_ddl` (`crates/core/src/reserved.rs:181`) enforces the module prefix on setup SQL only. An F24 rule "a module writes only its own tables" would pass today for all six module crates.

## 7. Decisions for the founder

1. Record Event log, Commands + Policy, Ctx, Entity store and Erased commands as admitted in `KERNEL.md`?
2. Does an additive change (Module registry, #245) block freezing?
3. Is "no production caller starts an engine run" intended for this phase?
