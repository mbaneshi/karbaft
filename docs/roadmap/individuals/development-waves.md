# Development waves (موج‌های توسعه)

Follows the business roadmap's rule: **a wave is done only when real individuals repeatedly benefit** (the business matrix: done only when a real business of that archetype is live). The brief's sequence is evaluated against the data and a re-ordering is **proposed**; nothing here starts any initiative that is on hold (#344 personal-assistant idea, #380 proposal and #381 vision, all on hold until the founder settles UI, AI and rebranding; FD-42 order of work).

## The brief's sequence, challenged

| Brief wave | Verdict | Why |
|---|---|---|
| 0 Universal AI conversation and identity | **Insufficient alone** | The P0 needs are mostly trust and daily utility (memory control, cost caps, honest uncertainty, Jalali reference, reminders, outage mode), not chat alone. Chat is the commodity; trust + utility is the product. |
| 1 Personalization and everyday tools | **Merge into 0/1** | Reminders/tasks/notes are the retention engine and the most-reached capability (CAP-026, 44.6% reach); personalization needs memory first. |
| 2 First specialized packs | **Keep, but after one validated audience** | Pack choice depends on the focused segment (see prioritization). |
| 3 Persistent knowledge and memory | **Pull forward** | NEED-001/002 (persistent context and its control) are P0 and the main differentiator against ChatGPT-by-VPN. A memory *v1* belongs in wave 1. |
| 4 Proactive assistance and automation | **Keep, gated** | Needs engine roles and the safe-tools questions #234 (which commands may never be agent tools) and #235 (risk tier R3 and read/write roles), currently open. |
| 5 Personal applications | **Keep late** | Highest safety and complexity; evidence is D-grade. |
| 6 Personal digital environment | **Keep late / vision** | #381 vision; not a delivery target yet. |
| 7 Individual–business connections | **Option to pull forward for IND-12** | If creators/sellers are the first audience, the bridge to the shop module is the product, not an add-on. |

## Proposed waves

```mermaid
flowchart LR
  S[Spikes: Persian quality, cost, legal] --> W0[W0 Trust+utility core, ~100 invited]
  W0 --> W1[W1 Memory v1, documents, notes, 2-3 packs]
  W1 --> W2[W2 Focused packs + voice/image after spikes]
  W2 --> W3[W3 Proactive: briefing, recurring tasks]
  W3 --> W4[W4 Agents with approval, automation]
  W2 --> WB[WB Bridge to Karbaft Business]
  W4 --> W5[W5 Personal apps]
  W5 --> W6[W6 Personal environment]
```

| Wave | Target individuals | Needs addressed | Included | Excluded | Dependencies | Real-world validation | Success metrics (proposed) | Expected learning | Exit criteria |
|---|---|---|---|---|---|---|---|---|---|
| **S Spikes** (no product) | none | – | Persian quality benchmark on 50–100 real prompts; measured token cost per conversation; resale-terms check; lawyer review; ISPA primary data | any build | founder go | 10–20 interviews | – | which model/provider is good enough; true cost | go/no-go on W0 scope |
| **W0 Trust + utility core** | ≤100 invited, 1 focused segment + friends-and-family | P0 set below | chat with streaming/cancel, Persian register, safety layer, reminders/tasks/notes, Jalali calendar + reference data, memory v1 + 'what you know about me', cost visibility + caps in toman, per-person wallet, phone sign-in, extended redaction, offline-capable shell | voice, images, agents, automation, web search, packs | per-person identity/wallet design (#446 member tool run, blocked), kernel-budget decision | diary study + usage logs | time to first useful outcome; D7 retention (#380 proposes >25%); weekly useful tasks | do people return for reminders or for chat? | D7 and cost per active user within a pre-agreed range |
| **W1 Personal context** | same, + 300–1,000 | P1 set | documents + OCR (after spike), notes, goals/habits, 2–3 packs of the focused audience, notifications on Bale/SMS | proactive actions | W0 | pack-activation experiments | pack activation rate; repeat workflow use | which packs earn repeat use | ≥1 pack with repeated weekly use |
| **W2 Specialised packs + senses** | broader | P1/P2 | up to 5 packs, voice and image *only if* spikes pass | agent actions | W1; data-policy decision on #359 vs #575 | WTP experiments | paid conversion; cost per active user | what people pay for | unit economics positive on paying cohort |
| **W3 Proactive** | engaged users | P2 | daily briefing, recurring tasks, suggestions | external side effects | memory control proven; permission model (CAP-047) | trust surveys | opt-in rate; complaint rate | tolerance for proactivity | no trust incidents |
| **W4 Agents + automation** | power users | P2/P3 | personal agents with approval, rules | irreversible actions | #234, #235 resolved; audit + kill switch | red-team | task success; approval rate | where agents are trusted | safe approval flows in production use |
| **WB Bridge** | IND-12/IND-08 first | bridge needs | consent-based exchange with a Karbaft Business site | – | Business shop module; shared identity decision | pilot with real shops | orders via assistant | whether personal↔business is a wedge | pilot shops live |
| **W5–W6** | later | D-grade | app builder; personal environment | – | all above | – | – | – | out of scope for now |

## P0 needs (18) — the wave-0 backbone

| Need | English | Conf | Safety | Capabilities |
|---|---|---|---|---|
| NEED-001 | Be known without re-explaining: persistent personal context across sessions | C | 2 | CAP-022, CAP-023, CAP-031, CAP-044 |
| NEED-002 | See, edit, export and delete what the assistant knows about me | C | 1 | CAP-023, CAP-038, CAP-044, CAP-045, CAP-046 |
| NEED-003 | Be understood and answered in my own register: colloquial Persian, mixed Finglish/English, | B | 1 | CAP-004, CAP-008, CAP-009, CAP-022 |
| NEED-005 | Write the right message in the right tone: formal letters, requests, apologies, ta'arof-aw | B | 1 | CAP-004, CAP-009, CAP-021, CAP-052 |
| NEED-010 | Get a trustworthy, current, sourced answer to an everyday question and compare options bef | A | 2 | CAP-001, CAP-002, CAP-005, CAP-006, CAP-007 |
| NEED-020 | Draft, edit and format work documents: reports, proposals, minutes, slide outlines, in pro | B | 1 | CAP-009, CAP-010, CAP-016, CAP-021 |
| NEED-022 | Turn chaotic inputs (messages, voice notes, emails, promises) into a prioritised work to-d | C | 1 | CAP-025, CAP-026, CAP-027, CAP-036, CAP-052 |
| NEED-200 | Do not forget what I must do (reminders and tasks) | C | 1 | CAP-004, CAP-026, CAP-027, CAP-036, CAP-052 |
| NEED-218 | See and control what the assistant knows and remembers about me | B | 2 | CAP-023, CAP-038, CAP-044, CAP-045, CAP-046 |
| NEED-309 | Jalali calendar with official holidays and religious/national occasions | B | 1 | CAP-004, CAP-026, CAP-027, CAP-060 |
| NEED-315 | Automate recurring daily/weekly routines | B | 1 | CAP-026, CAP-027, CAP-033, CAP-036, CAP-052 |
| NEED-323 | Quick exact conversions: Jalali/Gregorian/Hijri dates, units, rial/toman, currency | B | 1 | CAP-004, CAP-007, CAP-027, CAP-060, CAP-061 |
| NEED-327 | Keep a useful assistant when only the national network works | B | 3 | CAP-001, CAP-005, CAP-025, CAP-051, CAP-052, CAP-059 |
| NEED-333 | See, edit and delete what the assistant remembers about me | B | 2 | CAP-023, CAP-038, CAP-044, CAP-047 |
| NEED-334 | Transparent costs and spending caps in toman | A | 1 | CAP-005, CAP-041, CAP-042, CAP-043 |
| NEED-335 | Know where my sensitive data goes and who can see it | B | 3 | CAP-044, CAP-047, CAP-049, CAP-051, CAP-059 |
| NEED-337 | Honest uncertainty: hallucination warnings, sources, and "I don't know" | A | 4 | CAP-001, CAP-006, CAP-007, CAP-031, CAP-059 |
| NEED-338 | Natural Persian register: formal, colloquial, mixed English, and local languages | B | 1 | CAP-001, CAP-004, CAP-008, CAP-009 |

Note duplicates: NEED-002/218/333 (memory control) and NEED-003/338 (Persian register) are the same need written by different drafters ([`data/need-duplicates.csv`](data/need-duplicates.csv)); so the P0 backbone is about **15 distinct needs**.

## What blocks W0 today (from the code audit)

- No consumer chat surface; no streaming/cancel; message content is a plain string (no attachments).
- Wallet is per site (`CHECK (id = 1)`); #446 (member tool run with per-end-user wallet) is blocked and cannot be specified yet.
- End-user cookie does not open `/v1`; auth path for individuals is new.
- ADR 0020: one process and SQLite per business; a shared multi-tenant process was rejected. At ≈32–35 MB idle RSS per instance, 40 instances fit a 4-core/8 GB VPS (ADR ceiling); a one-site-per-person pilot of ≤100 fits; 10,000 resident instances would not.
- Kernel is at 26,724 of a 26,750-line budget; any kernel change needs the founder's `core-change` label (FD-50). Likely answer: a module/crate outside the kernel (proposal).

## Open questions

- Which single focused audience do we pilot with? (validation first)
- Is a ≤100-user pilot on one-site-per-person acceptable, as a measurement tool only?
- Who owns the Persian-quality spike and with which provider budget (AvalAI wallet cap 500,000 toman from FD-34)?

## Sources

[prioritization.md](prioritization.md), [common-capabilities.md](common-capabilities.md), issues in [related-issues.md](related-issues.md), code audit in capabilities.csv.