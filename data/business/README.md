# `data/business/`: the opportunity atlas (v0)

**Status:** draft, part of #520 (opportunity program tracking), workstream W2. Extends #280 (business knowledge map). Planning data only: the engine does not read these files.
**Scope (founder, 2026-12-18):** global for planning and content. A row in this folder is a **record of opportunity**, never a claim that Karbaft is available there.

## Files

| File | What it holds | Status |
|---|---|---|
| `README.md` | ids, statuses and how records join | v0 |
| `content-plan/README.md` | the 1,000-topic editorial plan: columns and allocation | v0 |
| `content-plan/*.csv` | the topic rows, one file per category | v0 being filled |
| later: `industries.csv`, `countries.csv`, `languages.csv`, `organisations.csv`, `business-models.csv`, `web-types.csv`, `features.csv`, `workflows.csv`, `agents.csv`, `solutions.csv`, `products.csv` | registries | not started |

CSV is used so the files diff well, open in a spreadsheet and need no tooling. UTF-8, comma-separated, quoted where needed, and Persian in Persian script.

## Ids: one namespace per record type

| Prefix | Record | Source of the id | Example |
|---|---|---|---|
| `arch:` | archetype | `docs/roadmap/README.md` | `arch:A2` |
| `fam:` | licence family (38) | `data/licenses/families.json` (PR #278, licence families) | `fam:dental` |
| `pack:` | industry pack | `packs/<id>/` | `pack:dental` |
| `cap:` | capability | `docs/roadmap/matrix.csv` `id` | `cap:booking` |
| `feat:` | feature | `features.csv` (W4) | `feat:booking.reminder-sms` |
| `ind:` | industry beyond the families, for global scope | ISIC Rev.4 class when one fits (#283) | `ind:isic-8620` |
| `geo:` | country or territory | ISO 3166-1 alpha-2, lower case; subdivisions ISO 3166-2 | `geo:ir`, `geo:ir-07`, `geo:ae` |
| `lang:` | language or locale | BCP 47 | `lang:fa`, `lang:fa-AF`, `lang:ar-AE` |
| `org:` | organisation type | this folder | `org:multi-branch` |
| `dept:` | department or function | this folder (APQC-style) | `dept:sales` |
| `bm:` | business model | this folder | `bm:appointment` |
| `web:` | website or app type | this folder | `web:booking-portal` |
| `wf:` | workflow | this folder | `wf:lead-to-customer` |
| `agent:` | AI agent role | this folder | `agent:sales.followup` |
| `sol:` | commercial solution | `solutions.csv` | `sol:dental-clinic` |
| `prod:` | commercial product | `products.csv` (#521, product tiers and pricing) | `prod:module.crm` |
| `tier:` | maturity tier | tiers proposal (PR #519) | `tier:T3` |
| `art:` | canonical article | `content-plan/*.csv` | `art:0001` |

Ids never change once merged. A renamed record keeps its id and gains an alias.

## Two status scales that are never mixed

**Opportunity** (market, industry, country, language): `catalogued` (in the list) → `researched` (sources checked) → `targeted` (content planned) → `available` (Karbaft can actually serve it: providers, payments, language and law are in place).

**Feature maturity** (capability, feature, agent, workflow): `proposed` → `designed` (approved spec) → `planned` (issue with an acceptance line) → `in-development` → `built` (merged, with tests) → `tested` (on a demo or staging site) → `production-proven` (a real customer uses it). Side states: `experimental`, `deprecated`, `unavailable`, `excluded` (for example clinical records).

**Claim status** on pages and articles is derived from feature maturity: `available` (built or better), `coming` (designed, planned or in development, with the issue linked) or `vision` (proposed only, or not even that). FD-47 applies: nothing `coming` or `vision` is ever sold.

## How records join

```
industry ─┬─ archetype ── capabilities ── features ── evidence (PR, test, live site)
          ├─ licence family ── pack ── demo
          └─ solution ── tiers ── products ── price proposals (FD-37 approval)
article ── solution(s) (many-to-many) ── landing page ── demo / pricing / features
country ── languages ── currency, tax, payments, providers ── availability
```

A solution is the commercial unit. Many articles point to one solution, and one solution has one page per sub-topic (overview, features, pricing, demo, agents, workflows, compare). No solution page is duplicated for each article.
