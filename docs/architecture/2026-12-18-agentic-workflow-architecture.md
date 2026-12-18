# Universal agentic and workflow architecture

**Date:** 2026-12-18 · **Status:** **proposed**, planning only, part of #520 (opportunity program tracking). Nothing here is approved or built unless a row says `exists` with a file path. **Boxes:** 1 (engine `karb`, `crates/engine`) and 3 (customer space); Karbaft's own workforce also touches 2 (control room).
**Order of work:** FD-42 (clean up → industry packs → provisioning → AI) and the AI-native OS order chosen on 2026-12-17 (platform C → senses B → heartbeat A, building after the own sites are ported). This document changes neither.
**Registries:** [`data/platform/agentic/`](../../data/platform/agentic/README.md) (`agents.csv` 132, `skills.csv` 102, `workflows.csv` 32, `tools.csv` 114, `autonomy-levels.csv` 6).
**Companions:** module architecture `docs/architecture/2026-12-18-universal-module-architecture.md` (owns `mod:` and `mfam:`), organisation architecture `docs/architecture/2026-12-18-organization-architecture.md` (owns `role:` and authority), FD-55 proposal `docs/architecture/2026-12-18-autonomous-karbaft-proposal.md`.

Status labels: **exists** (code + test) · **partial** · **designed** (approved or founder-answered spec) · **planned** (issue) · **proposed** (new here).

---

## 1. Where things stand (verified in code on this branch)

| Fact | Evidence |
|---|---|
| Two agent loops. The **dashboard assistant** is live; the **engine** is built and idle. | `crates/core/src/agent/turn.rs`; `crates/engine/src/runner.rs`; spec 2026-12-17 §4 R1 |
| The assistant's tools: `read__pages`, `read__page`, `read__brain`, and four page commands queued as one changeset. | `turn.rs toolbox()`; `crates/core/src/changeset.rs SIMULATED_COMMANDS` |
| The engine has durable runs, a step journal, exactly-once effects, risk tiers R0–R4, budgets, approvals where the approver executes, three kill switches, retries and a circuit breaker, and wallet holds on model calls. | `crates/engine/src/*.rs` and 13 test files; ADR 0025; PR #408 (safety fixes) |
| **No run is ever created in production**, no production role exists, and the engine's owner is `Actor::system()` with no permissions, so no engine tool can run. | `crates/server/src/engine.rs` ("Phase A has no owner identity"); `RunStore::create` has no caller outside tests |
| Agents may run only these commands directly (`Auto`, reviewed F1 allowlist): `*.intake`, `appointment.find_slots`, `appointment.day`, `knowledge.search`, `crm.outreach.draft`, `crm.outreach.check`, `crm.outreach.reconcile`. | `crates/server/tests/h0_safety.rs` |
| Every generated entity write (`<type>.create/update/delete`) is `Ask`; `<type>.erase` is `Never`. There is **no read command for any entity**. | `crates/core/src/entity/commands.rs`; #387 |
| `AgentDef.skills`, `max_turns`, `per_run_usd` and `node` are loaded but not enforced; `StepKind::Handoff` and `Wait` are declared but unused. | `crates/engine/src/config.rs`, `journal.rs` |
| **Three approval queues**: changesets (page and theme, dashboard only), engine approvals (everything else), outreach drafts (CRM, founder). No single "waiting for you" list. | `changeset.rs`; `approval.rs`; `crates/modules/crm/src/outreach.rs`; spec 2026-12-17 C0 |
| No generic workflow engine. Fixed background loops run under `supervise_on`: outbox, retention sweep, appointments due, payment reconcile, wallet-hold expiry, storage sweep, audit verify, engine tick, balance watch. | `crates/server/src/app.rs`, `engine.rs`, `pay.rs`, `health.rs`; `feat:engine.workflow` unavailable |
| No goals, no learned facts, no skills as data, no evaluation, no MCP. | #326, spec 2026-12-17 C1–C2, #389, #459 |

---

## 2. Vocabulary, mapped onto the engine

