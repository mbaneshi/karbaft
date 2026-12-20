# Capability coverage matrix (ماتریس پوشش قابلیت‌ها)

Which reusable capabilities serve which individuals. Cell = mean score (0-4) of the needs that list the capability, for that segment. Data: [`data/need-capabilities.csv`](data/need-capabilities.csv) × [`data/segment-needs.csv`](data/segment-needs.csv). Illustrative sample in the original brief (10 capabilities × 5 roles) is replaced here by the computed matrix over 62 capabilities and 23 direct segments.

## Top 30 capabilities by weighted reach

Weighted reach = share of total need-weight (sum of known scores over the 23 direct segments; total 8108) belonging to needs that list the capability.

| Capability | Name | Kind | Karbaft today | Needs | Reach % |
|---|---|---|---|---|---|
| CAP-026 | Tasks and reminders | det | partial | 83 | 44.6 |
| CAP-001 | Conversational AI | ai | partial | 64 | 40.6 |
| CAP-059 | Safety layer: red flags, crisis, referral | hybrid | proposed | 68 | 38.3 |
| CAP-052 | Notifications and channels | det | partial | 39 | 22.8 |
| CAP-010 | Summarisation | ai | partial | 33 | 21.0 |
| CAP-016 | Document understanding | ai | absent | 35 | 19.1 |
| CAP-009 | Writing and rewriting | ai | partial | 32 | 17.5 |
| CAP-023 | Personal memory (inspectable, editable) | hybrid | proposed | 26 | 16.3 |
| CAP-006 | Web search and research | hybrid | absent | 28 | 16.2 |
| CAP-007 | Reasoning and problem solving | ai | partial | 25 | 14.4 |
| CAP-049 | Redaction before model | det | implemented | 22 | 14.0 |
| CAP-018 | Spreadsheet analysis | hybrid | absent | 26 | 13.2 |
| CAP-027 | Calendar (Jalali) | det | partial | 20 | 11.8 |
| CAP-051 | Offline and low-bandwidth operation | det | absent | 15 | 10.3 |
| CAP-017 | Persian OCR and handwriting | ai | absent | 16 | 10.3 |
| CAP-036 | Recurring tasks | det | partial | 17 | 10.2 |
| CAP-025 | Notes | det | absent | 19 | 10.1 |
| CAP-031 | Personal knowledge base (search) | hybrid | partial | 15 | 9.7 |
| CAP-004 | Persian/English/mixed language handling | hybrid | partial | 13 | 9.4 |
| CAP-032 | Personal file storage | det | implemented | 17 | 9.3 |
| CAP-021 | File generation | det | absent | 23 | 9.3 |
| CAP-047 | Permission management | det | proposed | 16 | 9.3 |
| CAP-044 | Privacy and memory management | det | proposed | 14 | 9.2 |
| CAP-014 | Image understanding | ai | absent | 16 | 8.8 |
| CAP-054 | Verified and dated playbook knowledge base | hybrid | proposed | 12 | 8.6 |
| CAP-028 | Goals and habits | hybrid | proposed | 13 | 7.4 |
| CAP-029 | Projects | hybrid | proposed | 11 | 7.2 |
| CAP-038 | Activity history and audit | det | implemented | 8 | 5.6 |
| CAP-053 | Obligation and deadline ledger | det | proposed | 9 | 5.3 |
| CAP-060 | Iranian reference datasets | det | proposed | 9 | 5.3 |

## Capability × segment (mean score of served needs)

