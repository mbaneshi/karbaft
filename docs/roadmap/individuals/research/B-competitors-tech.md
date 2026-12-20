# Research B: Competitive landscape and Persian AI technology (research date 2026-12-20)

Tags: [VERIFIED-source] = I fetched/read the page. [SECONDARY] = reported by a search snippet or a non-primary/marketing/PR source. [INFERENCE] = my reasoning. NOT FOUND = searched, no source.

## 0. Headline findings
1. No major Western assistant officially supports Iran (OpenAI, Anthropic, Google lists all omit Iran). Iranians use them via VPN/resellers; access is account-, payment- and enforcement-fragile. [VERIFIED-source]
2. There is a real, active Iranian reseller/aggregator market (GapGPT, AvalAI, Roboo, Vira, Hooshang, Zigap, Bale AI) paid in rial/toman, almost all wrapping foreign APIs. An Iranian researcher says no independent Iranian frontier model exists. [SECONDARY]
3. Iran experienced an international-internet shutdown (Jan 2026, and still discussed Apr 2026). Aggregators that depend on foreign APIs degrade or die during cutoffs; this is a core product-risk finding. [SECONDARY]
4. Persian quality: closed frontier models lead; best open-weight ~60/100 vs ~72 for GPT-4o on MELAC; Persian-specific tuned models lag. Iranian culture/law/linguistics tasks are the weakest area. [VERIFIED-source]
5. Tokenization: Arabic-script text costs roughly 2x Latin per character on cl100k. No Persian-specific tokens/word figure found. [VERIFIED-source for Arabic; Persian = INFERENCE]

## 1. Availability in Iran of Western/foreign AI

| Service | Status | Evidence |
|---|---|---|
| ChatGPT / OpenAI API | Iran NOT in supported list. Page says an unlisted location means API is not available; account may be blocked; payment methods from unsupported countries cause blocking. Practical access via VPN reported; one forum user (May 2025) reported access without VPN. | OpenAI help "ChatGPT and OpenAI API supported countries and territories", https://help.openai.com/en/articles/7947663-chatgpt-and-openai-api-supported-countries , fetched 2026-12-20, "Updated 18 days ago" (no exact date) [VERIFIED-source]. Forum: https://community.openai.com/t/access-to-chatgpt-from-iran-without-vpn-may-2025-is-access-restored/1250817 [SECONDARY, anecdote] |
| Claude / Anthropic | Iran NOT listed; "Any country or region not listed is unsupported"; policy effective Nov 12, 2026. Reportedly extends restriction to legal entities majority-owned/linked to unsupported regions (Mehr). | https://www.anthropic.com/supported-countries (fetched 2026-12-20) [VERIFIED-source]; ownership clause via Mehr News 22 Aban 1405 (~13 Nov 2026) https://www.mehrnews.com/news/7007979/ [SECONDARY] |
| Gemini / Google AI Studio / API | Iran not in available regions (dev-forum statement); reports of Google restricting new accounts for Iranians. Not confirmed on the official list directly (snippet cut off). | https://ai.google.dev/available_regions ; https://discuss.ai.google.dev/t/request-for-help-google-ai-studio-access-restrictions-for-users-in-iran/191006 ; Mehr article above says Iran absent from OpenAI, Anthropic and Google lists [SECONDARY] |
| Perplexity, Copilot, Grok | NOT FOUND (no official or reliable Iran status). Digikala (Apr 2026) says Copilot gave no access during shutdown. GapGPT resells Perplexity and Grok. | Digikala https://www.digikala.com/mag/connected-ai-models-during-internet-shutdown/ (31 Farvardin 1405 ~ 20 Apr 2026) [SECONDARY] |
| DeepSeek | Uncertain. Author could reach site on phone but login needs Google/Apple account (blocked); previously logged-in users may work. Readers also mention Qwen, Kimi, Grok, Character.AI as working for some. | Digikala, same URL [SECONDARY, unverified comments] |
| Sanctions framing | Mehr: US sanctions do NOT impose a blanket ban on all digital services to Iran; company caution drives the restriction. Open-weight models (Qwen, DeepSeek, Llama, Gemma) with Ollama/vLLM suggested as alternatives. | https://www.mehrnews.com/news/7007979/ [SECONDARY]. Legal conclusion = NOT VERIFIED (not legal advice) |

