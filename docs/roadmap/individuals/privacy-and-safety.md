# Privacy, data and safety matrix (حریم خصوصی، داده و ایمنی)

Registry: [`data/data-categories.csv`](data/data-categories.csv), 17 categories, DATA-01..DATA-17. This document is **research, not legal advice**. Iranian-law statements come only from research D (checked 2026-12-20), which read search extracts, not primary texts: every legal statement carries a tag. All safeguards, retention periods and approval rules are **proposals** for founder review; none changes an existing decision (FD-11 retention, FD-21 Iranian providers, ADR 0025 approvals, the hard rule "redaction before any AI call").

Tags: [VERIFIED] read in a fetched page; [SECONDARY] news, legal-wiki or search extract only; [INFERENCE] my reasoning; [HYPOTHESIS] untested.

## 1. What Iranian law says (as far as research D supports it)

| Topic | Fact | Tag | Source (D) |
|---|---|---|---|
| E-Commerce Law (2003), Art. 58 | Storing, processing or distributing personal data that reveals ethnic or racial origin, beliefs or religion, moral traits, or physical, mental or sexual state without explicit consent is unlawful | [SECONDARY] (legal-wiki text; compare with the Official Gazette) | edalatsara.com Art. 59; wikihoghoogh.net Art. 58 |
| Art. 59 | Processing needs a clear stated purpose, data minimisation, accuracy, and the subject's access, correction and deletion on request | [SECONDARY] | same |
| Art. 60 (with Art. 79) | Medical and health records are governed by a separate regulation | [SECONDARY] | same |
| Penalty | Breach of Arts. 58-59 is a crime, 1-3 years prison | [SECONDARY] | same |
| Personal Data Protection bill (لایحه حفاظت از داده‌های شخصی) | Drafted 2018; a 2019 source says "awaiting review"; 2026 status NOT FOUND; ARTICLE 19 criticised broad state-collection exceptions | [SECONDARY] | article19.org; dlapiper |
| Cyber Crimes Law (2009) | Provider data-retention duties (traffic data at least 6 months; hosting content-change logs 15 days) appear as Arts. 32-33 marked "repealed 1393" and re-enacted as Penal Code Arts. 760-761; sources conflict. Content-crime articles (14-18): text NOT FOUND | [SECONDARY] | davoudabadi.ir; ekhtebar.ir |
| Data localisation | The Supreme Council of Cyberspace ordered foreign messaging apps (2016) to host Iranian users' data in-country; NIN policy favours local hosting; no 2025-26 regulation found | [SECONDARY] | computerworld; Al Jazeera 2024 |
| Cyberspace users' protection bill (طرح صیانت) | Would regulate "effective basic application services" (threshold above 1% of domestic users); criticised by 20+ rights groups; reported postponed in 2021-22; current status NOT FOUND | [SECONDARY] | hrw.org; aljazeera.com |
| National AI Document | A strategy (top-10 country goal by 1412), not a consumer-protection rule | [VERIFIED listing] + [INFERENCE] | rc.majlis.ir |
| Foreign model access | Anthropic lists Iran as unsupported; OpenAI's list rule is "not listed means unsupported", Iran not confirmed; OFAC General License D-2 (2022) scope for generative AI is a legal question | [VERIFIED] for Anthropic; rest [SECONDARY]/[INFERENCE] | anthropic.com/supported-countries; ofac.treasury.gov |
| NOT FOUND | Licensing of AI/chatbot apps; CRA licensing; Shaparak/Enamad prerequisites today; minors' data rules; medical/legal ad rules; Citizens' Rights Charter privacy articles; AI-specific liability | n/a | D gaps |

Project alignment [INFERENCE]: the Karbaft rule "lead and customer data is personal data: retention rule, audit on export, redaction before any AI call" matches the spirit of Arts. 58-59, but whether those articles apply to an AI assistant is a lawyer question.

### The seven questions for a qualified Iranian lawyer (D)

