# Karbaft — Master Product, Business & Architecture Reference

**Date:** 2026-12-11  
**Status:** Consolidated discussion reference; not an approved implementation specification  
**Audience:** Founder, engineers, coding agents, product and commercial collaborators

## 0. How to use this document

This document consolidates available discussions from December 5–11, 2026 and related earlier project context. It is written in English for repository and agent use. **D** denotes a previously reported decision or direction; **P** a proposal requiring review; **V** an unverified claim or validation target. Repository HEAD, private operational notes and raw competitor extracts were not inspected for this consolidation. Existing approved specifications, decision ledgers and production evidence take precedence. Do not treat this document as authorization to refactor, deploy, spend money, contact customers or expand scope.

## 1. Vision and product identity

**D —** Karbaft is a service-led, product-enabled, AI-native, eventually partner-scaled business platform. Sell measurable business outcomes, not technical architecture. Karb is the underlying application engine (formerly Ground); Karbaft is the commercial distribution and service; industry solutions are purchasable products. The longer-term open-source engine/SDK direction remains subject to licensing and release decisions.

**P —** Evolve toward a programmable, goal-driven business operating system: represent a business, expose its operations through multiple interfaces, automate authorized work, observe outcomes and adapt. Universal coverage is an aspiration, not a demonstrated property. Physical work, specialist computation, legal accountability and high-risk decisions remain outside generic autonomous execution unless specifically supported and governed.

North star: one operator becomes dramatically more capable through software and AI. The historical 95% automation aspiration is not a measured result or a promise.

## 2. Commercial strategy and immediate scope

**D —** Start with dental clinics in Shiraz and Fars; target five paying customers. Use a dedicated demo, founder-led meetings, clear proposals, limited time-boxed pilots, onboarding, delivery and feedback. Do not wait for a universal ERP. Prioritize dental demo, internal business dashboard, leads/CRM and marketing/content; evolve the engine only from demonstrated needs. Payment and licensing proceed in parallel.

Commercial loop: discover → research → qualify → prepare demo → contact/meeting → proposal → contract → onboard → deliver → payment → support → feedback/referral.

Dental offer: responsive website, clinic profile, services, doctors, gallery, contact and appointment inquiries, FAQ, AI information assistant, blog, leads, analytics, dashboard and branding. Exclude diagnosis, clinical management and patient medical records from the initial offer. An appointment inquiry is not necessarily a confirmed booking.

Track prospects, meetings, proposals, wins, collected revenue, MRR, onboarding time, support hours and retention. Establish baseline before setting conversion targets. Avoid unlimited free work. Pricing should cover hosting, support, AI/SMS consumption, acquisition and margin; no final price is established here.

## 3. Competitor landscape

The following is a research map, not a verified current feature or pricing comparison. Prior discussions reported detailed Wix, Shopify and Bitrix24 teardowns; Bitrix24 reportedly yielded 589 feature rows across five plans. Raw evidence was not available for this consolidation.

| Family | Reference competitors | What to study |
|---|---|---|
| Website/design | Wix, Squarespace, WordPress, Webflow | onboarding, editor, templates, responsive design, publishing |
| Commerce | Shopify, WooCommerce | catalog, checkout, inventory, merchant operations |
| CRM/marketing | HubSpot, Salesforce | leads, pipelines, campaigns, reporting |
| Integrated business | Bitrix24, Odoo, ERPNext/Frappe, SAP | modules, organization, workflows, pricing, extensibility |
| Collaboration | Slack, Telegram, Bale, Google Meet | groups, realtime, voice/video, permissions |
| Scheduling | Calendly | availability, reservations, reminders |
| Automation | n8n, Temporal, Camunda, ServiceNow | triggers, durable execution, process modeling |
| Data/infra | Directus, Supabase, Umami | metadata, storage, auth, analytics |
| AI/ontology | ChatGPT, Claude, Palantir Foundry | tools, knowledge, operational semantics |
| Iran AI/infra | AvalAI, Aban, Morshed, Paasta | local providers, integration and distribution |

| Geography | Candidate competitors / substitutes |
|---|---|
| Iran | Portal, Shopfa, Webzi, Sazito, Mixin, Vitrin; WordPress, social commerce, marketplaces |
| Gulf | Salla, Zid |
| Other Arabic markets | Wuilt, ExpandCart, Makane, YouCan |
| Turkey | ikas, Ticimax, IdeaSoft, T-Soft, Shopier |
| Central Asia/Caucasus | InSales, Bitrix24 |
| Global | Wix, Shopify, WordPress, Odoo |

Validate market availability, local payment access, pricing, language, distribution, customer reviews and feature evidence before commercial claims. Do not assume global vendors serve every jurisdiction. Compare outcomes, total cost, deployment, ownership, portability, AI autonomy and support, not just feature counts.

