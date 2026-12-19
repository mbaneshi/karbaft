# Competitor pricing, pass 2 (2026-12-18)

**Status:** draft, part of #525 (competitor pricing database) under #520 (opportunity program tracking). Planning data only. This file holds public facts with links, plus labelled interpretations. It holds no Karbaft prices, margins or internal economics. It recommends no Karbaft price.

**Files appended:** `sources.csv` +29 (now 69 rows), `competitors.csv` +20 (now 56), `price-history.csv` +109 (now 285, ids `ph:*-177` to `ph:*-285`), and `competitor-features.csv` +108, which this pass started (header plus 108 rows, 12 competitors × 9 features). Every row has a `src:` id and was checked on 2026-12-18. Rows were checked by id and URL before appending. No existing row was edited.

## Method and limits

- Same method as pass 1. Each page was read once with a fetch tool, from outside Iran. There were no sign-ups, no logins and no attempts to get past a block. Facts were recorded, not page text.
- **Search snippets:** where a vendor page was script-rendered or timed out, a figure from a search-engine snippet of the official page is recorded at `confidence=low` with `evidence_class=observation`. The note says so. This covers Nobat Bale, Ghasedak and ArvanCloud.
- **Competitor-written sources:** Reserve System's blog comparison (`src:reservesystem-blog-compare`) and Didar's comparison with Payamgostar (`src:didar-vs-payamgostar`) are tier T3. Their figures are `low` and are used only where the vendor page was not read.
- **List prices versus discounts:** list prices are recorded, with the discount in `notes`, as in pass 1. There is one exception: Nobyta's annual figure is recorded after its 20% discount, because the page shows no other annual price.
- **No FX conversion.** `amount_monthly_norm` stays in the original currency. It divides by the term length: 3 months for Mihan Web Host, 6 for Revaal, 12 for annual prices.
- **Terms and robots** are still `unknown` on every new source. Under the README, no scheduled reading may happen until they are checked.

## What was added

| Area | Competitors added (`cpt:`) | Result |
|---|---|---|
| Iranian booking | nobyta, revaal, nobatgir, reserve-system, pedra (verified); nobat-bale, nobatet, nobysa (low); paziresh24, doctoreto (no public tariff) | Reservkade was rechecked. Its figures match pass 1, and its features (trial limits, FA/EN/AR page, deposits) are now in `competitor-features.csv` |
| Iranian hosting | iranhost, iranserver, mihanwebhost (verified); hostiran (redirect only) | ArvanCloud: one low-confidence EUR figure from a snippet. ParsPack: still unresolved (see gaps) |
| Iranian SMS | melipayamak, sms-ir (verified); ghasedak (low) | Kavenegar rechecked: **the per-SMS rate is not public**. The page says only that the 1000 prefix costs the same on all operators and the 2000 prefix does not |
| Iranian CRM and accounting | hesabfa (verified); payamgostar (one cloud figure); holoo (no price on the official page) | Didar rechecked. The page now shows pairs of lower figures (for example 884,000 and 832,000 beside 1,140,000) under a 3/6/12/24-month selector, still without a label per figure |
| Pass 1 unreadable | — | Vitrin still 404, Pipedrive and Salla pricing still 403: left as they are. Salla features came from its help centre and developer docs, which were readable |
| Exchange rates | `src:cbi-exrates`, `src:tgju-free-market` | Rates are recorded in each source's `notes` (below). No price was converted |
| Features | 12 competitors × 9 features | See the matrix summary below |

## Exchange-rate sources (no conversion done)

| Source | Rate type | Date | USD | EUR | AED |
|---|---|---|---|---|---|
| `src:cbi-exrates` (Central Bank of Iran) | Remittance rate (نرخ حواله), computed from the previous working day at the Iran Currency and Gold Exchange Center | 1405/09/27 (2026-12-18) | 2,031,442 IRR | 2,168,259 IRR | 553,150 IRR |
| `src:tgju-free-market` (TGJU, private aggregator) | Free market (ارز آزاد) | 1405/09/26 (2026-12-17) | 2,865,000 IRR | 3,104,200 IRR | 788,810 IRR |

Iran has several exchange rates at once: the CBI remittance rate, the exchange-center rates and the free market. On these dates the free-market USD rate was about 41% above the CBI rate. Any future normalisation must name the rate it uses in `fx_source_id`. Choosing the rate is a founder decision, not a data decision.

