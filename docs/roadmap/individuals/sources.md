# Sources (منابع)

All external facts in this folder trace to the five research files below, each of which lists its URLs, dates and an evidence tag per claim ([V] read, [S] secondary, [I] inference, NOT FOUND). Primary publications (Statistical Centre of Iran, Sanjesh, ISPA PDFs, Shaparak/CRA texts) were **not** parsed; many figures are relayed by Persian outlets. Re-check any number against its primary source before quoting it publicly.

| File | Scope | Compiled | URLs |
|---|---|---|---|
| [A-demographics](research/A-demographics.md) | Demographics, economy, education, connectivity and shutdowns, platforms, AI adoption, language | 2026-12-20 | 27 |
| [B-competitors-tech](research/B-competitors-tech.md) | Availability of global assistants in Iran, Iranian assistants and resellers, global pricing, Persian quality benchmarks, ASR/TTS/OCR, self-hosting | 2026-12-20 | 23 |
| [C-integrations](research/C-integrations.md) | Official-API feasibility for ~60 services | 2026-12-20 | 15 |
| [D-legal-trust](research/D-legal-trust.md) | Personal-data law, AI policy, sanctions/ToS, user trust, safety domains, reference standards | 2026-12-20 | 39 |
| [E-needs-evidence](research/E-needs-evidence.md) | Everyday needs by domain with usage numbers | 2026-12-20 | 26 |

## Karbaft sources (internal)

- Code audit of `dev` @ 94df145d (release v0.18.13) → `karbaft_status` and `karbaft_evidence` in [data/capabilities.csv](data/capabilities.csv); key files: `crates/core/src/wallet.rs`, `crates/core/src/capability/ai.rs`, `crates/core/src/capability/redact.rs`, `crates/core/src/end_user.rs`, `crates/providers/openai_compat/src/lib.rs`, `crates/engine/`, `crates/modules/knowledge`, `web/dashboard/src/routes/agent/+page.svelte`.
- Method: [../README.md](../README.md), [../matrix.csv](../matrix.csv), [../integrations.csv](../integrations.csv); ADRs 0004, 0016, 0019, 0020, 0023, 0025, 0028, 0029; `KERNEL.md`; `docs/PRIMITIVES.md`; `docs/metrics.md`; `docs/business/2026-12-10-pricing-proposal.fa.md`.
- Issues and PRs: see [related-issues.md](related-issues.md).

## External URLs by research file

The complete, tagged list lives inside each research file; the unique URLs are:

### A-demographics

- https://aljazeera.com/news/2026/4/20/iran-expands-limited-internet-access-but-restrictions-remain-for-most
- https://aljazeera.com/news/2026/6/5/red-meat-is-a-dream-iran-inflation-hits-highest-level-since-world-war-ii
- https://amar.org.ir/Portals/2/Statistics/LFS-Spring
- https://blog.cloudflare.com/iran-protests-internet-shutdown
- https://blog.cloudflare.com/q2-2025-internet-disruption-summary/
- https://datareportal.com/reports/digital-2026-iran,
- https://en.eghtesadonline.com/en/news/2002053/housing-costs-in-iran-twice-as-high-as-in-europe
- https://filter.watch/wp-content/uploads/sites/2/2026/01/Iran-Internet-Shutdown-Technical-Analysis-January-2026.pdf
- https://gamaan.org/wp-content/uploads/2026/02/GAMAAN-Media-Survey-2023-English.pdf;
- https://gs.statcounter.com/ai-chatbot-market-share/all/iran
- https://mei.edu/publications/what-irans-emerging-demographic-tsunami-means-tehran
- https://report.az/en/region/iran-s-population-approaches-86-million,
- https://results.gamaan.org/en/question/spoken-language-home-2024;
- https://snn.ir/fa/news/1464479/...
- https://tejaratnews.com/...
- https://tomsguide.com/computing/vpns/80-percent-of-iranians-are-using-vpns-to-access-the-internet-but-could-government-restrictions-loosen
- https://windscribe.com/censormap/iran;
- https://www.euronews.com/business/2026/06/30/irans-inflation-spiral-deepens-as-rial-slides-and-tensions-rise
- https://www.mehrnews.com/news/6755022
- https://www.opb.org/article/2026/05/28/iranians-are-back-online-after-a-monthslong-shutdown/
- https://www.tehrantimes.com/news/522381/aging-rate-in-iran-exceeds-global-average
- https://www.tehrantimes.com/news/523774
- https://www.theglobaleconomy.com/Iran/elderly_population/
- https://www.zoomit.ir/business/469774-bale-messenger-performance-report-ai/
- https://www.zoomit.ir/tech-iran/445074-snapp-superapplication-annual-report-1403/
- https://www.zoomit.ir/tech-iran/448208-ispa-survey-social-media-ai-usage-iran-1404/
- https://www.zoomit.ir/tech-iran/458104-digital-ecosystem-development/