## 4. Capability atlas and industry taxonomy

**P —** Maintain a versioned Capability Atlas with stable capability IDs, definitions, dependencies, entities, commands, UI views, permissions, integrations, tests, competitor evidence, implementation status and applicable industries/geographies. Use explicit states: unknown, proposed, implemented, tested, production-proven, deprecated. A capability is not equivalent to a crate or a screen.

Capability families: identity/organization; website/CMS/design; CRM/sales; booking/resource allocation; commerce/catalog/orders; inventory/procurement; projects/tasks; documents/files; communication/groups/realtime; finance/billing; analytics; content/marketing; knowledge/search; workflow/rules; AI/agents; goals/KPIs; localization/compliance; deployment/operations; specialist computation.

| Industry | Core domain capabilities | Representative specialist extension |
|---|---|---|
| Dental/health services | leads, appointments, services, communication | regulated clinical systems (not initial scope) |
| Engineering/surveying | projects, contracts, documents, maps, resources | CAD/GIS, adjustment and computation |
| Retail/carpet/export | catalog, inventory, orders, payments, shipping | export documents and product provenance |
| Manufacturing | procurement, BOM, production, quality, inventory | machine/industrial integration |
| Hospitality | capacity, reservations, pricing, guests | channel management |
| Education | enrollment, courses, schedules, assessment | learning delivery |
| Real estate | listings, leads, maps, visits, contracts | spatial search |
| SaaS (Karbaft itself) | leads, subscriptions, provisioning, support, usage | deployment and operational control |

Shared concepts are not interchangeable without domain invariants: a patient is not merely a customer; a hotel reservation and a medical appointment have different rules. The matrix is a proposed research seed, not an exhaustive taxonomy or an implementation inventory.

## 5. Composition model

**P —** Business application = kernel + capabilities + industry pack + geography pack + business model + organization + policies + workflows + goals + presentation + integrations. Packs should compose explicitly, declare dependencies/conflicts, carry versions and support migration/rollback. Tenant customization must have defined precedence and must not weaken mandatory security or compliance constraints.

Business setup: Business Profile → Industry Pack → Brand → Content → Karb Selection → Preview → Deployment → Ongoing Operation.

| Configuration axis | Examples |
|---|---|
| Build | Cargo features, optional compiled modules |
| Runtime | enabled capabilities, typed settings, limits |
| Data | fields, relationships, constraints, indexes |
| UI | forms, tables, calendars, maps, dashboards, custom editors |
| Logic | deterministic rules, calculations, policies |
| Workflow | transitions, triggers, timers, approvals |
| AI | providers, tools, context, budgets, autonomy |
| Goals | metrics, target, deadline, owner, stop conditions |
| Industry | vocabulary, specialist operations, templates |
| Geography | locale, currency, tax, regulation, providers |
| Organization | groups, roles, responsibilities, access |
| Deployment | domain, storage, resource limits, isolation |

## 6. Architecture baseline and principles

**D (reported) —** Rust + Svelte + SQLite; modular monolith; one isolated process and database per business/site; single binary; compiled modules enabled at runtime; provider traits; in-process events; typed entities; central `Commands::run` mutation path; authorization and autonomy gates; event/audit history; transactional outbox; AI changesets with preview/approval. Preserve this spine. Dynamic native plugins and WASM are deferred; public SDK/contracts evolve from customer needs.

Core invariants: validate and authorize every command on the server; enforce business invariants transactionally; record actor, causation, correlation and outcome; emit committed events and queue external effects durably; make retries idempotent; never give AI direct unrestricted SQL, shell, secrets or privileged access. Audit history is not automatically full event sourcing. Avoid recording sensitive payloads unnecessarily.

SQLite remains default; evaluate PostgreSQL only when measured concurrency, HA, distributed execution or analytics demands justify it. Use controlled transactions, WAL where appropriate, tested backups and migrations. No assumption that all data must be stored in JSON or that a generic ORM solves domain semantics.

## 7. Business ontology and runtime

**P —** Define a minimal semantic vocabulary: Actor, Organization, Resource, Entity, Relationship, Commitment, Activity, Command, Event, Policy, Workflow, Goal, Metric, Knowledge, Artifact. Domain modules extend vocabulary with typed schemas and invariants. Separate logical model from physical database layout. Use a hybrid of stable relational tables, typed domain schemas and configurable metadata; avoid unconstrained EAV/JSON for critical data.

A common versioned command envelope (LLVM IR analogy) can unify UI, API, bots, workflows and AI. It contains command identity/version, authenticated principal, scope, validated input, idempotency key and provenance. Server derives authority rather than trusting caller-provided identity. Pipeline: parse → validate → authorize → enforce policy/approval → transact → record event/outbox → deliver effects → observe result. No need to adopt LLVM itself.

