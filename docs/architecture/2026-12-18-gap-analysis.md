# Karbaft gap analysis: AS-IS, TO-BE and the gap registry (v0)

**Date:** 2026-12-18 · **Status:** draft for the founder, part of #520 (opportunity program tracking) and #540 (autonomous Karbaft). Planning only: no code, schema or config changes. **Boxes:** 1, 2 and 3.
**Registry:** [`data/platform/gaps.csv`](../../data/platform/gaps.csv), 172 rows. This is the single gap registry FD-56 point 9 asks for. Tracks A (product and platform), B (market, content, commercial) and C (autonomous Karbaft, demos, delivery) share it.
**Governed by:** FD-42/43 (order of work), FD-47 (nothing unbuilt is sold), FD-48, FD-50, FD-53, FD-54, FD-55 (autonomous Karbaft, in principle), FD-56 (security and governance first, then FD-42/43; one registry); `KERNEL.md`, `PRINCIPLES.md`, ADR 0005, 0006, 0009, 0016, 0022, 0024, 0025.
**Built from:** `data/business/features.csv` and its report, `data/platform/*.csv`, `data/platform/org/`, `data/platform/agentic/`, the ten pilots, the intelligence registries, the 2026-12-18 architecture and business documents, `PARKING.md`, the FD ledger and the issue export. Doubtful points were re-checked in the code (file paths in the CSV `evidence` column).