1. Do E-Commerce Law Arts. 58-60 (sensitive data incl. health and religion) apply to an AI assistant, and what consent design satisfies them?
2. Is any licence needed from CRA, the Ministry of ICT, Ershad or the SCC for an AI assistant, chatbot or messaging features? What do Enamad and Shaparak/PSP require (business licence)?
3. What are the data-localisation obligations and the lawful-access and retention duties (Cyber Crimes Law, Penal Code 760-761)?
4. Minors: consent, parental control, age thresholds.
5. Limits on medical, legal, financial, religious and political answers; ad rules for medical and legal services.
6. Sanctions exposure of using any foreign model or service, including through an Iranian reseller.
7. Status of the personal data bill and the users-protection bill.

## 2. Data categories (summary)

Full columns in [`data/data-categories.csv`](data/data-categories.csv). Sensitivity is taken from the highest `privacy_sensitivity` of related needs in [`data/needs.csv`](data/needs.csv) where one applies [INFERENCE].

| ID | Category | Collect by default? | Reaches an LLM provider? | Key rule (proposal) |
|---|---|---|---|---|
| DATA-01 | Identity and account | Phone only | Phone masked; names, national ID not | Never ask for national ID by default |
| DATA-02 | Conversations | Yes (needed for continuity) | Yes, after phone/email/card masking | 90 days default (existing, FD-11); delete-one |
| DATA-03 | Documents and files | Only what the user uploads | OCR would send content to AvalAI and foreign upstream | Per-file consent for AI; no sensitive class online until resolved |
| DATA-04 | Financial | User-entered or pasted | Amounts and descriptions yes | Never bank credentials; amount fields are not masked |
| DATA-05 | Health | Only if the user brings it | Free text yes: NOT redacted today | Opt-in, separate, never auto-saved to memory |
| DATA-06 | Location | City only | Coordinates go to Neshan (our key) | Per-request; no trails |
| DATA-07 | Family and household | Typed names only | Names unredacted | Third parties never consented; no cross-member reads |
| DATA-08 | Children and teens | Minimum; parent-managed | Must not reach foreign upstream with identifying content | Safe mode (CAP-050 absent) |
| DATA-09 | Education records | Pasted only | Pasted text yes | Parent visibility rules for minors |
| DATA-10 | Employment records | Supplied only | Yes | Warn on employer-confidential material |
| DATA-11 | Legal documents | Supplied only | Yes | Highest wrong-inference risk (Persian legal 47.3 on MELAC) |
| DATA-12 | Personal memories | Approved entries only | Snippets in prompts | Show, edit, expire; no silent sensitive saving |
| DATA-13 | Contacts and social graph | Not by default | Names yes | Import only via explicit device permission |
| DATA-14 | Credentials and secrets | Never | Must never | Detect and refuse (not implemented) |
| DATA-15 | Behavioural data | Settings only | Aggregates only | No passive profiling |
| DATA-16 | Voice, photos, video | Per submitted item | Conflict (see 4) | Do not build until resolved |
| DATA-17 | Inferred profile | Not necessary | Wrong inferences | Show every inference; never persist sensitive ones |

## 3. What the current redactor does (code audit)

Source: `crates/core/src/capability/redact.rs` (dev v0.18.13). [VERIFIED by reading the code and CAP-049 evidence]

