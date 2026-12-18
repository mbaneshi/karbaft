# Universal Organization Architecture (v0)

**Date:** 2026-12-18 · **Status:** proposed. Nothing here is built unless a row says **exists** with a file path. Planning only: no runtime, schema or config changes (#520, opportunity program tracking).
**Boxes (FD-24, FD-33):** the organisation model lives in box 3 (customer space: one SQLite per business) and is enforced by box 1 (the `karb` kernel and `crates/engine`). Karbaft's own organisation is box 3 (karbaft.ir is a customer space) plus box 2 (the control room, today the `fleet` module).
**Registries:** [`data/platform/org/`](../../data/platform/org/README.md).
**Evidence labels:** **exists** (code + test) · **partial** · **designed** (approved spec) · **planned** (issue) · **proposed** (new here).

## 1. Purpose

Karbaft must model any organisation it serves, and the people and AI agents who work in it, with **one** model: a freelancer, a dental clinic with a receptionist, a franchise, a cooperative, and Karbaft itself. Three rules follow from the existing architecture:

1. **The agent is an operator** (ADR 0016, PRINCIPLES.md). An AI worker acts through the same Commands, permissions and history as a person. So the organisation model is a model of **principals and their authority**, not a separate "AI staff" subsystem.
2. **Authority is Commands + Policy, budgets and approvals** (ADR 0006, ADR 0025). Every concept below must reduce to "which principal may run which Command, within which limit, approved by whom".
3. **Two consumers to enter the kernel** (KERNEL.md). Org units, positions and delegation stay proposed until two real modules need them (§11).

## 2. What exists today

| Concept | What the repo has | Evidence | Label |
|---|---|---|---|
| Principal | `Actor { sub, username, perms, kind }` with `ActorKind` Human, Agent, System, Visitor; deny-by-default `RolePolicy` | `crates/core/src/auth.rs`, `crates/core/src/policy.rs`, `crates/core/tests/policy.rs` | exists |
| Role (access) | `roles` (name, JSON perms) and `user_roles`; one seeded role `admin` with `*:*` | `crates/core/migrations/0001_init.sql` line 60 | partial |
| User and membership | `users` per instance (ADR 0014); `user_roles` is the only membership; users only by CLI: `karb user create-owner`, `karb user add --role` | `crates/server/src/main.rs` (`UserCommand`); feat:auth.permissions | partial |
| Staff roles screen | none | feat:auth.staff-roles | proposed |
| End user | a site's own members (customers, patients) signed in by SMS code, kept apart from operators: no permissions | `crates/core/src/end_user.rs` (#91) | exists |
| Organisation | one instance = one business (FD-24); the business profile ("brain": name, industry, services, area, hours, tone, audience, FAQs) | `crates/core/src/agent/brain.rs`; #333 (assistant interviews the business) planned | partial |
| Organisation, as seen by Karbaft | CRM `crm_business`, `contact` (with free-text `role`), opportunity, activity; fleet `fleet_customer_site.business_id` → `crm_business` | `crates/modules/crm/src/lib.rs`, `crates/modules/fleet/src/lib.rs` | exists |
| Party | one Party record across leads, CRM, clinics | `docs/PRIMITIVES.md` row 7 | planned |
| Branch | `Location` and `Provider` (a practitioner, linked to a location, **not** to a user) inside appointments | `crates/modules/appointments/src/model.rs`; feat:booking.multi-branch in development | partial (one module) |
| Agent role | engine `AgentDef { role, model_class, skills, tools, per_run_usd, reads_untrusted, reads_sensitive }` loaded from `agents/*.toml` | `crates/engine/src/config.rs`; fixtures `crates/engine/tests/fixtures/config/agents/` | exists (no production role: #326, AI OS spec R3) |
| Delegation | `Actor::agent_for(user)` = user's perms minus `changeset:*`; `role_actor` = that ceiling ∩ the role's tool permissions | `crates/core/src/auth.rs`, `crates/engine/src/identity.rs` | exists; in production the engine owner is `Actor::system()`, so nothing is delegated (`crates/server/src/engine.rs:211`, R2) |
| Risk tiers | R0–R4 per tool; kernel autonomy Auto/Ask/Never is a floor; R3 needs approval, R4 never runs | `crates/engine/src/policy.rs` | exists |
| Approval | human-only decision; the approver must hold the command's permission and **executes it** with cause `engine:<run>:<step>`; changesets for page edits | ADR 0025; `crates/engine/src/approval/decide.rs`; `crates/core/src/changeset.rs` | exists |
| Budgets | per run, per role-day, global day and month (USD micro-dollars); prepaid wallet hold/capture per business | `crates/engine/src/budget.rs`; `crates/core/src/wallet.rs` (FD-20) | exists |
| Emergency stop | `pause_role`, `pause_agents`, `hold_outbox` | `crates/engine/src/control.rs` | exists |
| Rule of Two | a role that reads untrusted and sensitive input may not hold outbound tools | `crates/engine/src/config.rs` (`RuleOfTwo`) | exists |
| Audit | hash-chained append-only event log with actor and cause; audit table; engine journal | ADR 0005; `crates/core/src/eventlog.rs`; `crates/engine/src/journal.rs` | exists |

**Finding: "role" means two things today.** The kernel's `roles` table is an *access role* (a bundle of permissions given to a user). The engine's `AgentDef.role` is an *agent role* (a job with tools and a budget). This architecture keeps both, names them apart (access role, agent role) and joins them through the **position** (§3).

## 3. Vocabulary

### 3.1 Structure

| Term | Definition | Maps to today | Label |
|---|---|---|---|
| Organisation | A body that has a purpose, owns data and is served by one Karbaft deployment | one instance (one SQLite) + its profile; seen from Karbaft as `crm_business` | partial |
| Legal entity | The registered person or company that signs, owns money and pays tax. An organisation has one or more; a holding has one per subsidiary | none (Moadian will need the economic code, cap:moadian_invoice) | proposed |
| Unit | Any part of an organisation's structure: branch, division, department, team, project. A tree, with a type | appointments `Location` is a branch-like unit in one module | proposed |
| Department | A unit grouped by function (sales, finance). Ids from `departments.csv` (`dept:`) | none | proposed |
| Team | A small unit of people and agents working together, inside a department or a project | none | proposed |
| Position (seat) | A slot in a unit with a job: "front desk at the Tehran branch". Filled by a person, an AI agent, or both (hybrid). Holds access roles and, if an agent fills it, an agent role | none; appointments `Provider` is a position-like record without a user | proposed |
| Role | A reusable job definition (`role:` in `roles.csv`) that a position instantiates. Splits into access role (permissions) and agent role (tools, budget) | `roles` table; `AgentDef.role` | partial |
| Person | A human, once, across the roles they play: staff user, booking provider, CRM contact, end user | four separate records today (users, provider, contact, end_user); Party planned | proposed |
| Membership | The link "this principal holds this position (or role) in this organisation, from … to …" | `user_roles` without dates, unit or status | partial |
| Principal | Whoever acts and is recorded as actor: **human**, **AI agent**, or **system** (kernel, scheduler, host agent; visitor for public intake) | `Actor` + `ActorKind` | exists |

### 3.2 Authority and governance

| Term | Definition | Maps to today | Label |
|---|---|---|---|
| Responsibility | What a position must get done (an outcome, a workflow step). Not a permission | goals planned (#326) | proposed |
| Authority | What a principal **may** do: a set of Command permissions, a risk-tier ceiling, budgets and approval limits | perms + tiers + budgets | partial |
| Delegation | A principal granting part of its authority to another, never more than it holds, with scope, limits and expiry | `agent_for`, `role_actor` (human → agent only, no expiry) | partial |
| Approval | A named human letting one pending action run, and running it as themselves | engine approvals, changesets | exists |
| Policy | A rule the system enforces: deny-by-default permissions, tier floors, Rule of Two, budgets, approval rules, retention | `RolePolicy`, engine policy file, retention | partial |
| Governance body | A group that decides together (board, general assembly, steering committee) with quorum and voting | none | proposed |
| Reporting line | Who a position reports to; used for routing approvals and escalations | none | proposed |
| Operating model | How the organisation runs: its structure type, which work is done by humans, agents or both, and its approval and escalation policies | none; the profile (#333) is where it would be asked | proposed |

### 3.3 The model in one picture

```
Organisation ──1..n── Legal entity
     │
     └── Unit (tree: branch / division / department / team / project; type from structures.csv)
            │
            └── Position ── instantiates ── Role (role:)  ─┬─ access role → Command permissions
                   │                                        └─ agent role  → tools, budget, tier ceiling
                   │
                   └── Membership (from, to, status) ── Principal
                                                          ├─ human  → Person (Party, planned)
                                                          ├─ AI     → agent configuration (agent:)
                                                          └─ system → kernel, scheduler, host agent

Authority of a principal = permissions ∩ delegator's authority ∩ unit scope, bounded by tier, budget and approval limits
```

## 4. Archetypes

27 rows in `org-types.csv`, including all 20 `org:` ids the content plan uses. Summary:

| Family | Archetypes (`org:`) | Typical scale | Instances model |
|---|---|---|---|
| personal | individual, freelancer, solo-professional, home-business | S0–S1 | one instance |
| ai-native | one-person-ai (one-person automated business), ai-native | S0–S3 | one instance; Karbaft itself |
| size bands | micro, smb | S1; S2–S4 | one instance |
| ownership | family-business, startup, holding (and subsidiaries) | S1–S7 | holding: one instance per subsidiary, no consolidation |
| service and operations | agency, multi-branch, franchise, marketplace, distributed (and virtual) | S1–S7 | multi-branch: one instance with locations; franchise: one per franchisee plus franchisor |
| member-owned | cooperative, association, community-group | S0–S5 | one instance |
| non-profit and education | ngo, school, university, research-institute | S1–S6 | one instance |
| public | public-body, municipality | S3–S7 | not served (CLAUDE.md: public systems come later) |
| temporary | project-org, consortium | S1–S7 | consortium needs cross-instance sharing: not served |

Scale codes are the pricing standard's **S0–S7** (personal 1 · micro 2–5 · small 6–20 · growing 21–50 · medium 51–250 · large 251–1,000 · enterprise 1,000+ · ecosystem).

**Conflict found:** the commercial ontology §1 says an organisation type is "structure and governance, **not size**", but the content plan uses `org:micro` and `org:smb`, which are size bands. They are kept (ids are used), marked `size-band`, and mapped to S1 and S2–S4. New content should tag size with an S code and type with a structural `org:` id.

## 5. Structure types

`structures.csv`, 10 rows: solo, flat, hierarchical, functional, divisional, matrix, project, network, franchise, hybrid (`struct:`, new prefix). Each row says how authority flows and which unit types it uses.

Today every structure is flattened to "the users of one site". Only `struct:solo` fits the kernel as it is. Matrix (two reporting lines) and network (authority by agreement) are the hardest: they need approval rules with two approvers or a tie-break, and cross-instance access.

## 6. Departments and functions

`departments.csv`, 32 rows grouped by the APQC Process Classification Framework's 13 level-1 categories, including all 25 `dept:` ids the plan uses.

| APQC category | `dept:` ids |
|---|---|
| 1.0 Vision and strategy | exec, strategy |
| 2.0 Products and services | research, product, design, engineering |
| 3.0 Market and sell | marketing, sales, commerce |
| 4.0 Deliver physical products | procurement, inventory, logistics, production |
| 5.0 Deliver services | ops (alias operations), delivery, projects, health-admin, education |
| 6.0 Customer service | support |
| 7.0 Human capital | hr |
| 8.0 Information technology | it, infrastructure, qa |
| 9.0 Financial resources | finance |
| 10.0 Assets | facilities |
| 11.0 Risk and compliance | governance, legal |
| 12.0 External relationships | partnerships |
| 13.0 Business capabilities | knowledge, localisation, quality |

Notes: `dept:operations` (3 plan rows) is an alias of `dept:ops` (37 rows). `dept:qa` (testing and reviewing outputs) sits under `dept:quality` (service quality). `dept:engineering` is used by the plan both for software engineering and for engineering offices' professional work; kept as one id. New ids for Karbaft's own units: strategy, product, delivery, infrastructure, plus production, facilities and partnerships for coverage.

## 7. Roles and authority

### 7.1 Three kinds of workers, one mechanism

`roles.csv`, 202 rows: 38 human, 148 AI, 12 hybrid, 4 system.

| Kind | Who | How authority is held | Examples |
|---|---|---|---|
| Human | a person with a user account | access roles → permissions; may approve, delegate, commit | `role:owner`, `role:receptionist`, `role:accountant`, `role:external-accountant` |
| AI | an agent configuration (`agent:`) filling a position | its agent role's tools, intersected with its delegator's authority; tier ceiling; budgets | `role:ai.sales.followup`, `role:ai.intel.pricing` |
| Hybrid seat | one position shared by a person and agents | the agents work within the person's authority; the person approves their R3 steps and takes exceptions | `role:hybrid.front-desk`, `role:hybrid.bookkeeping`, `role:hybrid.release-desk` |
| System | kernel, visitor, scheduler, host agent | fixed in code | `role:system.visitor` (intake permissions only) |

Every `agent:` id in the content plan (116) and in the intelligence registry (22) has an AI role, plus six new ids for Karbaft's own work (`agent:product.roadmap`, `agent:engineering.builder`, `agent:engineering.release`, `agent:delivery.provisioner`, `agent:delivery.onboarding`, `agent:sales.demo-builder`). The plan's `agent:core.*` ids are concepts (articles about agents in general), not single roles; they are listed so the ids resolve.

### 7.2 Authority types

`authority-model.csv`, 18 types. The ones the assignment names, with their mechanism today:

| Authority | Mechanism today | Label |
|---|---|---|
| read | `<type>:read` under `RolePolicy`; reads become agent-Auto one reviewed command at a time (ADR 0025 §6) | exists |
| draft | "drafts are not sent" (AI OS spec §6); no draft state on records | designed |
| execute internal | Auto command + engine tier R0–R2 → runs (`gate`) | exists |
| execute external | R3 / `outbound_tools` → approval; `hold_outbox`; Rule of Two | partial (few send commands exist) |
| spend | wallet hold/capture (FD-20); `BudgetGuard` caps; no limit on business payments, refunds or discounts | partial |
| approve | `engine.approval.decide` and `changeset.approve`: humans only, approver must hold the permission and executes | exists; no routing or amount limits |
| delegate | `agent_for`, `role_actor` | partial; inert in production (R2) |

Also: read-sensitive, propose-change, publish, commit, administer, configure, emergency-stop, audit, export, erase, deploy.

### 7.3 How a human delegates to an AI agent within limits

The mechanism exists in the engine; what is missing is a real owner identity and a role in production.

| Step | Mechanism | Today |
|---|---|---|
| 1. The owner gives a position "follow-up" to `agent:sales.followup` | a position record with an agent role: `tools = [crm.activity.create, leads.read, …]`, `per_run_usd`, `reads_*` flags | agent role file exists (`AgentDef`); position is proposed |
| 2. The agent's ceiling is computed | `Actor::agent_for(owner)` = owner's permissions minus `changeset:*`; `role_actor` keeps only the permissions of the role's own tools that the ceiling holds; never a wildcard | exists |
| 3. Each tool call is gated | kernel autonomy is the floor; config tier decides: R0–R2 run, R3 waits for a human, R4 never | exists |
| 4. Money is capped | wallet hold before each model call; per-run, per-role-day, global caps | exists for the assistant; engine hold is #382 (R4) |
| 5. The owner can stop it | `pause_role:<role>`, `pause_agents`, `hold_outbox` | exists |
| 6. Limits on the delegation itself | scope (unit, record types), amount limits, expiry, revocation | proposed |

Invariant (keep): **an agent never holds more than its delegator, and never decides approvals or changesets.**

### 7.4 How approvals route

Today any human who holds the command's permission can decide any pending approval (`ListInput {}` has no filter). Proposed routing, in order, each step a policy rule rather than code per module:

1. **Owner of the delegation** (the human the agent acts for) gets it first.
2. **Above a limit** (money, risk tier, record type), route to the next position on the reporting line, or to a named role (`role:accountant` for payments).
3. **Governance-body decisions** (cooperative assembly, board) need a quorum: proposed, parked.
4. **Timeout** (`approval_ttl_hours`, default 24, exists) → expire and escalate to the next approver instead of only expiring.
5. One "waiting for you" list for engine approvals and changesets (AI OS spec C0).

### 7.5 Separation of duties

| Rule | Today | Proposed |
|---|---|---|
| An agent never approves | `decide` refuses non-human actors; `agent_for` strips `changeset:*` | keep |
| The approver can do the action themselves | approver must hold the command's permission (ADR 0025) | keep |
| The approver is not the requester | not checked between humans; for an agent's step the delegating owner may approve their own agent | for multi-person orgs: a policy "requester ≠ approver" per command class (payments, refunds, staff changes, price changes) |
| Read untrusted + read sensitive + send out never in one role | Rule of Two at config load | keep; extend to positions |
| Who creates a payee does not pay them | none | proposed with cap:ledger |
| Who configures an agent's tools is a human with `auth:configure` | config files on the server | proposed: agent roles as versioned data edited by the owner (AI OS spec C1 "skills as data") |

For an S0 business (one person) separation of duties is impossible; the safeguards are tiers, budgets, the kill switch and the audit trail. The policy must say so explicitly rather than pretend.

## 8. Governance

### 8.1 Policies

| Policy | Holds | Today |
|---|---|---|
| Permission policy | deny by default | exists (`RolePolicy`) |
| Autonomy and tier policy | which commands an agent may run without approval | exists (engine policy file; kernel floor) |
| Budget policy | money caps per run, role, day, month | exists (AI spend only) |
| Approval policy | who approves what, above which limit | proposed |
| Data policy | personal data: retention, redaction before AI calls, audit on export | partial (retention, masking; R10) |
| Delegation policy | what may be delegated to agents at all; #234 (commands that may never be agent tools) | planned |
| Escalation policy | when an agent stops and asks | partial (R3 park; alerts logged only, R4) |

### 8.2 Decision rights (RACI), a default for an S1–S3 business

R = does, A = accountable (decides), C = consulted, I = informed.

| Decision | Owner | Manager | Staff | AI agent | Karbaft operator |
|---|---|---|---|---|---|
| Reply to a lead (draft) | I | A | R | R (draft) | – |
| Send a message to a customer | I | A | R | R only after approval | – |
| Publish a page or post | A | R | C | R via changeset | – |
| Change a price | A | R | C | C (proposes) | – |
| Refund or discount | A | R (within limit) | C | – | – |
| Add or remove staff, change roles | A | R | I | – | – |
| Give an agent new tools or a higher budget | A | C | I | – | C |
| Flip a kill switch | A | R | R | C (proposes) | R (on request) |
| Upgrade or restore the site | I | I | – | – | R/A (FD-50 verbs) with owner consent |
| Sign a contract, commit money | A | C | – | – | – |

### 8.3 Audit and escalation

- **Audit exists:** every change is an event with actor and cause; an approved agent step names the human and carries `engine:<run>:<step>`. Missing: a readable "acting for" view (agent → delegator → approver) per position.
- **Escalation:** agent → its position's human → reporting line → owner. Today only "park for approval" and logged alerts exist; delivery of alerts is #382.

## 9. Karbaft as an organisation (the first internal customer)

Karbaft is an `org:one-person-ai` growing into an `org:ai-native` organisation: **one human (the founder) and AI workers**. Today those AI workers are **Claude Code sessions**, governed by documents (`.claude/CLAUDE.md`, `docs/guides/working-agreement.md`, FD-50, sudoers), not by karb Commands. The karb engine has no production role yet (#326). Full rows: `karbaft-org.csv`.

| Unit | Human owner | Planned AI agents | What Karbaft does through its own tools today | Missing |
|---|---|---|---|---|
| Strategy | founder | exec.chief-of-staff, exec.planner, intel.synthesis, intel.opportunity | decisions ledger, VISION, PARKING, #520; sessions draft proposals | decisions are not records; no goals or morning brief (#326) |
| Market research | founder | intel.* (22), research.market, research.competitors | intelligence registries (`data/business/intelligence/`), `docs/research/` | no runtime agents or scheduler (FD-54) |
| Marketing and content | founder | marketing.content-planner, copywriter, seo, repurpose, localisation.translator | karbaft.ir on karb (CMS, blog, SEO, analytics), gh-pages, 1,000-topic plan | content engine not built; founder approves every publication |
| Product | founder | product.roadmap (new), intel.features | `features.csv`, `matrix.csv`, tiers proposal, specs, issue triage scripts | evidence is checked by hand |
| Engineering | founder | engineering.builder (new), engineering.release (new), engineering.triage | Claude Code sessions per worktree; CI; one merger (release-agent); `core-change` label | sessions are not karb principals; audit is GitHub only; no per-session budget |
| Design | founder | design.brand, design.photos | design system, UI catalog, themes, brand identity spec | Composer not built |
| Sales | founder | sales.qualifier, followup, quote-drafter, pipeline, sales.demo-builder (new) | crm module built for Karbaft's prospecting; «ساخت دمو»; site requests | sales loop on hold (#377); production ships `leads` only, so CRM on karbaft.ir must be checked; no approved prices |
| Finance | founder | finance.ai-cost, finance.wallet, finance.bookkeeper, intel.unit-economics | wallet per business; engine budgets and credit runway; Zibal top-up | own books outside karb; alerts logged only (#382) |
| Infrastructure | founder | it.monitor, it.backup, it.security, it.local-model | arvan-box, host agent, fleet status, FD-50 wrappers, backups, smsgate | production steps beyond the wrappers are the founder's |
| Delivery | founder | delivery.provisioner (new), delivery.onboarding (new), ops.coordinator | packs, `karb pack apply`, demo provisioning (FD-48), first-run checklist and lessons | self-serve trial designed only (#195); portal on hold (#198); feature gates (#200) |
| Support | founder | support.faq, handoff, visitor-assistant, bale | faq, knowledge, owner alerts, karb-hub Bale bot | no inbox; visitor assistant not built |
| QA | founder | qa.tester, qa.reviewer, intel.verifier | CI, safety tests (`h0_safety.rs`, F1), UI conformance suite | no AI answer evaluation (#389) |
| Knowledge | founder | knowledge.curator, librarian, interviewer | `docs/`, CLAUDE.md as shared memory | knowledge lives in the repo, not in karbaft.ir |
| Governance (cross-cutting) | founder | governance.approvals, audit, autonomy, budget, kill-switch | FD ledger, ADR 0024 label, engine approvals and kill switches, FD-50 verbs | two approval stores; sessions governed by documents only |

**What "first internal customer" means here.** Each unit should eventually run on karbaft.ir as positions filled by karb engine roles, with the founder as delegator and approver, so that the same organisation model, approvals and audit that Karbaft sells are the ones it uses. The `role:hybrid.release-desk` row is the first working example of a hybrid seat, but it runs outside karb today.

## 10. Gaps against the kernel today

Each gap is an engineering need. **Kernel-entry rule:** a capability enters the kernel at its second real consumer and is frozen at its third (KERNEL.md); a kernel change needs the `core-change` label (ADR 0024). Until then it stays in its first module. Sequencing stays FD-42 and FD-43: none of these jumps the queue.

| # | Gap | Engineering need | Consumer 1 | Consumer 2 | Until then lives in | Box |
|---|---|---|---|---|---|---|
| G1 | One `admin` role; roles created only by CLI | staff roles and a role editor (feat:auth.staff-roles) | appointments (receptionist ≠ practitioner) | karbaft.ir itself once a second person joins, or crm (sales rep) | existing kernel `roles` table (already kernel: a change, not an entry) | 3 |
| G2 | No staff invitation or membership lifecycle (invite, accept, suspend, leave, dates) | membership with status and dates; invitation by phone code (#192 sign-in exists) | first pilot clinic with a receptionist | karbaft.ir | CLI `karb user add` | 3 |
| G3 | One person is four records: user, appointments provider, CRM contact, end user | Person/Party linking them (PRIMITIVES row 7) | crm | appointments (provider ↔ user), leads | each module | 3 |
| G4 | No org units | Unit tree (branch, department, team) | appointments `Location` | crm branches (feat:crm.branches) or shop | appointments | 3 |
| G5 | Permissions are `type:action` only; no record scope | scope by unit and by "own records" in Policy | multi-branch booking | crm per sales rep | none | 1, 3 |
| G6 | Engine owner is the system actor; nothing is delegated | a real owner principal per run (AI OS spec C0) | dashboard assistant | engine runs | engine | 1 |
| G7 | Approvals have no routing, limits or requester ≠ approver | approval policy as data: route, threshold, SoD, escalation on expiry | engine approvals | changesets | engine | 1 |
| G8 | Budgets cover AI spend only | money approval limits per role and unit (refunds, discounts, purchases) | shop (refunds) | procurement or ledger | proposed only (no consumer yet) | 3 |
| G9 | No human-to-human delegation (cover, acting role, expiry) | delegation record: from, to, scope, limits, expiry | multi-person clinic | agency | proposed only | 3 |
| G10 | One person across several organisations | SSO across instances (ADR 0014; feat:auth.sso planned) | external accountant | Karbaft operator across customer sites | control room | 2 |
| G11 | The profile has no organisation shape | profile fields: org type, scale, structure, units, legal entities, who does what (asked by #333) | assistant | packs and pricing (S-scale) | kernel settings group `brain` (exists) | 3 |
| G12 | Agents are not visible as members | positions filled by agents, shown in the staff list with their owner, tools and budget | engine roles (#326) | dashboard assistant | engine | 1, 3 |
| G13 | Legal entities and multi-instance groups (holding, franchise) | a group record in the control room linking instances; no consolidation | franchise | holding | control room (fleet links site → crm_business) | 2 |
| G14 | Agent roles and policies are server files | agent roles, skills and approval policies as versioned data the owner edits (AI OS spec C1) | engine | assistant | engine config | 1 |
| G15 | Claude Code sessions act outside the event log | record Karbaft's own AI sessions as principals (at least their PRs and wrapper runs) in karbaft.ir | engineering | infrastructure | GitHub + wrapper logs | 2 |
| G16 | Governance bodies (board, assembly, quorum) | multi-approver decisions with quorum | cooperative | association | proposed only; park | 3 |

## 11. Links

| To | How |
|---|---|
| Opportunity atlas (`data/business/README.md`) | `org:` and `dept:` ids are defined here; all plan ids resolve |
| Content plan (`data/business/content-plan/`) | `07-organisations.csv` (`org:`), `02-agents.csv` (`agent:`, `dept:`); every `agent:` has a `role:ai.*` row |
| Commercial ontology (`docs/business/2026-12-18-commercial-ontology.md` §1) | organisation type = structure and governance; agent = role with skills, tools, budget and authority |
| Pricing standard (`docs/business/2026-12-18-pricing-standard.md` §3) | S0–S7 in `org-types.csv` `typical_scale`; charges follow real users and usage, so positions filled by agents count as usage, not seats (proposal) |
| Intelligence agents (`data/business/intelligence/agents.csv`) | 22 `agent:intel.*` have role rows under `dept:research` |
| AI-native business OS (`docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md`) | C0 (one loop, real owner), C1 (skills as data), goals (#326) are the engine side of this model |

## 12. Conflicts and open questions

1. **Registry location.** `data/business/README.md` says `org:` and `dept:` live "in this folder" (`data/business/`, with `organisations.csv` listed as later). This assignment puts them in `data/platform/org/`. One home should be chosen and the README updated.
2. **`org:micro`, `org:smb` are sizes** (§4), against the ontology rule.
3. **`dept:operations` duplicates `dept:ops`**; alias proposed.
4. **"Role" has two meanings** (access role, agent role); proposed terms in §2.
5. **The founder approves his own agents' steps.** Correct for S0, but it means no separation of duties at Karbaft until a second human exists. State it in policy.
6. **Which modules run on karbaft.ir** (CLAUDE.md: production builds `leads`; the control room is the `fleet` module in karbaft.ir) needs checking before the sales and support units can be described as running on karb.
