# Onboarding as a product capability (آشنایی و شروع)

Status: PROPOSAL for founder review. Nothing here is built, decided or scheduled; #344 (personal AI assistant for individuals in Iran), #380 (personal-assistant epic) and #381 (personal OS vision) are on hold. Question text lives in [onboarding-question-bank.md](onboarding-question-bank.md) and [data/onboarding-questions.csv](data/onboarding-questions.csv). Companions: [personalization.md](personalization.md), [progressive-disclosure.md](progressive-disclosure.md).

Evidence tags: [VERIFIED] read in a source, [SECONDARY] news or search extract, [INFERENCE] my reasoning from the data, [HYPOTHESIS] untested.

## 1. Why onboarding matters here

Facts from the research that shape the design:

| Fact | Implication | Source |
|---|---|---|
| 32.3% of Iranians 15+ use AI (35.6% not familiar, 32.1% heard the name only); by age 15-29 54.2%, 50+ 16.1%; below-diploma 11.3%; villages 12.4% [VERIFIED]. A newer poll reports 41.6% (different method) [SECONDARY]. Show as a range 32-42%. | Most first-time users do not know what to ask. A blank chat box fails them; examples and suggestions are needed. | research-E section 1 (ISPA Sep 2025, Jun 2026); research-A section 7 |
| Persian-first ChatGPT habit already exists via VPN (ChatGPT ~79-93% of AI users, base unclear) [SECONDARY] | We compete with a free default that has no sign-up wall we must beat. A long onboarding loses to a blank ChatGPT tab. | research-E section 1; research-B |
| Trust: 53.6% high, 25.3% medium, 20.7% low trust in AI [VERIFIED]; domestic messengers have close government ties and weak encryption (OTF audit) [VERIFIED-source]; privacy-specific trust data NOT FOUND | Users may fear a domestic assistant watches them. Early, plain-language privacy control builds trust; asking for personal facts early destroys it. | research-A section 7; research-D section 3 |
| International internet was cut or tiered in Jan 2026 and again after Feb 2026; foreign-API assistants degraded or died [SECONDARY] | Onboarding must work on a domestic-only path and degrade gracefully (queue, retry, light mode). | research-A section 5; research-B |
| Data price after the shutdown ~US$2.25 per 30 GB (Tehran, May 2026) [VERIFIED news] | Light and resumable screens matter; no heavy assets on first visit. | research-A section 4 |
| Sana-style portals list "SMS code not arriving" and unstable internet among common failures [SECONDARY] | A phone-code sign-in is a known failure point; it must not gate the first value. | research-E (Sana row) |
| Measured AI cost 37.5-80 toman per assistant message (gpt-4o-mini via AvalAI, dental-clinic assistant, not a consumer product) [VERIFIED code audit] | Guests and free users cost real money; limits must be explicit and honest. | analysis_summary.md |
| Wallet is per site, not per person; end-user cookie cannot reach `/v1`; no consumer chat UI exists; streaming/cancel absent [VERIFIED code audit] | Everything below assumes work not yet done. This doc designs the experience, not the engineering. | capabilities.csv notes |

## 2. Options compared

