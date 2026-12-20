# Personalization and the personal profile model (شخصی‌سازی و پروفایل)

Status: PROPOSAL. Nothing here is built or decided; #380 (personal-assistant epic) and #381 (personal OS vision) are on hold. Today CAP-022 (profile and preferences) is only partial (phone sign-in exists, no preferences model) and CAP-023 (personal memory) has no store (capabilities.csv, code audit). This doc defines what a profile would hold and how it should behave. Companions: [onboarding.md](onboarding.md), [onboarding-question-bank.md](onboarding-question-bank.md), [progressive-disclosure.md](progressive-disclosure.md).

Design stance [INFERENCE]: one person is many identities (a student who freelances and is a parent). The model therefore stores facets and goals, not a single "segment". The IND-xx segments in the registry are analysis lenses for us, never labels shown to or stored about the user as a type.

## 1. Profile model

Each field has a source, a default and a sensitivity (1-4, as in needs.csv). "Ask" refers to question IDs in the question bank.

| Facet | Fields | Typical source | Sensitivity | Notes |
|---|---|---|---|---|
| Identity | display name, address register (شما / تو) | ONB-002, 003 | 1 | Phone number is an account key, not a profile fact |
| Roles | multiple, each with start and optional end date | ONB-012, 016, 017 | 1-3 | Role maps to IND lenses internally only |
| Life stage | coarse band (ATT-LS-01..07) | ONB-004, 005 | 2 | Used for safe defaults, never shown as a label |
| Goals | list with status (active, paused, done, dropped), optional deadline | ONB-024, 025, 048 | 2 | ATT-GOAL-01..14 as seeds; backed by CAP-028 |
| Projects | named, with goal link | user creates | 1 | CAP-029 (proposed) |
| Interests | tags from ONB-001 | ONB-001 | 1 | Interests only offer packs |
| Skills and level | free tags (language level, programming) | ONB-023, 041 | 1 | |
| Responsibilities | e.g. children age bands, caregiving | ONB-020, 021, 022 | 3-4 | Contextual only, no names |
| Preferences | answer length, language, notification channel, quiet hours | ONB-006, 009, 011, 027 | 1-2 | |
| Communication style | register, tone, voice or text | ONB-003, 007 | 1 | |
| Available time | per day, per week | ONB-026 | 1 | |
| Accessibility and device | ATT-ACC-01..04, ATT-DIG-01..05, ATT-NET-01..04, ATT-DEV-01..04 | ONB-007, 008, 010, 031 | 2 | A preference, never a diagnosis; ATT-ACC is a self-chosen setting |
| Activated packs | list with activation date, source (user, suggested) | user action | 1 | Pack IDs from feature-packs.csv |
| Approved integrations | list with scope and expiry | explicit approval | 2-3 | See permission management, CAP-047 |
| Memory preferences | memory mode, history retention, redaction | ONB-029, 030, 034 | 3 | |
| Automation permissions | ask-always, ask-for-important, suggest-only | ONB-032 | 3 | Default ask-always; CAP-037, CAP-039, CAP-047 |
| Spend settings | cap, wallet link | ONB-033 | 2 | CAP-043, CAP-041 |

## 2. Classification of information

Every stored item carries a class. The class decides where it can be used and how it expires.

| Class | Definition | Example | Retention | Use in prompts | Needs confirmation |
|---|---|---|---|---|---|
| Explicit | The user typed or tapped it as a setting or onboarding answer | Preferred register, interests | Until changed | Yes, as context | Already user-given |
| User-confirmed memory | Extracted from conversation, shown to the user, kept after "yes" (CAP-023) | "Preparing Konkur experimental track" | Until forgotten; reviewed in re-onboarding | Yes | Yes, before saving |
| Temporary context | Relevant to this session or a bounded period | "Travelling to Shiraz this week" | Auto-expires (default 14 days or end date) | Yes while active | No, but visible and removable |
| Inferred | The system's guess from behaviour | "Probably a student" | Short, never persisted as fact | Only to suggest, never to assert | Must be confirmed before it becomes memory |
| Time-sensitive | Facts that decay (prices, deadlines, exam dates, rates) | "Exam in Tir" | Carries a date; flagged stale after expiry | Yes with date shown | Yes |
| Sensitive | Health, finance details, religion, politics, children, caregiving, sexual or mental state (aligned with E-Commerce Law Arts.58-59 categories, research-D; applicability unconfirmed) | A diagnosis, a debt amount | Only if the user opts in per item | Only in the pack that needs it | Yes, per item |
| Never-infer / never-retain | Must not be inferred or stored | See below | Never | Never | n/a |

Never infer or retain [proposal]: religion or beliefs, political views, sexual orientation, health conditions, mental state, ethnicity or mother tongue (as an inference), exact location, national ID, bank or card numbers, passwords or one-time codes, children's names or photos, other people's private details a user pastes. Sensitive-looking text in a conversation is processed for that answer only; CAP-049 (redaction before the model) masks emails and card numbers today (implemented, narrow) and CAP-059 handles red flags and crisis referral (proposed).

## 3. User controls (inspect, correct, forget, disable, delete)