### B-competitors-tech

- https://aclanthology.org/2025.ranlp-1.40
- https://ai.google.dev/available_regions
- https://arxiv.org/html/2510.12389v1
- https://blog.faradars.org/گپ-جی-پی-تی/
- https://cafebazaar.ir/app/ir.roboo.pwa
- https://community.openai.com/t/access-to-chatgpt-from-iran-without-vpn-may-2025-is-access-restored/1250817
- https://developers.googleblog.com/gemma-3-quantized-aware-trained-state-of-the-art-ai-to-consumer-gpus/
- https://digiato.com/iran-technology-news/divar-introduces-ai-shopping-assitant
- https://digiato.com/iran-technology-news/dorna-llm-gets-updated
- https://discuss.ai.google.dev/t/request-for-help-google-ai-studio-access-restrictions-for-users-in-iran/191006
- https://gapgpt.ir/
- https://gapgpt.ir/pricing
- https://gs.statcounter.com/ai-chatbot-market-share/all/iran
- https://help.openai.com/en/articles/7947663-chatgpt-and-openai-api-supported-countries
- https://www.anthropic.com/supported-countries
- https://www.digikala.com/mag/connected-ai-models-during-internet-shutdown/
- https://www.eghtesadnews.com/
- https://www.mehrnews.com/news/7007979/
- https://www.notebookcheck.net/ChatGPT-vs-Gemini-What-AI-subscriptions-cost-now.1439605.0.html
- https://www.tabnak.ir/fa/news/1298306/
- https://www.zoomit.ir/business/469774-bale-messenger-performance-report-ai/
- https://www.zoomit.ir/iran-news/472749-iran-national-ai-platform-development/
- https://www.zoomit.ir/tech-iran/429541-ivira-ai-persian-part

### C-integrations

- https://aladhan.com/prayer-times-api
- https://aljazeera.com/news/2026/4/20/iran-expands-limited-internet-access-but-restrictions-remain-for-most
- https://apidocs.nobitex.ir/
- https://docs.bale.ai/
- https://eitaayar.ir/
- https://github.com/Hameds/APIs-made-in-Iran
- https://github.com/divar-ir/kenar-docs
- https://help.zibal.ir/
- https://kavenegar.com/rest.html
- https://li.neshan.org/
- https://melipayamak.com/api
- https://rubika.ir/botapi
- https://windscribe.com/censormap/iran
- https://www.github.com/Jooyeshgar/moadian
- https://www.zarinpal.com/docs/apiDocs/

### D-legal-trust