## 8. UI and design system

**P —** UI is a projection of business semantics, not the source of authority. Reuse schema-driven forms, tables, cards, calendars, kanban, charts, timelines, trees, maps, documents and conversation. Maintain custom Svelte components for specialist interactions (CAD, GIS, complex editors). AI may propose UI composition from approved components and schemas; never let generated UI bypass authorization or inject arbitrary executable code.

**D/P —** Persian-first, responsive, accessible, token-driven identity; Orosi signature direction inspired by Nasir al-Mulk, Rangnameh palette collection, Living Weave logo concept. Candidate colors: primary #006B70, ivory #FFF8ED, turquoise #38C8BE to gold #F2B84B. Theme variants Ronas, Zaferan, Khesht, Hirkan, Tazhib. These are design directions, not verified current tokens. Study Wix's approachable onboarding and Shopify's confident product storytelling without copying assets or proprietary text.

## 9. Workflow, rules and goals

**P —** Distinguish deterministic rules (what is allowed), workflows (how a known process runs), and goals (what outcome is desired). Durable workflows require persisted state, retries, timeouts, cancellation, compensation, human tasks and versioning. Goal-driven agents observe → reason → propose → authorize → execute → evaluate → adapt. Define metric formula, baseline, target, deadline, owner, budget, permitted actions, stopping conditions and escalation. Do not let agents optimize a proxy at the expense of safety, privacy or customer experience.

Example: reduce missed appointments using consent-aware reminders and waitlist offers; measure actual no-show rate against baseline. Changes to appointments, budget or policy require appropriate approval. This is a future scenario, not a live clinical capability.

## 10. AI, knowledge and communication

**D/P —** AI orchestrates; deterministic commands retain authority. Model/provider adapters support AvalAI and future alternatives. Tool discovery uses typed schemas and permissions. Persist relevant runs, tool calls, proposals, approvals, costs and outcomes. Bound autonomy by principal, scope, budget, risk, time and revocation. Treat retrieved content and user-uploaded documents as untrusted data, not instructions.

Content Intelligence pipeline: business/internal/external context → retrieval (SQLite FTS5 first) → context builder → model selection → artifact repository → review/approval → publishing. Preserve provenance, access controls and versioned summaries. Derived summaries must not expose content beyond source permissions.

Communication proposal: WebSocket event hub for realtime, WebRTC for media, external TURN/SFU only when justified. Groups are context and permission boundaries; humans and agents are principals. Conversation, messages, meetings, decisions, tasks and summaries are related entities. Recording/transcription requires consent and retention policy. External effects (SMS, payment, publishing, destructive changes) require risk-aware authorization, idempotency and reconciliation. Do not equate successful queueing with successful delivery.

Bale front door example: founder sends text/voice/business-card photo → assistant drafts CRM contact/opportunity/follow-up → preview link → explicit approval → command execution and audit. Do not silently create records or contact prospects.

## 11. Geography and localization

**P —** Geography packs are independent of industry packs. Support language/RTL, typography, calendar, time zone, currency/precision, address/phone formats, tax, invoicing, privacy, consent, payment, messaging, hosting and local support. Legal policies need jurisdiction-specific verification and effective dates; localization alone does not establish compliance. Store canonical instants and money with explicit currency; localize display. Iran first; international expansion is deferred until the initial offer is validated. **Amended 2026-12-18 (FD-52):** architecture, opportunity research, content, SEO and the language roadmap are global-first, and localisation is language-independent. Iran stays the initial *commercial validation* market, not a geographic limit. Commercial, infrastructure, integration and regulatory readiness are decided per market, on evidence. Global planning does not imply availability anywhere.

## 12. Rust extensibility and reference systems

| Reference | Lesson |
|---|---|
| Linux | small core, modules, capability boundaries |
| LLVM | common intermediate representation and processing passes |
| PostgreSQL | typed data, transactions, extensions |
| Kubernetes | desired state and reconciliation |
| Frappe/Odoo | metadata-driven applications and domain composition |
| Palantir | operational ontology |
| Temporal/Camunda | durable workflows |
| Unreal/VS Code | engine and extension contribution points |
| WASM/WASI | bounded portable extensions |

**P —** Extension ladder: typed configuration → static module composition → declarative rules/workflows → versioned Rust SDK → isolated dynamic extensions. Candidate crates (evaluate, do not install by default): serde, toml, schemars, config/figment, inventory/linkme, petgraph, rhai, wasmtime, wit-bindgen. Native dynamic libraries have ABI and trust challenges; defer. WASM isolation depends on host capability design and resource limits.

