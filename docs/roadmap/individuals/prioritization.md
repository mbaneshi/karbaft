# Prioritization (اولویت‌بندی)

Two rankings, both **transparent and fragile by design**: segments (who first) and capabilities (what first). Neither decides anything: per the business roadmap's own rule, *rank with it, don't decide with it*; if a rank flips when one input moves by ±1, treat it as a tie.

## 1. Segment ranking

**Inputs.** Data-driven from the catalog: breadth of highly important needs (score ≥3), frequency × pain, retention potential, reuse of shared capabilities, evidence mix (A–D), risk (privacy/safety, negative), gap to what Karbaft has today (negative). **Manual 1–5 hypotheses** (no data exists): population, AI-use propensity, reachability (acquisition difficulty), willingness to pay — informed by research A (e.g. ISPA: AI use 54.2% age 15–29, 16.1% age 50+; graduates >50%, below diploma 11.3%; provincial centres 43.7% vs villages 12.4% [SECONDARY]) but not derived from it.

**Base weights:** willingness-to-pay .14, reachability .12, AI propensity .10, retention .10, frequency×pain .09, population .08, reuse .08, breadth .08, risk −.08, gap −.07, evidence .06.

| Rank | Segment | Name | High needs | Score | Top-3 in sensitivity | Median rank |
|---|---|---|---|---|---|---|
| 1 | IND-12 | Content creator and online seller | 98 | 0.510 | 100% | 1.0 |
| 2 | IND-05 | Migration and study-abroad applicant | 65 | 0.479 | 82% | 2.0 |
| 3 | IND-17 | Parents of children and teens | 105 | 0.448 | 30% | 4.0 |
| 4 | IND-08 | Manager and small-business owner | 107 | 0.445 | 26% | 5.0 |
| 5 | IND-03 | Undergraduate student | 85 | 0.442 | 22% | 6.0 |
| 6 | IND-02 | Konkur candidate | 27 | 0.440 | 22% | 6.0 |
| 7 | IND-22 | Lifestyle and hobby enthusiast | 70 | 0.439 | 14% | 6.0 |
| 8 | IND-11 | Freelancer and remote worker | 107 | 0.436 | 0% | 7.0 |
| 9 | IND-07 | Salaried employee | 89 | 0.435 | 2% | 8.0 |
| 10 | IND-09 | Technical professional (developer, engineer) | 86 | 0.423 | 0% | 10.0 |
| 11 | IND-04 | Graduate student and researcher | 68 | 0.420 | 0% | 11.0 |
| 12 | IND-06 | Job seeker and new graduate | 63 | 0.419 | 0% | 11.0 |
| 13 | IND-18 | Couples preparing marriage and newlyweds | 85 | 0.414 | 0% | 12.0 |
| 14 | IND-01 | Secondary school student | 15 | 0.398 | 2% | 14.0 |
| 15 | IND-16 | Household manager | 107 | 0.392 | 0% | 15.0 |
| 16 | IND-21 | Saver and retail investor | 61 | 0.390 | 0% | 15.0 |
| 17 | IND-10 | Licensed professional (doctor, lawyer, accountant, architect) | 83 | 0.373 | 0% | 17.0 |
| 18 | IND-23 | Teenager (13-17) | 48 | 0.371 | 0% | 17.0 |
| 19 | IND-13 | Teacher and tutor | 61 | 0.356 | 0% | 19.0 |
| 20 | IND-19 | Family caregiver | 71 | 0.330 | 0% | 20.0 |
| 21 | IND-14 | Tradesperson and field worker | 49 | 0.291 | 0% | 21.0 |
| 22 | IND-20 | Retired and older adult | 77 | 0.234 | 0% | 22.0 |
| 23 | IND-15 | Farmer and rural resident | 35 | 0.163 | 0% | 23.0 |

Full inputs per segment: [`data/prioritization-segments.csv`](data/prioritization-segments.csv).

### Sensitivity analysis

