# Proposal: Autonomous Karbaft and one-click solution delivery

**Date:** 2026-12-18 · **Status:** **proposed, awaiting the founder's approval.** If approved, it becomes FD-55. Nothing here is built or approved. **Boxes:** 1, 2 and 3.
**Source:** the founder's strategic direction of 2026-12-18 ("Autonomous Karbaft & One-Click Solution Delivery"). The consultant's own text says to record it only after the founder approves.

## 1. The direction

Karbaft becomes **its own first agentic, progressively autonomous organisation**, and an **autonomous solution factory**: it researches, designs, composes, demonstrates, prices, configures, delivers, maintains and improves business systems. Every commercially supported solution eventually has a **working reusable demo** and a **standard one-click delivery path**.

Future customer journey: **Discover → Compare → Configure → Demo → Price → Order → Provision → Validate → Deliver → Operate → Improve.**

The target is **zero-touch delivery for standard, supported configurations**. Tenant isolation, permissions, budgets, approvals, audit, automated tests, rollback, recovery, and human escalation for exceptional or high-risk cases stay in place. Autonomy covers what policy allows. Anything outside policy stops and asks.

**No codebase per industry or customer.** A solution is a **versioned, reproducible composition** of modules, themes, capabilities, agents, workflows, localisation packs, configuration, policies and an infrastructure profile.

## 2. The thirteen "factories", mapped to what already exists

None of these is a new system to build from scratch. Each one widens something the repo already has or has designed.

| Proposed system | What exists or is designed today | Gap (future engineering) |
|---|---|---|
| Module factory | compile-time module crates, `module.toml`, the SDK boundary (FD-3, `core::sdk`), `KERNEL.md` admission rules | module scaffold and testkit (FD-37 P0 1), module SDK (parked) |
| Solution composer | packs (`packs/*`, `karb pack apply`, "manifests seed, the dashboard owns"); #201 (sites from a specification: industry × modules × tier) | solution records → pack + build features + settings |
| Theme factory | theme engine and looks (`docs/superpowers/plans/2026-12-17-theme-looks.md`), Rangnameh Composer (FD-18), UI catalog (FD-27) | generated themes within the catalog's conformance rules |
| Agent factory | engine roles, budgets, approvals (ADR 0025); agent catalogs (`data/platform/agentic/`) | per-skill autonomy (parked), the skill registry |
| Workflow factory | outbox, scheduler, booking reminders; no generic workflow engine | durable workflow engine (master reference §9; later) |
| Demo factory | «ساخت دمو» through the host agent and job runner (FD-48); #257 (a demo for every licence), #262 (demo fleet, nightly reset), #261 (synthetic data), #263 (explore mode) | demo per solution × tier, from the pilot specs |
| Pricing engine | pricing standard, units, price books (data only); wallet (FD-20) | parked (`PARKING.md`, 2026-12-18) |
| Deployment factory | host agent verbs `provision`, `job`, `suspend`, `resume` (FD-48); `karb-ctl`; #325 (a binary per feature set, built once and cached) | self-serve order → provision without a human step (FD-48 v1 serves the founder's demos) |
| Onboarding engine | first-run checklist (#225) and plain-language lessons (#232), merged; #202 (owner onboarding); #333 (business interview) | interview → profile → configured site |
| Operations engine | health checks, backups, restore drills, owner alerts, `karbaft-ops upgrade` (FD-50) | monitored self-healing within FD-50-style wrappers |
| Quality, security and evaluation | CI, CodeQL, conformance suite (FD-27), engine evals (#389, content engine slice 3), H0 acceptance drills | gate per delivery (tests, isolation, audit) |
| Upgrade and lifecycle | `scripts/promote`, release tags, rollback copies, migrations (ADR 0012) | per-site staged upgrades with automatic rollback |
| Autonomous supervisor | release-agent rule (one merger), FD-50 narrow wrappers, engine budgets and kill switch | a supervisor role over the other factories, with approval routing |

## 3. Karbaft as its own first customer

| Unit | Agents (future) | What runs today |
|---|---|---|
| Strategy | opportunity analysis, goals | founder; this program (#520) |
| Market research | competitors, countries, prices (`agent:intel.*`) | manual passes (#525) |
| Marketing | content writing and updating | the 1,000-topic plan; content engine #361 (designed) |
| Product | solution definition and composition | pilots (`data/business/pilots/`) |
| Engineering | develop, test, fix | Claude Code sessions; release-agent merges |
| Design | themes and UI | theme engine, UI catalog |
| Sales | needs analysis, proposals | #415 (revenue circulation); #377 (sales loop, on hold) |
| Finance | cost, price, margin | wallet ledger; pricing research #526–#531 |
| Infrastructure | provision and deploy | host agent (FD-48), FD-50 wrappers |
| Delivery | configure and launch | «ساخت دمو», packs |
| Support | monitor, diagnose, fix | health checks, owner alerts |
| QA | validate products and agent output | CI, conformance suite, engine evals |
| Knowledge | keep knowledge current | knowledge module; the intelligence registries |

The organisation and agent architectures (`docs/architecture/2026-12-18-organization-architecture.md`, `…-agentic-workflow-architecture.md`) define these units, roles and authority in detail.

## 4. Zero-touch delivery targets

| Step | Target | Gate that always stays |
|---|---|---|
| Demo generation | automatic | synthetic data only; nothing sent (#340 rules) |
| Product configuration | automatic | only verified features (`features.csv`) |
| Price calculation | automatic from **approved** price books | founder approval of every price (FD-37, FD-53) |
| Customer intake | automatic | consent; personal-data rules |
| Payment | automatic | the provider's checks; reconciliation |
| Provisioning | automatic | host agent verbs; tenant isolation |
| Test and QA | automatic | the delivery gate |
| Delivery | one click | owner onboarding exists (FD-42 rule) |
| Standard support | automatic | escalation path |
| Updates | automatic with rollback | FD-50-style wrappers |
| Exceptional or high-risk | to an authorised human | always |

## 5. What approval would and would not change

- **Would:** make "autonomous solution factory" the long-term product and operating direction; make the pilot packages, demo specs and module compositions the inputs to future delivery automation; make Karbaft's own operations the first proof of the agentic architecture.
- **Would not:** change FD-42 or FD-43 (order of work; AI last), FD-47, FD-48, FD-50, the release governance, or the planning-only boundary of the current phase. The factories are recorded as future engineering in `PARKING.md` when approved.

**Decision asked:** approve §1 as FD-55, with §5 as its boundary?
