# Individual Needs Matrix for Iran (ماتریس نیازهای افراد)

> **Status: research draft v0.1.0 (2026-12-20). Every score, segment size and priority is a hypothesis.** Nothing here decides scope, brand, architecture or roadmap; nothing starts an initiative that is on hold (#344 personal-assistant idea, #380 proposal and #381 vision, on hold until the founder settles UI, AI and rebranding). Not committed, not pushed, no issues created.

A systematic, evidence-graded map from **individuals in Iran → roles and situations → needs → workflows → reusable capabilities → Karbaft components and external integrations**, built to test one hypothesis before engineering resources are committed: *can a small set of shared capabilities, plus onboarding and personalization, satisfy most everyday individual needs?* It extends the method of the business matrix in [`../README.md`](../README.md).

**Answer so far (conditional, see [capability-coverage-matrix.md](capability-coverage-matrix.md)):** partly. About 26 of 62 referenced capabilities reach ≈80% of weighted need mass in the *partial* sense, but covering a need *completely* is slower (≈38% at 26 capabilities, ≈48% at 30). The top shared capabilities are **reminders/tasks, conversation and a safety layer**, and two of those three are not LLM features. The result is a map of assumed dependencies, not a measurement of demand.

## Start here

| If you want… | Read |
|---|---|
| The one-page conclusions | [executive-summary.md](executive-summary.md) |
| How this was built and its limits | [methodology.md](methodology.md) |
| What we know about Iranian individuals | [iran-market-research.md](iran-market-research.md) → [research/](research/) |
| Who the individuals are | [individual-taxonomy.md](individual-taxonomy.md), [segment-profiles.md](segment-profiles.md), [personas.md](personas.md) |
| What they need | [life-domains.md](life-domains.md), [needs-catalog.md](needs-catalog.md), [individual-needs-matrix.md](individual-needs-matrix.md) |
| What to build, in what order | [common-capabilities.md](common-capabilities.md), [specialized-feature-packs.md](specialized-feature-packs.md), [capability-coverage-matrix.md](capability-coverage-matrix.md), [prioritization.md](prioritization.md), [development-waves.md](development-waves.md) |
| Onboarding and personalization | [onboarding.md](onboarding.md), [onboarding-question-bank.md](onboarding-question-bank.md), [personalization.md](personalization.md), [progressive-disclosure.md](progressive-disclosure.md) |
| Journeys | [user-journeys.md](user-journeys.md) |
| Iran-specific integrations and trust | [iran-integrations.md](iran-integrations.md), [privacy-and-safety.md](privacy-and-safety.md) |
| Business ↔ personal | [business-personal-bridge.md](business-personal-bridge.md) |
| Money | [monetization.md](monetization.md) |
| How to test it | [validation-plan.md](validation-plan.md) |
| What is undecided | [open-decisions.md](open-decisions.md), [related-issues.md](related-issues.md) |
| Evidence | [sources.md](sources.md) |

## Data (`data/`, normalized, stable IDs)

| File | Rows | Content |
|---|---|---|
| segments.csv | 25 | canonical segments IND-01…25 (23 direct, 2 cross-cutting/guarded) |
| attributes.csv | 45 | reusable modifiers ATT-* (life stage, digital capability, accessibility, connectivity, device, income, region, goals) |
| domains.csv | 32 | life domains DOM-01…32 (30 from the brief + 2 discovered) |
| needs.csv | 171 | needs NEED-001… with 27 fields incl. job to be done, Iranian context, AI/software/automation opportunity, privacy, safety, WTP, confidence, sources |
| segment-needs.csv | 4,275 | need × segment score 0–4 or `?` (171 × 25) |
| need-prompts.csv | 513 | example Persian requests (reconstructions, not collected language) |
| capabilities.csv | 63 | CAP-001…063 with **real Karbaft status from a code audit** |
| need-capabilities.csv, pack-needs.csv, pack-capabilities.csv | 644 / – / – | relationships |
| feature-packs.csv | 36 | PACK-01…36 |
| need-duplicates.csv | 17 | clusters of overlapping needs (14 firm merges → ≈157 distinct needs) |
| prioritization-segments.csv, prioritization-capabilities.csv | 23 / 62 | computed rankings and inputs |
| onboarding-questions.csv | 50 | ONB-001…050 |
| personas.csv | 33 | PERS-01… (fictional) |
| workflows.csv | 24 | FLOW-01…24 |
| integrations.csv | 74 | INT-01…74 (same vocabulary as the business registry) |
| data-categories.csv | 17 | DATA-01…17 |
| validation-plan.csv | 30 | VAL-01…30 |

## Tools (`tools/`)

```
python3 tools/analyze_coverage.py && python3 tools/analyze_priorities.py   # recompute rankings
python3 tools/build_matrix_docs.py && python3 tools/build_capability_docs.py && python3 tools/build_priority_docs.py   # regenerate derived docs
python3 tools/validate.py   # ids, foreign keys, 25 scores per need, every ID mentioned in any doc exists, relative links
```

Derived files are generated; edit the CSVs (or the prose generators' source) and re-run. `segment-profiles.md` is generated from the CSVs by scripts that were kept outside the repo; treat it as a snapshot of this version.

## Maintenance

When evidence arrives (interviews, surveys, usage): change `confidence`, `sources` and scores in the CSVs → bump [`data/VERSION`](data/VERSION) → re-run tools → log the change in [validation-plan.md](validation-plan.md). Never reuse or renumber an ID.

## Open questions

- Does the founder approve running interviews while #344/#380/#381 are on hold? (First open question of [validation-plan.md](validation-plan.md).)
- Where should `segment-profiles.md`'s generator live so it can be re-run from the repo?

## Sources

[sources.md](sources.md).