Usage-share data (conflicting, treat as unreliable): Statcounter AI chatbot share Iran fetched 2026-12-20 shows Perplexity 48.37%, Gemini 25.49%, ChatGPT 16.99%, Claude 9.15% (title says Nov 2026); a search snippet quoted a different cut (ChatGPT 92.57%, Perplexity 4.52%, Claude 1.07%). The two disagree wildly; referrer-based, VPN-biased. https://gs.statcounter.com/ai-chatbot-market-share/all/iran [SECONDARY, low reliability]

## 2. Iranian-made / Iran-targeted assistants and resellers

### GapGPT (gapgpt.ir; gapgpt.app redirects, 301)
- Self-described Persian AI platform; reseller of GPT, Claude, Gemini, DeepSeek, Grok, Perplexity, Midjourney, Veo/Kling/Seedance video. Free tier ("GapGPT 6.2 Lite", DeepSeek Flash, Gemini Flash-Lite, Flux Schnell), limited. Claims "15+ models" (self-reported). Features: voice conversation, file analysis (PDF/Excel/Word/images), web search, custom GPTs, API for developers, mobile app. Payment: rial gateways, logos for Zarinpal, Zibal, SnappPay (4-installment). https://gapgpt.ir/ fetched 2026-12-20 [VERIFIED-source of marketing claims]
- Pricing page (2026-12-20): Eco 219,000 toman/mo; Plus 539,000; Pro 1,699,000; ProMax price not stated (15x Plus quota, video credits 100/week). Plus gives Claude Sonnet, Gemini Flash, Grok, Perplexity, advanced voice, Deep Research, 5-hour quota refill. https://gapgpt.ir/pricing [VERIFIED-source]
- Earlier prices (Apr 2026, Digikala): Plus 400,000, Pro 1,170,000, Org1 899,000, Org2 10,000,000 toman; free service was then paused; reviewer called answers weak and noted foreign APIs. [SECONDARY] So prices rose roughly +35-45% (Plus) in ~8 months [INFERENCE from two sources].
- Jan 2026 (Eghtesad News citing Mehr, 28 Dey 1404): GapGPT rated "active and stable" best during shutdown; pricing "from ~149,000 toman up to ~4M toman/mo". https://www.eghtesadnews.com/ (article 765012) [SECONDARY, headline vs body inconsistent]
- Faradars advertorial comparing to ChatGPT Plus (paid placement, disclaims accuracy): https://blog.faradars.org/گپ-جی-پی-تی/ [SECONDARY, weak]
- User count: NOT FOUND. Reviews/complaints: only Digikala's "weak answers, foreign API"; no app-store review mining done.

### Bale messenger AI (Bale AI)
- Zoomit, 3 Aban 1405 (~25 Oct 2026): 17.5M monthly users of the AI; >400,000 subscriptions; >1M questions/day; 342M total questions; started 2025 (1404). Bale total users >64.5M, 45M sent messages. Features: text and image generation, file creation, content analysis. Pricing: not in article. https://www.zoomit.ir/business/469774-bale-messenger-performance-report-ai/ [VERIFIED-source; figures are company-reported]
- Early launch: built on a GPT-4o-class model, can be added to groups/channels, no VPN (Tabnak). https://www.tabnak.ir/fa/news/1298306/ [SECONDARY]
- Digikala Apr 2026: works during shutdown but answers outdated, pushes subscription. [SECONDARY]
- Relevance: this is the strongest distribution proof that mass-market Iranians use AI inside a super-app they already have.

