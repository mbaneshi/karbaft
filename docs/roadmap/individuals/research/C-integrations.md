# Research C: Integration feasibility for a Persian-first personal AI assistant (checked 2026-12-20)

Vocabulary: official_api = yes (read official doc page) / own / unverified / no.
"read" = I fetched the official page this session. "search-only" = seen via web search snippet or third-party list, NOT confirmed on the official site. Nothing below was tested live (no keys, no calls). Fee/rate numbers are omitted unless seen.

## Messaging channels
| service | exists | official_api | auth | terms/commercial | cost | user value | segments | privacy | reliability | alternative | source (2026-12-20) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Bale bot API + mini-apps | yes | yes (read) | per-bot token in URL (tapi.bale.ai/bot<token>/METHOD), Telegram-like; BotFather | ToS not seen. Separate "business API" with funded account, per-message charge, higher quota for bulk/re-contact. Mini-apps via web_app button (docs.bale.ai/miniapp, not read). | standard bots: none seen; business messages paid (rate not seen) | primary Iranian chat channel for the assistant; invoices via sendInvoice + Bale wallet (provider token from BotFather; test token exists) | all | messages pass through Bale servers; user chat id only, no phone by default (unverified) | updates kept 24h/2000 msgs; webhook ports 443/88; file 20MB dl; rate-limit retry_after | Telegram-compatible libs; own PWA | https://docs.bale.ai/ |
| Eitaa bot API | partial | unverified (EitaaYar page says API exists, built by Eitaa devs; no docs/endpoints shown) | unknown | unknown | unknown | channel posting/scheduling | content, community | unknown | unknown | Bale/Rubika | https://eitaayar.ir/ (no API docs seen) |
| Rubika bot API | yes | yes (read) | bot token via @BotFather; POST botapi.rubika.ir/v3/{token}/{method}; getUpdates polling or webhook (updateBotEndpoint, needs HTTPS domain) | ToS not seen; no rate limits/quotas documented on page | none seen | secondary channel, reaches Rubika-only users | all, esp. non-Bale users | messages via Rubika servers | webhook paused on endpoint errors | Bale | https://rubika.ir/botapi |
| Telegram / WhatsApp / Instagram | yes (foreign) | yes in principle (Telegram Bot API, WhatsApp Business Cloud, Instagram Graph) but NOT checked this session: unverified | n/a | n/a | n/a | optional foreign channel only; needs relay server abroad (matches ger plan) | diaspora, power users | data leaves Iran jurisdiction, user consent needed | Filtering per Windscribe CensorMap + Al Jazeera 2026-04: Telegram and Instagram blocked; WhatsApp unblocked Dec 2024 then restricted again from Jan 2026 (sources partly conflict); Google Play status unconfirmed. Access shifting to whitelist / paid "Internet Pro" tier. Treat all as unreliable inside Iran. | Bale/Rubika/PWA | https://windscribe.com/censormap/iran ; https://aljazeera.com/news/2026/4/20/iran-expands-limited-internet-access-but-restrictions-remain-for-most |