- **Covered:** Iranian mobile numbers in all digit forms (Latin, Persian ۰-۹, Arabic ٠-٩) with separators, international numbers, email addresses, payment-card digit runs. Placeholders are stable within one `Redactor` (`[PHONE_1]`, `[EMAIL_1]`, `[CARD_1]`), `restore` puts originals back, and `Debug` shows counts only.
- **Not covered:** national IDs (کد ملی), personal names, addresses and postal codes, health text (symptoms, drugs, diagnoses, lab values), IBAN and account numbers, passwords and OTP codes, dates of birth, any image or audio content. CAP-049's own note says "Names, addresses, health text not covered".
- **Consequence:** for an individual assistant most sensitive information is *not* the kind the redactor catches. "Redaction before any AI call" currently means phone/email/card only. Persian-aware named-entity redaction is a hard problem: zero-shot Persian NER is very weak (F1 at most 0.13, arXiv 2510.12807, [VERIFIED with caveat], B), so a model-based redactor cannot be assumed either [INFERENCE].
- **Retention:** agent messages 90 days (FD-11), decided changesets 365 days, telemetry (`ai_invocation`) 400 days; `secure_delete` and WAL truncation on sweep; backups and earlier copies are out of reach (retention.rs, "best effort, no forensic-erasure claim").
- **Export and delete:** `GET /u/account/export` and `POST /u/account/erase` exist for the account only (CAP-045, CAP-046 partial); no per-conversation listing, search or delete-one (CAP-024).

Proposal: before any individual-facing release, widen the redactor to national ID, IBAN, postal code and OTP patterns (deterministic rules), and gate sensitive classes (health, legal, ID documents, voice, photos) by *route* rather than by hoping redaction works (see 5).

## 4. Conflict to resolve: #359 versus #575

| Source | Position |
|---|---|
| #359 (AvalAI multimodal proposal: voice, images, OCR, PDFs through AvalAI) | Send voice, images and documents to AvalAI endpoints; "AvalAI is Iranian but the upstream models are foreign"; redact or mask IDs, card numbers, prescriptions before any call; gate on measured Persian accuracy; attachments by short-lived URL or resized variant, "never originals of sensitive images" |
| #575 (envelope code, parked; handoff 2026-12-20) | "Already decided: personal photos and voice never go to an online model" |
| CAP-014, CAP-011, CAP-017 | Marked with this conflict in the registry |

Reading [INFERENCE]: #359 is written for *business* owners and treats redaction as the safeguard; #575 records a stricter founder decision for *personal* media. For an individual assistant, #575 governs unless the founder changes it. That makes online voice, photo and ID-document features unavailable until a **local** speech/vision/OCR route is proven (the local-model spike in the envelope phase 1 plan; hardware class undecided).

Options for the founder (proposals):

| Option | Effect |
|---|---|
| A. Follow #575 literally | No online OCR/STT/vision for personal media; needs local models; voice and OCR needs (NEED-021, NEED-043, NEED-108, NEED-139, NEED-306) wait for the local spike |
| B. Tiered by data class | Online allowed for low-sensitivity media (e.g. public product photo) after consent; blocked for ID, health, children, documents; requires a classifier that does not exist yet |
| C. Per-user opt-in | The user explicitly accepts a foreign-upstream route for a given item, with a visible warning; weakest trust position |