**Marks used in every section:** **fact** (seen in code, tests, the repo or an issue) · **hypothesis** (likely, not proven) · **recommendation** (proposed here, needs the founder's go where it changes order or scope).

## How to read `gaps.csv`

| Column | Values |
|---|---|
| `id` | `gap:<area>.<name>` (the area part is shortened for `markets-localisation` → `markets`, `commercial-pricing` → `commercial`, `operations-support` → `operations`, `provisioning-delivery` → `provisioning`) |
| `area` | the 19 areas of the assignment |
| `as_is`, `to_be`, `evidence` | what exists, what is wanted, and file paths, `feat:`, `mod:`, FD or issue ids |
| `depends_on` | other `gap:` ids; checked: no cycles, and no gap depends on one of lower priority |
| `risk` · `complexity` | critical · high · medium · low · S · M · L · XL |
| `customer_value` · `commercial_value` · `reusability` · `automation_potential` | 1–3 each |
| `stage` | the stage the gap blocks: implementation · testing · production · commercial · automation |
| `priority` | P0 (blocks the first paying local delivery or is a security/governance precondition) · P1 (needed for repeatable delivery or the first autonomous loop) · P2 (next widening) · P3 (later or parked) |
| `track` · `box` | A · B · C; 1, 2, 3 or combinations |
| `issue` | an existing issue with a short description, or `new` |
| `status` | open · in-progress (a branch or merged part exists) · decision (waits on the founder) · partly-closed (dev has closed part of it since the registries were written) · parked |
| `kind` | verified (167) · hypothesis (5) |

Counts: P0 12 · P1 40 · P2 54 · P3 66. Track A 107 · B 30 · C 35. By area: governance 20, module 19, feature 14, agents 14, kernel 13, provisioning-delivery 11, the rest 3–8 each.

---

## 1. Consolidated current state

### 1.1 What exists (**fact**)

| Layer | Counted in | Status counts | Reading |
|---|---|---|---|
| Features | `data/business/features.csv` (243) | 15 production-proven · 11 tested · 128 built · 3 in development · 30 planned · 11 designed · 28 proposed · 16 unavailable · 1 excluded | 154 may be claimed (`available`), 44 are `coming`, 45 `vision` |
| Modules | `data/platform/modules.csv` (63) | 9 exists · 4 partial · 10 designed · 8 planned · 32 proposed | site, faq, leads, crm, knowledge, appointments, shop, licenses, fleet exist; cad partial |
| Shared services | `shared-services.csv` (33) | 22 exists · 10 partial · 1 designed | strong kernel; partial: authz, orgs, currency, policies, entitlements, export, observability, scheduler, engine, search |
| Agent roles | `agentic/agents.csv` (132) | 12 exists · 12 partial · 3 designed · 10 planned · 95 proposed | "exists" rows are the dashboard assistant and mechanisms; **no engine role runs in production** |
| Skills · tools · workflows | `skills.csv` 102 · `tools.csv` 114 · `workflows.csv` 32 | skills 2 exist · tools 90 exist (they are Commands) · workflows 8 exist (fixed system tasks) | tools exist because Commands exist; skills and workflows as data do not |
| Roles | `org/roles.csv` (208) | 4 exists · 1 planned · 203 proposed | only `admin` is seeded in code |
| Compositions | `compositions.csv` (33) | 10 exist as a pack or core · 1 partial · 22 proposed | 8 packs in `packs/` |
| Market intelligence | `data/business/intelligence/` | 176 price records, 36 competitors, 40 sources; country, industry, observation, comparison and competitor-feature files hold a header only | research is begun, matrices are empty |
| Content | 1,000 plan rows, 10 drafted articles | nothing published (FD-54, FD-56) | 284 plan rows were corrected against features |
| Pilots | 10 packages | commercial readiness `unavailable` for all ten (FD-47) | 01 dental is strongest |

**What is production-proven on karbaft.ir (fact):** pages, block catalogue, header and footer, blog, sitemap, robots, theme tokens, RTL with a vendored font, the consent lead strip, daily backups, deploy and rollback, health checks. Nothing in booking, shop, CRM or AI is production-proven, and the production build (`deploy/Dockerfile` `ARG FEATURES=leads`) carries no booking or shop.

**What changed on dev after the registries were written (fact):** `origin/dev` merged #483 (foreign phone numbers and the English lead form, `878c2d3`) and #484 (posts in a second language, `356b01c`). The lead form now has translated labels and accepts international numbers when a second language is on. Booking, shop and sign-in still take Iranian mobiles only, and `booking.html` still has Persian labels. `features.csv` is therefore stale on two rows. That is the first measured case of registry drift (`gap:governance.registry-drift`).

### 1.2 Why there is no single "% complete" (**fact** about the data, **recommendation** about reporting)

A figure such as "63 % of features, 16 % of modules, 9 % of agents" is a **catalogue coverage ratio**, not completion, and it should not be reported as one:

1. **The denominators are wish lists of different grain.** 243 features, 63 modules and 132 agent roles were catalogued from the vision, the content plan and competitors. Adding a proposed row lowers the ratio without anything getting worse; dropping one raises it without anything being built.
2. **The units are not comparable.** One module (appointments, 135 tests) weighs more than twenty blog features; an agent role row may be a mechanism ("Not a standalone agent").
3. **"Exists" is one dimension of seven.** The ontology's readiness has technical, testing, commercial, geographic, localisation, demo and pricing dimensions. A feature can be `built` and `tested` on a demo yet absent from the production build, sold nowhere (FD-47), and refused for foreign numbers.
4. **Activation is not counted.** The engine "exists" and runs nothing; the Kavenegar adapter "exists" and its line is inactive.
5. **The catalogues will grow.** A global-first catalogue (FD-52) keeps expanding, so any percentage drifts down by design.

**Recommendation:** report a readiness ladder per solution and market instead of a percentage:

| Rung | Dental clinic, `geo:ir` today | Evidence |
|---|---|---|
| Technically built | T1–T3 and T5 reminders | pilot 01 §5–6 |
| Tested on a demo | booking, reminders | `demo-dental.karbaft.ir` |
| In a standard production build | **no** (leads only) | `gap:provisioning.standard-build` |
| Providers activated | **no** (Kavenegar inactive, Zibal sandbox) | #319 |
| Onboarding gate met (FD-42) | **not confirmed** (#202 open) | `gap:provisioning.owner-onboarding` |
| Priced and sellable | **no** (FD-47, FD-53) | pricing decisions |
| Delivered to a paying customer | **no** | — |
| Repeatable without the founder | **no** | FD-48 v1 serves the founder's demos |

### 1.3 The main finding (**fact**, with the reading as **hypothesis**)

The parts that exist are good and tested; what is missing is mostly **activation, connection and governance**, not more modules:

- built but idle: the engine (owner is `Actor::system()`, `crates/server/src/engine.rs:211`), booking and shop in production, Kavenegar, Zibal;
- built but disconnected: modules never react to each other's events; leads and CRM are separate lists; three approval queues;
- built but ungoverned for more than one person: one `admin` role, no invitations, no approval routing, no requester ≠ approver check.

**Hypothesis:** activating and connecting the ten existing modules, and governing them, is worth more in the next quarter than building ten new ones.

---

## 2. Desired-state architecture on one page (**recommendation**, built from approved directions)

| Layer | TO-BE | Approved by | Main gaps |
|---|---|---|---|
| Opportunity | Global catalogue of segments, problems, personas and markets; Iran is the validation market; every market row has a source | FD-52, FD-54 | `gap:markets.matrices-empty`, `gap:content.global-backlog` |
| Commercial | Offer = solution × tier × entitlements × delivery × market × lane × price-ref; availability per solution × feature × market; prices from approved books only | FD-53, FD-47, ontology §1 | `gap:markets.features-markets`, `gap:commercial.*`, `gap:shared-service.entitlements` |
| Content | Every claim points to `feat:` and `src:` evidence; a validator refuses a claim above its features; nothing published without the founder | FD-54, FD-56 | `gap:governance.claim-validator`, `gap:content.*` |
| Intelligence | Registries kept current by agents that recommend, never publish (Gap Intelligence and market intelligence) | FD-54 (planning only) | `gap:governance.registry-drift` |
| Module | Compile-time modules with a checked manifest; optional event handlers (ADR 0009 seam); qualified ids; shared Party, Item, Document at their second consumer | ADR 0009, 0022, FD-56 point 1 | `gap:kernel.*`, `gap:entity.party` |
| Organisation | Positions join access roles and agent roles; staff invitations; approval routing with limits and separation of duties; S0 exception written | org architecture (proposed) | `gap:roles.*`, `gap:governance.approval-routing` |
| Agentic | One loop with a real owner identity; skills as data with evals; triggers and workflow instances on the existing engine tick; L0–L5 autonomy; approvals only in the dashboard | ADR 0025, FD-56 points 2–3, AI OS spec C0–C3 | `gap:agents.*`, `gap:kernel.scheduler-triggers` |
| Technical and delivery | Named, CI-built feature sets containing only validated features; spec-driven provisioning through the host agent; delivery gate and delivery record per site; nightly demo reset; FD-50-style upgrades | FD-48, FD-50, FD-56 point 4 | `gap:provisioning.*`, `gap:demos.*`, `gap:infrastructure.ci-release-image` |

The one-line target (FD-55): **Discover → Compare → Configure → Demo → Price → Order → Provision → Validate → Deliver → Operate → Improve**, zero-touch for standard configurations, a human for exceptions.

---

## 3. The prioritised gap registry (**fact** for as-is and evidence; **recommendation** for priority)

The top 25, in dependency order inside each priority. The other 147 are in the CSV.

| # | Gap | Prio | Risk | Track | Blocks | Issue | Status |
|---|---|---|---|---|---|---|---|
| 1 | `gap:governance.never-agent-tools`: approved steps run with the approver's permissions and leak restricted results to the model | P0 | critical | A | automation | #234 (commands that may never be agent tools) | decision |
| 2 | `gap:governance.r3-two-meanings`: R3 means "outbound" and "needs approval" | P0 | high | A | automation | #235 (R3 means two things) | decision |
| 3 | `gap:governance.approval-routing`: any permission holder decides any approval; expiry never escalates | P0 | critical | A | automation | new | open |
| 4 | `gap:governance.self-approval`: requester ≠ approver not checked | P0 | high | A | automation | new | open |
| 5 | `gap:governance.kernel-budget`: about 40 raw lines left under F20 on dev, raised twice in two days | P0 | high | A | implementation | new | decision |
| 6 | `gap:demos.side-effects`: "demos send nothing" is a rule; no demo outbox mode found | P0 | high | C | production | #262 (demo fleet) | open (hypothesis) |
| 7 | `gap:content.custom-domain-claim`: the unpublished dental page and plans promise a custom domain | P0 | high | B | commercial | #196 (custom domains) | in-progress (local branch `content/qualify-custom-domain`) |
| 8 | `gap:infrastructure.ci-release-image`: CI never builds the release image | P0 | high | A | production | #476 (release image) | open |
| 9 | `gap:provisioning.standard-build`: production builds `leads` only; no named customer feature set | P0 | critical | A | production | #325 (a binary per feature set) | open |
| 10 | `gap:integrations.kavenegar-line`: "412 invalid sender", line in test mode | P0 | critical | C | production | #319 (activate SMS line, sign-in, Zibal) | decision (founder action) |
| 11 | `gap:operations.sms-reliability`: setup-link SMS depends on one phone; the failure alert went by SMS | P0 | critical | C | production | #356 (SMS reliability) | open |
| 12 | `gap:provisioning.owner-onboarding`: checklist and lessons merged, #202 still open; FD-42 gate | P0 | critical | C | commercial | #202 (owner onboarding) | in-progress |
| 13 | `gap:integrations.second-sms`: Melli Payamak adapter | P1 | high | A | production | #502 (Melli Payamak) | open |
| 14 | `gap:provisioning.site-spec`: sites are not created from one specification | P1 | high | C | automation | #201 (sites from a specification) | open |
| 15 | `gap:shared-service.entitlements`: no site gate | P1 | high | A | commercial | #200 (feature gates and tiers) | open |
| 16 | `gap:provisioning.delivery-gate`: nothing checks a delivered site before hand-over | P1 | high | C | automation | new | open |
| 17 | `gap:commercial.sms-metering`: SMS never charged to the wallet | P1 | high | A | commercial | #343 (SMS log and metering) | open |
| 18 | `gap:roles.staff-roles`: only `admin`, users by CLI | P1 | high | A | commercial | new | open |
| 19 | `gap:roles.staff-invitations`: no invite, accept, suspend | P1 | high | A | commercial | new | open |
| 20 | `gap:governance.registry-drift`: registries stale against dev (#483, #484) | P1 | high | B | commercial | new | open |
| 21 | `gap:integrations.moadian`: undecided | P1 | high | A | commercial | #330 (when to integrate Moadian) | decision |
| 22 | `gap:kernel.event-seam`: no module reacts to another's events | P1 | critical | A | implementation | new | open |
| 23 | `gap:agents.owner-identity`: runs have no owner principal | P1 | critical | A | automation | new | open |
| 24 | `gap:governance.three-queues`: changesets, engine approvals, outreach drafts | P1 | high | A | automation | new | open |
| 25 | `gap:agents.engine-idle`: no production role, system owner, no run created | P1 | critical | C | automation | #326 (goals and a background agent) | open |

Required rows and where they are: Iranian-only phones and Persian labels → `gap:feature.intl-phone-booking-shop` and `gap:feature.form-labels` (partly closed by #483 for the lead form); broad solution ids → `gap:commercial.broad-solution-ids`; checkout → `gap:module.checkout`; quotes → `gap:module.quotes`; Party → `gap:entity.party`; module manifest → `gap:kernel.module-manifest`; qualified ids → `gap:kernel.qualified-ids`; content engine → `gap:module.content-engine`; explore mode → `gap:demos.explore-mode`; nightly reset → `gap:demos.nightly-reset`; self-serve → `gap:provisioning.self-serve`.

---

## 4. The critical dependency path (**recommendation**, reconciled with FD-56 point 1, then FD-42 and FD-43)

Where the work stands (**fact**): H0 is done (FD-39); clean-up and industry packs have delivered (8 packs, ADR 0026 public pages); provisioning has started for the founder's own demos («ساخت دمو», FD-48); FD-43's three lanes run in parallel; AI is last. The path below does not reorder that; it inserts the security and governance preconditions first, as FD-56 requires, and names what each step unlocks.

| Step | Gaps (in order) | Kind of work | FD-42/43 place | Unlocks |
|---|---|---|---|---|
| **S0 Security and governance decisions** | `never-agent-tools` (#234) → `r3-two-meanings` (#235) → `approval-routing` + `self-approval` (policy text, owner-first rule, S0 exception) → `kernel-budget` ruling → `demos.side-effects` (verify, then mechanism) → `content.custom-domain-claim`, `open-source-claims`, `customer-naming` | decisions, specs, one small mechanism | before everything (FD-56) | every later kernel or agent change can be reviewed against a written rule |
| **S1 A deliverable standard build** | `ci-release-image` (#476) → `standard-build` (#325: named feature sets, the first being starter + booking) → `build-feature-field` | engineering, no kernel change | clean up and stabilise | a paying site runs only validated features (FD-56 point 4) |
| **S2 Working messages** | `kavenegar-line` (#319, founder) → `sms-reliability` (#356) → `second-sms` (#502) → `provider-activation` record | founder action plus adapter | clean up and stabilise | setup links, sign-in and reminders arrive |
| **S3 The FD-42 onboarding gate** | `owner-onboarding` (#202 done-when checked) → `delivery-gate` → `delivery-metrics` | test and small jobs | FD-43 lane 3 | the first preview link may go to a customer (founder's go) |
| **S4 First paid local delivery** | `cost-to-serve` → `p-series` and `no-approved-price` (founder) → `zibal-merchant` → `how-customers-pay` (#197) | founder decisions plus activation | FD-43 lanes; FD-47 lifted per page | one pilot clinic pays (manual provisioning through the existing job) |
| **S5 Repeatable delivery** | `site-spec` (#201) → `entitlements` (#200) → `sms-log` + `sms-metering` (#343) → `demos.registry` → `nightly-reset` (#262) → `staff-roles` + `staff-invitations` (clinics with a receptionist) | engineering, kernel change for roles | provisioning rung | the same delivery twice without hand steps; trials can be capped |
| **S6 Self-serve** | `provisioning.self-serve` (#195) after S5, with `demos.explore-mode` (#263) | engineering, kernel change (auth) | FD-43 lane 2 | visitors start their own trial |
| **S7 Contracts and the event seam** | `module-manifest` → `qualified-ids` (ADR 0022) → `event-seam` → `leads-to-crm` → `entity.party` | kernel changes, each with `core-change` | FD-56 direction; scheduled after S0 and within the budget ruling | cross-module workflows; one person, one record |
| **S8 AI, last** | `read-commands` (#387) → `owner-identity` → `three-queues` → `engine-idle` (one read-and-draft role on karbaft.ir) → `skills-unenforced` + `evals` (#389) → `scheduler-triggers` → `workflow-instance` → `goals` (#326) → `outcome-trial` (#393) | AI platform | FD-42 last step | the first autonomous loop with agents doing steps |

S1–S3 can run side by side once S0 is written. S7 can start inside S5 if the founder rules the kernel budget for it; it is not on the path to the first paid delivery.

**The first autonomous delivery loop (FD-55's milestone) is reachable at S5 without the engine (hypothesis):** the steps that repeat (provision from a spec, apply a pack, run the delivery gate, reset demos, upgrade through FD-50 wrappers) are deterministic jobs on the host agent, measured by the delivery record. Agents join the loop at S8 as operators of the same Commands.

---

## 5. Security and governance blockers (**fact** for what exists; **recommendation** for the rule)

| Blocker | Today | Rule before widening | Gap |
|---|---|---|---|
| Approved reads leak | approver's permissions reach the model (#234) | denylist; intersection of approver and role permissions | `governance.never-agent-tools` |
| R3 overloaded | every write counts as outbound (#235) | separate outbound flag | `governance.r3-two-meanings` |
| No approval routing | any permission holder decides; `ListInput {}` | owner-first, then role or line above a limit; escalate on expiry | `governance.approval-routing` |
| Self-approval | not checked between humans | requester ≠ approver per command class for S1+; S0 exception written | `governance.self-approval` |
| Engine owner | `Actor::system()`; fail-closed, so safe today | a real owner principal before any production role | `agents.owner-identity` |
| Send caps | declared, not enforced | enforced per channel per day | `governance.send-caps` |
| Redaction | phones only (Iranian and, on dev, international) | names, health details, images, audio before personal files reach a model | `governance.redaction-coverage` |
| Demo isolation | rule in #262 and #340; no mechanism found | outbox records and never sends on demo sites | `demos.side-effects` (hypothesis) |
| Clinical boundary | policy text | per-pack command denylist | `governance.clinical-denylist` |
| Three queues | separate stores | one list, decided only in the dashboard (FD-56 point 3) | `governance.three-queues` |
| Kernel budget | ~40 raw lines left on dev | founder ruling per kernel change, `core-change` label | `governance.kernel-budget` |
| Release image | not built by CI | built and smoke-tested before tagging | `infrastructure.ci-release-image` |
| Claims | custom domain promised; "open source" without licence; old engine name | removed or qualified (FD-56 points 5–6) | `content.custom-domain-claim`, `governance.open-source-claims` |
| Customer names | named in public issue titles | consent record or neutral wording (FD-56 point 7) | `governance.customer-naming` |
| Paused off-site copy | one customer site since 2026-11-21 (#187) | off-site copies and a restore drill for every customer site | `operations.customer-offsite-backup` |
| Karbaft's own sessions | outside the event log | recorded as principals later | `governance.sessions-outside-log` (P2) |

What already protects the system and must stay (**fact**): deny-by-default `RolePolicy`; kernel autonomy Auto/Ask/Never as a floor; agents never approve (`decide` refuses non-human actors); Rule of Two; three kill switches; wallet hold before each model call; hash-chained event log; FD-50 narrow wrappers; the one-merger rule; the H0-3 deploy gate (`deploy/deploy.sh:29-36`).

---

## 6. Existing capabilities that can be activated or reused (**fact** for existence; **recommendation** for use)

| Capability | Where | Reuse without a new module | What activation needs |
|---|---|---|---|
| Demo provisioning «ساخت دمو» | `crates/server/src/fleet/jobs.rs`, `deploy/karb-job-runner`, `deploy/karb-host-ops` | provision the first pilot's site with the same job (kind customer) | founder's go per FD-42; a recorded site spec |
| Per-feature-set binaries | `deploy/karb-host-ops` (`install-new-sites <v> <features>`, `karb-<v>-f.<features>`) | the base of #325's named feature sets | CI building the sets; a list of validated sets |
| Packs and `karb pack apply --dry-run` | `packs/*` (8), `crates/server/src/pack.rs` | solution compositions for the pilots | fix `pack:professional`; add `build` per pack |
| Owner checklist and lessons | `crates/server/src/api/onboarding.rs`, `web/dashboard/src/lib/components/patterns/OnboardingChecklist.svelte`, `web/dashboard/src/lib/messages/guide.ts` | the FD-42 onboarding gate | check #202's done-when on a fresh demo |
| Booking reminders | `crates/modules/appointments/src/due.rs`, `messages.rs` (`run_due`) | the T5 offer for clinics and salons | an active SMS line; the `appointments` build |
| CRM outreach queue with human approval | `crates/modules/crm/src/outreach.rs` | Karbaft's own sales loop (internal use) | #377 is on hold; consent per prospect (#194) |
| Prepaid wallet and Zibal top-up | `crates/core/src/wallet.rs`, `crates/core/src/payment.rs`, `crates/providers/zibal` | billing for the first pilot | live merchant (#319, #320); SMS metering (#343) |
| Backups, off-site copy, restore | `crates/core/src/backup.rs`, `deploy/karb-backup@.timer`, `deploy/karb-offsite` | "we run backups for you" (production-proven on karbaft.ir) | the paused customer copy (#187) |
| Phone-code sign-in | `crates/core/src/phone_signin.rs` (#192) | staff invitations by phone | an active SMS line |
| SMS provider failover | `crates/core/src/capability/sms.rs` | Melli Payamak plugs in as a third adapter | #502 |
| Lead form in a second language | `origin/dev` #483, #484 | `/en` lead capture for foreign visitors | registry update; booking and shop still Persian |
| Engine approvals, budgets, kill switches | `crates/engine` (13 test files) | the agent runtime, unchanged | owner identity; #234, #235 |
| Assistant changesets | `crates/core/src/changeset.rs`, `crates/core/src/agent/turn.rs` | "propose a page change, you approve" (T6) | none for pages; #179 for other entities |
| Knowledge with FTS5 | `crates/modules/knowledge` | internal knowledge for staff | staff roles |
| Host agent and FD-50 wrappers | `deploy/karbaft-ops`, `deploy/karb-host-ops`, `deploy/karb-ctl` | upgrade with backup and rollback for provisioned sites | extend to provisioned customer sites |
| Release notes and What's new | #456 (merged) | customer communication of changes | none |
| Table export and data browser | `crates/core/src/daftar` | partial data export for owners | #323 for full export |
| Registries | `features.csv`, `data/platform/*`, intelligence | inputs of the claim validator, the demo registry and the Gap Intelligence Agent | the validator |

---

## 7. Deferred items (**recommendation**; each stays in the CSV as P3 or parked)

| Group | Items | Why deferred | Returns when |
|---|---|---|---|
| Commerce depth | checkout, payment links, shop variants and bulk edits, stock, quotes, projects, quote-to-cash | FD-42: catalogue and request form first; no customer asks yet | a catalogue customer pays and asks |
| Money documents | invoices and books (#329) | spec not approved; Moadian undecided | #329 approval and #330 decision (those two decisions are P1) |
| Organisation depth | units, record scope, delegation, SSO (#193), groups, governance bodies, external accountant | no multi-person customer yet | the first clinic with a receptionist |
| Agent depth | memory, multimodal (#359), supervision and handoff, MCP (#459), visitor assistant (FD-47) | FD-42: AI last | S8 |
| Workflows | quote-to-cash, recall, registry executability | need the workflow instance | S8 |
| Foreign markets | foreign lane (#474), foreign payments, LTR check, languages beyond fa/ar/en, currency, visitor time zone | FD-52: Iran validates first | an evidence-backed foreign offer |
| Infrastructure | on-prem drill, sync, control-room store, CI speed, observability (#378 on hold) | not on the delivery path | a customer needs on-prem or the fleet grows |
| Integrations | ZarinPal (#517), Google (#341), Torob, Divar, Neshan, contact import (#331) | second gateways after the first works | demand per solution |
| Partners | partner model (P-17), Moadian intermediary | no partner yet | first partner or #330 option 2 |
| Kernel hygiene | cause index (#238), changeset transaction, log-head signing, outbox cancel (#499), Item primitive | low risk today | the second consumer or a tamper-evidence need |

---

## Conflicts found while building the registry

1. **Registries vs dev.** `features.csv` marks `feat:forms.intl-phone` unavailable and `feat:lang.posts` planned; dev has merged #483 and #484. The CSV records them as `partly-closed`; the feature rows need a re-check.
2. **The kernel budget vs the approved direction.** FD-56 approves the event seam, and the organisation architecture puts roles, routing and Party in the kernel; F20 leaves about 40 lines. One ruling is needed.
3. **Customer names in public issue titles** vs FD-56 point 7.
4. **Bale approvals in specs** (#178, #182, engine spec R-053) vs FD-56 point 3.
5. **FD-49 and FD-51** are used without ledger rows on dev.
6. **The module id for the content engine** (`mod:content` vs `mod:content-engine`, D9).

## For `PARKING.md` (not edited here)

- Gap Intelligence Agent (runtime): watches merges, tests, deployments, feature availability, market intelligence and feedback; opens and closes `gap:` rows with evidence. Planning only now (FD-56; no monitoring infrastructure).
- Delivery record as a karb entity in the control room (time per step, human minutes, cost), once the first loop has been measured by hand.
- Demo outbox mode as a site kind (if the side-effect check confirms it is missing).
