# User journeys and workflows (جریان‌های کاربری)

Sixteen required journeys and eight extra high-value flows, each tied to needs, capabilities and the Karbaft code audit. Machine-readable: [`data/workflows.csv`](data/workflows.csv) (FLOW-01..24). Everything here is a **proposal and hypothesis**; nothing is decided about scope, brand or architecture, and the personal-AI initiatives (#380 personal-assistant epic, #381 personal-OS vision) remain on hold per the founder.

## Legend

| Marker | Meaning |
|---|---|
| U | User action |
| AI | Model step (probabilistic; can be wrong) |
| D | Deterministic step (code, no model; arithmetic, dates, scheduling, redaction, storage) |
| AP | Approval gate: nothing consequential happens before the user confirms |

Design rule used in every flow [PROPOSAL]: money, dates, schedules and deadlines are computed deterministically; the model proposes, the user approves, and every external effect is logged (CAP-038 activity history is implemented in Karbaft).

Karbaft status labels come from the code audit in `data/capabilities.csv` (`karbaft_status`, dev at v0.18.13): implemented / partial / proposed / absent. Cross-cutting audit facts: no consumer chat UI (owner chat only), no streaming, vision, audio, web search or embeddings; the wallet is per site, not per person; the end-user cookie cannot reach `/v1`; ADR 0020 keeps one SQLite per business.

External APIs are cited only where Research C read an official page (Bale bot and invoices, Rubika bot, Neshan routing, Kavenegar, Melipayamak, ZarinPal GraphQL, Zibal). For government portals, Digikala, Torob, banks, Snapp and Tapsi, Research C found **no confirmed open third-party API**: flows rely on user-entered data, uploaded documents, deep links and reminders.

## Summary table

| ID | Journey | Needs | Main gaps |
|---|---|---|---|
| FLOW-01 | Textbook upload to personalised study plan | NEED-013, NEED-016, NEED-203, NEED-215 | No file understanding (CAP-016/017 absent) and no per-person scheduler; storage and quotas exist (CAP-032 implemented) |
| FLOW-02 | Months-long Konkur preparation | NEED-014, NEED-015, NEED-203, NEED-205, NEED-204 | Goals/habits (CAP-028) proposed only; scheduler partial; no consumer UI |
| FLOW-03 | Daily English voice conversation practice | NEED-018, NEED-003, NEED-029 | Voice stack absent (CAP-011/012/013); no Iranian STT/TTS provider verified in research |
| FLOW-04 | Categorise household expenses from receipts | NEED-033, NEED-034, NEED-211, NEED-321 | No receipt OCR (CAP-017 absent); no ledger primitive (CAP-056 proposed); redaction implemented for phone, email, card only |
| FLOW-05 | Voice message to tasks and reminders | NEED-022, NEED-200, NEED-004, NEED-026 | STT absent; scheduler primitive partial (outbox with retry exists; per-person scheduler planned) |
| FLOW-06 | Job interview preparation | NEED-029, NEED-027, NEED-031 | No voice stack; no job-board integration (Jobinja/JobVision APIs unverified, Research C) |
| FLOW-07 | Generate a Persian CV | NEED-027, NEED-213 | No file generation (CAP-021 absent); no document understanding |
| FLOW-08 | Understand a rental agreement (with tracking-code note) | NEED-129, NEED-130, NEED-232, NEED-212, NEED-234 | No document pipeline; verified playbook KB proposed (CAP-054); obligation ledger proposed (CAP-053) |
| FLOW-09 | Weekly family meal plan | NEED-110, NEED-101, NEED-109, NEED-033 | No Iranian nutrition or price dataset (CAP-060 proposed) |
| FLOW-10 | Plan an affordable domestic trip | NEED-119, NEED-142, NEED-118, NEED-120 | No web search (CAP-006 absent); price feeds unverified |
| FLOW-11 | Compare products before purchase | NEED-113, NEED-114, NEED-116, NEED-326, NEED-317 | No price feed (CAP-057 proposed); no search |
| FLOW-12 | Prepare a professional report | NEED-020, NEED-023, NEED-021 | No spreadsheet or document understanding (CAP-016/018 absent); no file generation |
| FLOW-13 | Social-media content calendar | NEED-135, NEED-136, NEED-322, NEED-304 | Content engine (FD-49, planned) is business-side; no personal calendar |
| FLOW-14 | Organise a medical-appointment history | NEED-042, NEED-043, NEED-104, NEED-209 | No OCR; memory/privacy controls proposed (CAP-044); no health-specific consent flow |
| FLOW-15 | Turn a personal goal into a recurring plan | NEED-204, NEED-205, NEED-315, NEED-321 | Goals and habits (CAP-028) proposed; scheduler partial |
| FLOW-16 | Create a personal application through conversation | NEED-320, NEED-321, NEED-316, NEED-318 | Karbaft UI catalog and engine exist for sites; nothing personal; vision on hold |
| FLOW-17 | Scam and phishing check | NEED-227, NEED-011, NEED-228 | Scam checker proposed (CAP-058); redaction exists |
| FLOW-18 | Outage (national network only) mode | NEED-327, NEED-328, NEED-329, NEED-330, NEED-331 | No offline mode (CAP-051 absent); local model first-class status unverified |
| FLOW-19 | BNPL and instalment ledger | NEED-117, NEED-037, NEED-202, NEED-324 | Calculators and ledgers proposed (CAP-056) |
| FLOW-20 | Rental tenancy lifecycle and dates | NEED-232, NEED-234, NEED-130 | Obligation ledger proposed (CAP-053) |
| FLOW-21 | Freelancer invoice and Moodian reminder | NEED-302, NEED-307, NEED-126, NEED-040 | Karbaft commerce side targets Moodian; no personal invoicing |
| FLOW-22 | Bale shop order handling | NEED-304, NEED-138, NEED-306 | Bale hub and shop module exist on business side; personal link missing |
| FLOW-23 | Elder medication reminders | NEED-044, NEED-105, NEED-108 | TTS and caregiver sharing absent |
| FLOW-24 | Safe document share | NEED-214, NEED-209, NEED-335 | Storage and share links exist (CAP-032 implemented); masking absent |

## The 16 required journeys

### FLOW-01. Textbook upload to personalised study plan

**Segments:** IND-01, IND-02, IND-03. **Needs:** NEED-013, NEED-016, NEED-203, NEED-215. **Trigger:** Student photographs or uploads textbook chapters/slides and an exam date.

```mermaid
flowchart LR
  n010["U Upload"]
  n011["AI Read pages"]
  n012["U Confirm topics"]
  n013["D Compute blocks"]
  n014["AI Rank by weakness"]
  n015["AP Approve plan"]
  n016["D Schedule"]
  n017["AI Quiz"]
  n010 --> n011 --> n012 --> n013 --> n014 --> n015 --> n016 --> n017
  style n011 fill:#e8d8ff,stroke:#555,color:#111
  style n014 fill:#e8d8ff,stroke:#555,color:#111
  style n017 fill:#e8d8ff,stroke:#555,color:#111
  style n013 fill:#d8f0e0,stroke:#555,color:#111
  style n016 fill:#d8f0e0,stroke:#555,color:#111
  style n015 fill:#ffe8c0,stroke:#555,color:#111
  style n010 fill:#e0e8ff,stroke:#555,color:#111
  style n012 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Upload | Photo or PDF of the chapter plus exam date |
| 2 | AI | Read pages | OCR and layout; list topics |
| 3 | U | Confirm topics | User fixes the topic list |
| 4 | D | Compute blocks | Free hours x days to exam, fixed constraints |
| 5 | AI | Rank by weakness | Uses test log and difficulty estimate |
| 6 | AP | Approve plan | Activate reminders, optional parent summary |
| 7 | D | Schedule | Create recurring reminders in Jalali |
| 8 | AI | Quiz | Generate practice questions from own pages |

- **AI reasoning:** Extract topics, estimate difficulty, order by exam weight and weakness, produce practice questions. **Personal context used:** Exam calendar, past test scores, free hours, preferred study time.
- **Deterministic operations:** Date arithmetic in Jalali, block scheduling to fixed constraints, reminder queue, storage quota.
- **Data stored:** Uploaded files, topic list, plan, test log; student's choice to keep or delete. **Approvals:** Plan activation; parent summary sharing for minors. **External effects:** Reminders via Bale or SMS (CAP-052).
- **What fails:** OCR misreads handwriting or Persian equations; plan unrealistic. **Recovery:** Show extracted topic list for correction; user edits blocks; re-plan on demand.
- **Step-level failures:** OCR error -> user correction step; empty or blurry page -> ask re-photograph; plan overload -> auto-lighten week 1.
- **Expected outcome:** A week-by-week plan with daily blocks, reminders and a first quiz. **Success measure:** Share of planned blocks completed in week 2; plan edits per week. **Cost drivers:** OCR and vision calls per page; long-context summarisation; reminders.
- **Safety:** Minor: parent summary only; no study-stress data to third parties; answers flagged as study aids.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-016 Document understanding | absent | S3 storage exists, no text extraction (core/src/storage) |
| CAP-017 Persian OCR and handwriting | absent | #359 lists mistral-ocr-4-0 / cohere-parse-v5; accuracy unmeasured |
| CAP-010 Summarisation | partial | LLM-only |
| CAP-028 Goals and habits | proposed | #326 (business goals), #381 (personal goals) |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-027 Calendar (Jalali) | partial | Jalali libs + DatePicker (web/dashboard/src/lib/jalali.ts); no personal calendar |
| CAP-036 Recurring tasks | partial | engine park/wake scheduler without run creators |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |
| CAP-032 Personal file storage | implemented | core/src/storage, S3 provider, quotas |

**Gap summary:** No file understanding (CAP-016/017 absent) and no per-person scheduler; storage and quotas exist (CAP-032 implemented).

### FLOW-02. Months-long Konkur preparation

**Segments:** IND-02, IND-01, IND-17. **Needs:** NEED-014, NEED-015, NEED-203, NEED-205, NEED-204. **Trigger:** Candidate sets an exam goal date and target rank or field.

```mermaid
flowchart LR
  n020["U Set goal"]
  n021["D Countdown"]
  n022["AI Draft plan"]
  n023["AP Approve"]
  n024["D Daily reminder"]
  n025["U Log test"]
  n026["AI Re-plan weekly"]
  n027["AP Parent summary"]
  n020 --> n021 --> n022 --> n023 --> n024 --> n025 --> n026 --> n027
  style n022 fill:#e8d8ff,stroke:#555,color:#111
  style n026 fill:#e8d8ff,stroke:#555,color:#111
  style n021 fill:#d8f0e0,stroke:#555,color:#111
  style n024 fill:#d8f0e0,stroke:#555,color:#111
  style n023 fill:#ffe8c0,stroke:#555,color:#111
  style n027 fill:#ffe8c0,stroke:#555,color:#111
  style n020 fill:#e0e8ff,stroke:#555,color:#111
  style n025 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Set goal | Exam date, field, hours |
| 2 | D | Countdown | Days left, weeks, mock-test dates |
| 3 | AI | Draft plan | Weak topics first, spaced review |
| 4 | AP | Approve | Activate plan |
| 5 | D | Daily reminder | Block start and log prompt |
| 6 | U | Log test | Scores and error notes |
| 7 | AI | Re-plan weekly | Adjust blocks; explain why |
| 8 | AP | Parent summary | Optional weekly summary |

- **AI reasoning:** Re-balance weekly plan from test trends; explain errors; draft practice sets. **Personal context used:** Test history, error log, sleep and stress notes the user chooses to keep, parent policy.
- **Deterministic operations:** Countdown and Jalali dates, weekly re-plan rules, streaks, reminders.
- **Data stored:** Plan, test scores, error log, weak-topic list. **Approvals:** Weekly plan change; parent weekly summary. **External effects:** Bale/SMS reminders; optional parent message.
- **What fails:** Candidate stops logging; stress or burnout signs; wrong answer from the model on content. **Recovery:** Soft re-engagement after missed days, plan lightening, safety layer signposts crisis resources; model answers cite the textbook page when possible.
- **Step-level failures:** Missed days -> lighter plan; failed delivery -> SMS fallback; model unsure -> says so and cites page.
- **Expected outcome:** A living plan updated weekly from real scores. **Success measure:** Weekly log rate; share of weak topics improved between tests (self-reported). **Cost drivers:** Daily reminders (SMS cost if Bale unavailable); weekly re-plan; practice-question generation.
- **Safety:** Minor-safe tone; no ranking predictions presented as facts; crisis phrases routed to referral (CAP-059).

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-028 Goals and habits | proposed | #326 (business goals), #381 (personal goals) |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-036 Recurring tasks | partial | engine park/wake scheduler without run creators |
| CAP-031 Personal knowledge base (search) | partial | modules/knowledge: FTS5 only, no embeddings |
| CAP-007 Reasoning and problem solving | partial | reasoning models reachable via AvalAI (gotcha: empty small max_tokens) |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |
| CAP-052 Notifications and channels | partial | Bale hub, SMS outbox; Eitaa not built |
| CAP-059 Safety layer: red flags, crisis, referral | proposed | none |
| CAP-014 Image understanding | absent | Message.content is String (core/src/agent/brain.rs) |

**Gap summary:** Goals/habits (CAP-028) proposed only; scheduler partial; no consumer UI.

### FLOW-03. Daily English voice conversation practice

**Segments:** IND-03, IND-05, IND-06, IND-09. **Needs:** NEED-018, NEED-003, NEED-029. **Trigger:** Fixed daily time or user taps practice.

```mermaid
flowchart LR
  n030["D Start session"]
  n031["U Speak"]
  n032["AI Transcribe"]
  n033["AI Reply"]
  n034["AI Speak back"]
  n035["AI Feedback card"]
  n036["D Schedule review"]
  n030 --> n031 --> n032 --> n033 --> n034 --> n035 --> n036
  style n032 fill:#e8d8ff,stroke:#555,color:#111
  style n033 fill:#e8d8ff,stroke:#555,color:#111
  style n034 fill:#e8d8ff,stroke:#555,color:#111
  style n035 fill:#e8d8ff,stroke:#555,color:#111
  style n030 fill:#d8f0e0,stroke:#555,color:#111
  style n036 fill:#d8f0e0,stroke:#555,color:#111
  style n031 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | D | Start session | Timer and last-session recap |
| 2 | U | Speak | English or mixed |
| 3 | AI | Transcribe | STT |
| 4 | AI | Reply | Level-appropriate answer |
| 5 | AI | Speak back | TTS |
| 6 | AI | Feedback card | Top 3 mistakes, 5 words |
| 7 | D | Schedule review | Spaced repetition |

- **AI reasoning:** Converse at level, correct gently, track vocabulary and recurring mistakes. **Personal context used:** Level, goals, mistake log, vocabulary list.
- **Deterministic operations:** Session timer, streak, vocabulary spaced-repetition schedule.
- **Data stored:** Mistake log, vocabulary, optional audio (off by default). **Approvals:** Audio storage opt-in. **External effects:** STT and TTS provider (Iranian provider required on critical path, FD-21: not verified).
- **What fails:** STT misrecognises accent; TTS unavailable; data limit hit. **Recovery:** Fallback to text chat; low-bandwidth mode; show transcript to correct STT.
- **Step-level failures:** STT error -> transcript edit; no audio provider -> text mode; cost cap reached -> pause with notice.
- **Expected outcome:** A 10-minute spoken session with a short feedback card. **Success measure:** Sessions per week; vocabulary retained at 7 days. **Cost drivers:** STT + LLM + TTS per minute; highest cost per minute among flows.
- **Safety:** Audio is personal data: no retention by default; minors need consent.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-011 Voice input (STT) | absent | no audio code; #359 proposes AvalAI STT |
| CAP-012 Voice output (TTS) | absent | no audio code |
| CAP-013 Natural voice conversation | absent | none |
| CAP-008 Translation | partial | LLM-only; no dedicated path |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |
| CAP-028 Goals and habits | proposed | #326 (business goals), #381 (personal goals) |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-004 Persian/English/mixed language handling | partial | Persian normaliser in modules/knowledge; ADR 0004 |

**Gap summary:** Voice stack absent (CAP-011/012/013); no Iranian STT/TTS provider verified in research.

### FLOW-04. Categorise household expenses from receipts

**Segments:** IND-16, IND-17, IND-07. **Needs:** NEED-033, NEED-034, NEED-211, NEED-321. **Trigger:** User photographs a receipt or forwards a bank SMS.

```mermaid
flowchart LR
  n040["U Send receipt"]
  n041["D Redact"]
  n042["AI Extract"]
  n043["U Confirm"]
  n044["D Add to ledger"]
  n045["D Budget check"]
  n046["AI Month summary"]
  n040 --> n041 --> n042 --> n043 --> n044 --> n045 --> n046
  style n042 fill:#e8d8ff,stroke:#555,color:#111
  style n046 fill:#e8d8ff,stroke:#555,color:#111
  style n041 fill:#d8f0e0,stroke:#555,color:#111
  style n044 fill:#d8f0e0,stroke:#555,color:#111
  style n045 fill:#d8f0e0,stroke:#555,color:#111
  style n040 fill:#e0e8ff,stroke:#555,color:#111
  style n043 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Send receipt | Photo, SMS or typed |
| 2 | D | Redact | Card and phone numbers removed |
| 3 | AI | Extract | Merchant, amount, date |
| 4 | U | Confirm | One-tap correction |
| 5 | D | Add to ledger | Toman arithmetic, category total |
| 6 | D | Budget check | Cap warning if exceeded |
| 7 | AI | Month summary | Plain-words insight |

- **AI reasoning:** Extract merchant, amount, date; suggest category; detect anomalies. **Personal context used:** Monthly budget, category rules learned from past corrections.
- **Deterministic operations:** Amount arithmetic in toman, Jalali dates, budget caps, monthly totals, card/phone redaction.
- **Data stored:** Expense ledger, category rules, optional receipt image. **Approvals:** Bulk import and rule changes; sharing with spouse. **External effects:** None required; bank API access is not available (Research C: unverified).
- **What fails:** OCR misreads digits; duplicate entries; unclear merchant. **Recovery:** Show extracted fields for one-tap fix; duplicate detector; totals always computed deterministically, not by the model.
- **Step-level failures:** OCR error -> correction; duplicate -> merge prompt; over budget -> deterministic alert.
- **Expected outcome:** A categorised month with a safe-to-spend figure. **Success measure:** Receipts logged per week; corrections per entry; month-end budget variance. **Cost drivers:** Vision/OCR per receipt; ledger is deterministic and cheap.
- **Safety:** Redact card numbers before model; no bank credentials ever; financial data stays user-visible.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-014 Image understanding | absent | Message.content is String (core/src/agent/brain.rs) |
| CAP-017 Persian OCR and handwriting | absent | #359 lists mistral-ocr-4-0 / cohere-parse-v5; accuracy unmeasured |
| CAP-018 Spreadsheet analysis | absent | none |
| CAP-049 Redaction before model | implemented | core/src/capability/redact.rs (phone, email, card only) |
| CAP-056 Deterministic calculators and ledgers | proposed | none |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |

**Gap summary:** No receipt OCR (CAP-017 absent); no ledger primitive (CAP-056 proposed); redaction implemented for phone, email, card only.

### FLOW-05. Voice message to tasks and reminders

**Segments:** IND-07, IND-08, IND-09, IND-14, IND-16. **Needs:** NEED-022, NEED-200, NEED-004, NEED-026. **Trigger:** User sends a voice note or speaks a to-do list.

```mermaid
flowchart LR
  n050["U Send voice note"]
  n051["AI Transcribe"]
  n052["AI Split into tasks"]
  n053["D Resolve dates"]
  n054["U Confirm"]
  n055["D Create reminders"]
  n056["D Deliver"]
  n050 --> n051 --> n052 --> n053 --> n054 --> n055 --> n056
  style n051 fill:#e8d8ff,stroke:#555,color:#111
  style n052 fill:#e8d8ff,stroke:#555,color:#111
  style n053 fill:#d8f0e0,stroke:#555,color:#111
  style n055 fill:#d8f0e0,stroke:#555,color:#111
  style n056 fill:#d8f0e0,stroke:#555,color:#111
  style n050 fill:#e0e8ff,stroke:#555,color:#111
  style n054 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Send voice note | Colloquial Persian |
| 2 | AI | Transcribe | STT |
| 3 | AI | Split into tasks | Titles, people, dates |
| 4 | D | Resolve dates | Relative to Jalali calendar |
| 5 | U | Confirm | Ambiguous items only |
| 6 | D | Create reminders | Queue with retry |
| 7 | D | Deliver | Bale or SMS at the time |

- **AI reasoning:** Transcribe, split into tasks, resolve relative dates, ask about ambiguity. **Personal context used:** Calendar, contacts, working hours, past task patterns.
- **Deterministic operations:** Date resolution to Jalali, reminder queue, deduplication, delivery retry.
- **Data stored:** Tasks, reminders, optional audio (off by default). **Approvals:** Each task before it is created if date is ambiguous. **External effects:** Bale/SMS delivery.
- **What fails:** Mis-transcription of names and numbers; wrong date. **Recovery:** Show tasks with transcribed source; confirm uncertain dates; undo.
- **Step-level failures:** Name misheard -> shown in confirmation; ambiguity -> asks; delivery failure -> retry then SMS.
- **Expected outcome:** 3-5 tasks with times created from one voice note. **Success measure:** Tasks confirmed without edit; reminders acted on. **Cost drivers:** STT per minute; light LLM parsing.
- **Safety:** Voice is sensitive: no retention by default; other people's names handled carefully.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-011 Voice input (STT) | absent | no audio code; #359 proposes AvalAI STT |
| CAP-019 Audio transcription | absent | #359 STT list |
| CAP-004 Persian/English/mixed language handling | partial | Persian normaliser in modules/knowledge; ADR 0004 |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-027 Calendar (Jalali) | partial | Jalali libs + DatePicker (web/dashboard/src/lib/jalali.ts); no personal calendar |
| CAP-036 Recurring tasks | partial | engine park/wake scheduler without run creators |
| CAP-052 Notifications and channels | partial | Bale hub, SMS outbox; Eitaa not built |
| CAP-049 Redaction before model | implemented | core/src/capability/redact.rs (phone, email, card only) |

**Gap summary:** STT absent; scheduler primitive partial (outbox with retry exists; per-person scheduler planned).

### FLOW-06. Job interview preparation

**Segments:** IND-06, IND-05, IND-03. **Needs:** NEED-029, NEED-027, NEED-031. **Trigger:** User gets an interview invitation.

```mermaid
flowchart LR
  n060["U Paste ad"]
  n061["AI Predict questions"]
  n062["U Draft answers"]
  n063["AI Feedback"]
  n064["D Schedule"]
  n065["AI Mock round"]
  n060 --> n061 --> n062 --> n063 --> n064 --> n065
  style n061 fill:#e8d8ff,stroke:#555,color:#111
  style n063 fill:#e8d8ff,stroke:#555,color:#111
  style n065 fill:#e8d8ff,stroke:#555,color:#111
  style n064 fill:#d8f0e0,stroke:#555,color:#111
  style n060 fill:#e0e8ff,stroke:#555,color:#111
  style n062 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Paste ad | Job ad and CV |
| 2 | AI | Predict questions | Role, company, skills |
| 3 | U | Draft answers | Typed or spoken |
| 4 | AI | Feedback | Strengths, gaps, rewrite |
| 5 | D | Schedule | Practice slots, day-before reminder |
| 6 | AI | Mock round | Question-answer loop |

- **AI reasoning:** Predict questions from the ad, mock interview, feedback on answers. **Personal context used:** CV, experience, target role, earlier practice sessions.
- **Deterministic operations:** Interview countdown, practice schedule, reminder day before.
- **Data stored:** Question set, answers, feedback notes. **Approvals:** Saving feedback to memory. **External effects:** None.
- **What fails:** Generic questions; unrealistic feedback; salary advice unreliable. **Recovery:** Ask for company details; label salary info as unverified.
- **Step-level failures:** Weak ad -> asks user for more; STT unavailable -> text.
- **Expected outcome:** A prepared answer set and two mock rounds. **Success measure:** Mock rounds completed; user confidence rating. **Cost drivers:** LLM tokens; voice mock adds STT/TTS cost.
- **Safety:** No promises about outcomes; no discrimination-prone coaching.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-007 Reasoning and problem solving | partial | reasoning models reachable via AvalAI (gotcha: empty small max_tokens) |
| CAP-009 Writing and rewriting | partial | LLM-only |
| CAP-011 Voice input (STT) | absent | no audio code; #359 proposes AvalAI STT |
| CAP-012 Voice output (TTS) | absent | no audio code |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-021 File generation | absent | none |

**Gap summary:** No voice stack; no job-board integration (Jobinja/JobVision APIs unverified, Research C).

### FLOW-07. Generate a Persian CV

**Segments:** IND-06, IND-03, IND-05, IND-11. **Needs:** NEED-027, NEED-213. **Trigger:** User wants to apply for a job or program.

```mermaid
flowchart LR
  n070["U Provide facts"]
  n071["AI Extract"]
  n072["AI Draft"]
  n073["U Review"]
  n074["D Render PDF"]
  n075["AP Export"]
  n070 --> n071 --> n072 --> n073 --> n074 --> n075
  style n071 fill:#e8d8ff,stroke:#555,color:#111
  style n072 fill:#e8d8ff,stroke:#555,color:#111
  style n074 fill:#d8f0e0,stroke:#555,color:#111
  style n075 fill:#ffe8c0,stroke:#555,color:#111
  style n070 fill:#e0e8ff,stroke:#555,color:#111
  style n073 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Provide facts | Fill or upload old CV |
| 2 | AI | Extract | Structure facts |
| 3 | AI | Draft | Persian and English versions |
| 4 | U | Review | Confirm each claim |
| 5 | D | Render PDF | RTL template |
| 6 | AP | Export | Send or download |

- **AI reasoning:** Structure, rewrite achievements, tailor to ad, produce Persian and English versions. **Personal context used:** Stored credentials and past CVs, preferred tone.
- **Deterministic operations:** Template layout, RTL PDF generation, date formatting (Jalali for Persian, Gregorian for English).
- **Data stored:** CV versions, credentials. **Approvals:** Downloading or sending the CV. **External effects:** File export; optional send via Bale.
- **What fails:** Invented achievements; broken RTL/Latin mixing in PDF. **Recovery:** Highlight AI-added claims for confirmation; preview before export.
- **Step-level failures:** Unverified claim -> flagged; font issue -> alternative template.
- **Expected outcome:** Two polished CV files tailored to a given ad. **Success measure:** CV versions exported; user edits after generation. **Cost drivers:** Small LLM cost; PDF generation deterministic.
- **Safety:** No fabricated experience; ID and phone redacted before AI unless needed.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-009 Writing and rewriting | partial | LLM-only |
| CAP-016 Document understanding | absent | S3 storage exists, no text extraction (core/src/storage) |
| CAP-021 File generation | absent | none |
| CAP-022 Profile and preferences | partial | end_user table, phone sign-in (core/src/end_user.rs); no preferences model |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |
| CAP-032 Personal file storage | implemented | core/src/storage, S3 provider, quotas |

**Gap summary:** No file generation (CAP-021 absent); no document understanding.

### FLOW-08. Understand a rental agreement (with tracking-code note)

**Segments:** IND-07, IND-18, IND-03, IND-11. **Needs:** NEED-129, NEED-130, NEED-232, NEED-212, NEED-234. **Trigger:** Tenant receives or drafts a rental contract.

```mermaid
flowchart LR
  n080["U Upload contract"]
  n081["D Redact"]
  n082["AI Explain clauses"]
  n083["AI Flag risks"]
  n084["D Checklist"]
  n085["AP Approve reminders"]
  n086["U Ask landlord"]
  n080 --> n081 --> n082 --> n083 --> n084 --> n085 --> n086
  style n082 fill:#e8d8ff,stroke:#555,color:#111
  style n083 fill:#e8d8ff,stroke:#555,color:#111
  style n081 fill:#d8f0e0,stroke:#555,color:#111
  style n084 fill:#d8f0e0,stroke:#555,color:#111
  style n085 fill:#ffe8c0,stroke:#555,color:#111
  style n080 fill:#e0e8ff,stroke:#555,color:#111
  style n086 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Upload contract | Photo or PDF |
| 2 | D | Redact | National ID, phone |
| 3 | AI | Explain clauses | Plain words, source text shown |
| 4 | AI | Flag risks | Unusual deposit, penalty, renewal terms |
| 5 | D | Checklist | Dated playbook: tracking code, deposit, dates |
| 6 | AP | Approve reminders | Rent dates, renewal window |
| 7 | U | Ask landlord | Script provided |

- **AI reasoning:** Explain clauses in plain words, flag unusual terms, list questions to ask; no legal advice. **Personal context used:** City, rent and deposit, move-in date, prior contract.
- **Deterministic operations:** Date and amount extraction, deadline ledger, redaction of national ID, checklist from dated playbook.
- **Data stored:** Contract file (user option), key dates, checklist. **Approvals:** Saving contract; setting reminders. **External effects:** None; the tracking-code system is a government portal, no confirmed open API (Research C).
- **What fails:** OCR error; clause misunderstanding; legal claim stated with false certainty. **Recovery:** Show source text beside explanation; mark 'consult a lawyer' for high-risk clauses; playbook dated and cited.
- **Step-level failures:** OCR error -> user fixes; unknown rule -> 'not verified' note; landlord refuses code -> escalation options from playbook.
- **Expected outcome:** Plain-words explanation, red-flag list and dated checklist including how to obtain the tracking code. **Success measure:** Checklist completed; user-reported surprise terms avoided. **Cost drivers:** Long-context summarisation per contract.
- **Safety:** Not legal advice; national ID redacted; rules vary and change, so playbook entries show a verified date. Research E: new Khodnevis and Katib systems replaced the old registry, landlords often resist issuing the code (SECONDARY), and the system accepts only Iranian national IDs (foreign nationals excluded).

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-016 Document understanding | absent | S3 storage exists, no text extraction (core/src/storage) |
| CAP-017 Persian OCR and handwriting | absent | #359 lists mistral-ocr-4-0 / cohere-parse-v5; accuracy unmeasured |
| CAP-010 Summarisation | partial | LLM-only |
| CAP-049 Redaction before model | implemented | core/src/capability/redact.rs (phone, email, card only) |
| CAP-054 Verified and dated playbook knowledge base | proposed | knowledge module could host content; needs human curation |
| CAP-059 Safety layer: red flags, crisis, referral | proposed | none |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-053 Obligation and deadline ledger | proposed | none; builds on scheduler (CAP-026) |

**Gap summary:** No document pipeline; verified playbook KB proposed (CAP-054); obligation ledger proposed (CAP-053).

### FLOW-09. Weekly family meal plan

**Segments:** IND-16, IND-17, IND-22. **Needs:** NEED-110, NEED-101, NEED-109, NEED-033. **Trigger:** Weekly (e.g. Thursday evening) or on request.

```mermaid
flowchart LR
  n090["D Weekly trigger"]
  n091["U Answer 3 questions"]
  n092["AI Compose plan"]
  n093["D Total and scale"]
  n094["D Build list"]
  n095["AP Share list"]
  n090 --> n091 --> n092 --> n093 --> n094 --> n095
  style n092 fill:#e8d8ff,stroke:#555,color:#111
  style n090 fill:#d8f0e0,stroke:#555,color:#111
  style n093 fill:#d8f0e0,stroke:#555,color:#111
  style n094 fill:#d8f0e0,stroke:#555,color:#111
  style n095 fill:#ffe8c0,stroke:#555,color:#111
  style n091 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | D | Weekly trigger | Thursday evening |
| 2 | U | Answer 3 questions | Stock, people, budget |
| 3 | AI | Compose plan | 7 dinners |
| 4 | D | Total and scale | Budget check |
| 5 | D | Build list | Merge and dedupe |
| 6 | AP | Share list | Spouse or note |

- **AI reasoning:** Compose 7 dinners from stock and budget; merge into a shopping list. **Personal context used:** Dietary restrictions, favourite dishes, past ratings, budget.
- **Deterministic operations:** Quantity scaling, budget sum in toman, shopping list dedupe, reminder.
- **Data stored:** Meal plans, ratings, list. **Approvals:** Sending list to spouse or a shop. **External effects:** None (price feeds unverified, Research C).
- **What fails:** Dishes unavailable or prices outdated; allergies missed. **Recovery:** Ask allergens explicitly each first time; label prices as estimates.
- **Step-level failures:** Over budget -> cheaper variant; missing ingredient -> substitution.
- **Expected outcome:** Seven dinners with one shopping list and an estimated cost. **Success measure:** Plans accepted without edit; money saved (self-reported). **Cost drivers:** Small LLM cost.
- **Safety:** Allergy and medical-diet flags; no medical diet claims.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-001 Conversational AI | partial | dashboard owner chat only: web/dashboard/src/routes/agent/+page.svelte; POST /v1/agent/chat |
| CAP-060 Iranian reference datasets | proposed | Jalali code exists; no holiday/occasion/prayer/nutrition data |
| CAP-025 Notes | absent | none |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-056 Deterministic calculators and ledgers | proposed | none |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |

**Gap summary:** No Iranian nutrition or price dataset (CAP-060 proposed).

### FLOW-10. Plan an affordable domestic trip

**Segments:** IND-22, IND-07, IND-17. **Needs:** NEED-119, NEED-142, NEED-118, NEED-120. **Trigger:** User states destination and budget (often before Nowruz).

```mermaid
flowchart LR
  n100["U State trip"]
  n101["AI Draft itinerary"]
  n102["D Budget sum"]
  n103["U Edit"]
  n104["D Checklist"]
  n105["AP Reminders"]
  n100 --> n101 --> n102 --> n103 --> n104 --> n105
  style n101 fill:#e8d8ff,stroke:#555,color:#111
  style n102 fill:#d8f0e0,stroke:#555,color:#111
  style n104 fill:#d8f0e0,stroke:#555,color:#111
  style n105 fill:#ffe8c0,stroke:#555,color:#111
  style n100 fill:#e0e8ff,stroke:#555,color:#111
  style n103 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | State trip | Where, days, budget |
| 2 | AI | Draft itinerary | Stops and order |
| 3 | D | Budget sum | Toman totals |
| 4 | U | Edit | Swap days or stops |
| 5 | D | Checklist | Documents, car, packing |
| 6 | AP | Reminders | Set pre-trip dates |

- **AI reasoning:** Draft itinerary, order stops, flag peak-season constraints. **Personal context used:** Family size, preferences, car papers status.
- **Deterministic operations:** Budget arithmetic, date math in Jalali, car-paper reminder, packing checklist.
- **Data stored:** Trip plan, budget, documents checklist. **Approvals:** Bookings made by the user; links only. **External effects:** Neshan routes (Research C: official routing API, key pricing not read); booking sites are deep links.
- **What fails:** Stale hotel info; no live prices; closed roads. **Recovery:** Show dated sources; say no live pricing; user confirms on booking sites.
- **Step-level failures:** Missing data -> says so and gives estimate range; route issue -> alternative route via Neshan if available.
- **Expected outcome:** A day-by-day itinerary with costs and a checklist. **Success measure:** Trips planned; budget variance (self-reported). **Cost drivers:** LLM and web search.
- **Safety:** No invented availability; travel safety notices flagged.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-006 Web search and research | absent | no search provider in any crate |
| CAP-007 Reasoning and problem solving | partial | reasoning models reachable via AvalAI (gotcha: empty small max_tokens) |
| CAP-029 Projects | proposed | #381 Projects destination |
| CAP-056 Deterministic calculators and ledgers | proposed | none |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-034 Context-aware suggestions | absent | none |

**Gap summary:** No web search (CAP-006 absent); price feeds unverified.

### FLOW-11. Compare products before purchase

**Segments:** IND-07, IND-16, IND-18. **Needs:** NEED-113, NEED-114, NEED-116, NEED-326, NEED-317. **Trigger:** User considers a purchase.

```mermaid
flowchart LR
  n110["U Describe need"]
  n111["AI Shortlist"]
  n112["AI Compare"]
  n113["U Paste prices"]
  n114["D Store"]
  n115["AP Set alert"]
  n110 --> n111 --> n112 --> n113 --> n114 --> n115
  style n111 fill:#e8d8ff,stroke:#555,color:#111
  style n112 fill:#e8d8ff,stroke:#555,color:#111
  style n114 fill:#d8f0e0,stroke:#555,color:#111
  style n115 fill:#ffe8c0,stroke:#555,color:#111
  style n110 fill:#e0e8ff,stroke:#555,color:#111
  style n113 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Describe need | Category, budget |
| 2 | AI | Shortlist | 3 options |
| 3 | AI | Compare | Specs and review summary |
| 4 | U | Paste prices | Current offers |
| 5 | D | Store | Price log |
| 6 | AP | Set alert | Below threshold |

- **AI reasoning:** Compare specs, summarise reviews, give buy-now or wait view. **Personal context used:** Budget, past purchases, warranty records.
- **Deterministic operations:** Price history storage, alerts, warranty date ledger.
- **Data stored:** Wish list, price notes, alerts. **Approvals:** Alert creation. **External effects:** No official Digikala or Torob consumer API (Research C); user pastes links or prices.
- **What fails:** Fake reviews; stale prices; scraping not allowed. **Recovery:** Rely on user-provided prices and links; mark data age; never present scraped data as official.
- **Step-level failures:** No source for price -> asks user; conflicting reviews -> states disagreement.
- **Expected outcome:** A short comparison with a clear recommendation and alert. **Success measure:** Decisions made; alerts triggered. **Cost drivers:** LLM plus search where available.
- **Safety:** No false certainty about price trends; second-hand scam hints.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-006 Web search and research | absent | no search provider in any crate |
| CAP-010 Summarisation | partial | LLM-only |
| CAP-057 Price and rate feed with alerts | proposed | none; sources unverified (research C) |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |

**Gap summary:** No price feed (CAP-057 proposed); no search.

### FLOW-12. Prepare a professional report

**Segments:** IND-07, IND-08, IND-09, IND-10. **Needs:** NEED-020, NEED-023, NEED-021. **Trigger:** User needs a weekly or monthly report.

```mermaid
flowchart LR
  n120["U Provide notes and data"]
  n121["D Compute numbers"]
  n122["AI Draft narrative"]
  n123["U Review"]
  n124["D Render"]
  n125["AP Send"]
  n120 --> n121 --> n122 --> n123 --> n124 --> n125
  style n122 fill:#e8d8ff,stroke:#555,color:#111
  style n121 fill:#d8f0e0,stroke:#555,color:#111
  style n124 fill:#d8f0e0,stroke:#555,color:#111
  style n125 fill:#ffe8c0,stroke:#555,color:#111
  style n120 fill:#e0e8ff,stroke:#555,color:#111
  style n123 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Provide notes and data | Upload |
| 2 | D | Compute numbers | Spreadsheet engine |
| 3 | AI | Draft narrative | Persian formal |
| 4 | U | Review | Edit |
| 5 | D | Render | Template |
| 6 | AP | Send | Approval |

- **AI reasoning:** Structure, summarise, write narrative, highlight numbers. **Personal context used:** Template, audience, tone, earlier reports.
- **Deterministic operations:** Number calculations in a spreadsheet engine, formatting to template.
- **Data stored:** Reports, templates. **Approvals:** Final export and sending. **External effects:** File export.
- **What fails:** Wrong numbers; misread tables. **Recovery:** Numbers computed deterministically and shown; model text cites them.
- **Step-level failures:** Bad table parse -> shows parsed table for confirmation.
- **Expected outcome:** A formatted draft report in the user's template. **Success measure:** Time saved (self-reported); edits after draft. **Cost drivers:** LLM and spreadsheet processing.
- **Safety:** Confidential documents: user controls what leaves; redaction.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-009 Writing and rewriting | partial | LLM-only |
| CAP-010 Summarisation | partial | LLM-only |
| CAP-016 Document understanding | absent | S3 storage exists, no text extraction (core/src/storage) |
| CAP-018 Spreadsheet analysis | absent | none |
| CAP-021 File generation | absent | none |

**Gap summary:** No spreadsheet or document understanding (CAP-016/018 absent); no file generation.

### FLOW-13. Social-media content calendar

**Segments:** IND-12, IND-22, IND-11. **Needs:** NEED-135, NEED-136, NEED-322, NEED-304. **Trigger:** Weekly planning day.

```mermaid
flowchart LR
  n130["D Weekly trigger"]
  n131["U Pick goals"]
  n132["AI Generate ideas"]
  n133["U Edit"]
  n134["D Place on calendar"]
  n135["AP Publish manually"]
  n130 --> n131 --> n132 --> n133 --> n134 --> n135
  style n132 fill:#e8d8ff,stroke:#555,color:#111
  style n130 fill:#d8f0e0,stroke:#555,color:#111
  style n134 fill:#d8f0e0,stroke:#555,color:#111
  style n135 fill:#ffe8c0,stroke:#555,color:#111
  style n131 fill:#e0e8ff,stroke:#555,color:#111
  style n133 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | D | Weekly trigger | Planning day |
| 2 | U | Pick goals | Topics |
| 3 | AI | Generate ideas | Voice-matched |
| 4 | U | Edit | Pick drafts |
| 5 | D | Place on calendar | Jalali dates |
| 6 | AP | Publish manually | Copy or approved channel |

- **AI reasoning:** Generate post ideas, captions and hashtags in the user's voice. **Personal context used:** Voice samples, audience, past performance.
- **Deterministic operations:** Calendar placement in Jalali, reminders, draft storage.
- **Data stored:** Calendar, drafts, voice profile. **Approvals:** Every publish action; publishing off by default. **External effects:** Instagram access in Iran is filtered (Research A); channel posting only through relay or manual copy.
- **What fails:** Generic tone; wrong hashtags; platform blocked. **Recovery:** Drafts never publish automatically; copy-ready text and Bale channel as the supported target.
- **Step-level failures:** Platform filtered -> manual copy; poor tone -> adjust voice profile.
- **Expected outcome:** A week of drafts with captions, ready to copy. **Success measure:** Drafts used; posts per week. **Cost drivers:** LLM; image generation if used.
- **Safety:** No impersonation; copyright awareness.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-009 Writing and rewriting | partial | LLM-only |
| CAP-015 Image generation | absent | none; gpt-image-1 unavailable at AvalAI tier 1 |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-036 Recurring tasks | partial | engine park/wake scheduler without run creators |
| CAP-052 Notifications and channels | partial | Bale hub, SMS outbox; Eitaa not built |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |

**Gap summary:** Content engine (FD-49, planned) is business-side; no personal calendar.

### FLOW-14. Organise a medical-appointment history

**Segments:** IND-19, IND-17, IND-20, IND-16. **Needs:** NEED-042, NEED-043, NEED-104, NEED-209. **Trigger:** User uploads prescriptions, lab results or appointment slips.

```mermaid
flowchart LR
  n140["U Upload papers"]
  n141["D Redact"]
  n142["AI Extract"]
  n143["U Confirm"]
  n144["D Timeline"]
  n145["AP Share"]
  n146["D Reminders"]
  n140 --> n141 --> n142 --> n143 --> n144 --> n145 --> n146
  style n142 fill:#e8d8ff,stroke:#555,color:#111
  style n141 fill:#d8f0e0,stroke:#555,color:#111
  style n144 fill:#d8f0e0,stroke:#555,color:#111
  style n146 fill:#d8f0e0,stroke:#555,color:#111
  style n145 fill:#ffe8c0,stroke:#555,color:#111
  style n140 fill:#e0e8ff,stroke:#555,color:#111
  style n143 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Upload papers | Photos |
| 2 | D | Redact | National ID |
| 3 | AI | Extract | Dates, doctors, medicines |
| 4 | U | Confirm | Fix entries |
| 5 | D | Timeline | Sorted |
| 6 | AP | Share | With family member only |
| 7 | D | Reminders | Next visit |

- **AI reasoning:** Extract dates, doctors, medicines; build a timeline; summarise in plain words. **Personal context used:** Family member profiles, allergies, chronic conditions (explicit consent).
- **Deterministic operations:** Timeline sorting, reminders, redaction, access control per family member.
- **Data stored:** Health records, timeline (strongest consent and retention rules). **Approvals:** Every share; every new family member profile. **External effects:** Paziresh24 appointment booking has a community-listed API only (unverified, Research C).
- **What fails:** OCR errors on prescriptions; wrong drug names; privacy breach. **Recovery:** Never interpret doses; show the original photo; clear delete; red flags routed to a clinician.
- **Step-level failures:** Unreadable handwriting -> asks manual entry; wrong profile -> merge/undo.
- **Expected outcome:** A searchable timeline with next-appointment reminders. **Success measure:** Records organised; reminders acted on. **Cost drivers:** OCR and summarisation per document.
- **Safety:** Health data is highly sensitive (Research D); no diagnosis; consent for any third-party profile.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-016 Document understanding | absent | S3 storage exists, no text extraction (core/src/storage) |
| CAP-017 Persian OCR and handwriting | absent | #359 lists mistral-ocr-4-0 / cohere-parse-v5; accuracy unmeasured |
| CAP-025 Notes | absent | none |
| CAP-031 Personal knowledge base (search) | partial | modules/knowledge: FTS5 only, no embeddings |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-049 Redaction before model | implemented | core/src/capability/redact.rs (phone, email, card only) |
| CAP-044 Privacy and memory management | proposed | #380 'what you know about me' screen |
| CAP-059 Safety layer: red flags, crisis, referral | proposed | none |

**Gap summary:** No OCR; memory/privacy controls proposed (CAP-044); no health-specific consent flow.

### FLOW-15. Turn a personal goal into a recurring plan

**Segments:** IND-03, IND-06, IND-07, IND-22. **Needs:** NEED-204, NEED-205, NEED-315, NEED-321. **Trigger:** User states a goal (learn, save, exercise).

```mermaid
flowchart LR
  n150["U State goal"]
  n151["AI Clarify"]
  n152["AI Break down"]
  n153["AP Approve"]
  n154["D Recurring reminders"]
  n155["U Check in"]
  n156["AI Adjust"]
  n150 --> n151 --> n152 --> n153 --> n154 --> n155 --> n156
  style n151 fill:#e8d8ff,stroke:#555,color:#111
  style n152 fill:#e8d8ff,stroke:#555,color:#111
  style n156 fill:#e8d8ff,stroke:#555,color:#111
  style n154 fill:#d8f0e0,stroke:#555,color:#111
  style n153 fill:#ffe8c0,stroke:#555,color:#111
  style n150 fill:#e0e8ff,stroke:#555,color:#111
  style n155 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | State goal | Free text |
| 2 | AI | Clarify | Make measurable |
| 3 | AI | Break down | Steps and cadence |
| 4 | AP | Approve | Start |
| 5 | D | Recurring reminders | Rules |
| 6 | U | Check in | Done or skipped |
| 7 | AI | Adjust | Weekly |

- **AI reasoning:** Break into steps, propose cadence, adapt on missed check-ins. **Personal context used:** Past goals, free hours, energy patterns.
- **Deterministic operations:** Recurrence rules, streaks, check-in prompts, progress counters.
- **Data stored:** Goal, plan, check-ins. **Approvals:** Starting the plan; changing cadence. **External effects:** Bale/SMS reminders.
- **What fails:** Goal too vague; plan abandoned. **Recovery:** Ask clarifying questions; lighten plan after 3 misses; offer to pause.
- **Step-level failures:** Missed check-ins -> lighter plan; confusion -> restate goal.
- **Expected outcome:** A recurring plan with weekly review. **Success measure:** Check-in rate in weeks 2-4. **Cost drivers:** Cheap: mostly deterministic scheduling.
- **Safety:** No health or diet claims; gentle nudge tone.

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-028 Goals and habits | proposed | #326 (business goals), #381 (personal goals) |
| CAP-036 Recurring tasks | partial | engine park/wake scheduler without run creators |
| CAP-026 Tasks and reminders | partial | outbox with retry (kernel); scheduler planned (PRIMITIVES row 10) |
| CAP-033 Personalised daily briefing | absent | none |
| CAP-052 Notifications and channels | partial | Bale hub, SMS outbox; Eitaa not built |
| CAP-023 Personal memory (inspectable, editable) | proposed | ADR 0016 and #380 describe; no store |

**Gap summary:** Goals and habits (CAP-028) proposed; scheduler partial.

### FLOW-16. Create a personal application through conversation

**Segments:** IND-09, IND-11, IND-16, IND-12. **Needs:** NEED-320, NEED-321, NEED-316, NEED-318. **Trigger:** User asks for a small tool (tracker, calculator, list).

```mermaid
flowchart LR
  n160["U Describe tool"]
  n161["AI Draft spec"]
  n162["D Validate"]
  n163["U Preview"]
  n164["AP Approve"]
  n165["D Run"]
  n160 --> n161 --> n162 --> n163 --> n164 --> n165
  style n161 fill:#e8d8ff,stroke:#555,color:#111
  style n162 fill:#d8f0e0,stroke:#555,color:#111
  style n165 fill:#d8f0e0,stroke:#555,color:#111
  style n164 fill:#ffe8c0,stroke:#555,color:#111
  style n160 fill:#e0e8ff,stroke:#555,color:#111
  style n163 fill:#e0e8ff,stroke:#555,color:#111
```

| # | Type | Step | Detail |
|---|---|---|---|
| 1 | U | Describe tool | Persian description |
| 2 | AI | Draft spec | Fields, views |
| 3 | D | Validate | Against catalog |
| 4 | U | Preview | Try sample data |
| 5 | AP | Approve | Save app |
| 6 | D | Run | Render and store data |

- **AI reasoning:** Translate description to a safe declarative spec; propose fields and views. **Personal context used:** Existing data, preferences, other apps.
- **Deterministic operations:** Spec validation, rendering from catalog components, data storage, permissions.
- **Data stored:** App spec, user's data. **Approvals:** Creation, permissions requested, any external action. **External effects:** None initially.
- **What fails:** Spec ambiguous; unsafe data permission; overly complex request. **Recovery:** Preview first; start with a template; refuse unsafe operations; undo.
- **Step-level failures:** Invalid spec -> explains why; request outside catalog -> suggests nearest template.
- **Expected outcome:** A working tracker the user can edit in conversation. **Success measure:** Apps still used after 14 days. **Cost drivers:** Spec generation is one-time; ongoing cost is deterministic.
- **Safety:** Generated apps cannot call arbitrary code; sandboxed catalog only; this is a vision flow on hold (#380 personal-AI epic, #381 personal-OS vision).

**Capabilities and Karbaft status** (exists vs missing):

| Capability | Status | Audit evidence |
|---|---|---|
| CAP-029 Projects | proposed | #381 Projects destination |
| CAP-039 Personal automations | absent | none |
| CAP-037 Personal agents with approval | partial | engine approvals implemented (ADR 0025); no production roles; #234/#235 open |
| CAP-032 Personal file storage | implemented | core/src/storage, S3 provider, quotas |
| CAP-021 File generation | absent | none |

**Gap summary:** Karbaft UI catalog and engine exist for sites; nothing personal; vision on hold.

## Eight additional flows (data in `data/workflows.csv`)

| ID | Flow | Trigger | Key caps | Safety and gap |
|---|---|---|---|---|
| FLOW-17 | Scam and phishing check | User forwards a suspicious SMS, link, or call description | CAP-058, CAP-059, CAP-010, CAP-049, CAP-001 | Never request secrets; link to official channels. Gap: Scam checker proposed (CAP-058); redaction exists |
| FLOW-18 | Outage (national network only) mode | International connectivity lost or whitelist period | CAP-051, CAP-061, CAP-055, CAP-052, CAP-060 | Do not promise AI quality offline. Gap: No offline mode (CAP-051 absent); local model first-class status unverified |
| FLOW-19 | BNPL and instalment ledger | User adds an instalment purchase | CAP-056, CAP-053, CAP-026, CAP-018 | Not credit advice. Gap: Calculators and ledgers proposed (CAP-056) |
| FLOW-20 | Rental tenancy lifecycle and dates | Tenant moves in | CAP-053, CAP-054, CAP-026, CAP-032 | Not legal advice. Gap: Obligation ledger proposed (CAP-053) |
| FLOW-21 | Freelancer invoice and Moodian reminder | Month end or job completion | CAP-056, CAP-021, CAP-053, CAP-026, CAP-032 | Tax data; user keeps own certificate key. Gap: Karbaft commerce side targets Moodian; no personal invoicing |
| FLOW-22 | Bale shop order handling | Customer message arrives in Bale | CAP-052, CAP-009, CAP-014, CAP-026, CAP-041 | Customer phone numbers are personal data. Gap: Bale hub and shop module exist on business side; personal link missing |
| FLOW-23 | Elder medication reminders | Scheduled medicine time | CAP-012, CAP-026, CAP-047, CAP-052, CAP-055 | No dosage advice. Gap: TTS and caregiver sharing absent |
| FLOW-24 | Safe document share | User needs to send an ID or contract | CAP-063, CAP-049, CAP-047, CAP-038, CAP-032 | National ID handling. Gap: Storage and share links exist (CAP-032 implemented); masking absent |

## Cross-journey observations

- Four capabilities recur in almost every flow: tasks and reminders (CAP-026), personal memory (CAP-023), document understanding with OCR (CAP-016/017) and the safety layer (CAP-059). The first is partial in Karbaft; the other three are proposed or absent (audit).
- Money, dates and deadlines are always deterministic in these flows; the model is used for reading, drafting and explaining. This keeps per-flow AI cost low except voice flows (FLOW-03, FLOW-05, FLOW-18), where STT/TTS cost dominates. Karbaft's only measured AI cost is 37.5-80 toman per assistant message at gpt-4o-mini via AvalAI for the dental-clinic assistant (not a consumer flow); no voice cost is measured.
- Flows that touch government portals (FLOW-08, FLOW-20, FLOW-21) can only remind, explain and deep-link, because Research C confirmed no open API.
- FLOW-18 (outage) is the one flow that depends on an unverified Karbaft target: a first-class local model (project instructions mark it not yet verified, H1).

## Open questions

- Which of the 16 journeys should be prototyped by hand (concierge test) first to measure real demand before any build?
- Which Iranian STT/TTS provider, if any, is acceptable under FD-21 for voice flows (03, 05, 18, 23)?
- Does the personal ledger (FLOW-04, FLOW-19) belong in a kernel primitive or a module? That is for the founder and architecture decisions, not this document.
- How should consent and retention differ for health flows (FLOW-14, FLOW-23) versus finance flows?
- What does the founder want to do about FLOW-16 given #380/#381 are on hold?
- Which Moodian rules apply to natural persons (Research C: not read officially)?

## Sources

- Research C (integrations, official-API status and gaps); Research A (shutdowns, platforms, AI adoption); Research D (minors, health and financial data); Research E (needs evidence; rental tracking code section "Rent/housing").
- `data/capabilities.csv` (Karbaft code audit, `karbaft_status`, `karbaft_evidence`); `data/needs.csv`; `data/need-capabilities.csv`; analysis summary (capability reach).