3,000 random weight vectors (each weight × U(0.5, 1.5), renormalised):
- **IND-12 (creators and online sellers)** is in the top 3 in 100% of draws and first in ≈93%.
- **IND-05 (migration and study abroad)** is in the top 3 in ≈82%.
- **IND-17 parents, IND-08 owners, IND-02 Konkur, IND-03 undergrads, IND-22 lifestyle** are in the top 3 in 14–30% of draws — **effectively a tie** for places 3–7.
- **Dropping willingness-to-pay** changes the top 3 to IND-03, IND-12, IND-22: the two leaders depend on our WTP hypotheses (4/5 for both).
- The weakest segments (IND-20 retired, IND-15 farmers, IND-14 tradespeople, IND-19 caregivers) are low in every draw — but this is partly *because* AI propensity and reachability are low *today*, which says little about their need.

**What this does and does not say.** The model says: *under our current hypotheses*, creators/sellers and migration applicants are the most attractive first audiences, and the rest of the top is undecided. It does **not** say there is demand; evidence confidence is mostly C/D. IND-12 also overlaps the **Karbaft Business** shop module (a bridge, not a pure consumer audience) and IND-05 faces sanctions and regulatory friction (research D). Treat both as **candidates to validate**, not a decision.

### Answers to the brief's questions (all conditional on the above)

| Question | Candidate answer | Basis | Confidence |
|---|---|---|---|
| Best initial segment | IND-12 creators/sellers, then IND-05 | robust in sensitivity; WTP/reach hypotheses | low–medium |
| Best three | IND-12, IND-05 + one of IND-17 / IND-08 / IND-03 / IND-02 (tie) | rank frequencies | low |
| Best for revenue | IND-12, IND-05, IND-08 | highest WTP hypothesis (4–5) | low |
| Best for organic growth | IND-12 (existing Instagram/Bale seller networks; research A: messenger MAU Rubika 55.5M, Eitaa 40.4M, Bale 28.7M [VERIFIED via Zoomit]) and IND-03 (students share tools) | inference | low |
| Best for retention | IND-01 / IND-02 (study cycles) by the data proxy, but both are seasonal and mostly minors; IND-13, IND-04, IND-19 follow | retention column | low |
| Best for differentiation | IND-05 (a pipeline of documents/tests/deadlines under sanctions friction), IND-12 (shared with Business) | inference | low |
| Best for low-cost operation | no clear winner: the share of AI-only capabilities among a segment's high needs ranges only 27–33%, so cost does not discriminate segments; it depends on usage per person | computed proxy | medium (that it does not discriminate) |
| Postpone | IND-20, IND-15, IND-14, IND-19 (low AI propensity/reach today; voice-first and offline needs are real but unmeasured); IND-23/IND-25 minors until CAP-050 and legal review; IND-01 until minors path exists | rank + safety | medium |

### General-purpose assistant vs focused audience

- **Broad first** matches what everyone already does with ChatGPT-by-VPN (≈90% of Iranian AI users per IRNA-based secondary report; ISPA: 32.3% of people 15+ use AI, Sept 2025) and competes head-on with resellers (GapGPT, Hooshang; research B) on the same upstream models, with no differentiation except price and rial payments.
- **Focused first** lets us build deep workflows and gather real usage and evidence for one audience, at the cost of a smaller initial market and a risk that the audience is wrong.
- **Proposal:** a *universal trust-and-utility core* (reminders, notes, Jalali reference, safe chat, memory control, outage-ready shell) used by a **focused first audience** with 2–3 packs. The universal core is segment-independent (its three most-reached capabilities — reminders, chat, safety layer — each reach 38–45% of weighted need mass), so the audience choice can be corrected later without rewriting it.

## 2. Capability priority

`priority index = weighted reach % × mean pain / effort` (S=1, M=2, L=4, XL=8). Effort is a relative size, **not weeks**; dependencies still override score (a capability is not built before its prerequisites).

