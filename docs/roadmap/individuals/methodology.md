# Methodology (روش‌شناسی)

This matrix extends the method in [`../README.md`](../README.md) (the **Business Needs Matrix**) to individuals. It reuses what works and changes what does not fit.

## What is reused

| Business matrix | Individual matrix |
|---|---|
| Archetypes by *how they operate* (A1–A7) | Canonical segments by *recurring need pattern* (IND-01…25), plus reusable attributes (ATT-*) |
| `matrix.csv`: capability × archetype, 0/1/2, `reach` | `segment-needs.csv`: need × segment, 0–4 + `?`; `reach` per capability computed |
| "Every cell is a hypothesis; `evidence` records what backs it" | Every need has a `confidence` grade A–D and a `sources` cell; every score is a hypothesis |
| `integrations.csv`: `official_api` yes/own/unverified; "nothing is designed on an unverified row" | `data/integrations.csv` uses the same vocabulary and rule |
| `priority = (reach × value × unlock × own_use) / effort_weeks`, rank with it, don't decide with it | Adapted (below); same rule: ±1 flips rank → treat as a tie |
| Waves done only when a real business is live | Waves done only when real individuals *repeatedly* benefit |
| Interviews during the previous wave | [validation-plan.md](validation-plan.md) |

## What differs, and why

1. **People hold overlapping, changing identities.** A business is one archetype; a person is a student *and* a parent *and* a freelancer, and next year something else. So: one **primary** segment + **overlay** segments + **attributes**; none of these is a separate account (see [personalization.md](personalization.md)).
2. **Needs are scored, not capabilities.** The business matrix scores capabilities per archetype. For individuals the unit that is stable across products is the **human need** (job to be done). Capabilities are *derived* from needs, so a feature never enters without a need that justifies it.
3. **A five-point scale.** 0 none · 1 occasional · 2 regular · 3 highly important · 4 essential, plus **?** for unknown (never averaged as 0).
4. **Trust and safety are first-class columns.** Privacy sensitivity and safety risk are scored per need because a wrong answer about health or law has a different cost than a wrong catering order.
5. **Evidence is often thin.** Grades: **A** a named source with a number; **B** credible qualitative report; **C** reasoned inference from related evidence; **D** pure hypothesis. The matrix reports its own confidence mix (see [needs-catalog.md](needs-catalog.md)).

## Pipeline

```mermaid
flowchart TD
  R[Research A-E: demographics, competitors+tech, integrations, legal+trust, needs evidence] --> T[Taxonomy: segments, attributes, domains]
  K[Code audit of Karbaft dev] --> C[Capabilities registry with real status]
  T --> N[Needs catalog: 171 rows]
  R --> N
  N --> S[Need x segment scores]
  N --> NC[Need -> capability map]
  C --> NC
  S --> P[Prioritization + sensitivity]
  NC --> P
  NC --> W[Capability coverage and waves]
```

## Identifiers

| Prefix | Meaning | File |
|---|---|---|
| IND-xx | canonical segment | data/segments.csv |
| ATT-xx | reusable attribute | data/attributes.csv |
| DOM-xx | life domain | data/domains.csv |
| NEED-xxx | individual need | data/needs.csv |
| CAP-xxx | reusable capability | data/capabilities.csv |
| PACK-xx | specialized feature pack | data/feature-packs.csv |
| PERS-xx, FLOW-xx, ONB-xxx, INT-xx, DATA-xx, VAL-xx | persona, workflow, onboarding question, integration, data category, validation item | their own CSVs |

IDs are stable: never reused, never renumbered. Retire by setting a `status` or listing in `need-duplicates.csv`. `tools/validate.py` fails on any dangling reference.

## Scoring and weights

- **Need weight** = sum of known scores over the 23 direct segments (IND-24 accessibility and IND-25 child are cross-cutting/guarded and excluded). Total weight is a *relative* measure, not a market size.
- **Capability reach** = share of total need weight in needs that list the capability.
- **Capability priority index** = `reach% × mean pain / effort` with effort S=1, M=2, L=4, XL=8 (relative units, *not* weeks — the business formula's `unlock` and `own_use` terms have no meaningful values for individuals yet and are omitted; `own_use` would be 2 for needs the founder himself has).
- **Segment score** = weighted sum of 11 dimensions. Data-driven: breadth of high needs (score ≥3), frequency × pain, retention, capability reuse (share of its high needs' capabilities in the top-24 greedy set), evidence mix, risk (negative), gap to Karbaft today (negative). **Manual hypotheses (1–5)**: population, AI propensity, reachability, willingness to pay — these four dominate the result and are the weakest inputs.
- **Sensitivity**: 3,000 random weight vectors (each weight × U(0.5, 1.5), renormalised) and a drop-one-dimension test. Results are reported as rank frequencies, not point estimates. See [prioritization.md](prioritization.md).

## Known limitations (read before quoting any number)

1. Capability lists per need and all scores were assigned by structured judgement from the research files and segment definitions (four drafting agents + review), not measured. The coverage result is therefore partly **circular**: it shows the dependency structure we assumed.
2. **Duplicates:** 171 rows contain 17 clusters of overlapping needs ([`data/need-duplicates.csv`](data/need-duplicates.csv)); firm merges reduce the *distinct* count to about **157**. Rows are kept so evidence is not lost; weights double-count merged needs, which slightly inflates the reach of memory, register and tax capabilities.
3. Confidence mix is weak: most rows are C or D. Do not read the ranking as demand.
4. Market facts are secondary reports relayed by Persian outlets; primary sources (SCI tables, Sanjesh, ISPA PDFs) were not parsed. Conflicting figures are shown as ranges ([research/](research/)).
5. Persian prompts are plausible reconstructions, not collected user language.
6. **Score inflation.** 66 of 171 needs score 3–4 for at least 12 of the 23 direct segments (and 110 for at least 6): the drafting scores are *generous*, so "needs shared by most segments" partly reflects that generosity and weakly discriminates segments. The segment ranking therefore leans on the manual hypotheses and on the (smaller) differences in breadth, retention and risk. Validate with real respondents before relying on it.
7. NEED ids quoted in drafting-agent chat reports did not always match the files (an off-by-some error found and corrected); always trust the CSVs.

## Regeneration

Derived files (`prioritization-*.csv`, `needs-catalog.md`, `individual-needs-matrix.md`, `capability-coverage-matrix.md`, `pack-*.csv`) are generated by `tools/` from the registry CSVs; do not edit them by hand. `tools/validate.py` checks uniqueness, foreign keys, score completeness (25 scores per need) and that every ID mentioned in any `.md` exists. **Maintenance:** when evidence arrives, change `confidence`/`sources`/scores in the CSV, bump `data/VERSION`, re-run the tools, and record the change in the validation log (see [validation-plan.md](validation-plan.md)).

## Open questions

- Do we want a second independent reviewer to re-derive the need→capability lists, to test the circularity?
- Should population and willingness-to-pay stay manual 1–5 hypotheses, or wait for survey data before ranking segments at all?

## Sources

[../README.md](../README.md), [../matrix.csv](../matrix.csv), [../integrations.csv](../integrations.csv); research in [research/](research/).