## Maps, mobility, shopping, classifieds, jobs
| service | exists | official_api | auth | terms/commercial | cost | user value | segments | privacy | reliability | alternative | source |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Neshan | yes | yes (read) routing w/ traffic, car+motorcycle, place search, reverse geocode, TSP, web/Android/iOS SDK | API key from user panel (how key is passed: unverified) | ToS accepted at signup; support by ticket (24 working h) | prepaid pay-as-you-go; 200,000 Toman trial credit, 3 months; rates on pricing page (not read) | route/ETA, address lookup, errands | commuters, parents, freelancers | sends user coordinates to Neshan; key is ours, not end-user auth | OSM-based data; no SLA seen | map.ir (corp.map.ir), Parsimap listed in community index (unverified) | https://li.neshan.org/ |
| Balad | yes (app) | unverified (search found nothing) | ? | ? | ? | maps | commuters | ? | ? | Neshan | search 2026-12-20, no doc found |
| Snapp, Tapsi | yes | unverified; no official third-party developer API found (only a 2018 unofficial CLI) | ? | likely partnership-only | ? | book rides | commuters | location, trips | ? | deep links to app (unverified); do not use unofficial endpoints | search 2026-12-20 |
| Digikala | yes | unverified publicly; seller API possibly exists for registered sellers; consumer/search API no. Third-party scrapers only | seller login | scraping likely breaches ToS | ? | price/product search | shoppers | ? | ? | Basalam has developer docs (developers.basalam.com/docs, listed in community index, not read) | search 2026-12-20 |
| Torob | yes | no official API found (scrapers on Apify only) | - | scraping legality unverified | - | price comparison | shoppers | - | - | partner request to Torob | search 2026-12-20 |
| Emalls | yes | unverified (not searched deeply) | - | - | - | price comparison | shoppers | - | - | - | none |
| Divar (Kenar) | yes | partial: official add-on/OAuth platform "Kenar" (kenar.divar.dev; docs repo github.com/divar-ir/kenar-docs, README says archived 2026-11-09). Seems built for businesses/plugins posting and chatting on ads, not generic consumer search. Capabilities/scopes: unverified (kenar.divar.dev returned 403). Community example shows OAuth code flow + API key. | API key (Kenar panel) + user OAuth | unknown | unknown | track own ads, listings | sellers, movers | needs end-user OAuth | ? | none | https://github.com/divar-ir/kenar-docs |
| Sheypoor | yes | unverified (not searched) | - | - | - | classifieds | - | - | - | Divar | none |
| Jobinja, JobVision, IranTalent | yes | unverified (not searched) | - | - | - | job search | job seekers | - | - | manual links | none |

## Payments and money
| service | exists | official_api | auth | terms/commercial | cost | user value | segments | privacy | reliability | alternative | source |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ZarinPal | yes | yes (read): GraphQL at next.zarinpal.com/api/v4/graphql, OAuth2 bearer. Classic REST gateway docs exist too (zarinpal.com/docs) but page body was empty on fetch: unverified details | OAuth2 access token (steps not read) | merchant onboarding/KYC required; sandbox, rate limits, fees not on pages read | unverified | top-up wallet, pay invoices | all | payment data via PSP; store tokens only | widely used (anecdotal) | Zibal, IDPay | https://www.zarinpal.com/docs/apiDocs/ |
| Zibal | yes | yes (read index): IPG, corporate banking (ebank), platform wallet/splitting; separate "Zohal" inquiry webservices (Shahkar, card-to-IBAN claimed by community, not on page) | merchant key (not read) | fee guide exists, rates not seen | unverified | wallet, payments, identity inquiry | all | inquiry services handle national ID: needs consent + legal basis | in use by Karbaft already | ZarinPal | https://help.zibal.ir/ |
| IDPay, Pay.ir, PayPing, NextPay, Vandar | yes | unverified officially; IDPay only third-party wrapper seen; community index lists docs for PayPing, Vandar, NextPay | - | - | - | gateway alternates | - | - | - | adapters for failover | https://github.com/Hameds/APIs-made-in-Iran (community list, unverified) |
| Sadad (Melli), Behpardakht, Pasargad, Irankish, Navaco | yes | community index claims bank gateway docs (sadadpsp.ir, pep.co.ir/ipg, irankish.com, navaco.org); not read | merchant contract | needs business license / eNamad | - | gateway failover | - | - | - | PSPs above | community list, unverified |
| Shaparak open banking / bank statement APIs (Fanap, Sayan, Finnotech) | claimed | unverified: search found no Iranian open-banking source. Finnotech (finnotech.ir/doc) listed in community index for card/IBAN inquiries, not read. Per-user bank-statement access with user consent: unverified, probably contract-gated | - | likely regulated (CBI) | - | auto expense tracking | all | very high (financial data) | - | manual statement/SMS import; user-entered | community list; search 2026-12-20 |
| Card-to-card | yes | no public API (and Bale removed card-to-card in invoices) | - | - | - | - | - | - | - | gateway | Bale docs |
| Moodian e-invoice (individuals/freelancers) | yes | yes in practice but not read officially: certificate-based (JWS nonce, private key + certificate), base reportedly tp.tax.gov.ir/requestsmanager/api/v2 (unconfirmed). Third-party Laravel package exists. | taxpayer certificate + unique id | legal obligations of the taxpayer; natural-person registration | free to call (assumed, unverified) | freelancer invoicing | freelancers, shop owners | tax data; must sign with user's own key | - | Karbaft commerce module already targets it | search 2026-12-20; https://www.github.com/Jooyeshgar/moadian (unofficial) |
| Kavenegar | yes | yes (read) REST api.kavenegar.com/v1/{key}/...; send (200 recipients/call), verify/lookup templated OTP (needs advanced plan, template approval), TTS call, status | API key in URL | limits per call; some methods need IP allowlist; price per message in response (e.g. 120 rials in example) | tariffs not on page | OTP + reminders by SMS | all | phone number processing | in use by Karbaft | Melipayamak, smsgate | https://kavenegar.com/rest.html |
| Melipayamak | yes | yes (docs at melipayamak.com/api; REST + SOAP, pattern/template webservice; token auth; endpoint details not read) | token | approved account | not read | second SMS gateway | - | - | approved by founder 2026-12-18 | Kavenegar | https://melipayamak.com/api |