| Option | Description | Time to first value | Personalization depth | Trust risk | Drop-off risk | Fit with Iran evidence |
|---|---|---|---|---|---|---|
| A. Immediate chat, no onboarding | Open box, no questions | Seconds | Nothing until the user volunteers context | Low | High on "what do I ask?" (35.6% unfamiliar [VERIFIED]) | Good for trust and cost, poor for novices |
| B. Short structured questionnaire | 5-10 form questions up front | Minutes | Medium | Medium to high (feels like data collection) | High; forms hurt low-literacy and low-trust users [INFERENCE] | Weak |
| C. Conversational onboarding | The assistant interviews you in chat | 1-3 minutes | Medium to high | Medium (a chatty "interrogation" can feel invasive) | Medium; costs AI messages for every new user | Mixed |
| D. Progressive profiling | Ask one thing when a request makes it useful | Seconds | Grows with use; slower to fill | Lowest (asks follow the user's own action) | Lowest | Strong |
| E. Hybrid | A + a few optional cards + D, with an optional C "get to know me" | Seconds | Good and consent-based | Low | Low | Strong |

## 3. Recommendation (proposal)

Option E, built on A and D, with C only as an opt-in. Concretely:

1. The first screen is a working chat plus 4-6 tappable example requests (not an empty box). Value arrives before any question.
2. At most 3 skippable first-visit cards (ONB-001 interests, ONB-002/003 name and register, ONB-029 memory choice), each answerable by a tap.
3. Everything else is progressive profiling (D): a question appears only when the user's own request makes the answer useful.
4. A "بیشتر منو بشناس" (get to know me) button offers conversational onboarding (C) for people who want deeper personalisation; never forced.

Reasoning: (a) novices need examples, not forms [VERIFIED 35.6% unfamiliar]; (b) the incumbent is a free blank chat, so any wall loses [INFERENCE]; (c) trust deficit means asking less, earlier, is safer [INFERENCE]; (d) outages mean the first minute may run offline or on a degraded path, so nothing in the first minute may depend on a long round trip; (e) cost per message means B/C for every visitor is a cost, while D spends tokens only on engaged users. Counter-risks: D under-collects and personalisation stays shallow (mitigated by the day-1 and first-week prompts), and A without any profile means generic answers on day one. Validate with a prototype before committing [HYPOTHESIS].

## 4. The journey

```mermaid
flowchart TD
    V[First visit: web or PWA] --> G{Guest or sign in?}
    G -->|Guest| GC[Guest chat: limited, nothing saved]
    G -->|Sign in| P[Phone number then code]
    P -->|Code arrives| H[Home with example requests]
    P -->|Code fails 2x| F[Fallback: resend, voice call, Bale or Eitaa code, try later]
    F --> H
    GC -->|Wants to save or hits limit| P
    H --> C1[3 skippable cards: interests, name and register, memory choice]
    C1 --> T[First useful task]
    T --> O[First outcome + 'did it help?']
    O --> D1[Day 1: roles, goals, packs offered]
    D1 --> W[First week: briefing, channel, quiet hours]
    W --> R[Returning user: Today view]
    R -->|Life changes or 90 days| RE[Re-onboarding review]
    RE --> R
    R -->|Contextual trigger| PP[Progressive profiling question]
    PP --> R
```

## 5. Stage design

### 5.1 First visit (اولین ورود)
- Mobile-first web or PWA (see research-A for device mix; no native app is assumed). Light by default; pre-cache nothing heavy. Persian RTL and Jalali dates (project hard constraint).
- Screen: a greeting, a text and mic box, and 4-6 example requests drawn from the top needs (e.g. summarise this text, set a reminder, write a polite message, explain an exam topic). Examples come from the authentic prompts in [data/need-prompts.csv](data/need-prompts.csv) [HYPOTHESIS: ranking by real clicks later].
- A one-line plain privacy statement with a link to the privacy centre (CAP-044): what is stored, where (inside Iran), and how to delete. Legal wording needs a lawyer (research-D).
- Offline or slow link: the screen loads text-first; a failed model call shows a retry with the user's text preserved (CAP-051 is absent today; this is a requirement, not an existing feature).

### 5.2 Registration (ثبت‌نام)
- Method: phone number plus one-time code (CAP-040, implemented for web pages only; #563 (Kavenegar one-time codes through an approved template) merged on dev). No password, no email, no national ID.
- Known failure mode: "SMS code not arriving" is a recurring complaint on Iranian portals [SECONDARY, research-E Sana row]. Reliability and cost of Karbaft's own OTP path are NOT MEASURED.
- Cost: Kavenegar's price per message appears in its API example as 120 rials, a single example, tariffs not published on the page read [SECONDARY, research-C Kavenegar row]. Treat as unverified. Each failed attempt costs money, so cap resends and add a cooldown.
- Proposed resilience (all [HYPOTHESIS], need verification of provider support): resend with cooldown; a second SMS gateway (Melipayamak, approved by the founder on 2026-12-18 per research-C); Kavenegar offers a TTS voice-call API (research-C) usable for a voice-read code, which also helps low-literacy and elderly users; a Bale-delivered code for users already on Bale; always "continue as guest" while the code is pending. Per FD-21 the critical path stays on Iranian providers.
- Sign-in must be rate-limited and abuse-resistant (OTP flooding is a cost attack); design in the engineering phase.
- Separate identity from profile: the phone number is an account key, never a profile fact, and is never used for marketing (see personalization.md).

### 5.3 Guest experience (تجربهٔ مهمان)
- Purpose: let a user prove value before giving a phone number, which matters because trust is mixed and SMS can fail.
- Proposal: guest chat with a small honest limit (the number is a cost decision, not set here), no memory, no history after the session, no packs that store data, no file upload, no reminders. Always say what signing in unlocks (save, remind, sync) in one sentence.
- Guests never see sensitive packs (health, finance, caregiving) and the minors gate (ONB-004) still applies.
- Abuse and cost controls for anonymous traffic need design (device-level rate limits). [HYPOTHESIS: guest limit that converts without burning budget; test with a pilot.]

### 5.4 Initial personalisation (shaping the first minute)
Three cards maximum, each a tap, each skippable, none blocking:

| Card | Questions | Why now |
|---|---|---|
| Interests | ONB-001 (12 options, mapped to packs in the question bank) | Changes the first screen and suggestions |
| Name and register | ONB-002, ONB-003 | Persian address is core to feeling understood |
| Memory | ONB-029 (default: ask each time) | Consent must precede the first save |

Accessibility and communication preferences (text size, voice, light data mode, answer length, language) are not a quiz: they are visible toggles on the first screen and in Settings (ONB-007, 008, 009, 010, 011). Role, goal and interest selection is described below.

### 5.5 Role, goal and interest selection
- Interests (ONB-001) are first because they are the lowest-sensitivity, highest-signal question. Roles (ONB-012) and goals (ONB-024) wait until day 1, after value. A person may hold several roles; the model is multi-role (personalization.md).
- Goals are presented as chips drawn from the attribute list (ATT-GOAL-01..14), with a free-text option; a goal object (CAP-028) is created only after the user confirms.
- Packs: selecting an interest offers a pack, which the user activates with one tap (see progressive-disclosure.md). Packs are never auto-activated, especially health (PACK-21), religious (PACK-33), finance (PACK-14, PACK-15) and caregiving (PACK-35).

### 5.6 First useful task (اولین کار مفید)
Instead of "welcome", propose one small task tied to the chosen interest (ONB-045 style suggestion). Examples [HYPOTHESIS: pick from top-priority needs once validated]:

| Interest | First useful task | Capabilities |
|---|---|---|
| Learning | Summarise a paragraph or explain a topic | CAP-001, CAP-010 |
| Work | Rewrite a message politely | CAP-009 |
| Money | Calculate a deadline or instalment | CAP-056 |
| Daily life | Set a reminder with Jalali date | CAP-026, CAP-027 |
| Family | Check whether a link or message looks like a scam | CAP-058 |
| Chat only | Anything the user types | CAP-001 |

The reminders, chat, summarisation and writing capabilities are the top-ranked by weighted reach and priority index (analysis_summary.md); choosing first tasks from them keeps the first minute on high-reach capabilities [INFERENCE from model output, not measured].

### 5.7 First successful outcome
Define success as "the user got a result and used it", not "answered a quiz". Proposal: after the first completed task, show ONB-043 ("did that help?") once; a thumbs-up or a follow-up message counts as a success event. Then offer exactly one next step (e.g. "save this as a reminder", "want a morning summary?") and the day-1 questions. Success definition and metrics are [HYPOTHESIS] pending a pilot.

### 5.8 Day two, first week
- Day 2: a single return hook only if there is an explicit open item (ONB-045); no "we miss you" nagging. Notification channel is asked only when the user creates a reminder (ONB-006).
- Day 1 to 7: ONB-012 roles and ONB-024 goals with ONB-025 and ONB-026; ONB-030 history; ONB-028 daily briefing (opt-in, off by default); ONB-027 quiet hours; ONB-050 offline kit if connection failures were seen.
- Cap: at most one new profile question per session after day 1, and none during an error or a long task.
- First-week check: show "what I know about you" (CAP-044) once so the user sees and can correct the profile, which doubles as a trust moment.

### 5.9 Returning user
Opens on a Today view (progressive-disclosure.md), with continue-where-you-left-off first, not a questionnaire. Profile gaps are filled only through contextual triggers (listed in the question bank).

### 5.10 Re-onboarding when circumstances change (بازنگری)
Triggers: every 90 days, a user-initiated "update my situation", or detected drift (new topics for about three weeks). Asks ONB-046..ONB-050. Rules: never infer a big life change from one message; present a suggestion, never an assumption; expiry for temporary contexts; closing or dropping goals has no guilt or streak language. Transition handling is specified in personalization.md section 4.

## 6. Minors and sensitive contexts
- Age gate ONB-004 routes under-18 users to the guarded path (CAP-050, CAP-059); under-13 (IND-25) only through a parent. Iranian minors' data rules are NOT FOUND, so treat this as conservative [INFERENCE] pending a lawyer (research-D, item 4).
- Medical, financial, religious and caregiving questions are contextual only; their answers default to "do not store".

## 7. Metrics to watch in a pilot (all hypotheses)
Time to first useful result; first-session outcome rate (ONB-043); share who skip each card; code-delivery success rate and cost per verified user; day-2 and day-7 return; share who open the privacy centre. No targets are proposed because no baseline exists.

## Open questions
- What guest limit converts users without exposing unbounded AI cost (37.5-80 toman per message measured on a different product)?
- What is the real OTP delivery rate and cost per verified user on Kavenegar and the second gateway during normal and degraded periods?
- Is a voice-call or Bale-delivered fallback code acceptable under provider terms and cost?
- Should the first-visit cards be skipped entirely for returning devices or shared devices (ATT-DEV-04)?
- Does a domestic-only assistant need a different first-run message during an international cut (honest degraded-mode banner)?
- Who owns the legal wording of the privacy statement and the age gate (Iranian lawyer, research-D)?

## Sources
- research-A-demographics.md sections 4, 5, 7 (data price, shutdown timeline, AI usage by age and education, trust).
- research-B-competitors-tech.md (competitors, shutdown degradation).
- research-C-integrations.md (Kavenegar, Melipayamak rows).
- research-D-legal-trust.md sections 1, 3, 4 (data law, trust, safety domains).
- research-E-needs-evidence.md (AI usage polls, what people ask AI, Sana failures).
- gen/analysis_summary.md (capability reach and priority; code-audit facts).
- data/capabilities.csv, feature-packs.csv, attributes.csv, needs.csv, need-prompts.csv (registry).