## Price ranges (Iran, Toman unless marked)

| Category | Range seen | Notes |
|---|---|---|
| **SMS, per Persian message (70 characters)** | **about 125 to 305** | Melli Payamak: 1000/9000 lines 263 down to 188 by panel tier; 998 line 225 to 161, and 149 on the reseller panel; 9999 line up to 305. SMS.ir: 219/219/199/180, with page ranges of 125–260. Ghasedak (low): 149–189. Reservkade SMS packs from 340 per part (pass 1). Kavenegar: not public. Melli Payamak adds 10% VAT and a 40 IRR per-SMS levy on top. SMS.ir says operators collect the 40 IRR levy |
| SMS panel fee | 0 to 3,500,000 per year | SMS.ir 0 / 299,000 / 999,000 / 1,999,000. Melli Payamak list prices 189,000 to 3,500,000 (discounted 359,000 to 2,500,000). A higher panel fee buys a lower per-SMS rate at both |
| **WordPress hosting, per month** | **entry about 183,000 to 650,000; top tiers 1.1M to 4.07M** | Mihan Web Host 183,333 (1 GB, annual) to 1,100,000 (20 GB, quarterly), no monthly option. Iranhost Iran list 649,000 to 1,500,000 (549,000 to 1,200,000 for 1-month payment). Iranserver 488,000 to 4,067,000 (set A) and 498,000 to 2,462,000 (set B), with about 20% off when paid annually. ParsPack 1,100,000 to 3,870,000 (pass 1). Plans tier by storage (500 MB to 50 GB). ParsPack also states vCPU and RAM, so the plans are not like for like |
| **Booking SaaS, per business per month** | **0 / about 99,000 up to 3,990,000** | Revaal 99,000 (59,000 on its landing page), all features, priced by term. Nobatgir free, then 199,000 / 499,000 / 1,290,000. Nobyta 200,000 / 350,000 / 500,000. Nobat Bale (low) 249,000 single doctor, 499,000 clinic. Reserve System individual free, then 450,000 / 720,000 / 980,000; organisation 1,350,000 to 3,990,000. Reservkade 720,000 to 3,590,000 list. Nobatet 499,000 and Nobysa 250,000 (low, from a competitor's blog) |
| Booking marketplaces, per booking | 80,000 to 420,000 IRR | Pedra: 320,000 IRR per online booking, 420,000 per virtual visit, 80,000 IRR per in-person booking paid by the doctor. Paziresh24 and Doctoreto publish no practitioner tariff |
| Accounting SaaS | 590,000 to 2,590,000 per month, plus 10% VAT | Hesabfa, 5 plans by documents per month (150 to unlimited); annual is 20% off |
| CRM | Payamgostar cloud base plan for 10 users: 8,400,000 per year | Didar 1,140,000 to 2,160,000 per user per month (pass 1). Payamgostar also sells a perpetual on-prem web edition with no public price |

## Feature matrix summary (`competitor-features.csv`)

Competitors: Portal, Webzi, Sazito, Reservkade, Didar, Shopify, Wix, WordPress.com, HubSpot, Calendly, Zapier and Salla. The `feature_ref` ids are `feat:booking.online`, `feat:crm.records`, `feat:shop.checkout`, `feat:lang.pages`, `feat:deploy.custom-domain`, `feat:assistant.chat`, `feat:deploy.onprem` and `feat:platform.api`. SMS uses `feature_label` "SMS sending (notifications or campaigns)", because no single `feat:` id covers it. Where a page says nothing about a feature, the value is `unknown`, never `absent`.

| Feature | present | limited | add-on | unknown |
|---|---|---|---|---|
| Booking | 3 | 2 | 0 | 7 |
| CRM | 2 | 5 | 0 | 5 |
| Shop checkout | 7 | 3 | 0 | 2 |
| Multilingual | 3 | 2 | 0 | 7 |
| Custom domain | 6 | 2 | 0 | 4 |
| AI assistant | 5 | 2 | 1 | 4 |
| On-prem / self-hosted | 0 | 0 | 0 | 12 |
| SMS | 3 | 3 | 2 | 4 |
| API | 6 | 2 | 0 | 4 |

## Observations (interpretations, not recommendations)

1. **Interpretation:** Iranian SMS sells at roughly 125–305 Toman per message, and the rate falls with a prepaid panel tier. Global booking tools sell SMS as a separate meter (SimplyBook.me $8 per 100, Shopify pay-per-send, Salla through a third-party provider). Iranian booking and commerce products tend to bundle an SMS quota instead (Sazito, Reservkade, Reserve System, Didar). This bears on SMS metering through the wallet (`feat:wallet.sms-metering`, FD-20).
2. **Interpretation:** Iranian booking SaaS splits into two price bands. Single-business tools cost about 100,000–1,300,000 Toman per month. Multi-staff and organisation tiers cost 1.3–4 million. Doctor marketplaces (Pedra, and Paziresh24 by secondary sources) charge per booking, not per month. Revaal sells one feature set priced only by term, which shows a low-price, no-tier position exists.
3. **Interpretation:** AI is now listed on the plan pages of every global builder sampled (Shopify Sidekick, Wix, WordPress.com, HubSpot Breeze, Zapier Agents). In Iran it appears only as vague claims (Portal "AI tools", Sazito "connection to AI assistants") or as metered credits (Reserve System: 120–2,000 AI credits per plan). Webzi, Reservkade and Didar do not mention it.
4. **Interpretation:** None of the 12 pricing pages states an on-prem or self-hosted option. On-prem exists in Iranian CRM and accounting: Payamgostar's perpetual web edition on the customer's server, and Holoo's editions with network users. In this sample, deployment choice is a differentiator only against SaaS builders and booking tools.
5. **Interpretation:** Iranian hosting is cheap per account but varies widely for similar storage. Pages often conflict with themselves: Iranserver's "10% off" label sits on figures about 20% lower; Iranhost's annual monthly equivalent for حرفه‌ای (1,329,167) is above its 1-month price (1,200,000); ParsPack shows two unlabelled sets. Page figures in this category need a manual check before any comparison is published.
6. **Interpretation:** Multilingual support is uneven. Shopify translates on all plans. HubSpot caps languages (3 on Free, 50 on Starter). Salla limits it to 2 of 8 themes. Among Iranian tools, only Reservkade (FA/EN/AR booking page) and Webzi (plan unclear) list it.

## Conflicts with existing rules

- The README forbids automated reading while `robots_allowed` and `automated_ok` are `unknown`. This pass, like pass 1, made single operator-directed reads for #525 and recorded that in every source's notes. Checking terms and robots is still open before any scheduled monitoring.
- Melli Payamak is both a competitor row here and a Karbaft SMS supplier candidate (`feat:provider.sms-second-gateway`). Its prices are public facts. Any supplier economics stay out of the repo.

## Remaining gaps

- **Booking:** Nobat Bale is script-rendered (the reader got only the title), so its figures are from a snippet only. Paziresh24 and Doctoreto publish no practitioner or clinic tariff. Nobatgir's `/pricing` page was not read. The Nobatet and Nobysa vendor pages were not read. Rezerver (hkm-reserve.ir) shows tiers without prices.
- **Hosting:** ParsPack's two sets are still unexplained. The page has a location selector (ایران / اروپا) and a term selector (monthly to annual) but labels neither set, so a person needs to check it in a browser. Hostiran and ArvanCloud return only a redirect notice; ArvanCloud has one EUR snippet figure. Iranserver's sets are not labelled by location.
- **SMS:** Kavenegar's per-SMS rate is not public. Ghasedak timed out, so its figures are from a snippet. SMS.ir shows a single rate and a range per plan without saying which applies.
- **CRM and accounting:** Payamgostar's other cloud plans (its compare page was not read) and on-prem prices. Holoo has no price on its official page; reseller prices conflict and were not recorded. Didar's figures per term are still unlabelled.
- **Pass 1 carry-overs:** Vitrin (404), Pipedrive and Salla pricing (403), Zoho paid editions, HubSpot Professional and Enterprise, and the Calendly and Notion billing toggles.
- **Features:** the on-prem column is `unknown` for all 12 competitors. HubSpot API and SMS, Wix CRM and multilingual, and Salla booking, CRM and AI are `unknown`; each needs a product or docs page, not a pricing page. `wix.com/plans` was truncated for the reader, so the vendor blog was used.
- **Terms and robots** are unchecked for all 69 sources.