| Term | Definition here | Engine or kernel concept today | Status |
|---|---|---|---|
| **Agent** | An AI actor with one role, tools, memory scope, budget and authority, working for an owner | `AgentDef` keyed by `role` (`config.rs`); actor `agent:{role}` built by `role_actor` (`identity.rs`) | exists (idle) |
| **Role** | Two meanings, kept apart. *Engine role*: the `AgentDef` name. *Organisation role*: a human or AI position with authority (`role:*` in the org registry). | `AgentDef.role`; human roles are permission sets (`crates/core/src/auth.rs`, `policy.rs`) | exists |
| **Skill** | A versioned procedure: prompt pack, input and output schema, allowed tools (narrowing only), approval points, eval set | `AgentDef.skills: Vec<String>`, not enforced; test fixtures `draft-post`, `web-research` | designed (C1), not built |
| **Tool** | A module Command (or a read query) offered to the model with its JSON schema; nothing else | `core::agent::tools::command_tools`; the assistant's three `read__*` tools | exists |
| **Memory: fact** | A learned statement with text, source, date, trust, expiry; listed for the owner to correct or delete; never an instruction | none | designed (C2) |
| **Memory: episodic** | What happened: a conversation or a run's steps | `agent_message` rows (assistant); `engine_step` journal ("the journal is the only memory of a run") | exists |
| **Memory: knowledge** | Curated sources and the business profile | `kb_source` + FTS5 `knowledge.search`; business brain (`crates/core/src/agent/brain.rs`) | exists |
| **Goal** | A KPI, a target and a period set by the owner | none | planned (#326) |
| **Metric** | A named measure computed from records | bazdid analytics; booking KPIs planned (#393); metric definitions proposed (`mod:reports`) | partial |
| **Plan** | The ordered proposals an agent makes toward a goal or request | none (the model's own turn) | proposed |
| **Run** | One durable execution of one role on one input, pinned to a config hash and code version | `engine_run`, `RunStatus` queued/running/parked/waiting/done/failed/cancelled/over_budget | exists |
| **Step** | One model call, tool call, wait or handoff inside a run | `engine_step`, `StepKind`, `Provenance`, `cost_usd_micros` | exists (handoff, wait unused) |
| **Workflow** | A record: trigger → condition → skill or command → approval, with a budget and an off switch | none generic; fixed loops and the outreach queue | designed (C3) |
| **Trigger** | What starts a run or workflow: manual, chat, time, business event, goal gap | chat only (assistant); the engine tick claims runs nobody creates | partial |
| **Orchestration** | Choosing, sequencing and resuming steps | `Runner::work_once`, `Scheduler::tick` (park and wake) | exists (single run) |
| **Delegation** | One agent hands a sub-task to another as a child run | `StepKind::Handoff` declared, unused | proposed |
| **Supervision** | Watching agents and stopping them | kill switches, budget alerts, `OwnerAlertSink` | partial (no supervisor role) |
| **Approval** | A person's decision on one proposed action | changesets (FD-32), engine approvals (ADR 0025), outreach approve | exists (three queues) |
| **Budget** | A spend ceiling | `BudgetScope` Run / RoleDay / GlobalDay / GlobalMonth; wallet hold per call; `max_sends_per_channel_day` not enforced | exists |
| **Autonomy level** | L0–L5 (§3): what an agent may do without a person | kernel `Autonomy` Auto/Ask/Never per command | partial |
| **Risk tier** | R0–R4 per tool, from config, never from the model; floored by kernel autonomy | `RiskTier`, `policy::gate`, `floored_tier` | exists; R3 has two meanings (#235) |
| **Evaluation** | A fixed Persian case set per skill run before any prompt or model change | none | designed (spec 2026-12-17 R; #389) |
| **Escalation** | Handing a decision to a named person | approvals expire after `approval_ttl_hours` (24); alerts to the owner | partial |
| **Kill switch** | Stop agents at once | `engine.pause_agents`, `engine.pause_role`, `engine.hold_outbox` (all `Never`); approvals held too | exists |

**Naming rule (proposed).** An engine role is named `<dept>.<role>`, so its actor sub `agent:{role}` equals the registry id `agent:<dept>.<role>` and its organisation role is `role:ai.<dept>.<role>`. One name across config, events and registries.

---

## 3. Autonomy model

### 3.1 Levels (`autonomy-levels.csv`)

| Level | Name | The agent may | Kernel autonomy it uses | Engine gate | External effects | Tier | Agent maturity | Status |
|---|---|---|---|---|---|---|---|---|
| L0 | Manual | nothing | — (people; deterministic system jobs) | no run | by people or fixed system jobs | T0–T5 | — | exists |
| L1 | Assist | read and explain, with sources | `Auto` reads | Run (R0–R2) | none | T6 | AG0–AG1 | partial |
| L2 | Draft | L1 + create inert drafts, proposals, simulated changesets | `Auto` draft commands; `Ask` only as simulated changeset ops | Run for drafts | none | T6–T7 | AG2–AG3 | exists (assistant, outreach drafts) |
| L3 | Human-approved execution | L2 + request `Ask` commands; each is approved, the approver executes | `Ask` | NeedsApproval (R3) | only after a per-action approval | T7 | AG3–AG5 | partial (idle) |
| L4 | Bounded automation | L3 + run named commands inside an approved standing policy (counts, spend, recipients, hours, consent) | `Ask` under a policy grant — **impossible today** (kernel floor) | Run under grant + budget + kill switch | only inside an approved policy, and only on the founder's go | T7–T8 | AG4–AG6 | proposed |
| L5 | Goal-driven | L4 + start its own runs and workflows from goals, plan, delegate | per action, as L2–L4 | per action | as L3–L4 | T8 | AG7–AG8 | planned (#326) |

T5 (Automated) is deterministic automation (reminders, outbox, rules) and sits at L0 for AI: an agent is not needed for a timer.

### 3.2 Rules

1. **Effective autonomy is a minimum.** For each tool call: `min(agent level, skill level, workflow gate, kernel autonomy, engine risk tier, kill switches, budget)`. A skill or workflow can only narrow; nothing widens the kernel's `Autonomy` (ADR 0025 §2; spec 2026-12-17 C1).
2. **External effects need approval** (SMS, Bale, email, publishing, payments, provisioning) until the founder changes the rule (tiers proposal §4; spec 2026-12-17 builder's call 1). `Never` commands are never offered to a model and never approvable.
3. **No agent approves.** `changeset:` permissions are stripped from every agent actor (`identity.rs`), and `engine.approval.decide` is `Never`. Changesets are approved on the dashboard only (FD-32).
4. **Promotion is measured, per skill and per business:** shadow (proposals logged, nothing sent) → approved (L3) → bounded (L4), each step with a recorded period and the founder's go for L4 (#393 steps 2–4). Demotion is automatic on a tripped limit or a failed eval.
5. **An agent never raises its own level, budget, permissions or goals.** `engine.budget.raise_today`, `engine.pause_*` and goal changes are human commands.

### 3.3 What L4 needs that does not exist

| Need | Why | Where it lands |
|---|---|---|
| Per-skill autonomy | today every agent write is a changeset or an approval | parked (PARKING.md 2026-12-07); needs skills as data (C1) |
| A standing policy grant for an `Ask` command | the kernel floor makes every `Ask` an approval (K4) | kernel decision → ADR + `core-change` label; or grants only on new engine-side commands |
| Enforced send caps | `max_sends_per_channel_day` is "not enforced in phase A" | engine, with the outbox |
| Separate "outbound" from "needs approval" | R3 means both (#235) | #235 option 3 (explicit outbound flag) |

---

## 4. The agent definition standard

Every agent row in `agents.csv` and every future engine role file carries these fields. "Today" is the matching `AgentDef` field.

| Field | Meaning | Today in `AgentDef` | Status |
|---|---|---|---|
| identity | `agent:<dept>.<role>`, name, version | `role` | exists |
| role | org role `role:ai.<dept>.<role>` it holds; the owner it works for | `role_actor(owner, …)` — owner is the system actor | partial |
| goals | goal ids it may pursue | — | planned (#326) |
| skills | versioned skill ids | `skills` (not enforced) | designed |
| tools | module Commands only, each tiered in `policy.toml` | `tools` + `PolicyFile.tiers` | exists |
| memory scope | which facts and conversations it reads and writes | — | designed (C2) |
| knowledge access | which knowledge sources; never `kb_source:restricted` (#234) | via `knowledge.search` permission | partial |
| data flags | reads untrusted, reads sensitive (Rule of Two) | `reads_untrusted`, `reads_sensitive` (required) | exists |
| model class | `writer`, `cheap`, `vision`, `embed` → providers per node | `model_class` + `Routing` (AvalAI → local) | exists |
| triggers | manual, chat, schedule, event, goal gap | — | designed (C3) |
| input and output schemas | JSON Schema; output validated with one retry | `NewRun.input` free JSON; structured output (phase A task 9) | partial |
| budget | per run, per role-day; wallet hold | `per_run_usd` (not enforced), `Budgets` | exists (run budget set by the run creator) |
| authority | the highest autonomy level; denylisted commands | kernel floor; denylist missing (#234) | partial |
| approvals | approval code and approver role | tier R3 → engine approval | exists |
| evaluation metrics | eval pass rate, approve/edit/reject rate, cost per accepted output | — | proposed |
| failure handling | retries, breaker, over-budget stop, provider fallback | gateway retries and breaker; `OverBudget`; failover order | exists |
| escalation | to whom, after what | approval TTL; alerts | partial |
| audit | events carry `cause = engine:<run>:<step>`; journal keeps no prompt text | `journal.rs`, K1 cause test | exists |

Shape of a role file (proposed extension of today's `agents/*.toml`; fields marked † do not exist):

```toml
role = "sales.followup"          # actor agent:sales.followup
model_class = "writer"
skills = ["followup-draft@3"]    # † version pin
tools = ["crm.outreach.draft", "crm.outreach.check", "entity.list"]
max_turns = 12
per_run_usd = 0.05
node = "hub"
reads_untrusted = false
reads_sensitive = true
autonomy = "L3"                  # † ceiling
memory = ["facts:sales"]         # †
triggers = ["wf:lead-to-customer#followup-due"]   # †
escalate_to = "role:owner"       # †
```

---

## 5. The skill standard

A skill is data, versioned and hashed like engine config, edited by the owner, shipped by packs (spec 2026-12-17 C1; #389 content engine slice 3).

| Part | Content | Rule |
|---|---|---|
| id and version | `skill:<name>@<n>`; content hash | every draft records skill version and model (#389) |
| purpose | one sentence | — |
| prompt pack | system rules, inputs (brain, channel profile, tool results), 2–3 few-shot examples per industry pack | Persian first; model names never in the pack, only model classes |
| input schema | JSON Schema of what the run receives | validated before the first model call |
| output schema | JSON Schema of the result | validated, one retry, then fail the step |
| allowed tools | a subset of the role's tools | narrows only |
| approval points | which outputs wait for whom | never fewer than the tool tiers require |
| eval set | ≥10 Persian cases per pack: expected tool calls, required citations, **forbidden actions**, a rubric | run before any prompt or model change; a regression blocks the change (`agent:qa.evaluator`) |
| measures | approve / edit / reject rate per version; cost per accepted output | recorded per version (#389) |

Lifecycle: proposed → eval passes → L2 → measured L3 → (founder's go) L4. Each `skills.csv` row names its forbidden action in the `eval` column.

---

## 6. The workflow standard

A workflow is a record the owner can read and switch off. Fields (`workflows.csv`):

| Field | Meaning |
|---|---|
| objective | the outcome, in one sentence |
| actors | human roles (`role:*`) |
| agents | `agent:*` ids |
| triggers | manual · schedule · business event · goal gap |
| preconditions | consent, module enabled, budget available, kill switches off |
| steps | each step is a Command, a skill run, a wait, or an approval |
| decisions | conditions on record fields only, evaluated in code, never by the model |
| exceptions | refusal codes, provider failure, expiry |
| events | each step's events carry the workflow run as cause |
| approval gates | AP codes and approver roles |
| compensation and rollback | a named compensating Command per step that has an external effect (withdraw, cancel, suspend, refund by a human) |
| metrics | per run and per period |
| automation potential | WF0–WF8 today and target |

### 6.1 Durable execution: have and missing

| Property | Have | Missing |
|---|---|---|
| Persisted state | `engine_run`, `engine_step` (journal replay rebuilds the conversation) | a workflow-instance record across several runs and waits |
| Leases and crash recovery | `RunStore::claim_due`, lease renew and fence | — |
| Exactly-once effects | effect key = event cause `engine:<run>:<step>` (K1); outbox for sends | an index on `event_log.cause` (#238) |
| Retries | gateway retries with backoff and jitter, circuit breaker; outbox retries | per-step retry policy |
| Timeouts | approval TTL (24 h); lease expiry | step deadlines; timers ("N hours after") |
| Idempotency | `turn_ref` for assistant turns; approvals bound to a content hash | idempotency keys on triggers |
| Triggers | the engine tick (60 s) claims queued runs | anything that creates runs: schedules, events, goal gaps (#326, PRIMITIVES rows 10–11) |
| Compensation | changeset reject, outreach reject and erase, fleet suspend | declared compensation per step |

### 6.2 Proposal

No separate workflow engine. A workflow instance is a small record whose steps are **engine runs or plain Commands**, driven by the same tick, using the journal and effect keys that already exist. Triggers are rows (manual, time, event, goal gap) that create runs. Every workflow ships switched off, with a budget cap and an off switch (C3). Deterministic branches are code over record fields; a model never decides a branch that leads to an external effect. This is C3 in the AI-native OS spec and `mod:workflows` in the module registry.

---

## 7. Orchestration and supervision

| Concern | Design | Status |
|---|---|---|
| Delegation | a parent run records a `handoff` step that creates a **child run** of another role with its own input, budget slice and tools; the parent parks until the child ends. The child's spend counts against the parent run's budget and its own role-day cap. | proposed (`StepKind::Handoff` exists, unused) |
| Least privilege | the child never gets more tools than its own role; a parent cannot pass permissions down | exists by construction (`role_actor`) |
| One writer per record | a run that proposes a write to a record holds an advisory claim on it; a second proposal on the same record waits or merges into one approval | proposed |
| Supervisor | `agent:core.supervisor` reads runs, spend, failure and approval rates; its one standing action is `pause_role` (with an alert); resuming and raising caps stay human | proposed (today a human runs `engine.pause_role`) |
| Reviewer | `agent:qa.reviewer` checks a draft against the brief, sources and policy before the owner sees it; comments only | proposed |
| Human in the loop | one "waiting for you" list across changesets, engine approvals and outreach drafts; dashboard decides (FD-32); Bale only links to it (RFC §1 item 8) | planned (C0, #382 gap 3) |
| Escalation ladder | retry (gateway) → another provider (routing) → ask a colleague agent (handoff) → ask a named human (`engine.escalate`, park) → expire after TTL and tell the model | partial |
| Limits | handoff depth ≤ 2; ≤ 5 children per run; one run per role per trigger key; global day and month caps; `max_pending_approvals` (20) | proposed (caps exist) |

---

## 8. Catalogs per module family

Counts and ids from the registries (`proposed` unless marked). Families follow `data/platform/module-families.csv`; families 25–29 (platform ops, reference data, files, engineering-spatial, education) have no separate agent entries.

| Family | Agents | Skills | Workflows |
|---|---|---|---|
| 01 Website and CMS | `design.brand`, `design.photos`, `localisation.formats`, `localisation.glossary`, `localisation.translator`, `localisation.variant` | 7 | — |
| 02 Digital experience | `experience.form-builder` | 1 | — |
| 03 Marketing | `marketing.campaigns`, `marketing.content-planner` (planned), `marketing.copywriter` (planned), `marketing.repurpose` (planned), `marketing.reputation`, `marketing.seo` | 9 | `content-to-publication` (planned), `seasonal-campaign` |
| 04 Commerce | `commerce.catalogue`, `commerce.feeds`, `commerce.replies`, `commerce.requests` | 5 | — |
| 05 Customer relationships | `engineering.proposals`, `sales.followup` (planned), `sales.pipeline`, `sales.qualifier` (planned), `sales.quote-drafter`, `sales.winback`, `sales.outreach-drafter` (planned), `sales.demo-builder` | 9 | `contract-to-renewal`, `customer-to-advocate`, `lead-to-customer` (partial), `outreach-approval` (exists) |
| 06 Customer service | `engineering.triage`, `health-admin.insurance`, `legal.intake`, `support.after-hours`, `support.deescalation`, `support.faq`, `support.handoff`, `support.insights`, `support.visitor-assistant` | 8 | `feedback-to-improvement`, `incident-to-resolution` |
| 07 Scheduling | `education.enrolment`, `health-admin.front-desk`, `health-admin.no-show` (planned), `health-admin.recall`, `ops.scheduler` | 6 | `appointment-to-service` (partial) |
| 08 Projects | `projects.field-notes`, `projects.reporter`, `projects.revisions`, `projects.risk` | 4 | — |
| 09 Finance | `finance.ai-cost` (partial), `finance.bookkeeper`, `finance.cash`, `finance.cheques`, `finance.collections`, `finance.document-collector`, `finance.moadian`, `finance.wallet` (exists) | 7 | `automation-billing` (exists), `quote-to-cash`, `record-to-report` |
| 10 HR | `hr.onboarding`, `hr.payroll`, `hr.privacy`, `hr.requests`, `hr.screener`, `ops.roster` | 5 | `hire-to-retire` |
| 11 Procurement | `procurement.buyer`, `procurement.comparer`, `procurement.price-watch` | 3 | `procure-to-pay` |
| 12 Inventory | `inventory.analyst`, `inventory.expiry`, `inventory.serials`, `inventory.watcher` | 4 | — |
| 13 Logistics | `logistics.export`, `logistics.router`, `logistics.tracker`, `ops.coordinator` | 4 | `order-to-delivery` (partial) |
| 14 Manufacturing | `manufacturing.production-planner` | 1 | — |
| 15 Assets | `it.backup`, `it.monitor` | 2 | — |
| 16 Knowledge | `engineering.standards`, `knowledge.curator`, `knowledge.interviewer`, `knowledge.librarian` | 3 | `knowledge-to-action` |
| 17 Communication | `education.attendance`, `support.bale` | 3 | `owner-alerts` (exists) |
| 18 Business intelligence | `marketing.analyst` (planned) | 1 | `data-to-insight` |
| 19 Governance | 17 `governance.*` mechanism and policy rows (approvals, budget, kill switch, permissions, redaction, residency, boundaries **exist**; audit, autonomy, escalation, hitl, recovery **partial**; memory **designed**); `health-admin.privacy` (partial), `it.access`, `it.security` (partial), `legal.compliance`, `legal.contracts`, `legal.deadlines` | 6 | `request-to-approval` (partial), `sms-consent` (partial), `changeset-approval`, `engine-approval`, `retention-sweep` (all exist) |
| 20 Strategy | `exec.chief-of-staff` (designed), `exec.delegation`, `exec.planner`, `delivery.onboarding` (planned), `product.roadmap` | 5 | `goal-to-outcome` (planned), `morning-brief` (designed), `onboarding-interview` (planned) |
| 21 Workflow automation | `engineering.release` (exists), `engineering.builder` (exists), `ops.checklist`, `qa.tester`, `automation.rule-builder`, `delivery.provisioner` | 6 | `automation-chain`, `foundations`, `rules-engine` (designed), `demo-provisioning` (exists), `site-upgrade` (exists), `solution-delivery` |
| 22 AI intelligence | `dashboard.assistant` (exists), `it.local-model` (partial), `it.offline-queue` (partial) | 1 | — |
| 23 Agentic workforce | `core.*` (runtime **exists**; tools, autonomous-ops **partial**; goal-agent **planned**), `core.supervisor`, `qa.reviewer`, `qa.evaluator` (designed) | 10 | — |
| 24 Market intelligence | `research.analyst`, `research.competitors`, `research.market` (customer-facing); Karbaft's own: 22 `agent:intel.*` in `data/business/intelligence/agents.csv` | 1 | — |

**Reading the catalog.** 12 of 132 agent rows exist; all but `dashboard.assistant` are mechanisms (runtime, wallet, kill switch …) or Karbaft's Claude Code sessions. **No customer-facing agent other than the dashboard assistant exists.** Many content-plan agent ids name mechanisms, not agents; the registry marks them "Not a standalone agent" so content does not sell them as agents (FD-47).

---

## 9. Karbaft's own AI workforce

| Unit | Agent | What runs today | Tool or rule | Gap |
|---|---|---|---|---|
| Engineering | `agent:engineering.builder` | Claude Code sessions, one lane per worktree; open a PR and stop | `.claude/CLAUDE.md`; `docs/operations/work-plan.md` | — |
| Release | `agent:engineering.release` | the release-agent session: the only merger; CLEAN PRs only; FD-50 wrappers | FD-50; one-merger rule (2026-12-17) | — |
| Product | `agent:product.roadmap` | done by hand in sessions | `features.csv`, `matrix.csv` | registry-vs-code check |
| Content | `agent:marketing.content-planner`, `agent:marketing.copywriter` | the 1,000-topic plan drafted in sessions; hand-run content kit outside karb | `data/business/content-plan/`; content engine #361 (designed) | engine role `content_writer` (#389) |
| Research | `agent:intel.*` (22) | manual passes in sessions | `data/business/intelligence/agents.csv`; #525 | runtime agents parked (FD-54) |
| Sales | `agent:sales.outreach-drafter`, `agent:sales.followup`, `agent:sales.demo-builder` | outreach drafts and the founder's approval queue (S4, PR #494); «ساخت دمو» | `crates/modules/crm/src/outreach.rs`; `crates/modules/fleet` | the pulse (S5), AI wording (S8) |
| Delivery | `agent:delivery.provisioner`, `agent:delivery.onboarding` | host-agent provisioning of demo sites; first-run checklist and lessons | FD-48; #225, #232 | self-serve order to site (FD-55, proposed) |
| Support and ops | `agent:it.monitor`, `agent:it.backup`, `agent:core.supervisor` | health probes, audit verify, owner alerts, `karbaft-ops upgrade` | `crates/server/src/health.rs`; FD-50 | supervisor role |
| QA | `agent:qa.evaluator`, `agent:qa.tester` | CI, conformance suite, engine tests | `.github/workflows`; FD-27 | eval sets (#389) |
| Operator assistant | `agent:dashboard.assistant` on karbaft.ir | live (karbaft.ir is customer zero) | `crates/core/src/agent/turn.rs` | the engine as the only loop (C0) |

Karbaft's sessions are governed by repository rules, not by the karb engine. Moving any of them into the engine follows C0–C3 and FD-55's boundary; until then the founder's approvals are the AP5 gate.

---

## 10. Safety

| Threat or need | Rule | Mechanism today | Gap |
|---|---|---|---|
| Prompt injection | **Retrieved content is data, never instructions.** Tool results are journaled `Untrusted`; a fact from an AI or an outside page is marked so and never counts as an instruction (C2). Rule of Two: a role that reads untrusted *and* sensitive data cannot hold an outbound tool. | `Provenance` on every step (`journal.rs`); `ConfigError::RuleOfTwo` (`config.rs`) | injection cases in every eval set; #235 makes Rule of Two block all writes |
| Personal data | Redact before every AI call, restore after; never in logs, events or alerts | `Redactor` (`crates/core/src/capability/redact.rs`), used by both loops | names, health details, images and audio are not covered (spec R10); an owner switch per kind before personal files go out (part B) |
| Approved reads leaking | An approved command runs with the approver's permissions; its output reaches the model | ADR 0025 consequence | #234: denylist (`notify.link_code`), intersection of approver and role permissions for approved reads |
| Cost | Spend can never exceed the wallet | wallet hold per model call, capture after (PR #408); run, role-day, global caps; alerts at 50/80/100 % | send caps not enforced; per-workflow caps (C3) |
| Runaway agents | Kill switches stop new steps and hold approvals | `pause_agents`, `pause_role`, `hold_outbox` | supervisor role; a dashboard switch |
| Quality | Eval before change; approve/edit/reject rates per version | none | R track, #389 |
| Audit | Events name the human; the run is in the cause; no prompt text stored | `engine:<run>:<step>` causes; telemetry without prompt text | per-agent audit view |
| Residency | Iranian providers on the critical path; local model as fallback | `Routing` AvalAI → local; FD-21 | local model not verified (H1) |
| Clinics | Administrative tasks only, never clinical decisions or records | policy only | encode as a denylist per pack |

---

## 11. Gaps and engineering roadmap

Dependency groups. Groups marked **non-AI** may land before FD-42's AI step (as #387 and #388 say of themselves); the rest wait for it and for the own-sites port (spec 2026-12-17 §7.1).

| Group | Content | Depends on | Issues | AI? |
|---|---|---|---|---|
| **G0 Decisions** | #234 (denylist and approved reads), #235 (split outbound from approval), FD-32 vs Bale approval cards (engine spec R-053), naming rule (§2) | — | #234, #235 | decisions |
| **G1 Read tools** | `entity.list`, `entity.get` with redaction; `knowledge.search`, `shop.catalogue.read`, `analytics.summary` in the toolbox; F1 allowlist entries | G0 (#234) | #387 | **non-AI** |
| **G2 Publisher and channels** | `channel_profile`, `Publisher` port (site, Bale channel) through the outbox; manual content first | — | #388 | **non-AI** |
| **G3 One loop (C0)** | the assistant becomes an engine run; a real owner identity; one "waiting for you" list across the three queues; engine alerts to the owner (done) | G0 | #382 gap 3; spec C0 | AI platform |
| **G4 Skills as data and evals (C1, R)** | skill records, prompt packs, schemas, eval sets, `agent:qa.evaluator`; the first skill: reply to a new lead | G1, G3 | #389; spec C1, R | AI |
| **G5 Memory (C2)** | facts with source, trust, expiry, owner view; conversation summaries | G3 | spec C2 | AI |
| **G6 Workflows and triggers (C3)** | trigger rows, workflow instances on engine runs, timers, budget and off switch per workflow; "lead unanswered N hours → draft" | G3, G4; PRIMITIVES rows 10–11 | spec C3; #415 S5 | AI platform (the timer half is non-AI) |
| **G7 Senses (B)** | `transcribe`, `vision`, `ocr`, `extract`, `embed`; owner switch per personal-file kind | G3; #359 Persian accuracy check | #359, #297, #180 | AI |
| **G8 Heartbeat (A) and goals** | goals as data, morning brief, background goal agent | G6 | #326, spec part A | AI |
| **G9 Outcome trial and bounded autonomy** | no-show trial: measure → shadow → approved → bounded (founder's go); per-skill autonomy; L4 policy grants | G6, G8; kernel decision | #393; PARKING per-skill autonomy | AI + kernel |
| **G10 Delegation and supervision** | handoff child runs, supervisor role, reviewer, limits | G3, G6 | proposed here | AI |
| **G11 MCP** | Commands as MCP tools with the same permissions and approvals; brain as resources | G1, G3 | #459 | AI-adjacent |
| **G12 Factories (FD-55)** | agent, workflow, demo and deployment factories over G4–G10 | FD-55 approval | proposal | later |

Order inside FD-42's AI step: G0 → G3 → G4 → G5 → G6 → G7 → G8 → G9, with G10 and G11 after G6 (founder's C → B → A).

---

## 12. Conflicts, open decisions and parking

**Conflicts found**

1. **Three approval queues, not two.** ADR 0025 names changesets and engine approvals; the CRM outreach queue (PR #494) is a third. The single list (C0) must cover all three.
2. **FD-32 vs approval from Bale.** The engine spec (R-053) and #178 describe a Bale approval card with approve; FD-32 says changesets are approved on the dashboard only. Proposed: Bale shows and links, the dashboard decides, for every queue, until the founder rules otherwise.
3. **`crm.outreach.draft` is agent-`Auto`.** It writes a draft record (internal effect only), which this document treats as L2. Any future draft command that can trigger a send must stay `Ask`.
4. **Content-plan agent ids that are mechanisms** (`governance.*`, `core.runtime`, `finance.wallet` …). Kept as rows with "Not a standalone agent"; articles must not present them as agents.
5. **Content engine design** is on branch `docs/content-engine` (commit 330ef73, draft), not on `dev`; #361 points to it.

**Founder decisions proposed**

- Adopt L0–L5 as the autonomy vocabulary, mapped as in §3 (no change to Auto/Ask/Never).
- Adopt the naming rule `agent:<dept>.<role>` = engine role = actor sub.
- Rule that Bale never decides an approval (extend FD-32 to engine and outreach approvals).
- Decide #234 and #235.

**For `PARKING.md`** (not edited here)

- Delegation and child runs (handoff), a supervisor role, a reviewer role (G10).
- L4 standing policy grants for `Ask` commands (needs a kernel decision).
- Advisory record claims for multi-agent writes.
- Per-pack command denylists (for example clinical records).
- Moving Karbaft's own Claude Code roles (builder, release, roadmap) onto the engine.