| Action | Meaning | Capability | State today (code audit) |
|---|---|---|---|
| Inspect | A "what I know about you" screen, grouped by class, with source and date; a "why did I see this" explanation on suggestions | CAP-044 privacy and memory management; CAP-023 | proposed, no store |
| Correct | Edit or replace any item; corrections beat inferences | CAP-023 | proposed |
| Forget | Remove one item, a topic or a time range, with a plain confirmation of what was deleted | CAP-023, CAP-046 | CAP-046 partial |
| Disable | Turn off memory, history, daily briefing, suggestions, or individual packs without losing the account | CAP-044, CAP-047 | proposed |
| Export | Download everything as a readable file | CAP-045 | partial |
| Delete account and data | Full deletion with a clear retention and backup statement | CAP-046 | partial |
| Review activity | See what the assistant did on your behalf | CAP-038 activity history | implemented (event log) |
| Devices and sessions | Sign out elsewhere | CAP-048 | partial |

Principles: the profile is always viewable in plain Persian; nothing is stored silently; "forget" takes effect immediately in future answers; deletion promises are only made where the system can keep them (backup behaviour needs an engineering answer and a lawyer's wording). One-SQLite-per-business (ADR 0020) means the personal profile storage architecture is an open decision; this doc does not choose it.

## 4. How personalization changes over time

Rule set [proposal]: facts drift, so every long-lived item has a review path; suggestions use confirmed items first; the system proposes a change, the user decides; the user can see the history of changes.

| # | Transition | Signals | What should change | What must NOT happen |
|---|---|---|---|---|
| 1 | Student to employee | graduation mention, job-search or office topics, ONB-046 | End the student role (keep history), offer PACK-06 and PACK-07, retire PACK-01/03 suggestions, keep skills | Delete study notes without asking; assume a title or field |
| 2 | Freelancer to company | tax, invoices, hiring, "my team" | Offer PACK-31 small-business bridge and any business tooling as a separate space; keep personal finance separate | Merge personal and business data without consent |
| 3 | Becoming a parent | user says so (ONB-020) | Offer PACK-17 and PACK-16; ask only age bands | Infer pregnancy or a child from searches or purchases |
| 4 | Starting English | user selects language learning (ONB-023) | Activate PACK-05 on tap, create a goal with time per day (ONB-026), schedule practice reminders | Push daily reminders by default; make streak guilt |
| 5 | Finishing an exam | exam date passed; user closes the goal | Archive plan, ask "how did it go?" once, offer next step (PACK-03, PACK-06) | Keep sending exam reminders; assume pass or fail |
| 6 | Abandoning a goal | 30 days inactive, or user says drop | Pause quietly, keep the notes, never nag; one gentle offer to revive in 60 days (ONB-048) | Delete data; shame language |
| 7 | Changing careers | new field topics for about three weeks, user confirms | Add a new role, keep the old as "previous", rebuild suggestions around the new, offer PACK-06 | Overwrite the old occupation in one step; reuse stale skills as current |
| 8 | Temporary travel | trip dates, ONB-049 | Time-boxed temporary context: local info, PACK-22, offline kit (PACK-36), different quiet hours | Make the temporary state permanent; track location |

Expiry defaults, review cadence (90 days) and the "temporary context" mechanics are [HYPOTHESIS] and need usability testing.

## 5. One account, many identities

- One phone-number account holds several roles that can overlap (a student who freelances and is a parent). The Today view merges them; the user can pin a "focus mode" (for example "work hours" or "study") that changes which role dominates [HYPOTHESIS].
- Spaces: optional named contexts (personal, study, work, family) each with their own memory and packs; the default is a single space (fewest choices for low-literacy users, ATT-DIG-02). Spaces are an advanced feature.
- Shared device (ATT-DEV-04): an app lock for sensitive spaces. Family or child sub-accounts are a guarded path (CAP-050) and need their own consent design; not covered here.
- Business separation: personal data never flows into a business account (Karbaft business) without explicit user permission and a visible link (PACK-31 is a bridge, not a merge).
- Registry observation: IND-xx segments overlap heavily (segments.csv common_overlaps) and many share the same needs; this model uses the shared capabilities, not segment-specific features, which matches the hypothesis that a small set of capabilities serves most needs (analysis_summary.md: 24 capabilities reach ~81% partial-credit coverage; a model output, not a measurement).

## Open questions

- Where is the personal profile stored and who can read it (per-person store versus the one-SQLite-per-business model, ADR 0020)? Architecture decision for the founder.
- What retention and backup promise can be made when a user presses "delete"?
- Are the sensitive-data categories (E-Commerce Law Arts.58-59) binding for an assistant, and what consent form is required (research-D, item 1)?
- Should inference be allowed at all for suggestions, given trust concerns (research-D section 3)?
- How are spaces and focus modes explained to ordinary users without adding choice overload?
- What is the right review cadence and default expiry for temporary context?

## Sources

- data/capabilities.csv (CAP-022, 023, 024, 037, 038, 039, 041, 043, 044, 045, 046, 047, 048, 049, 050, 059 and their karbaft_status), attributes.csv, feature-packs.csv, segments.csv, needs.csv (privacy_sensitivity).
- research-D-legal-trust.md sections 1, 3, 4 (E-Commerce Law Arts.58-60, trust, sensitive domains).
- gen/analysis_summary.md (capability coverage; code-audit facts including ADR 0020).
