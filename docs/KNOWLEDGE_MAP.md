# Knowledge map: work that exists but is easy to miss

For whoever is about to design or build something: look here first. It points at work that is on another branch, in a closed
or waiting pull request, or in `dev` but switched off. It is not a plan and approves nothing. What is current:
[`architecture/README.md`](architecture/README.md). What is being worked on: `NOW.md` on the branch `supervisor`.

Checked on 2026-12-27 against `dev` `fab0ce819`. **State** is one of: in dev · in dev, off · proposed · experiment ·
closed, kept. Kept by the [Repository Steward](operations/REPOSITORY_STEWARD_MANDATE.md).

## Not in dev

| Subject | Where | State | What is useful, and its limits |
|---|---|---|---|
| Opportunity atlas: feature and gap registers, product tiers T0 to T8, module and agent registers, pricing standard, 1,000-topic content plan | [#519 (planning programme)](https://github.com/mbaneshi/karbaft/pull/519), branch `docs/opportunity-atlas-baseline`, commit `84ec07a1e` | closed, kept | 131 files, only on that branch. A picture of 2026-12-18: counts are old and prices are hypotheses. What the founder decided from it is in the ledger: the tier ids T0 to T8 (FD-53, no price approved) and the content plan as a first baseline (FD-54), whose files are only on this branch. Never merge it whole. [#539](https://github.com/mbaneshi/karbaft/issues/539) (agentic architecture) and [#540](https://github.com/mbaneshi/karbaft/issues/540) (solution factory) cite files that exist only there. Its fate is question 2 of [#630](https://github.com/mbaneshi/karbaft/issues/630) |
| Record types defined at run time | branch `exp/e1-boundary`, commit `d98f2faa5`, `crates/modules/exprt` | experiment | A working trial of 2026-12-11: types, rules, permissions per field, metrics and command chains as checked data. Its tests also record what fails: reads are not filtered per row; old records are not checked again when a type changes; a chain of commands is not undone when a later step fails; the agent sees one generic tool, not the type's fields |
| The decision that trial informs | [#809](https://github.com/mbaneshi/karbaft/issues/809) (record types at run time); draft record `docs/adr/0809-*` inside [#816](https://github.com/mbaneshi/karbaft/pull/816); [ADR 0010](adr/0010-custom-fields.md) | proposed | The draft record does not mention the trial. Read both before building |
| The cell: one digital home for each person, business or body | [#816](https://github.com/mbaneshi/karbaft/pull/816) (one design from four), with [#813](https://github.com/mbaneshi/karbaft/pull/813), [#814](https://github.com/mbaneshi/karbaft/pull/814), [#815](https://github.com/mbaneshi/karbaft/pull/815) and closed [#811](https://github.com/mbaneshi/karbaft/pull/811); issues [#807](https://github.com/mbaneshi/karbaft/issues/807) to [#810](https://github.com/mbaneshi/karbaft/issues/810) | proposed | #816 says it brings the others together and waits for the founder. #814 and #815 carry a commit saying the founder accepted their defaults on 2026-12-22; no numbered founder decision records that. Built since from this line: site export ([#823](https://github.com/mbaneshi/karbaft/pull/823)), contract crate ([#820](https://github.com/mbaneshi/karbaft/pull/820)) |
| Interface as data: how far it reaches | [#830](https://github.com/mbaneshi/karbaft/pull/830) and [#844](https://github.com/mbaneshi/karbaft/pull/844) (landing sketches rebuilt as data) | proposed, record | Measured on v0.18.21: 12 of 61 sections could be expressed. The list of what was missing is the useful part; the number is out of date and nobody has measured again |
| Interface pieces waiting in conflict | [#1013](https://github.com/mbaneshi/karbaft/pull/1013) badge, [#950](https://github.com/mbaneshi/karbaft/pull/950) connector, [#1008](https://github.com/mbaneshi/karbaft/pull/1008) blended letters and swatches, [#1007](https://github.com/mbaneshi/karbaft/pull/1007) shadow and hover | proposed | Real code, to be decided after the refactoring. Issue [#670](https://github.com/mbaneshi/karbaft/issues/670) is their programme |
| Standing grants for agents, goals, memory, skills as data | plans in [#789](https://github.com/mbaneshi/karbaft/pull/789), [#786](https://github.com/mbaneshi/karbaft/pull/786), [#785](https://github.com/mbaneshi/karbaft/pull/785), [#842](https://github.com/mbaneshi/karbaft/pull/842) (automation) | proposed | Plans only |

## In dev, easy to overlook

| Subject | Where | What to know |
|---|---|---|
| Page layout as data (page builder) | `crates/core/src/settings/layout.rs`, `crates/core/src/theme/`; [#651](https://github.com/mbaneshi/karbaft/issues/651) (page model), spec for uneven grids [#898](https://github.com/mbaneshi/karbaft/pull/898) | in dev, off by default |
| What a site may use (feature gate) | `crates/core/src/entitlement.rs`, from [#946](https://github.com/mbaneshi/karbaft/pull/946) and [#1369](https://github.com/mbaneshi/karbaft/pull/1369) | built, although the open design [#829](https://github.com/mbaneshi/karbaft/pull/829) still says nothing is built |
| What a site can do, readable by programs | `crates/core/src/capability/`, `crates/contract` (`karb contract export`), [`SYSTEM_MAP.md`](architecture/SYSTEM_MAP.md) (generated, checked by a test) | ask these before writing an inventory by hand |
| Demo sites and provisioning | `packs/`, `showcases/`, host agent (`crates/agent`); [#935](https://github.com/mbaneshi/karbaft/pull/935), [#1187](https://github.com/mbaneshi/karbaft/pull/1187), [#1387](https://github.com/mbaneshi/karbaft/pull/1387) | works through packs and the host agent; there is no second system to build |
| Durable agent runs, approvals, budgets | `crates/engine`, [ADR 0025](adr/0025-engine-approvals-approver-executes.md) | built; the chat assistant can run on it behind a switch that is off ([#834](https://github.com/mbaneshi/karbaft/issues/834)) |

## Investigations: how far they got

| Subject | Where | Reach |
|---|---|---|
| Foundation audit | [#557](https://github.com/mbaneshi/karbaft/issues/557); findings [#596](https://github.com/mbaneshi/karbaft/issues/596) to [#616](https://github.com/mbaneshi/karbaft/issues/616) | only batch A was authorised and done; B to D never started |
| Coverage and backlog audit | [#595](https://github.com/mbaneshi/karbaft/issues/595) | a brief, not carried out as written; the steward's register [#1393](https://github.com/mbaneshi/karbaft/issues/1393) covers part of it |
| Research briefs on plugins, capabilities, entities, business as code, self-extension | [#590](https://github.com/mbaneshi/karbaft/issues/590) to [#594](https://github.com/mbaneshi/karbaft/issues/594) | briefs, not carried out |
| The founder's notes of 2026-12-14, item by item | [#328](https://github.com/mbaneshi/karbaft/issues/328) | a map of that day; the states in it are old |
| Open pull requests and issues, classified | branch `steward`: `prs.tsv`, `issues-reviewed.tsv` | baseline 2026-12-26 |