- https://cissm.umd.edu/sites/default/files/2026-02/2025-Oct.-CISSM-Trend%20Tables%20FINAL.pdf
- https://davoudabadi.ir/page/1782495/نگهداری-داده‌ها
- https://edalatsara.com/rules/قانون-تجارت-الکترونیکی/ماده-59
- https://filter.watch/english/2024/12/17/investigative-report-december-iranian-messaging-apps/
- https://genai.owasp.org/resource/owasp-top-10-for-llm-applications-2025/
- https://help.openai.com/en/articles/5347006-openai-api-supported-countries-and-territories
- https://iranintl.com/en/202410135352
- https://ofac.treasury.gov/recent-actions/20220923
- https://opentech.fund/wp-content/uploads/2024/12/Phase_II_Iranian_Msgs_Apps_Report.pdf
- https://rc.majlis.ir/en/law/show/1799928
- https://techora.ru/news/iran-vvodit-mnogourovnevyy-dostup-k-seti-2026-05-14
- https://wikihoghoogh.net/wiki/ماده_58_قانون_تجارت_الکترونیکی
- https://www.aljazeera.com/news/2021/7/26/under-pressure-iranian-mps-postpone-internet-restriction-bill
- https://www.aljazeera.com/news/2024/2/24/iran-unveils-plan-for-tighter-internet-rules-to-promote-local-platforms
- https://www.anthropic.com/news/updating-restrictions-of-sales-to-unsupported-regions
- https://www.anthropic.com/supported-countries
- https://www.article19.org/fa/resources/iran-parliaments-protection-bill-will-hand-over-complete-control-of-the-internet-to-authorities/
- https://www.article19.org/resources/irans-draft-data-protection-act-too-little-but-not-too-late
- https://www.article19.org/wp-content/uploads/2019/06/Legal-Analysis-of-Draft-Data-Protection-Act.pdf
- https://www.biometricupdate.com/202503/iran-rolls-out-ai-platform-prototype-amid-facial-recognition-surveillance-accusations
- https://www.computerworld.com/article/1669787/iran-orders-messaging-apps-to-store-data-of-in-country-users.html
- https://www.dlapiperdataprotection.com/?c=IR&t=law
- https://www.ekhtebar.ir/آیین‌نامه-جمع‌آوری-و-استنادپذیری-ادله-الکترونیکی
- https://www.ekhtebar.ir/قانون-تجارت-الکترونیکی/
- https://www.ekhtebar.ir/کوشا-برای-ایجاد-سامانه‌های-خدمات-حقوق/amp/
- https://www.govinfo.gov/content/pkg/FR-2022-10-13/pdf/2022-22233.pdf
- https://www.hamshahrionline.ir/news/1042637
- https://www.hrw.org/news/2022/03/17/iran-human-rights-groups-sound-alarm-against-draconian-internet-bill
- https://www.mehrnews.com/news/5264137/
- https://www.ndss-symposium.org/wp-content/uploads/2018/07/usec2018_04-1_Vaziripour.pdf
- https://www.radiofarda.com/a/iran-establish-organization-ai/33018654.html
- https://www.recordedfuture.com/research/iran-ai-asymmetric-playbook
- https://www.taadolnewspaper.ir/fa/news/396044/
- https://www.zoomit.ir/pr/465017-tarazoo-legal-ai-consultation/
- https://www.zoomit.ir/pr/471179-ai-chatbots-medical-advice-risks/
- https://www.zoomit.ir/report/463566-ispa-survey-iranian-attitudes-toward-internet-filtering/
- https://www.zoomit.ir/tech-iran/368051-most-businesses-enamad-do-not-have-license/
- https://www.zoomit.ir/tech-iran/377159-parliament-chief-warn-central-bank-economy-ministry/
- https://www.zoomit.ir/tech-iran/424311-national-document-of-artificial-intelligence/

### E-needs-evidence

- https://bimeh.com/mag/car-history-check/
- https://cafebazaar.ir/app/mobi.raimon.SayAzan
- https://digiato.com/article/2022/06/04/instagram-market-32-thousand-billion-tomans
- https://digiato.com/article/2022/08/30/the-number-of-doctor-doctor-appointments-reached-6-million
- https://digiato.com/iran-technology-news/snapp-food-report-1404
- https://ecoiran.com/fa/tiny/news-155385
- https://filter.watch/english/2026/05/21/investigative-report-may-2026-exploring-the-lived-experience-of-iranian-users-during-internet-blackouts/
- https://gs.statcounter.com/ai-chatbot-market-share/all/iran
- https://iranintl.com/en/202410135352
- https://jamejamonline.ir/fa/news/1577385/
- https://nihr.tums.ac.ir/uploads/288/2025/Oct/18/Mental%20Disorders%20Prevalence-digital.pdf
- https://snn.ir/fa/news/1284135/روایت-آماری-از-نوبت-دوم-کنکور-1404-جزئیات
- https://tale.razi.ac.ir/article_4005.html
- https://tejaratnews.com/امتناع-موجران-از-صدور-کد-رهگیری؛-مستاج
- https://www.alibaba.ir/1404report
- https://www.asriran.com/fa/news/1140793/ایرانی-ها-از-هوش-مصنوعی-چه-می-پرسند
- https://www.mehrnews.com/news/6620878/
- https://www.mehrnews.com/news/6703343/
- https://www.zoomit.ir/e-government-services/404928-adliran-registration-guide/
- https://www.zoomit.ir/report/454817-iran-bnpl-market-size-techrasa-report-1403/
- https://www.zoomit.ir/report/463878-snapp-annual-report-1404-war-internet-disruptions-taxi-market/
- https://www.zoomit.ir/tech-iran/426541-ponisha-annual-report
- https://www.zoomit.ir/tech-iran/440189-employment-rate-through-online-job-platforms/
- https://www.zoomit.ir/tech-iran/448208-ispa-survey-social-media-ai-usage-iran-1404/
- https://www.zoomit.ir/tech-iran/452868-iran-inflation-report-nov-1404/
- https://www.zoomit.ir/tech-iran/453248-ielts-exam-suspended-iran-2026/

## Open questions

- Which primary documents can we obtain (ISPA reports, SCI tables) to replace relayed numbers?

## Sources

This file.