| # | Capability | Kind | Karbaft today | Complexity | Needs | Reach % | Pain | Index |
|---|---|---|---|---|---|---|---|---|
| 1 | CAP-010 Summarisation | ai | partial | S | 33 | 21.0 | 3.27 | 68.6 |
| 2 | CAP-026 Tasks and reminders | det | partial | M | 83 | 44.6 | 2.94 | 65.6 |
| 3 | CAP-001 Conversational AI | ai | partial | M | 64 | 40.6 | 2.98 | 60.6 |
| 4 | CAP-009 Writing and rewriting | ai | partial | S | 32 | 17.5 | 2.69 | 46.9 |
| 5 | CAP-007 Reasoning and problem solving | ai | partial | S | 25 | 14.4 | 3.2 | 46.1 |
| 6 | CAP-052 Notifications and channels | det | partial | M | 39 | 22.8 | 3.08 | 35.1 |
| 7 | CAP-059 Safety layer: red flags, crisis, referral | hybrid | proposed | L | 68 | 38.3 | 3.28 | 31.4 |
| 8 | CAP-032 Personal file storage | det | implemented | S | 17 | 9.3 | 3.06 | 28.6 |
| 9 | CAP-049 Redaction before model | det | implemented | M | 22 | 14.0 | 3.23 | 22.7 |
| 10 | CAP-038 Activity history and audit | det | implemented | S | 8 | 5.6 | 3.12 | 17.4 |
| 11 | CAP-027 Calendar (Jalali) | det | partial | M | 20 | 11.8 | 2.65 | 15.6 |
| 12 | CAP-016 Document understanding | ai | absent | L | 35 | 19.1 | 3.14 | 15.0 |
| 13 | CAP-008 Translation | ai | partial | S | 8 | 4.7 | 3.12 | 14.7 |
| 14 | CAP-036 Recurring tasks | det | partial | M | 17 | 10.2 | 2.82 | 14.4 |
| 15 | CAP-021 File generation | det | absent | M | 23 | 9.3 | 3.04 | 14.2 |
| 16 | CAP-025 Notes | det | absent | M | 19 | 10.1 | 2.79 | 14.1 |
| 17 | CAP-044 Privacy and memory management | det | proposed | M | 14 | 9.2 | 3.07 | 14.1 |
| 18 | CAP-047 Permission management | det | proposed | M | 16 | 9.3 | 2.75 | 12.8 |
| 19 | CAP-004 Persian/English/mixed language handling | hybrid | partial | M | 13 | 9.4 | 2.69 | 12.7 |
| 20 | CAP-006 Web search and research | hybrid | absent | L | 28 | 16.2 | 3.14 | 12.7 |
| 21 | CAP-023 Personal memory (inspectable, editable) | hybrid | proposed | L | 26 | 16.3 | 2.69 | 11.0 |
| 22 | CAP-028 Goals and habits | hybrid | proposed | M | 13 | 7.4 | 2.85 | 10.6 |
| 23 | CAP-018 Spreadsheet analysis | hybrid | absent | L | 26 | 13.2 | 3.15 | 10.4 |
| 24 | CAP-022 Profile and preferences | det | partial | S | 6 | 3.7 | 2.83 | 10.4 |
| 25 | CAP-029 Projects | hybrid | proposed | M | 11 | 7.2 | 2.73 | 9.8 |

Full list: [`data/prioritization-capabilities.csv`](data/prioritization-capabilities.csv).

### Smallest useful universal feature set (proposal)

Capabilities that are both high-reach and either cheap or already partly in Karbaft: CAP-001 conversation (+ CAP-002 streaming, CAP-003 cancel), CAP-004 Persian handling, CAP-026 reminders/tasks, CAP-027 Jalali calendar + CAP-060 reference data, CAP-025 notes, CAP-052 channels, CAP-059 safety layer, CAP-049 redaction (extended), CAP-023 memory with CAP-044 control, CAP-041/043 per-person wallet and cost visibility, CAP-051 offline/low-bandwidth shell, CAP-040 sign-in. Roughly 15 capabilities; about half are deterministic software.

### Expensive or deferred

- **Expensive with limited early value:** CAP-013 natural voice conversation (XL), CAP-020 video understanding (XL), CAP-015 image generation, CAP-037 agents with approval (XL), CAP-039 personal automation.
- **Needs a Persian-quality spike first (no measurement exists):** CAP-011/012 voice, CAP-017 OCR/handwriting, CAP-014 image understanding.
- **Postpone indefinitely (until a validated need):** CAP-020 video understanding; image generation as a differentiator.

## Open questions

- Do we replace the four manual hypotheses with survey data before ranking segments further? See [validation-plan.md](validation-plan.md).
- Should IND-12 count as a consumer segment or as the first bridge to Karbaft Business?
- Is a seasonal segment (IND-02) a good *first* audience despite excellent retention-while-active?

## Sources

[methodology.md](methodology.md); research [A](research/A-demographics.md), [B](research/B-competitors-tech.md), [D](research/D-legal-trust.md); data files above.