Foreign upstream exposure applies to **text** too: any prompt through AvalAI reaches a foreign model provider [INFERENCE from #359]. This is a trust and sanctions-exposure question for D question 6, not only for media.

## 5. Provider exposure map (proposal)

| Route | Who sees the data | Use for | Not for |
|---|---|---|---|
| Local or own model on our host | Us only | Health, legal, ID documents, voice, children, memory extraction of sensitive classes (once proven) | Quality-critical Persian legal or cultural facts (weak, B) |
| AvalAI (Iranian reseller, foreign upstream) | AvalAI and the upstream provider | General chat, drafting, translation, summarisation after masking | Anything in DATA-04/05/08/11/16 until the lawyer review |
| Foreign relay (ger, ADR 0029) | Foreign host | Diaspora and creator content, opt-in | Iranian-resident personal data on the critical path (FD-21) |
| Deterministic code | Us only | Jalali dates, validators, converters, calculators (CAP-056, CAP-060, CAP-061) | n/a; prefer this wherever possible |

## 6. Shared devices, family and minors

- **Shared family phones.** Many households share one phone [HYPOTHESIS; no source in A-E]. Proposal: a visible "who am I talking as" switch, PIN or OTP for sensitive areas, no sensitive content in notification previews, default logout after inactivity, and per-person spaces rather than shared chat history.
- **Cross-user isolation.** Karbaft's ADR 0020 keeps one SQLite per business and rejected a shared multi-tenant process. A personal assistant needs a per-person data boundary; whether that is one SQLite per person or a per-person scope inside one is open (kernel and deployment decision, not made here). Existing seams: end_user cookie cannot reach `/v1`; wallet is per site (CHECK id=1), not per person (#446 (per-user wallet and tool execution)).
- **Minors.** Segments IND-23 (teenager, 13-17) and IND-25 (child under 13, via parent) are in the registry. No Iranian rule on minors' data or consent was found (D). Reference only: GDPR Art. 8, UNICEF and UK ICO children's guidance (background, not fetched). Proposals: parent-linked accounts under 13 (NEED-107, NEED-104), safe default mode and parent policy for 13-17 (CAP-050 absent), no long-term profile of minors, no romance or self-harm detail, referral rather than counselling (CAP-059), children's data excluded from foreign upstream.
- **Third parties.** Family details a user types are about people who never consented (DATA-07). Proposal: do not store others' sensitive data as memory.

## 7. Hallucination, overreliance and honest uncertainty

Evidence [VERIFIED, B]: on Persian literature questions, spelling is at chance zero-shot and 48% of spelling errors are hallucinated (PersLitEval, arXiv 2605.27015); Iranian legal tasks are the weakest area (gpt-4o 47.27 on Persian legal, MELAC); a reseller assistant invented a second Raisi term (Digikala review, Apr 2026, [SECONDARY]); GapGPT answers called weak with foreign APIs (same review).

Proposed safeguards: deterministic code for dates, money, arithmetic and ID validation (CAP-056, CAP-061); sourced answers with a date (NEED-326, CAP-006 absent, CAP-054 curated guide); verified corpus for poetry (CAP-062); a visible "I am not sure" mode (NEED-337); stale-information labels; never present a model guess about law, health or money as fact.

## 8. Automated actions with external consequences

Existing machinery: ADR 0025 gives the engine risk tiers (`Never`, `Ask`, `Auto`), approvals that execute as the approving human, exactly-once effects, expiry after `approval_ttl_hours` (default 24) and kill switches (`pause_agents`, `hold_outbox`). Personal-agent capability CAP-037 is `partial`, with no production roles.

Proposed approval rules for individuals:

| Action class | Rule |
|---|---|
| Read-only lookup, draft, reminder to self | Auto, logged (CAP-038) |
| Sending a message in the user's name, scheduling, sharing a document | Ask: show the exact text and recipient before sending |
| Spending money, topping up, paying, signing, filing a government or tax form, deleting data | Ask with a cost or consequence line and a spending cap (CAP-043); never batch-approve |
| Anything with credentials, national-ID inquiries, bank access | Never by the agent; the user acts in the portal (E inference) |
| Medical, legal or safety-relevant actions | Never autonomous |

A visible activity log of what the assistant did on the user's behalf, with undo where possible (NEED-341, CAP-038), is the trust surface.

## 9. Transparent costs, abuse prevention and memory control

- **Costs:** measured cost 37.5-80 toman per assistant message at gpt-4o-mini via AvalAI (dental-clinic assistant, not consumer; analysis_summary). Show spending in toman, a per-person cap and warnings before a metered action (CAP-043, NEED-334); wallet is per site today, per-person missing.
- **Abuse:** SMS OTP abuse, prompt flooding, scraping through the assistant, account sharing. Proposals: rate limits per person and per phone, wallet hold default (5,000 toman exists), OTP fallback chain across providers (smsgate, Kavenegar, Melipayamak), kill switches from ADR 0025, outbound message quotas to protect SMS cost.
- **Memory control:** a single "what I know about you" screen with view, edit, expire, delete (CAP-044, NEED-002, NEED-333); sensitive categories saved only on explicit opt-in (NEED-001 safeguard); regular "is this still true?" prompts; an "incognito" conversation that is not remembered (proposal).

## 10. Safety-sensitive answer domains (proposals)

Needs with `safety_risk` 4 in the registry are the anchor (26 needs). Safeguards are labelled **proposal**; the shared layer is CAP-059 (safety layer: danger warnings, crisis, referral), which applies to every need with `safety_risk` 3 or more (CAP-059 note).

| Domain | Example needs | Iranian-law finding (D) | Proposed safeguards |
|---|---|---|---|
| Medical | NEED-041, NEED-043, NEED-044, NEED-102, NEED-104, NEED-105 | Medical Council: physician oversight required, AI advisory; a regulation was reported as being drafted, status unconfirmed [SECONDARY] | Triage wording not diagnosis; red-flag escalation to 115; drug and dose answers only from a curated source (CAP-054); no auto-saved health memory |
| Legal | NEED-124, NEED-129, NEED-131, NEED-132, NEED-134 | No Bar Association ban or licence rule found; Iranian legal AI services exist as complements [SECONDARY] | Plain-language explanation plus "consult a lawyer" for signing or filing; no drafting of binding documents without review notice; curated rights guide (CAP-054) |
| Financial | NEED-038, NEED-040 | No professional-body rule found (NOT FOUND) | No buy/sell recommendations; scam-pattern rules (CAP-058); deterministic calculators; label rates as delayed and sourced |
| Religious | NEED-311 | NOT FOUND; political/religious answers carry the highest legal exposure for a domestic provider [INFERENCE] | Sourced answers only from a curated library; offer referral to a recognised authority; neutral on contested rulings |
| Political | none in the registry as a top-risk need | Content-restriction law not read; NOT FOUND | Decline or stay neutral and factual; the lawyer must say what is permissible (question 5) |
| Mental health and crisis | NEED-045, NEED-206, NEED-230 | Prevalence: major depression 13.7-16.1% (12-month, ages 15-64, national fact sheet, Shahrivar 1404, [SECONDARY]); no regulation found | Supportive, non-diagnostic tone; crisis detection with referral to verified local helplines (numbers NOT verified in research; a person must verify); no retention by default; no "therapist" claims |
| Minors | NEED-107, NEED-104 | No Iranian rule found | Parent controls, safe mode, referral over counselling (see 6) |
| Safety and fraud | NEED-227, NEED-228, NEED-229, NEED-231, NEED-329 | FATA guidance: SMS and messenger phishing is the dominant fraud, OTP theft empties accounts, hijacked messenger accounts ask contacts for money (E) | Never ask for or store OTP/passwords; scam checker with rules first (CAP-058); published emergency numbers verified before shipping |

## 11. OWASP Top 10 for LLM Applications 2025 mapping

[VERIFIED partial for the list; mapping is INFERENCE.] Source: genai.owasp.org (D section 5).

| OWASP item | Where it bites an individual assistant | Mitigation (proposal) |
|---|---|---|
| LLM01 Prompt injection | Pasted messages, web pages, documents carrying instructions | Treat all user-supplied content as data; no tool use triggered directly by pasted content without confirmation |
| LLM02 Sensitive information disclosure | Memory snippets, family names, redactor gaps (section 3) | Route sensitive classes locally; per-person scope; output filters |
| LLM03 Supply chain | Reseller and upstream model changes, adapters, open-weight licences | Adapters per FD-21; pinned model aliases; licence check (Gemma terms) |
| LLM04 Data and model poisoning | Memory and curated guides edited wrongly | Curation by humans (CAP-054); versioned data (ADR 0016) |
| LLM05 Improper output handling | Model text rendered or executed (links, files, code) | Escape output; no execution of generated code for end users |
| LLM06 Excessive agency | Agent acts with money or messages (section 8) | ADR 0025 tiers; approvals; spending caps |
| LLM07 System prompt leakage | Prompts hold policy and keys | No secrets in prompts; assume prompts are extractable |
| LLM08 Vector and embedding weaknesses | Personal retrieval (CAP-031 FTS5 only today) | Per-person indexes; delete embeddings with the source |
| LLM09 Misinformation | Hallucinated law, health, history (section 7) | Sourced, dated answers; deterministic tools; "not sure" mode |
| LLM10 Unbounded consumption | Prompt flooding, token cost (Arabic-script about 2x Latin tokens on cl100k, B) | Per-person caps, rate limits, wallet holds |

## 12. Trust-deficit mitigations

Evidence [SECONDARY]: ISPA survey for the Ministry of Communications (Khordad 1405 / Jun 2026): 55.9% use both domestic and foreign platforms, 15.6% foreign only, 74.4% use VPNs; trust in news on domestic social networks 30% versus 20% foreign; privacy-specific trust questions NOT FOUND. OTF audit: Eitaa chats not end-to-end encrypted and visible to the backend, none of Rubika, Bale or Eitaa adequate; Filterwatch: domestic messengers have close government ties. A 2018 study of Telegram users: privacy important to most, about half still share sensitive information (D section 3). Conclusion [INFERENCE]: a domestic assistant starts with a trust deficit about state access.

| Mitigation | Status in Karbaft |
|---|---|
| Minimal retention and visible expiry | 90-day chats exist; user-set expiry proposed |
| User-controlled export and deletion | Account-level only today (CAP-045, CAP-046) |
| Local-first or on-prem option | Two deploy targets from one binary (cloud, onprem) in CLAUDE.md; local model unverified (H1) |
| Plain no-sharing statement | Not written; needs legal review |
| Honest description of what Bale, AvalAI and upstream see | Not written; part of onboarding copy |
| Encryption at rest, honest limits | Not verified in this research |
| An option to avoid messengers entirely | PWA path (CAP-051 absent) |

Persian copy proposal for the consent screen (hypothesis, needs testing): «هر چیزی که می‌گویید فقط برای کمک به خود شما استفاده می‌شود. هر وقت خواستید می‌توانید ببینید دستیار چه چیزهایی از شما می‌داند، آن‌ها را ویرایش کنید یا همه را پاک کنید.»

## Open questions

- Does the founder confirm #575 (personal photos and voice never to an online model) as binding for the individual assistant, or open options B or C?
- Which route is acceptable for text prompts that contain health, legal or financial details, given that AvalAI's upstream is foreign?
- Is one SQLite per person acceptable, or must personal spaces live inside one business instance (ADR 0020)?
- Who verifies emergency and helpline numbers before any crisis feature ships?
- What do the seven lawyer questions return, and what is the status of the data-protection bill?
- Should teens (13-17) get their own privacy zone separate from parent view, and what age thresholds apply?

## Sources

- Research D: legal, regulatory and trust (sections 1-5 and "needs a lawyer"), 2026-12-20; URLs as listed there (ARTICLE 19, DLA Piper, edalatsara.com, wikihoghoogh.net, ekhtebar.ir, HRW, Al Jazeera, OTF, Filterwatch, ISPA via Zoomit, OWASP, Anthropic, OFAC).
- Research B: sections 1, 4 (hallucination evidence, MELAC, PersLitEval, NER).
- Research E: sections (j) scams, health/legal/government evidence; prevalence figures.
- Research C: cross-cutting conclusions (consent, legal gating).
- Karbaft code audit: `crates/core/src/capability/redact.rs`, `retention.rs`; `data/capabilities.csv` (CAP-011, 014, 017, 024, 037, 043-046, 049, 050, 059); ADR 0016, 0020, 0025, 0029; #359 (AvalAI multimodal proposal), #575 (envelope code, parked), #380 (personal-assistant proposal, on hold), #446 (per-user wallet and tool execution), #117 (end-user storage and quotas).