### AvalAI
- Named active during Jan 2026 shutdown; claims access to GPT-5/Claude 4.5. Eghtesad News (above) [SECONDARY]. (Already Karbaft's LLM provider; do own diligence on SLA.)

### Others (names and status only)
- Hooshang (هوشنگ): best Iranian option per Digikala Apr 2026; web search, image gen; 500,000 toman/mo or 1,350,000 / 3 mo. [SECONDARY]
- Roboo (روبو): chat/image/video/voice, "30+ models" (Cafebazaar listing), asks subscription; price NOT FOUND. https://cafebazaar.ir/app/ir.roboo.pwa [SECONDARY]
- Vira (ویرا): chatbot, image, speech, video; Digikala found it hallucinated (invented a second Raisi term). Zoomit page on Part project: https://www.zoomit.ir/tech-iran/429541-ivira-ai-persian-part [SECONDARY]. Possible link to Part AI: INFERENCE from the URL slug only.
- Zigap (زیگپ): product search, music, weather, currency; slow/dated. Hooshi (هوشی): depends on ChatGPT, failed in shutdown. Okian: free, ~3 h wait. Zarebin "Hooshzi/Shabuf/Boof": mentioned only in reader comments. [SECONDARY]
- Divar: AI shopping assistant, sales assistant (negotiation, repeated messages), smart support. Dates not found. https://digiato.com/iran-technology-news/divar-introduces-ai-shopping-assitant [SECONDARY]
- Rubika, Eitaa, Snapp, Hamrah-e Aval, Irancell AI products: NOT FOUND in searches.
- Many Cafebazaar apps (Hooshvare, Hooshify, Hooshak, Houshio, Hoshan): exist; no reliable counts extracted. [SECONDARY]
- National AI platform (Sharif University, Vice Presidency for Science): beta delivered Aban 1405; 14 features incl. LLM, vision, embeddings, OCR, ASR/TTS, fine-tuning; ~28 companies/universities use it; war damage slowed rollout; public access maybe later; no pricing. Zoomit 18 Azar 1405 (2026-12-09). https://www.zoomit.ir/iran-news/472749-iran-national-ai-platform-development/ [VERIFIED-source]

### Market observations [INFERENCE from above]
- Aggregator pricing (219k-1.7M toman) sits at roughly the price of a monthly mobile plan to several mobile plans; I did not verify income data (NOT FOUND).
- Moat is access + rial payment + Persian UX, not model quality. All are exposed to foreign-API cutoff.
- Dependence on shutdown resilience is a differentiator (local model + Iranian hosting) that none of the sources show anyone solving well.

## 3. Global consumer feature sets and pricing (Notebookcheck, US list, 1 Nov 2026) [VERIFIED-source]
https://www.notebookcheck.net/ChatGPT-vs-Gemini-What-AI-subscriptions-cost-now.1439605.0.html

| Vendor | Tiers (USD/mo) | Notable |
|---|---|---|
| ChatGPT | Free 0; Go 8 (may include ads); Plus 20; Pro 100/200/500 | Plus: projects, scheduled tasks, more Deep Research; Pro: agent, API credits |
| Claude | Free; Pro 20 (17 annual); Max 100; Ultra 200 | Claude Code, Claude in Chrome on Pro+ |
| Gemini | Free; AI Plus 4.99; AI Pro 19.99; AI Ultra 99.99/199.99 | storage bundles (400 GB to 20 TB+), YouTube Premium bundles |
| Perplexity | Pro ~20; Max 200 | from tech-insider/zemith, [SECONDARY], tier names across outlets conflict |
Feature benchmark set (memory, projects, voice, tasks/scheduling, deep research, connectors, canvas/artifacts, image gen, agents) appears across these tiers; per-feature matrix with sources NOT assembled (gap). Counter-point for Iran: ChatGPT Go ($8) and Gemini AI Plus ($4.99) show the global low-price anchor; Iranian resellers charge more than the equivalent in toman terms? NOT FOUND (needs exchange rate source; do not guess).

## 4. Persian language AI quality

### LLM benchmarks
- Open Persian LLM Leaderboard (Part AI + Amirkabir Univ.; HF org opll-org): tasks per secondary description: Part Multiple Choice, ARC Easy/Challenge, MMLU-Pro, AUT Multiple Choice Persian, 40k+ samples. Current rankings NOT FOUND (page not fetched). [SECONDARY]
- MELAC (arXiv 2508.00673, Aug 2025) [VERIFIED-source]: 41 LLMs, 19 datasets. Averages: gpt-4o-2024-08-06 72.61; gemini-2.0-flash 70.68; gpt-4.1 68.98; best open-weight QwQ-32B-Preview 60.37, Qwen3-32B 60.31, gemma-3-27b-it 60.27. Persian-tuned: Hormoz-8B 50.49, PersianMind 35.08, Maral-7B 34.71. gpt-4o 82.25 linguistic, 91.01 commonsense, but 47.27 on Persian legal. Only 1 of 41 models exceeded 50% on Persian/Iran-specific sets. Not assessed: long-form generation, dialogue.
- Khayyam Challenge / PersianMMLU (arXiv 2404.06644): 20,192 four-choice questions, 38 tasks from Persian exams. [VERIFIED-snippet]. Scores NOT extracted.
- Benchmarking open-source LLMs for Persian (arXiv 2510.12807): Gemma2 best (few-shot avg 0.61 vs zero-shot 0.42); NER very weak zero-shot (<=0.13); Persian ~18.7% below English. Paper has internal inconsistencies (my fetch noted); low-moderate reliability. [VERIFIED-source with caveat]
- PersLitEval (arXiv 2605.27015): Persian literature, 4,514 questions; Gemini 2.5 Flash 45.07%, GPT-4o 41.98%, others 30-35%; spelling at chance (25%) zero-shot; 48% of spelling errors hallucinated. Failure modes: semantic nuance, rhetoric, counting, morphology. [VERIFIED-source; single run, no human baseline]
- Dorna (Part AI): 8B open model, Dorna 2 context 8K->128K, Dec 2024; 13B version also announced; base model/license not stated on page. https://digiato.com/iran-technology-news/dorna-llm-gets-updated [SECONDARY]
- Practical implication [INFERENCE]: factual/legal/cultural Iranian tasks are the weak spot; general chat and commonsense are fine on frontier models.

### Failure modes
- ZWNJ (half-space) omission or confusion with spaces is common in user text (RANLP 2025 PerSpaCor paper) https://aclanthology.org/2025.ranlp-1.40 [SECONDARY]. Normalization of ye/kaf and ZWNJ barely changed NER F1 in one 2026 study (AbjadNLP) [SECONDARY]; impact on chat quality NOT FOUND.
- Jalali date errors in LLMs: NOT FOUND (no source). Colloquial vs formal, dialects, code-switching: NOT FOUND as measured results.
- Karbaft implication [INFERENCE]: do deterministic Jalali conversion, normalization and date parsing in code, not in the model.

### Tokenization cost
- cl100k_base: Arabic 1.28 chars/token vs Latin 2.61 (about 2x more tokens per character). arXiv 2510.12389 https://arxiv.org/html/2510.12389v1 [VERIFIED-source for Arabic]. No Persian-specific figure in that paper. Other studies (arXiv 2305.15425 "Language Model Tokenizers Introduce Unfairness Between Languages") exist; Persian number not extracted. Newer tokenizers (GPT-5/Claude) may differ: NOT FOUND for Persian. Recommended: measure own corpus [INFERENCE].

### ASR
- Whisper large-v3 zero-shot on Persian: ElevenLabs benchmark claims 24.0% WER (vendor, dataset unspecified) [SECONDARY]; BuzzASR model card: CER 14.0 (Common Voice 25), 7.18 (FLEURS) [SECONDARY]; fine-tuned large-v3 models on HF show WER ~26-39% on Common Voice splits [SECONDARY]; large-v3-turbo on CV22 fa: 47.2 WER / 26.8 CER [SECONDARY]. Numbers are not comparable (different splits/normalisation). Speechmatics lists Persian STT incl. Dari/Tajik. Iranian ASR vendors: NOT FOUND (search returned only foreign vendors; Sharif national platform lists STT/TTS).
### TTS
- Foreign vendors with Persian: ElevenLabs, Soniox (regions US/EU/JP, not Iran), Azure (2 Iran-accent voices per json2video), Google Cloud TTS; open: Piper; corpus ParsVoice (arXiv 2510.10774); ParsiGo offline CPU TTS (LinkedIn post only). Iranian TTS vendors and pricing: NOT FOUND. [SECONDARY]
### OCR/handwriting
- Persian in a Court (EvalMG 2025) benchmarks GPT-4o, Claude 3.5, Llama 3.2 90B on Persian OCR-QA; scores NOT extracted. Persian Pixel (2026) synthetic OCR dataset; classic OCR datasets Shotor, IDPL-PFOD2, Iranshahr, Sadri. VLM handwriting accuracy: NOT FOUND. [SECONDARY]

## 5. Open-weight models for self-hosting
- Best open on MELAC: Qwen3-32B and QwQ-32B (~60), Gemma-3-27B (~60). Persian-tuned small models far weaker (Hormoz-8B 50.5). [VERIFIED-source]
- VRAM: Gemma 3 27B ~54 GB BF16, ~14.1 GB int4 QAT (fits a 24 GB RTX 3090) per Google https://developers.googleblog.com/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/ [SECONDARY-vendor, VERIFIED-snippet]; third-party estimates ~16 GB (Gemma 3 27B) and ~19 GB (Qwen3 32B) at Q4 [SECONDARY]. Qwen3-32B is Apache 2.0; Gemma uses Google's Gemma license (check terms) [SECONDARY]. Newer Qwen3.6/Gemma 4 exist per 2026 articles; Persian scores for them NOT FOUND.
- Dorna 2 8B open, 128K context (license unconfirmed). Command-R/Aya-Expanse: tested in 2510.12807 (Aya-Expanse weak few-shot NER); no Persian-ranked results extracted.
- Concurrency/throughput costs per user: NOT FOUND.

## Research gaps
1. Official Google/Perplexity/Copilot/Grok/DeepSeek Iran status not confirmed from primary pages.
2. User counts for GapGPT, Hooshang, Roboo, Vira, AvalAI: NOT FOUND; only Bale AI (company-reported).
3. App-store reviews/complaints (Cafebazaar, Myket) not mined; only 1 independent journalist assessment (Digikala).
4. Open Persian LLM Leaderboard live ranking not fetched; PersianMMLU scores not extracted.
5. Persian tokens/word for current tokenizers (GPT-5, Claude, Gemini, Qwen) not measured; run tiktoken-equivalents on a Persian sample.
6. Jalali-date, colloquial, dialect, code-switching LLM error studies: NOT FOUND.
7. Iranian ASR/TTS/OCR vendors, pricing and SLA: NOT FOUND; handwriting VLM accuracy NOT FOUND.
8. Rubika, Eitaa, Snapp, MCI/Irancell AI offerings, Zarebin: NOT FOUND.
9. Income/affordability and USD-toman exchange rate for price comparison: not researched.
10. Dates: several figures come from Persian-calendar articles converted by me (approximate); statcounter data period ambiguous.
11. Legal/sanctions interpretation (OFAC general licenses for consumer software) not researched.
12. Shutdown risk: duration/frequency of international cutoffs in 2026 not quantified.
