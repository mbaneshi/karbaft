# `data/platform/agentic/`: agents, skills, workflows, tools and autonomy levels (v0)

**Status:** draft, part of #520 (opportunity program tracking). Planning data only: the engine does not read these files, and no row is a claim that an agent is available (FD-47).
**Spec:** [`docs/architecture/2026-12-18-agentic-workflow-architecture.md`](../../../docs/architecture/2026-12-18-agentic-workflow-architecture.md).
**Joins:** modules by `mod:` id from [`../modules.csv`](../modules.csv) and families by `mfam:` id from [`../module-families.csv`](../module-families.csv) (module architecture); approver roles by `role:` id from [`../org/roles.csv`](../org/roles.csv) (organisation architecture, which also gives every agent a `role:ai.<dept>.<name>`); market-intelligence agents stay in [`data/business/intelligence/agents.csv`](../../business/intelligence/agents.csv) (`agent:intel.*`, referenced, not copied); cross-module workflow steps are in [`../module-workflows.csv`](../module-workflows.csv).

CSV is UTF-8, every field quoted (`QUOTE_ALL`). Lists inside a field are separated by `; `. The generator lives outside the repo; edit by hand from now on.

## Files

| File | One row per | Rows | Key columns |
|---|---|---|---|
| `agents.csv` | agent role, `agent:<dept>.<role>` | 132 | includes every `agent:` id in `data/business/content-plan/*.csv` (120) except `agent:intel.*`, plus 12 added here |
| `skills.csv` | skill, `skill:<name>` | 102 | `agents`, `module`, `inputs`, `outputs`, `eval` |
| `workflows.csv` | workflow, `wf:<name>` | 32 | includes every `wf:` id in the content plan (23), plus 9 that exist or are designed |
| `tools.csv` | Command, query or proposed tool an agent could call | 114 | `kernel_autonomy`, `engine_tier_floor`, `agent_access_today`; `exists` rows are read from the code |
| `autonomy-levels.csv` | autonomy level L0–L5 | 6 | mapped to Auto/Ask/Never, engine gate, T-tiers and AG maturity |

## Status labels

`exists` (code and tests) · `partial` · `designed` (approved or founder-answered spec) · `planned` (issue) · `proposed` (new here). A row whose `purpose` starts with "Not a standalone agent" is a content-plan id that names a mechanism or a policy (kill switch, redaction, autonomy levels); its status is the mechanism's status, and `maturity` is `n/a`.

## Codes used in `agents.csv`

**`autonomy_level`:** the highest level the agent's first version is designed for (L0–L5, `autonomy-levels.csv`). Every action is still capped by the command's kernel autonomy and risk tier.

**`maturity`:** AG0–AG8 from `docs/business/2026-12-18-pricing-standard.md` §3 (informational · assistant · specialist · tool-enabled · workflow agent · proactive · coordinating · multi-agent team · goal-driven).

**`risk_tier`:** the highest engine risk tier among the agent's tools after the kernel floor (`crates/engine/src/policy.rs floored_tier`): R0–R2 run, R3 needs approval, R4 never runs for an agent.

**`budget_rule`:**

| Code | Rule |
|---|---|
| B0 | no model calls (deterministic checks only) |
| B1 | per-run cap (`per_run_usd`, default $0.30) and per-role day cap (`per_role_day_usd`, default $2.00); wallet hold before each model call, capture after (FD-20, `crates/engine/src/budget.rs`, `runner.rs`) |
| B2 | B1 plus a per-workflow monthly cap; a quiet day costs nothing (spec 2026-12-17 part A); global day and month caps apply |
| Bn | not applicable (mechanism or policy row) |

**`approvals`:**

| Code | Meaning | Mechanism today |
|---|---|---|
| AP0 | nothing to approve: reads, reports and alerts only | `Auto` reads (F1 allowlist) |
| AP1 | the agent writes drafts or proposals; a person decides each one | `crm.outreach.draft` pattern; proposals not built |
| AP2 | page and theme edits as a changeset, approved on the dashboard only | `crates/core/src/changeset.rs`, FD-32 |
| AP3 | every `Ask` command as an engine approval; the approver executes | `crates/engine/src/approval/decide.rs`, ADR 0025 |
| AP4 | every outbound message or publish approved per item, until the founder changes the rule | `crm.outreach.approve` (Never for agents) |
| AP5 | Karbaft internal: the founder's labels, reviews and FD-50 wrappers | `.claude/CLAUDE.md`, `docs/operations/work-plan.md` |

## Codes used in `workflows.csv`

**`automation_level`:** WF0–WF8 from the pricing standard §3 (single action · simple rule · multi-step · conditional · cross-module · cross-system · AI-enhanced · agentic · goal-driven).

## Codes used in `tools.csv`

**`agent_access_today`:** what the code allows an agent actor now. "engine: direct" means the command is `Auto` and on the F1 allowlist (`crates/server/tests/h0_safety.rs`); "engine: only through an engine approval" means `Ask`; "never" means `Never`, which `Commands::list_for` hides from agents. **No production engine role exists and the engine's owner is the permissionless system actor (`crates/server/src/engine.rs`), so in practice no engine tool runs today.** The only live agent is the dashboard assistant (`crates/core/src/agent/turn.rs`).

## Agents added here (not in the content plan)

`agent:core.supervisor`, `agent:qa.evaluator`, `agent:sales.outreach-drafter`, `agent:delivery.onboarding`, `agent:delivery.provisioner`, `agent:sales.demo-builder`, `agent:engineering.release`, `agent:engineering.builder`, `agent:product.roadmap`, `agent:automation.rule-builder`, `agent:experience.form-builder`, `agent:manufacturing.production-planner`. The last three give families 02, 14 and 21 a catalog entry. The organisation registry has no `role:ai.*` yet for six of them (`core.supervisor`, `qa.evaluator`, `sales.outreach-drafter`, `automation.rule-builder`, `experience.form-builder`, `manufacturing.production-planner`).
