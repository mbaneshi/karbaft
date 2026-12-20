# Iran integrations and localisation (یکپارچگی‌ها و بومی‌سازی)

Registry: [`data/integrations.csv`](data/integrations.csv), 74 rows, IDs INT-01..INT-74. It follows the convention of the business registry [`../integrations.csv`](../integrations.csv) (same first eleven columns), plus ten columns for the individual assistant. Evidence is research C (integrations), B (competitors and Persian technology), A (demographics), D (legal and trust) and E (needs evidence), all checked 2026-12-20. Nothing here was tested live: no keys, no calls. Everything architectural is a proposal; the founder has not decided scope, brand or roadmap, and #344 (personal assistant for individuals), #380 (personal-assistant proposal) and #381 (personal OS vision) stay on hold.

## 1. Integration reality (the conclusion first)

[INFERENCE from C, conclusions 1-2]

1. **Official APIs reach our own channels, not the user's accounts in other apps.** The verified, documented APIs are service-level, developer-key APIs: Bale bot, invoices, Rubika bot, Neshan, Kavenegar, Melipayamak, ZarinPal, Zibal, Nobitex market data. Each lets *us* send, route, charge or message. None lets us read a person's Snapp trips, Digikala orders, bank balance, school grades or government record.
2. **The personal data people care about lives behind apps with no public API** (Snapp, Tapsi, Digikala, Torob, Divar consumer side, banks, government portals, school portals). In our registry 49 of 74 rows are `unverified` and 3 are `no`, because C could not confirm them ([counts](#2-summary-by-integration-class)). Do not assume an API exists; do not use unofficial or scraped endpoints (INT-36 is the lone `rejected` row, card-to-card; scraping is listed in each commerce row as a ToS risk).
3. **The realistic integration pattern is five fallbacks**, in order of reliability:

| Fallback | How it works | Examples |
|---|---|---|
| User-entered data | The assistant asks, validates, remembers | Expenses, instalments, exam dates |
| Deep links | We prepare the request, the user finishes it in the app | Snapp ride, Alibaba ticket, portal login page |
| Uploads and share-to-assistant | Photo, PDF, screenshot, pasted SMS or link | Receipts, contracts, Divar ad link, bank SMS paste |
| Reminders and calendar | The assistant owns the *deadline*, not the portal | Vehicle insurance, tax deadlines, exam dates |
| Own reference data | Built in-house, works offline | Jalali calendar, holidays, prayer times, converters (CAP-060, CAP-061) |

4. **Own-able reference data should not depend on scraped community APIs** (C conclusion 3): holidays, prayer times, units and city lists are built in Karbaft and verified yearly.
5. **Foreign channels are optional, relay-only, and assumed blocked inside Iran** (C conclusion 4): Telegram, WhatsApp, Instagram sit behind the ADR 0029 foreign lane and FD-21; Telegram and Instagram are `rejected` for business alerts in the business registry (FD-17a).
6. **National ID, bank, health and tax flows need legal and consent gating before any AI call** (C conclusion 5; see [privacy-and-safety.md](privacy-and-safety.md)).

Consequence for the product [INFERENCE]: the assistant is strongest as a *thinking, drafting, reminding and organising* layer that lives in Bale and a PWA, and weakest as an *agent that acts inside other apps*. NEED-318 (delegating multi-step tasks) must be designed around approval and deep links, not credentials.

## 2. Summary by integration class

Columns: rows per class (`port`), by `official_api`. `yes` = documented public API read in research C, or read by the Karbaft team per the repo (AvalAI endpoints in #359 (AvalAI multimodal proposal), read 2026-12-14; this affects INT-64, INT-70, INT-73, INT-74 which C did not re-read). `own` = our own service or data. `unverified` = nothing designed on it. `no` = none exists or none is lawful to use.

| Class (port) | Rows | yes | own | unverified | no | Headline |
|---|---:|---:|---:|---:|---:|---|
| Messengers (`messenger`) | 8 | 3 | 0 | 5 | 0 | Bale and Rubika bots are real APIs; Eitaa, mini-apps and foreign apps are unverified |
| Maps and transport (`maps`, `transport`) | 6 | 1 | 1 | 4 | 0 | Neshan is the only verified map API; Balad, Snapp, Tapsi unverified |
| Commerce, food, classifieds (`commerce`, `food`) | 7 | 0 | 0 | 6 | 1 | No consumer API at Digikala or Torob; Divar Kenar is business-side |
| Jobs (`jobs`) | 4 | 0 | 0 | 4 | 0 | Nothing verified; use user-forwarded links |
| Payments, banking, tax, identity (`payment`, `banking`, `tax`, `identity`) | 11 | 3 | 0 | 7 | 1 | ZarinPal, Zibal, Bale invoices verified; open banking, Shahkar, Moodian for individuals unverified |
| SMS and voice (`sms`) | 5 | 3 | 2 | 0 | 0 | Kavenegar and Melipayamak read; smsgate and device-SMS are own |
| Government (`gov`) | 3 | 0 | 0 | 3 | 0 | No confirmed third-party API; guide, remind, user logs in |
| Education (`education`) | 4 | 0 | 0 | 4 | 0 | Assume no; reminders and pasted results |
| Health (`health`) | 3 | 0 | 1 | 2 | 0 | Paziresh24 only community-listed; emergency numbers are static data to verify |
| Calendar and reference data (`calendar`) | 4 | 1 | 1 | 1 | 1 | Build in-house; do not rely on time.ir wrappers |
| Market data (`market`) | 3 | 1 | 0 | 2 | 0 | Rates and bourse unverified; Nobitex read but regulatory risk |
| Weather, news, media, travel (`weather`, `news`, `media`, `travel`) | 5 | 0 | 0 | 5 | 0 | Not researched beyond existence |
| AI and speech (`ai`, `stt`, `tts`, `ocr`) | 10 | 3 | 1 | 6 | 0 | AvalAI is the only verified route; local models parked; Iranian ASR/TTS NOT FOUND |
| Storage (`blob`) | 1 | 1 | 0 | 0 | 0 | ArvanCloud S3, already in Karbaft |

Status rule (adapted from the business registry): `candidate` = research shows it is feasible and plausibly useful; nothing is committed. `parked` = unverified, optional, or blocked on a founder decision. `planned` is unused: no individual-product consumer exists yet, and a row leaves `parked` only when `consumer` names a real consumer. `rejected` = not an integration. `onprem` keeps the business meaning: `queue` (waits, resumes), `degrade` (feature off), `local` (no network). Counts: 17 candidate, 56 parked, 1 rejected; onprem 10 queue, 56 degrade, 8 local.

Business-registry overlap (reuse, do not re-integrate): kavenegar, smsgate, avalai, ollama, bale, zibal, zarinpal, arvan_s3, neshan_map (display only), balad, digikala, torob, emalls, divar_ads, divar_chat, basalam, shahkar, iban_inquiry, moadian; `telegram` and `instagram` are rejected there; `eitaa` and `sepal` are unverified there. Provider crate `providers/mellipayamak` exists in the repo but the business `integrations.csv` has no Melipayamak row (a registry gap; #505 (Melipayamak SMS approval)).

## 3. The strongest verified foundation

| ID | Service | What we may rely on (C) | What we may not assume |
|---|---|---|---|
| INT-01 | Bale bot | Telegram-like bot API, token auth, invoices, polling works onprem, 24 h update retention | ToS, business-API tariffs, whether the user's phone number is shared |
| INT-05 | Rubika bot | v3 HTTP API, polling or webhook | Rate limits, ToS |
| INT-10 | Neshan | Routing with traffic, search, geocode; 200,000 toman trial credit for 3 months | Per-call price, key-passing format, offline tiles |
| INT-37 | Kavenegar | send, verify/lookup OTP, TTS call | Tariffs; template approval takes time |
| INT-39 | Melipayamak | Pattern webservice, token auth | Endpoint details (not read) |
| INT-28/29 | ZarinPal, Zibal | Payment APIs; Zibal already used by Karbaft | Fees, individual eligibility, sandbox for ZarinPal |
| INT-64 | AvalAI | OpenAI-compatible chat; STT, OCR, vision per #359 | Persian accuracy of STT/OCR (unmeasured), SLA, upstream privacy |

Distribution evidence [VERIFIED, company-reported, A/B]: Bale reports 64.5M total users and 17.5M monthly users of its AI (Zoomit, 3 Aban 1405). The IT Organisation report (Zoomit, ~17 Mar 2026) counts Bale at 28.7M accounts and 16.19M monthly (A); government-published, accounts not people, and the monthly sum across messengers (124.6M) exceeds internet users (73.8M), so treat as inflated. Competing with a free foreign default (ChatGPT via VPN: about 80% of users use VPNs per Majlis research centre poll, 2024, A) is the real baseline.

## 4. Localisation and requirements (بومی‌سازی)

For each item: what research says (A-E), what Karbaft has today (code audit at `dev` v0.18.13, 94df145d), and the gap. "Proposal" means unvoted by the founder.

| Requirement | Research says | Karbaft has today | Gap / proposal |
|---|---|---|---|
| RTL UI | Persian-first, 68.5% home language Persian, Azeri 11.3%, Kurdish 5.7% (GAMAAN 2024, A, VPN-sampled) | Dashboard `lang="fa" dir="rtl"`; Persian-first rule in CLAUDE.md | Consumer surface absent; other home languages (Azeri, Kurdish) not planned [HYPOTHESIS: later] |
| Mixed Persian-English text | Code-switching LLM error studies NOT FOUND (B) | CAP-004 partial; ADR 0004 | Bidi tests in the quality gate (CAP-004 note) |
| Arabic/Persian letter normalisation | Normalisation barely changed NER in one 2026 study; chat impact NOT FOUND (B, secondary) | `normalize_on_save` fixes ي/ى to ی and ك to ک (Persian only); `search_key` folds ة to ه and أ إ آ to ا | Existing and adequate for search; model prompts are not normalised (proposal) |
| Persian and Arabic digits | Needed for amounts, dates, phone, cards | `persian_digits`, `latin_digits`, redactor and `search_key` accept ۰-۹ and ٠-٩ | Output digit style per user preference (NEED-003) |
| ZWNJ (نیم‌فاصله) | Omission or confusion with space is common in user text (RANLP 2025, B, secondary) | `search_key` strips ZWNJ; text saved as typed | Quality test for model outputs; deterministic repair is a proposal |
| Jalali dates and holidays | LLM Jalali errors NOT FOUND; do conversion in code (B, inference). Holidays: no official API; 26 official holidays computable, Hijri days can be off by one (C) | `jalali.rs`: to/from Jalali, month length, day label; web `jalali.ts`; no holiday data (CAP-027 partial, CAP-060 proposed) | In-house yearly holiday table verified against time.ir (INT-53); never ask the LLM to convert dates (NEED-323) |
| Persian addresses | NOT FOUND in research | No address parser found in `crates/core` (not exhaustively searched) | Free-text address with city list; postal-code validation offline (CAP-061 proposal) |
| Phone numbers | Kavenegar and Bale identify by phone or chat id (C) | `normalize_ir_mobile`, `normalize_international`, `normalize_phone` | Done for mobile; landline and international formats partial |
| Toman and rial | Data price and subscriptions are quoted in toman (A, B) | `ai_invocation` records cost per call; wallet per site | Display toman by default, store rial or integer toman consistently; per-person wallet missing (#446 (per-user wallet and tool execution)) |
| Voice recognition (STT) | Whisper large-v3 zero-shot Persian WER about 24% (vendor), 26-39% fine-tuned; not comparable across sets (B, secondary); Iranian ASR vendors NOT FOUND | None (CAP-011, CAP-019 absent) | Measure on our own accents and noise before any promise (#359 gate); INT-70, INT-71 |
| Text to speech | Foreign vendors only; Iranian TTS NOT FOUND (B) | None (CAP-012 absent); Kavenegar TTS call exists in INT-38 | Local Piper-class voice for offline; elderly use (NEED-108) |
| Handwriting and OCR | Persian OCR datasets exist; VLM handwriting accuracy NOT FOUND (B) | None (CAP-017 absent); #359 lists mistral-ocr-4-0 and cohere-parse-v5 | Publish accuracy numbers before shipping (#359 gate); INT-73 |
| Payment gateways | ZarinPal and Zibal read (C) | Zibal built (CAP-041 partial); ZarinPal provider #517 | Failover adapters (INT-30, INT-31) |
| SMS | Kavenegar read; Melipayamak approved | smsgate built; Kavenegar verify/lookup merged (#563 (Kavenegar one-time code templates)) | Delivery fallback chain exists for OTP; reminders need quotas and costs (CAP-043) |
| Messengers | Domestic messengers grew sharply; Bale has the only AI distribution proof (A, B) | Bale hub built (CAP-052 partial); Eitaa not built | Bale first, Rubika second, Eitaa only if an official API appears |
| Maps | Neshan verified; offline tiles unverified (C) | Map embed only (business registry) | Routing and place search behind an adapter (INT-10) |
| E-commerce | No consumer APIs at Digikala, Torob, Snapp; Divar Kenar business-side (C) | Shop module (business) | Pasted links and deep links only |
| Transport | No developer API at Snapp, Tapsi (C) | none | Deep link; do not use unofficial endpoints |
| Education | No public APIs for Shad, Madreseh, Konkur, universities (C) | none | Reminders and exam-date table |
| Government | No third-party API confirmed; highest privacy (C) | none | Checklists, reminders, forms the user completes; assistant never holds credentials (E inference) |
| Jobs | Nothing verified; Jobvision about 4M members (E) | none | User-forwarded links, CV drafting (NEED-027, NEED-028) |
| Finance information | Rates and bourse sources unverified; scraping fragile (C) | none | Several sources plus cache; user-entered rate as manual override (CAP-057) |
| Domestic cloud | ArvanCloud is the critical path; Anthropic and OpenAI do not list Iran (B, D) | ArvanCloud S3, hosting, CDN; AvalAI | FD-21: Iranian providers on the critical path |
| Local AI providers | AvalAI reseller market active; most wrap foreign APIs; independent frontier model NOT FOUND (B) | AvalAI built | Provider SLA diligence still open (B gap 2) |
| Self-hosted models | Best open weights about 60 vs gpt-4o 72.6 on MELAC; Persian legal 47.3; Persian-tuned small models weaker (B) | `ollama` row parked, untested (H1) | A local server is a failover for cutoffs, not a quality match; measure per task class |
| Low bandwidth and offline | Blackouts Jan 2026 and ~88 days from 28 Feb 2026 (Windscribe via A); ~US$2.25 per 30 GB post-shutdown (OPB, A); mobile speed 57.64 Mbps pre-war (A) | Manifest only, no service worker (CAP-051 absent) | PWA with offline toolbox (CAP-061), queued messages (NEED-330), data-cost mode (NEED-331) |

## 5. Risks by integration (what could go wrong)

| Risk | Evidence | Mitigation (proposal) |
|---|---|---|
| Foreign-API dependence in cutoffs | Aggregators degraded or died in the 2026 shutdowns (B) | Local model failover; queue messages (`onprem=queue`) |
| Foreign upstream sees personal data | AvalAI is Iranian but upstream models are foreign (#359) | Redaction beyond phone/email/card; no sensitive classes online (see privacy doc) |
| Messenger trust deficit | OTF: no Iranian messenger adequate; Eitaa not E2E (D) | Say plainly what Bale sees; offer a PWA path |
| Filtering and whitelisting | Telegram and Instagram blocked; tiered access (C, A) | Keep foreign channels optional and off the critical path |
| Community APIs vanish | holidayapi.ir etc. have no SLA (C) | Own the data |
| Legal gating of ID, bank and tax | Shahkar via licensed intermediaries only (C) | Do not integrate before the lawyer review (D question 2) |
| Sanctions or regulatory risk of crypto and exchanges | Not assessed (C) | Keep Nobitex parked |

## 6. Priority view (hypothesis)

Derived from the registry fields in [`data/integrations.csv`](data/integrations.csv); not a decision. First-wave candidates use only rows that are `yes` or `own`: INT-01 (Bale bot), INT-37 and INT-39 (SMS), INT-10 (Neshan, route and ETA), INT-53 (own reference data), INT-64 (AvalAI), INT-74 (ArvanCloud), INT-28/29 (payments). Capability priority from the matrix analysis agrees: reminders (CAP-026), chat (CAP-001) and notifications/channels (CAP-052) carry the most need-weight (analysis_summary: 44.6%, 40.6%, 22.8%).

## Open questions

- Which Bale terms apply to a consumer assistant (ToS, business-API tariffs, phone-number sharing semantics)? C could not read them.
- Does Eitaa offer an official bot API? No docs were found.
- Are Persian STT, OCR and handwriting accurate enough on our own samples? None of the figures are ours.
- Which Iranian vendors offer ASR/TTS, and under what terms? Not found.
- Can any Iranian open-banking or per-user bank-statement API be used with user consent, and under which licence?
- Do the founder's decisions allow a foreign relay channel for the diaspora segments (ADR 0029), and under which consent rules?

## Sources

- Research C: integration feasibility (all service rows; URLs as cited in the CSV `source` column), checked 2026-12-20.
- Research B: sections 1, 2, 4, 5 (availability, resellers, Persian quality, ASR/TTS/OCR, open models).
- Research A: sections 4-6 (connectivity, shutdowns, messengers, Snapp, VPN).
- Research D: sections 1-3 (localisation law, trust surveys, OTF audit).
- Research E: sections on needs evidence (scams, government portals, budgeting apps, jobs).
- Karbaft code audit: `crates/core/src/text.rs`, `jalali.rs`, `types/phone.rs`, `capability/redact.rs`, `retention.rs`; business registry `../integrations.csv`; `data/capabilities.csv`.
- #359 (AvalAI multimodal proposal), #575 (envelope code, parked), #517 (ZarinPal provider), #505 (Melipayamak approval), #563 (Kavenegar one-time code templates).