Logical boundaries: core, types/schema/ontology, store, command/event, policy, rule/workflow, goal, agent, knowledge, UI, i18n, integration, runtime, SDK/testkit. These need not become separate physical crates now. Module manifests may declare identity/version, dependencies, capabilities, schema migrations, commands, events, UI contributions, AI tools and lifecycle. Prefer explicit registration and dependency validation. Avoid freezing public contracts before real use.

## 13. Deployment, operations and trust

**D (reported) —** Production cutover Ground→Karb v0.12.0 reported successful on Dec 10, with healthy site/hub, backup timer, rollback copies and preserved audit/wallet; not independently verified here. Domestic ArvanCloud production, foreign box for build/test/backups as previously discussed; Traefik front door, per-site process isolation. AvalAI, Kavenegar, Zibal and Bale are relevant adapters; verify actual activation and credentials separately. No secrets belong in this document.

H0 operational acceptance: disposable sites, HTTPS provisioning, failed upgrade rollback, backup/restore and audit verification, cross-site session rejection, password-change session invalidation, readiness and measured memory. Require evidence and founder approval before accepting customers. Never test destructively on customer data. Least privilege for management commands; no broad passwordless journalctl or unsafe root wrappers. Control plane and demo pool evolve after demand; avoid premature orchestration complexity. Reported private procedure files are drafts, not execution authorization.

## 14. Practical validation and falsification

Validate using dental offer, Karbaft's own operations and later engineering office; retail/manufacturing/hospitality/education are later stress tests. Every customer is both revenue and architecture evidence, but never an excuse to experiment unsafely on production.

| Axis | Acceptance evidence |
|---|---|
| UI | new view composed without changing kernel; specialized UI supported |
| Data | new typed fields/relations, migration and restore tests |
| Logic | domain invariants enforced across all interfaces |
| Workflow | restart/retry/approval tests, no duplicate effects |
| AI | permission denial, proposal/approval, budget and outcome tests |
| Goals | measured baseline and outcome; stopping/escalation verified |
| Geography | second locale/provider pack without weakening policies |
| Security | isolation, authorization, audit and backup tests |
| Commercial | paid customer, onboarding time, retention and support cost |

Proposed targets discussed: 95% core reuse, 80% configuration without coding, 90% automation of eligible repetitive tasks, five-minute provisioning, zero customer-specific kernel changes. These are hypotheses, not measured performance. Define denominators: reused core components/required core components; configuration-only requirements/all scoped requirements; automated eligible task instances/all eligible task instances. Measure provisioning from accepted request to healthy HTTPS site, excluding explicitly recorded external delays. Track exceptions, cost, failure rates and manual interventions. Revise targets based on evidence.

## 15. Roadmap and scope gates

**Now:** dental demo, Karbaft internal dashboard, leads/CRM, content/marketing, safe deployment, payment/licensing, founder-led sales. **Next, after evidence:** improve reusable metadata, module contracts, capability registry, knowledge and controlled agent tools. **Later:** durable generic workflow, goals engine, broader industry packs, public SDK, dynamic extensions, geography expansion (planned globally since FD-52; executed per market). No comprehensive ERP, clinical records, social automation, broad refactoring or standalone SDK product in the initial scope.

For each new request: identify customer outcome → map to existing capability → configure first → extend a domain module if needed → change kernel only for a demonstrated cross-domain invariant → add regression tests → measure outcome. Record alternatives and reasons. Do not equate a conceptual crate list with a development backlog.

## 16. Repository evidence and unresolved questions

Prior reported references (verify before relying on them): issue #93, OPS-1 PR #166, `AUDIT.md`, `REVIEW_ROUND_2.md`, `FINAL_REVIEW.md`. (A `KARBAFT_PROJECT_STATE_REPORT.md` was also cited; it is not in this repository.) Competitor teardowns and operational procedures live in the operator's private notes, outside this public repository; do not copy raw competitor content or sensitive operational details into it.

Open questions: exact current module inventory and schema; authoritative decision ledger; actual production version and H0 evidence; current payment/license readiness; approved pricing; feature-to-industry evidence; SDK stability boundary; metadata vs typed domain tradeoffs; workflow durability; goal metric semantics; extension threat model; localization compliance; customer outcomes. Reconcile with repository and private research before converting proposals into decisions.

## 17. Instructions for coding agents

Read the current repository and approved specs first. Report discrepancies with this reference rather than silently resolving them. Classify proposed work by customer outcome, capability, risk, evidence and scope gate. Prefer the smallest reversible change. Preserve the single write path, tenant isolation, typed invariants, audit, portability and operational safety. Do not deploy, mutate production, introduce dependencies or expand scope without applicable approval. Keep the atlas and decision ledger updated when evidence changes. Distinguish implemented, tested and production-proven.

**Summary:** Karbaft should earn its universal architecture through real business operations, not attempt to build every business in advance. First sell and deliver; then extract reusable abstractions, validate them in different domains, and expand deliberately.
