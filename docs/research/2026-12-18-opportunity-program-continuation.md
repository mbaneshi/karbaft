# Continuation record: opportunity, content, commercial and intelligence program

A portable record (no machine paths, no secrets). Update it at the end of every session that works on #520 (program tracking).

**Last updated:** 2026-12-18 · **Branch:** `docs/opportunity-atlas-baseline` · **PR:** #519 (docs: opportunity program, planning only; only `release-agent` merges).

## Decisions in force
- **FD-52:** global-first architecture, research, content and languages; Iran is the initial commercial validation market; FD-42 and FD-43 sequencing unchanged.
- **FD-53:** tiers T0–T8 with Persian labels; not cumulative; standalone and bundles; availability per solution × feature × market; pricing principles; EUR reference currency; no price approved; FD-47 stands.
- **FD-54:** the 1,000-topic baseline accepted, subject to verification; ten pilot packages before scale; continuous market intelligence (planning only); nothing is published without approval.

## GitHub records
| What | Number |
|---|---|
| Program tracking (workstreams W1–W13) | #520 |
| Tiers and commercial pages | #521 |
| Pricing standard, with research sub-issues #525–#532 | #524 |
| Market intelligence epic | #534 |
| Module · organisation · agentic architecture epics | #537 · #538 · #539 |
| Autonomous Karbaft (proposal, awaiting FD-55) | #540 |
| Discussions: atlas and content #522 · tiers #523 · pricing #533 · intelligence #535 · modules #541 · autonomy #542 | — |
| Project #25 | **blocked**: the founder's `gh` token needs the `project` scope (`gh auth refresh -s project`) |

## Files (all in this repo)
- `docs/research/2026-12-18-opportunity-program-baseline.md`: baseline and conflicts
- `docs/business/2026-12-18-product-tiers-proposal.md`, `…-pricing-standard.md`, `…-pricing-decisions.md`, `…-commercial-ontology.md`, `…-market-intelligence-strategy.md`, `…-intelligence-workflow-spec.md`
- `data/business/README.md` (ids, status scales), `data/business/features.csv` (feature-availability registry), `data/business/content-plan/` (1,000 topics plus a validator: `python3 -I tools/content-plan/validate.py data/business/content-plan/*.csv`), `data/business/pricing/`, `data/business/intelligence/`, `data/business/pilots/` (ten packages), `data/business/articles/` (P0 briefs and Persian drafts, unpublished)

## Done in session 1 (2026-12-18)
Baseline; tiers; pricing standard and reconciled decisions; commercial ontology; the 1,000-topic plan (verified); feature registry (243 features); competitor pricing pass 1 (36 competitors); market-intelligence specs; module, organisation and agentic architectures (`docs/architecture/2026-12-18-*`, `data/platform/`); ten pilot packages (`data/business/pilots/`); ten P0 Persian drafts (`data/business/articles/`).

## Open founder questions
`docs/business/2026-12-18-pricing-decisions.md`, "Still open" (P-1, P-2, P-3, P-4, P-8, P-9, P-11, P-13, P-14, P-19). The input of the server price V (`data/business/pricing/assumptions.csv`).

## Next actions (in order)
1. Apply the pilot schema lessons (`data/business/pilots/README.md`): the plan columns `products`, `evidence`, `demo`, `review`, `persona`, `problem`; the validator rule that a claim may not exceed its features; narrower `sol:` ids for the 34 rows; the offer `lane`; `features-markets.csv`.
2. Founder review of the first ten P0 drafts → revise → publish only on the founder's go (karbaft.ir, Persian; `en` and `ar` after #484, blog posts in a second language).
3. Pricing research #525–#531, starting with the server price V and setup hours.
4. Global content expansion backlog (`data/business/intelligence/README.md`).
