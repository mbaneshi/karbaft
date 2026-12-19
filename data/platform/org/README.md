# `data/platform/org/`: organisation registries (v0)

**Status:** draft, everything `proposed`. Part of #520 (opportunity program tracking). Planning data only: no code reads these files.
**Spec:** [`docs/architecture/2026-12-18-organization-architecture.md`](../../../docs/architecture/2026-12-18-organization-architecture.md).
**Box:** none (planning data). The model they describe lives in box 3 (customer space) and box 1 (engine); Karbaft's own rows describe karbaft.ir and the control room.

| File | Rows | What it holds | Id prefix |
|---|---|---|---|
| `org-types.csv` | 27 | organisation archetypes; includes all 20 `org:` ids the content plan uses | `org:` |
| `structures.csv` | 10 | structure types (solo, flat, hierarchical … hybrid) | `struct:` (new) |
| `departments.csv` | 32 | departments and functions in APQC-style categories; includes all 25 `dept:` ids the content plan uses | `dept:` |
| `roles.csv` | 202 | 38 human, 148 AI, 12 hybrid and 4 system roles, with department, typical authority, approval limit, supervisor and `agent:` link | `role:` (new) |
| `authority-model.csv` | 18 | authority types and the engine or kernel mechanism that implements each today | `auth:` (new) |
| `karbaft-org.csv` | 14 | Karbaft's own units: human owner, planned agents, tools today, gaps | `unit:` (new) |

## Rules

- Ids follow `data/business/README.md`. `org:`, `dept:` and `agent:` ids match the content plan exactly (`data/business/content-plan/*.csv`, `atlas_refs`). Ids never change once merged; a renamed record gets an alias (see `dept:operations` → `dept:ops`).
- AI roles are `role:ai.<agent suffix>` and link to the `agent:` id that fills them. A role is the seat in the organisation; the agent is the configuration that fills it. Every `agent:` id in the plan and in `data/business/intelligence/agents.csv` has a role row. Six new agent ids for Karbaft's own work are marked as new in `evidence`.
- `typical_authority` lists `auth:` ids. A suffix in brackets narrows the grant, for example `auth:execute-external(approval)`.
- `evidence_status` in `authority-model.csv` uses the shared scale: exists · partial · designed · planned · proposed.
- Write with Python's `csv` module, `QUOTE_ALL`, UTF-8. The generator is kept outside the repo.