| Cap | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CAP-026 Tasks and reminders | 0.9 | 0.9 | 1.9 | 1.7 | 1.5 | 1.6 | 2.2 | 2.5 | 2.1 | 2.2 | 2.4 | 2.2 | 1.8 | 2.0 | 1.6 | 2.6 | 2.5 | 2.3 | 1.9 | 2.2 | 1.6 | 1.9 | 1.3 |
| CAP-001 Conversational AI | 1.2 | 1.2 | 2.3 | 2.1 | 1.9 | 2.1 | 2.5 | 2.6 | 2.5 | 2.4 | 2.6 | 2.5 | 2.1 | 2.0 | 1.7 | 2.9 | 2.8 | 2.7 | 2.3 | 2.5 | 2.0 | 2.5 | 2.0 |
| CAP-059 Safety layer: red flags, cri | 0.9 | 1.0 | 1.8 | 1.7 | 1.7 | 1.9 | 2.3 | 2.5 | 2.2 | 2.3 | 2.5 | 2.2 | 1.6 | 1.9 | 1.6 | 2.6 | 2.6 | 2.4 | 2.3 | 2.4 | 2.0 | 1.9 | 1.4 |
| CAP-052 Notifications and channels | 1.2 | 1.3 | 2.1 | 1.7 | 1.7 | 1.8 | 2.4 | 2.7 | 1.9 | 2.0 | 2.4 | 2.5 | 1.9 | 2.1 | 1.8 | 2.8 | 2.8 | 2.1 | 2.3 | 2.5 | 1.8 | 1.9 | 1.8 |
| CAP-010 Summarisation | 1.0 | 1.0 | 2.3 | 2.3 | 1.9 | 2.2 | 2.8 | 2.9 | 2.5 | 2.7 | 2.8 | 2.7 | 2.2 | 2.2 | 1.7 | 2.7 | 2.7 | 2.5 | 2.3 | 2.4 | 2.2 | 1.9 | 1.5 |
| CAP-016 Document understanding | 0.7 | 0.7 | 2.0 | 2.2 | 2.0 | 1.9 | 2.4 | 2.7 | 2.4 | 2.8 | 2.5 | 2.2 | 1.9 | 1.7 | 1.3 | 2.3 | 2.1 | 2.3 | 1.9 | 1.9 | 1.8 | 1.5 | 0.8 |
| CAP-009 Writing and rewriting | 0.9 | 0.8 | 2.2 | 2.1 | 2.0 | 2.0 | 2.2 | 2.5 | 2.2 | 2.3 | 2.4 | 2.4 | 2.2 | 1.8 | 1.4 | 2.3 | 2.2 | 2.2 | 1.5 | 1.8 | 1.3 | 2.1 | 1.5 |
| CAP-023 Personal memory (inspectable | 1.4 | 1.7 | 2.5 | 2.3 | 2.5 | 2.6 | 2.4 | 2.5 | 2.8 | 2.4 | 2.8 | 2.5 | 2.2 | 1.5 | 1.2 | 2.5 | 2.2 | 2.2 | 2.0 | 2.1 | 1.8 | 2.7 | 2.2 |
| CAP-006 Web search and research | 0.9 | 1.0 | 2.2 | 2.0 | 2.0 | 2.4 | 2.4 | 2.4 | 2.4 | 2.1 | 2.6 | 2.5 | 1.8 | 1.9 | 1.4 | 2.6 | 2.3 | 2.4 | 1.7 | 2.0 | 2.0 | 2.2 | 1.5 |
| CAP-007 Reasoning and problem solvin | 1.2 | 1.4 | 2.6 | 2.2 | 1.9 | 2.4 | 2.3 | 2.4 | 2.5 | 2.1 | 2.6 | 2.4 | 1.9 | 1.7 | 1.3 | 2.3 | 2.0 | 2.0 | 1.7 | 1.7 | 2.1 | 2.3 | 1.8 |
| CAP-049 Redaction before model | 0.8 | 0.8 | 2.1 | 2.0 | 1.9 | 2.0 | 2.8 | 3.0 | 2.6 | 2.9 | 2.8 | 2.5 | 2.0 | 2.2 | 1.9 | 3.2 | 3.0 | 2.8 | 2.8 | 2.6 | 2.2 | 1.8 | 1.2 |
| CAP-018 Spreadsheet analysis | 0.5 | 0.5 | 1.6 | 1.2 | 1.0 | 1.3 | 2.2 | 3.0 | 2.3 | 2.4 | 2.9 | 2.7 | 1.3 | 2.0 | 1.4 | 2.5 | 2.0 | 2.3 | 1.5 | 1.7 | 2.3 | 1.7 | 0.8 |
| CAP-027 Calendar (Jalali) | 1.7 | 1.8 | 2.0 | 1.8 | 1.6 | 1.6 | 2.2 | 2.5 | 1.9 | 2.2 | 2.4 | 2.2 | 2.2 | 1.9 | 1.6 | 3.0 | 2.9 | 2.4 | 2.1 | 2.3 | 1.5 | 2.0 | 1.9 |
| CAP-051 Offline and low-bandwidth op | 1.7 | 1.7 | 2.6 | 2.3 | 2.3 | 2.0 | 2.7 | 2.6 | 2.3 | 2.7 | 2.5 | 2.4 | 2.3 | 2.6 | 2.3 | 3.1 | 3.1 | 2.3 | 2.9 | 2.9 | 2.1 | 2.1 | 2.2 |
| CAP-017 Persian OCR and handwriting | 0.6 | 0.6 | 2.1 | 2.1 | 1.9 | 2.0 | 2.7 | 3.1 | 2.7 | 2.8 | 3.0 | 2.7 | 1.9 | 2.2 | 1.8 | 3.4 | 3.1 | 3.1 | 2.7 | 2.4 | 2.1 | 1.9 | 0.9 |
| CAP-036 Recurring tasks | 1.0 | 1.4 | 2.1 | 1.7 | 1.6 | 1.9 | 2.5 | 2.8 | 2.2 | 2.2 | 2.6 | 2.6 | 1.8 | 2.1 | 1.5 | 2.9 | 2.6 | 2.5 | 2.1 | 2.4 | 2.2 | 2.4 | 1.3 |
| CAP-025 Notes | 1.0 | 1.2 | 1.9 | 1.7 | 1.4 | 1.4 | 2.0 | 2.3 | 2.0 | 1.8 | 2.2 | 2.1 | 1.8 | 1.9 | 1.7 | 2.8 | 2.5 | 2.1 | 2.0 | 2.2 | 1.5 | 2.3 | 1.3 |
| CAP-031 Personal knowledge base (sea | 1.9 | 2.2 | 2.7 | 2.9 | 2.5 | 2.3 | 2.3 | 2.2 | 2.5 | 2.5 | 2.3 | 2.3 | 2.7 | 1.5 | 1.3 | 2.4 | 2.5 | 2.3 | 2.2 | 2.1 | 1.9 | 2.4 | 2.3 |
| CAP-004 Persian/English/mixed langua | 2.1 | 1.9 | 2.8 | 2.6 | 2.5 | 2.4 | 2.9 | 3.0 | 2.3 | 2.8 | 2.8 | 2.7 | 2.6 | 2.6 | 2.2 | 3.0 | 2.6 | 2.6 | 2.5 | 2.8 | 2.4 | 2.5 | 2.3 |
| CAP-032 Personal file storage | 0.8 | 0.7 | 1.9 | 1.9 | 1.9 | 1.6 | 2.2 | 2.6 | 2.4 | 2.6 | 2.8 | 2.6 | 1.8 | 1.9 | 1.4 | 2.5 | 2.4 | 2.2 | 1.9 | 1.9 | 1.4 | 1.9 | 1.1 |
| CAP-021 File generation | 0.3 | 0.2 | 1.7 | 2.0 | 1.7 | 1.7 | 1.8 | 2.4 | 2.3 | 2.3 | 2.7 | 2.0 | 1.7 | 1.4 | 0.9 | 1.1 | 1.0 | 1.2 | 0.8 | 0.9 | 1.0 | 1.1 | 0.5 |
| CAP-047 Permission management | 1.1 | 0.9 | 1.9 | 1.8 | 1.8 | 1.5 | 2.3 | 2.7 | 2.8 | 2.4 | 2.6 | 2.6 | 1.9 | 1.8 | 1.5 | 2.7 | 2.8 | 2.1 | 2.5 | 2.2 | 1.8 | 2.3 | 1.6 |
| CAP-044 Privacy and memory managemen | 1.8 | 2.0 | 2.3 | 2.3 | 2.4 | 2.1 | 2.3 | 2.5 | 2.6 | 2.4 | 2.4 | 2.3 | 2.3 | 1.4 | 1.4 | 2.8 | 3.1 | 2.2 | 3.1 | 2.5 | 2.3 | 2.4 | 2.4 |
| CAP-014 Image understanding | 1.1 | 1.0 | 1.9 | 1.3 | 1.4 | 1.4 | 2.1 | 2.5 | 1.9 | 1.9 | 2.3 | 2.4 | 1.6 | 2.1 | 1.8 | 3.0 | 2.9 | 2.4 | 2.1 | 2.2 | 1.4 | 2.2 | 1.6 |

## Does a small set of capabilities satisfy 80% of needs?

Greedy selection (each step adds the capability with the largest gain in *partial coverage* = share of a need's capabilities present, weighted by need weight):

| # caps | Last added | Partial coverage % | Full coverage % (all of a need's caps present) |
|---|---|---|---|
| 1 | CAP-026 Tasks and reminders | 9 | 0 |
| 3 | CAP-059 Safety layer: red flags, crisis, r | 23 | 0 |
| 5 | CAP-010 Summarisation | 32 | 0 |
| 8 | CAP-023 Personal memory (inspectable, edit | 43 | 1 |
| 10 | CAP-007 Reasoning and problem solving | 49 | 4 |
| 12 | CAP-049 Redaction before model | 54 | 6 |
| 15 | CAP-021 File generation | 61 | 12 |
| 18 | CAP-031 Personal knowledge base (search) | 67 | 16 |
| 20 | CAP-036 Recurring tasks | 71 | 19 |
| 22 | CAP-017 Persian OCR and handwriting | 74 | 25 |
| 24 | CAP-032 Personal file storage | 78 | 30 |
| 26 | CAP-029 Projects | 81 | 38 |
| 28 | CAP-038 Activity history and audit | 83 | 45 |
| 30 | CAP-008 Translation | 85 | 48 |

**Reading:** 62 capabilities are referenced in total. The first 26 capabilities in greedy order reach ≈80% *partial* coverage, but *full* coverage of a need (every capability it lists) is slower: 26 capabilities give only ≈38% and 30 give ≈48%. So the hypothesis 'a small set of shared capabilities satisfies most everyday needs' is **supported in the partial sense and not yet in the strict sense**: shared capabilities are necessary but many needs also depend on a tail of specialised ones (documents, OCR, domain data, integrations).

**Assumptions and caveats:** (1) capability lists per need were assigned by structured judgement, so the result is partly circular; (2) scores are hypotheses; (3) need weight treats all needs as equally 'real' regardless of confidence (A–D); (4) integrations without official APIs are not modelled as capabilities; (5) cost and quality are not in this metric. Treat it as a map of dependency structure, not a measurement of demand.

## What this says about Karbaft

Weighted capability reach by Karbaft status (code audit, dev @94df145d): partial 45%, proposed 25%, absent 25%, implemented 6%.

- The three most-reached capabilities are **tasks/reminders (CAP-026), conversation (CAP-001) and a safety layer (CAP-059)**: two of the three are not LLM features.
- Deterministic capabilities carry ≈42% of weighted reach, hybrid ≈28%, AI-only ≈30% — consistent with the principle 'do not spend AI tokens on work ordinary software can do' from #380 (personal-assistant proposal, on hold).

## Open questions

- Should the per-need capability lists be re-derived independently by a second reviewer to test the circularity?
- Which absent capabilities (CAP-016 documents, CAP-017 OCR, CAP-011 voice) are worth a measured Persian-quality spike before any commitment?

## Sources

[methodology.md](methodology.md); code audit in capabilities.csv `karbaft_evidence`.