## Government (all: no confirmed open third-party API)
| service | exists | official_api | note | source |
|---|---|---|---|---|
| my.gov.ir / Iran Man, Sana (ثنا), Sejam (سجام), Police+10, vehicle fines, military service (نظام وظیفه), real-estate/accommodation system | yes | unverified. No official developer documentation found for any. Shahkar is accessible only via registered, licensed intermediaries (e.g. Zibal/Zohal, Melipayamak article). e-government interoperability working group (کارگروه تعامل‌پذیری) exists; NIX (ito.gov.ir/nix, ~5,300 e-services) and ecsw.ir/developer listed in community index, not read. | Do NOT assume. Likely requires legal entity + approval. Alternatives: reminders + deep links to portals, user does the login. Privacy: highest. | search 2026-12-20; https://github.com/Hameds/APIs-made-in-Iran |
| Tamin (Social Security) | yes | partial: apiissue.tamin.ir listed (drug and eligibility inquiries) in community index; not read | probably provider-facing | community list |
| Salamat/Bimeh Salamat, e-prescription (نسخه الکترونیک), TTAC/IFDA drug DB | yes | unverified (not found) | - | none |

## Education, health
| service | exists | official_api | note | source |
|---|---|---|---|---|
| Shad, Madreseh, university portals, Sanjesh, Konkur | yes | unverified, none found; assume no (login-walled) | reminders and calendar of exam dates only; user pastes results | none |
| Kanoon, Gaj, Mahan, Alaa, Maktabkhooneh, Faradars, Digi-learning | yes | unverified | - | none |
| Paziresh24 | yes | yes per community index: developers.paziresh24.com (doctor appointments, online visits; free and paid). Not read; search of the web did not surface it. Treat as unverified. | appointment booking high value, privacy high (health) | https://github.com/Hameds/APIs-made-in-Iran |

