# Iran market research for individuals (پژوهش بازار)

A synthesis of research A–E ([research/](research/)), compiled 2026-12-20 from web sources. **How to read:** `[V]` a page fetched and read; `[S]` secondary (a search-result summary or an outlet relaying someone else's number); `[I]` inference; **NOT FOUND** means no number was located. Primary documents (Statistical Centre of Iran tables, Sanjesh counts, ISPA PDFs) were **not** parsed; Persian outlets (Zoomit, Mehr, Tehran Times, Asriran…) relay most figures. Conflicts are shown as ranges. Nothing here is legal advice or a market-size claim.

## 1. The single most important fact: connectivity is unstable

| Fact | Source | Tag |
|---|---|---|
| Near-total international blackout on 8 Jan 2026; managed restoration and whitelisting from ≈18 Jan | Cloudflare Radar via research A | [V] to 10 Jan, [S] after |
| Full blackout from 28 Feb 2026 for ≈88 days (Windscribe); access began returning ≈27 May 2026 (AP/OPB) | A §5 | [S]/[V] |
| June 2025 shutdown ≈13–25 June (end date disputed 21–25) | A §5 | [S] |
| After return, mobile data ≈US$2.25 per 30 GB (peak ≈$7.50/GB during the shutdown) | AP/OPB via A | [V] |
| A tiered/whitelist model and a paid "Internet Pro" access exist | A | [S] |
| Aggregators depending on foreign APIs were degraded or dead during cut-offs (Eghtesad News, Digikala reports); AvalAI stayed active in January | B | [S] |

**Implication [I]:** a product that stays useful on the national network (Iranian providers, an offline-capable shell, queued actions) is a differentiator, not a feature. It also follows from the existing hard constraint FD-21 (Iranian providers on the critical path) and from NEED-327 (a useful assistant when only the national network works).

## 2. Population and economy

| Item | Value | Source | Tag |
|---|---|---|---|
| Population | 92.6 M (UN-based, DataReportal 2026) vs 85.96 M (Statistical Centre of Iran, Feb 2025) — **conflict, use a range** | A §1 | [V]/[S] |
| Urban share | 78.2% (DataReportal) / ≈77% (SCI) | A §1 | [V]/[S] |
| Median age | 34.0 | A §1 | [V] |
| Aged 60+ | 8.2% (2011 census) up to ≈14% (official quote); projection ≈31% by 1430 | A §1 | [S], conflicting |
| Unemployment, autumn 1404 (Sept–Dec 2025) | 7.8% overall; youth 15–24: 21.5% | SCI via Tehran Times | [V] |
| Female labour-force participation | ≈12–14% | World Bank-modelled | [S] |
| Inflation (point-to-point, Nov 2026) | ≈91% (SCI) vs 74.5% (Central Bank urban series) — **conflict** | A | [S] |
| Housing share of household basket (1402) | ≈42% | A | [S] |
| Konkur 1405 | ≈1.07–1.08 M applicants vs 485,078 seats; 496,806 admitted | A §2 | [S], figures conflict |
| School students | >16.3 M (one report); another says >9 M (narrower scope) | A | [S] conflict |

**NOT FOUND:** disability prevalence; university enrolment by level; informal-work share; smartphone ownership and digital-literacy measures; domestic data prices in rial; provincial breakdowns.

## 3. Digital behaviour

- **Internet users 73.8 M (79.6%), 151 M mobile connections** (DataReportal, Oct–Dec 2025) [V]; social-media user identities 48.0 M (51.8%) [V]. Median speed: mobile 57.6 Mbps, fixed 19.5 Mbps (Ookla, Aug 2025) [V].
- **Domestic messengers** (IT Organisation of Iran, 26 Esfand 1404 ≈17 Mar 2026, via Zoomit) [V]: Rubika 55.5 M monthly active (47.94 M daily), Eitaa 40.4 M (27.14 M), Bale 28.7 M (16.19 M; +159% in 1404). These are government-published account counts; their sum exceeds internet users, so duplication is likely [I].
- **Bale's own report:** 64.5 M users; an AI assistant with **17.5 M monthly users and >1 M questions a day**; payments 5.5 M users; government services (Kalabarg inquiry 14 M, e-prescription 2.67 M) [V, company-reported]. **The super-app-inside-a-messenger pattern is the local norm** [I].
- **Foreign apps still dominate despite filtering:** a state-backed student poll (2024) found Instagram 85.7%, WhatsApp 66.7%, Eitaa 38.4%, Rubika 29.6%, Bale 20.8% [S]. ISPA (Khordad 1405, for the Ministry of Communications): 55.9% use both domestic and foreign platforms, 15.6% foreign only, **74.4% use VPNs** [S]. Telegram, Instagram, YouTube, X, Facebook and TikTok are blocked; WhatsApp status conflicts (unblocked Dec 2024, reported restricted again from Jan 2026) [S].
- **Ride-hailing and food:** Snapp reports 81.5–90.3 M registered *accounts* (not people) and ≈88–90% ride-hail share; Snapp Food 26–37.7 M accounts [V, company-reported]. **NOT FOUND:** Digikala, Divar, Aparat, Tapsi, Neshan, Balad user counts.

## 4. AI adoption and competition

| Fact | Source | Tag |
|---|---|---|
| 32.3% of people aged 15+ use AI tools; 35.6% never heard of them (ISPA phone survey, Sept 2025, n=1,502). Use by age 15–29: 54.2%, 30–49: 31.2%, 50+: 16.1%; by education: graduates >50%, below diploma 11.3%; provincial centres 43.7%, villages 12.4%. Uses: general information >50%, education ≈28%, research ≈27%; 53.6% report high trust in answers | A §7 via Zoomit | [V] |
| A later ISPA face-to-face poll (Khordad 1405, n=4,060) reports 41.6% use; education/skills 44.1% of users, photo/video editing 38.7% | E | [S]; the ChatGPT share is reported inconsistently (78.6% vs 90.3%) |
| ChatGPT ≈90% of AI users (IRNA-based) | A | [S] |
| StatCounter chatbot share for Iran conflicts between cuts (Perplexity 48% in one, ChatGPT ≈92% in the other): **treat as unreliable** | B, E | [S] |
| OpenAI and Anthropic official supported-country lists do not include Iran (fetched 2026-12-20); Anthropic: "any country or region not listed is unsupported" (effective 12 Nov 2026); Mehr (13 Nov 2026) says sanctions are not a blanket ban and the restriction is company caution. Perplexity, Copilot, Grok and DeepSeek status: NOT FOUND from official sources | B | [V]/[S] |
| **Iranian resellers and assistants:** GapGPT resells GPT/Claude/Gemini/Grok/Perplexity/Midjourney: Eco 219k, Plus 539k, Pro 1,699k toman/month (Plus was 400k and Pro 1,170k in Apr 2026, i.e. ≈+35–45% in 8 months); limited free tier; pays via Zarinpal/Zibal/SnappPay. Hooshang 500k toman/month (rated best Iranian option by Digikala). Roboo, Vira, Zigap, Okian, Hooshi (fails when ChatGPT is unreachable), AvalAI, Divar AI assistants. National AI platform (Sharif/Vice Presidency) in beta Aban 1405 (≈28 institutions; public access unconfirmed) | B §2 | [S] |
| An Iranian researcher says **no independent Iranian frontier model exists**: these products are intermediaries on foreign models | B | [S] |
| Global list prices (Notebookcheck, 1 Nov 2026): ChatGPT Free/Go $8/Plus $20/Pro up to $200–500; Claude Pro $20/Max $100/Ultra $200; Gemini AI Plus $4.99/Pro $19.99/Ultra $99.99–199.99 | B §3 | [S] |

**Top reported topics asked of AI (Asriran, Bahman 1404; qualitative, no method):** economic survival (budgeting, buy-or-wait, debts), mental health, relationships and loneliness, politics, migration [E]. Treat as a hypothesis generator, not a measurement.

## 5. Persian language quality and technology

- **MELAC benchmark (41 LLMs):** gpt-4o 72.6, gemini-2.0-flash 70.7, gpt-4.1 69.0; best open-weight QwQ-32B 60.4, Qwen3-32B 60.3, Gemma-3-27B 60.3; Persian-tuned Hormoz-8B 50.5, PersianMind 35.1. Only 1 of 41 models passed 50% on Iran-specific tasks; **gpt-4o scored 47 on Persian legal tasks** [S, B §4].
- **PersLitEval (Persian literature):** Gemini 2.5 Flash 45%, GPT-4o 42%; spelling at chance level; many hallucinated errors [S].
- **ASR:** Whisper large-v3 zero-shot ≈24% WER (ElevenLabs' own benchmark); fine-tuned models 26–39% on Common Voice, not comparable across sources [S]. **Persian TTS:** only foreign vendors found. **OCR and handwriting:** no VLM accuracy figures found.
- **Tokenisation:** Arabic script ≈1.28 characters per token vs 2.61 for Latin on cl100k (≈2× tokens per character); no Persian-specific figure found [S].
- **Known failure modes:** ZWNJ (نیم‌فاصله), ی/ک forms, Jalali dates, dialect and code-switching are documented anecdotally; studies on Jalali and dialect NOT FOUND. **Proposal [I]:** do Jalali conversion and normalisation in code, not in the model. Karbaft already has this (`crates/core/src/jalali.rs`, the Persian normaliser in the knowledge module).
- **Self-hosting:** Gemma 3 27B ≈14 GB at int4 (Google's figure; third parties estimate 16–19 GB for Gemma 3 27B and Qwen3-32B at Q4), Qwen3-32B is Apache 2.0, Dorna 2 (8B) is open with licence unconfirmed [S]. Whether any of these is good enough in Persian for a consumer product is **unmeasured**.
- **AvalAI in the repo:** the only measured unit cost is 37.5–80 toman per assistant message (mean ≈45) on gpt-4o-mini, from the production ledger of a dental-clinic assistant; token counts were not recorded [measured, Karbaft].

## 6. Everyday pain evidence (research E)

- **Inflation and budgeting** is the top reported stress; buy-now-pay-later has grown: >5 M active users, ≈75,000 bn toman market, average credit 4–5 M toman (Techrasa via Zoomit) [S].
- **Admin portals** are a repeated pain: SMS codes not arriving, slow Sana (judicial e-notification) registration, national-ID gating [S]. **Rental tracking codes** (Khodnevis/Katib): landlords refuse to issue them (reasons reported: tax on vacant homes, the code being needed for the housing-deposit loan) [S].
- **Freelancers:** the obstacle is *getting paid*, not finding work; PayPal, Payoneer and Stripe are blocked, so intermediaries, exchanges or crypto are used [S].
- **Phishing and fraud:** SMS and messenger links themed on subsidies, fuel quotas, free mobile credit and zakat al-fitr, and hijacked messenger accounts asking contacts for money; the cyber police (FATA) repeat that nobody legitimately asks for an SMS code [S].
- **Study abroad:** IELTS testing in Iran stopped on 31 Jan 2026, creating demand around substitutes and logistics [S].
- **Platform scale:** Jobvision ≈4 M job seekers (interview); Ponisha ≈1 M users (1402); Sajam 47.5 M registrations but ≈2 M truly active [S].

**NOT FOUND** (no usable evidence): Paziresh24 volumes, Tapsi/Jobinja/Karlancer counts, language-learning and Noor/SID/Civilica usage, drug/diet/fitness apps, cooking and school-parenting support, passports and military service, Hafez-fal demand, password hygiene, individual-tax pain, real shared Persian prompts.

## 7. Language and region

GAMAAN 2024 home-language survey (raw n=58,015, online sample) [V]: Persian 68.5%, Azeri/Turkic 11.3%, Kurdish 5.7%, Luri/Bakhtiari 4.3%, Gilaki 1.8%, Mazandarani 1.5%, Baluchi 1.4%, Arabic 0.9%. Whole-population mother-tongue estimates put Persian lower (≈50–63%) [S]. **Implication [I]:** Persian-first is right for the interface, but a non-trivial share of users may think in another language; speech and dialect handling is a quality risk (ATT-REG-03).

## 8. What this does *not* tell us

No consumer demand, willingness-to-pay, acquisition cost, retention or conversion figure exists for a Persian personal assistant. Everything in [prioritization.md](prioritization.md) about those is a hypothesis to be tested by [validation-plan.md](validation-plan.md).

## Open questions

- Can ISPA primary reports and SCI tables be obtained to replace relayed figures?
- Is there any public data on prompts actually asked by Iranians (GapGPT or AvalAI aggregate statistics, Virgool and Telegram prompt posts)?
- How long and how often were the 2026 shutdowns, in a form we can design around?

## Sources

[research/A-demographics.md](research/A-demographics.md), [research/B-competitors-tech.md](research/B-competitors-tech.md), [research/E-needs-evidence.md](research/E-needs-evidence.md), [research/D-legal-trust.md](research/D-legal-trust.md); every URL and date is in those files.