## Calendars, finance data, weather, content, travel
| service | exists | official_api | auth | terms/cost | reliability / note | alternative | source |
|---|---|---|---|---|---|---|---|
| time.ir holidays | yes | no documented public API found; community/scrape wrappers (holidayapi.ir, persiancalapi.ir) with no published terms/SLA | none | free, no SLA | Offline calculation possible (Dart iranian_holidays computes the 26 official holidays; Hijri-dependent days can be off by one) | OWN: ship a yearly holiday table + Jalali algorithm in kernel, verify against time.ir yearly | search 2026-12-20 |
| Aladhan prayer times | yes | yes (site describes Prayer Times, Islamic Calendar, Qibla APIs) but endpoints/auth/limits/terms not on page read; Tehran/Jafari method not confirmed on page | not seen | terms at /credits-and-terms (not read) | foreign host: filtering risk | OWN offline computation (Jafari/Tehran), cache | https://aladhan.com/prayer-times-api |
| TGJU, Bonbast, NetArz, Nerkh, BrsAPI (rates, gold) | yes | no single official API read. Community index lists TGJU SANA, NetArz (free tier 15-min delayed), BrsAPI, Source Arena, etc.; none verified | keys | free/paid mix | scraping fragility | cache + multiple sources | https://github.com/Hameds/APIs-made-in-Iran (unverified) |
| TSETMC / bourse | yes | unverified (no official public API found) | - | - | - | Rahavard365 etc., unverified | search 2026-12-20 |
| Nobitex | yes | yes (apidocs.nobitex.ir: Market data, auth, user data, websocket; terms of use page exists; endpoint paths not read). Wallex unverified. | API key signed requests for private | ToS page not read | exchange is sanctioned/regulated risk (not assessed) | - | https://apidocs.nobitex.ir/ |
| Weather (IRIMO) | yes | unverified; community index lists no active weather API | - | - | - | Open-Meteo (foreign, unverified here) | community list |
| News/RSS | yes | unverified (RSS commonly exists; not checked per outlet) | none | copyright of outlets | - | - | none |
| Taaghche, Fidibo, Navar | yes | unverified | - | - | - | - | none |
| Aparat, Namava, Filimo, Radio Javan | yes | unverified (not checked) | - | - | - | deep links | none |
| Snappfood, Reyhoon | yes | unverified; no official consumer API found | - | - | - | deep link / partner | none |
| Alibaba.ir, Flightio, Safarmarket, Iran Air, Raja, hotels | yes | unverified (not checked); assume partner-only | - | - | - | deep links, user books themselves | none |
| Offline maps | - | Neshan SDK is online; offline tile packs unverified | - | - | - | OSM extracts (own) | - |

## Cross-cutting conclusions
1. Strongest verified foundation: Bale bot + mini-app + invoices, Rubika bot, Neshan, Kavenegar, Melipayamak, ZarinPal, Zibal. All are developer-key (service-level) APIs; none gives access to the end user's accounts in other apps.
2. The user's personal data in consumer apps (Snapp, Digikala, Divar, banks, gov portals) is mostly NOT reachable by official API. Realistic pattern: user-entered data, deep links, notifications/reminders, message/SMS paste or share-to-assistant, documents the user uploads.
3. Own-able reference data (holidays, Jalali, prayer times, units, city lists) should be built in-house, not depend on scraped community APIs.
4. Foreign channels: optional and relay-only, assume blocked in Iran.
5. Anything involving national ID, bank, health, tax: legal/consent gating before any AI call (redaction rule in CLAUDE.md).

## Gaps (not verified, needs follow-up)
- Bale: ToS, business-API tariffs, mini-app docs (docs.bale.ai/miniapp), user phone-number sharing semantics.
- Eitaa: whether any official bot API exists.
- Rubika/Bale rate limits. Neshan per-call prices and key-passing format.
- ZarinPal classic REST + sandbox + fees + individual eligibility; IDPay/Pay.ir/Sadad official docs.
- Moodian official PDF and natural-person rules; Shaparak/CBI open-banking regime; Finnotech docs.
- Divar Kenar capabilities (403); Balad, Snapp, Tapsi, Digikala, Torob partner programs; Sheypoor, jobs sites, Emalls.
- All government portals, education, drug/e-prescription, Salamat; Paziresh24 developer portal (only community-listed).
- TSETMC, TGJU terms, IRIMO weather, travel/food/media/e-book platforms.
- Aladhan endpoints, limits, Tehran/Jafari method.
- Current (Dec 2026) filtering status of WhatsApp/Google Play (sources conflict).
