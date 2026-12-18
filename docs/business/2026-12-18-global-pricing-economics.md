# Global pricing economics: a reference standard with market adjustments (research, v0)

**Date:** 2026-12-18 (sources read 2026-12-18 and 2026-12-19) · **Status:** research for the founder. **No price in this file is approved, recommended or offered.** Every amount below is an **illustration** that shows how the method works (FD-53: principles approved, no monetary price approved; FD-47: plans stay drafts).
**Builds on:** `2026-12-18-pricing-standard.md` (axes, charge types, price floor, regional books, lifecycle), `2026-12-18-commercial-ontology.md` §4 (seven price books), `2026-12-18-pricing-decisions.md` (P-7: EUR reference book plus market books; P-8: 70–80% software margin to test), `2026-12-10-pricing-proposal.fa.md` (measured costs), `data/business/intelligence/` (56 competitors, 285 prices, two Iranian rate sources). Part of #529 (regional books) under #520.
**Data:** `data/business/pricing/economics.csv` (328 rows: 20 markets × indicators; 246 known, 82 `unknown`). New sources are in `data/business/intelligence/sources.csv` (24 rows, `src:` ids below).
**Labels:** **[measured]** (Karbaft's own systems), **[sourced]** (a cited `src:` id), **[derived]** (computed here from sourced inputs; the formula is shown), **[assumed]** (needs validation), **[unknown]**.

## Summary

1. **Recommendation (method, not price):** keep **one EUR reference price per pricing unit** (P-7), and set each market's price as **reference × a market factor**. The factor is a **weighted geometric mean of several indices**: the general price level, the local cost of the labour the product saves, local competitor prices and, once it exists, measured willingness to pay. The result is then **bounded below by the delivery-cost floor** (standard §5) and **above by a share of the value created**, and rounded to local price points. Service labour (book 3) is priced separately, from hours × the delivering team's loaded cost, checked against the local alternative.
2. **PPP alone is the wrong adjuster for B2B software.** The World Bank says PPPs measure average economy-wide prices and cannot be used for individual sectors (`src:wb-icp-uses`). Observed B2B practice is close to exchange-rate parity, not PPP: Shopify Plus charges India 0.87 of USD parity although India's price level is 0.23 of the US. Mass B2C products go further: Spotify Premium in India costs 0.12 of the US price **[derived]**.
3. **Useful property for Iran:** when every index is measured in local currency, the market factor **does not depend on which Iranian exchange rate is used**. In the illustration, the CBI remittance rate and the free-market rate give 4.22 and 4.23 million rial a month for the same unit **[derived]**. The rate choice still matters for costs paid in foreign currency, for arbitrage and for reporting.
4. **The main finding from the illustration:** a market-derived Iranian monthly software price **cannot carry included human support at a 70–80% margin**. One hour of support a month already pushes the floor above the illustrated price. Under the standard (§5), the fix is the product (self-service, pooled support, support sold through book 3), not a cheaper price.
5. **Biggest gaps:** Karbaft's own costs (server price V, setup and support hours), local agency and service rates, and the value per recovered appointment (dental fees per visit) are all **[unknown]**. There is no willingness-to-pay evidence in any market yet.

## (a) Methodologies compared

| Method | What it answers | Works for SMB B2B software when… | Limits |
|---|---|---|---|
| **Cost-plus** (floor = direct cost ÷ (1 − margin), standard §5) | What must we charge not to lose money? | Always, as the **floor**. Already Karbaft policy. | Says nothing about what customers will pay. For software the marginal cost is tiny (16–17 MB of RAM per site **[measured]**), so cost-plus alone gives prices far below value. Its inputs are still **[unknown]** (V, support hours). |
| **Value-based** (price = a share of the economic value created) | What is it worth to this customer? | The value can be measured: recovered appointments, hours saved, leads answered. Fits FD-53 and the founder's "confident pricing" principle. | Value must be measured per segment and market, and customers discount promised value. Published evidence is mostly from health care in rich countries (§ value evidence below). Needs pilots (#393). |
| **Competitor-based** (anchor to the price of alternatives) | What does the buyer compare us with? | A clear local category exists. In Iran, booking SaaS costs 99,000–3,990,000 toman a month (pass 2) **[sourced]**. | It copies competitors' mistakes and can start a race to the bottom. Karbaft's bundle (site + booking + CRM + assistant + wallet) has no exact peer, so the index compares one module. |
| **Willingness to pay**: Van Westendorp price sensitivity meter | Which price range feels acceptable? | Early, with small samples, to find the range. | It measures stated perception, not purchases. It ignores margin and gives no demand curve. |
| **Willingness to pay**: Gabor-Granger | How many would buy at each price? | Testing a few price points inside a known range. | Yes/no answers give no reasons. The result depends on the price points chosen. Answers given in the same survey as Van Westendorp influence each other. |
| **Willingness to pay**: conjoint (choice-based) | Which features and prices people trade off | Packaging (which modules in which family, P-9) once there are enough respondents. | Needs a large sample and a survey platform, and is expensive. Not realistic for the first dental pilots. |
| **PPP-adjusted regional pricing** | Price relative to the local cost of living | B2C mass-market goods where income is the constraint. | PPP is an economy-wide average. The World Bank says expenditure-side PPPs **cannot give sector PPPs**, are **not equilibrium exchange rates**, and are less precise for services (`src:wb-icp-uses`). Non-benchmark years are extrapolations from ICP 2021 (`src:wb-wdi-api`). |
| **Exchange-rate equalisation** | The same price everywhere, in local currency | Global B2B with buyers paying in hard currency (Apple's default: one base storefront, equalised to 174 storefronts **by exchange rates and taxes**, with overrides allowed; `src:apple-set-price`). | It ignores local purchasing power, so it prices out low-income markets. It is unusable where the official and market rates diverge (Iran: 41% gap, `src:cbi-exrates`, `src:tgju-free-market`). |
| **Multi-variable published practice** | A blend | Valve's Steam offers three optional conversions from a USD base: exchange rate, purchasing power, and a **multi-variable** one combining purchasing power, the cost of comparable goods and the exchange rate. Valve says pricing stays "entirely in the hands of" the developer (`src:steam-pricing-doc`). | Designed for B2C games. The method publishes no weights. |

**Published regional practice (what is documented, and what is not):**

| Company | Documented practice | Ratio to US price **[derived]** |
|---|---|---|
| Shopify Plus (B2B) | Local-currency price lists for 7 currencies; USD for "any country without a supported local currency" (`src:shopify-plus-help`) | EUR 1.02 · GBP 1.03 · **INR 0.87** of USD parity at 2025 average rates (`src:wb-wdi-api`). India's price level is 0.23 of the US. |
| Spotify (B2C) | Different list prices per country (`src:spotify-in-premium`, `src:spotify-us-premium`) | India Premium Standard ₹139 vs US Individual $12.99: **0.12** |
| Apple App Store | Exchange rate plus tax equalisation by default, manual overrides allowed (`src:apple-set-price`) | — |
| Steam | Three optional conversions, developer decides (`src:steam-pricing-doc`) | — |
| JetBrains, GitHub, Figma, Notion, Adobe, Netflix | **No official public method found** in this pass. The JetBrains store page and the Netflix help page read show no regional rule. Secondary blogs claim regional prices, but they were not verified. | `unknown` |

**Interpretation:** B2B vendors move little from exchange-rate parity (Shopify Plus, −13% in India). B2C vendors move close to or below the price level (Spotify). Karbaft's SMB customers sit in between: they are businesses, so the value is economic, but they are micro and small, so budgets follow local revenue. This supports a **blend**, not PPP alone and not exchange-rate parity alone.

## (b) Proposed global reference model

### Formula

For a pricing unit *u* (`units.csv`) in market *m*:

```
P(u, m) = round_m( clamp( R(u) × F(m) × X(m),  Floor(u, m),  Ceiling(u, m) ) )  + tax(m)

F(m) = exp( Σ_i w_i × ln I_i(m) ) / normalised over the indices that exist for m

I_PL(m)  = price level ratio(m) / price level ratio(ref)          (general price level)
I_W(m)   = labour cost displaced(m) / labour cost displaced(ref)   (value of time saved)
I_C(m)   = competitor price index(m)                              (local alternatives, same category)
I_WTP(m) = measured acceptable price(m) / same measure(ref)       (willingness to pay; weight 0 until measured)

Floor(u, m)   = direct delivery cost(u, m) ÷ (1 − target margin)               (standard §5)
Ceiling(u, m) = value share × measured or evidenced value created per period(u, m)
```

- **R(u)** is the EUR reference price in book 1, 2, 4 or 5 for the **reference market**. The reference market is Germany (euro area, free-floating currency, `src:imf-areaer-2023`), so its factor is 1 by definition. Today R exists only as the founder addendum's hypotheses (`price-book-reference.csv`, all `hypothesis`).
- **X(m)** is the local currency per EUR on the book's effective date. It is used only to state the result in local currency. The book records which rate it used (`fx_source_id`).
- **Weights (hypothesis, to be calibrated):** w_PL = 0.2, w_W = 0.4, w_C = 0.4, w_WTP = 0 until a survey or pilot exists. Then w_WTP should rise towards 0.4 and the others shrink proportionally. The geometric mean keeps one extreme index from dominating, and a missing index drops out with the remaining weights renormalised (each book records which).
- **The floor always wins** over the factor, unless the founder approves a subsidy (standard §5, §8). **The ceiling** is a sanity check. If the price exceeds a stated value share (for example 10–30% of measured value, **[assumed]**, a common rule of thumb, not a sourced norm), the offer is repositioned, or the value case is collected first.
- **Rounding** follows local practice: toman for display and annual prepaid plans in Iran (pass 1 observation 1), monthly prices ending in 9 or 0 elsewhere **[assumed]**. VAT is added where it applies (`economics.csv`, `vat_standard_rate`).

### How each input is measured

| Input | Measure now | Source and refresh |
|---|---|---|
| I_PL | WDI PPP conversion factor ÷ market exchange rate (the archived price level ratio, derived) | `src:wb-wdi-api`, yearly. For Iran, use the rate the book uses, and flag the year mismatch |
| I_W | Monthly pay of the role the product saves (clinic receptionist or office administrator), converted at X | National survey where one exists (Iran: `src:jobvision-salary-1405`); otherwise ILO ISCO-08 group 4, clerical support (`src:ilostat-api`); yearly |
| I_C | Median of the local entry paid tier in the same category ÷ the reference market's equivalent, same unit (per business per month) | `price-history.csv` (#525), refreshed by the intelligence workflow |
| I_WTP | Van Westendorp acceptable range midpoint, or pilot conversion at tested prices | Karbaft's own interviews and pilots (§f) |
| Floor | Server share (V ÷ sites per server), included AI and SMS allowance at cost, payment fees, included support minutes × loaded hourly cost | `assumptions.csv` (#526, #527, #530) |
| Ceiling | Value per period (recovered visits × contribution per visit + admin hours saved × hourly cost + extra leads × conversion × margin) | Pilot measurement (#393) plus published evidence for priors |

### Why PPP alone is wrong (and why the exchange rate alone is wrong)

1. **The World Bank's own limits:** PPPs reflect average prices across the whole economy, cannot give sector PPPs from the expenditure side, are not equilibrium exchange rates, and are less precise for services (`src:wb-icp-uses`). B2B software is one sector with mostly imported cost inputs.
2. **Costs don't follow PPP.** AI tokens, foreign hosting and much of the tooling are priced in USD or track the free-market rate. The floor does not fall with the local price level, so a PPP price can land under the floor.
3. **Value follows wages and business revenue, not the consumer basket.** A booking system saves receptionist time and recovers chair time. Both are local business quantities. In the UAE the general price level index is 0.79 of Germany, but the receptionist wage index is 0.21 (`src:indeed-ae-receptionist`, low confidence) **[derived]**. PPP would overstate the value of time saved there.
4. **Observed B2B practice is near parity** (Shopify Plus INR 0.87 against a price level of 0.23), while B2C goes deeper (Spotify 0.12) **[derived]**.
5. **The exchange rate alone fails too.** It prices low-income markets out and has no single answer in Iran (CBI remittance 2,031,442 vs free market 2,865,000 rial per USD, a 41% gap, `src:cbi-exrates`, `src:tgju-free-market`).
6. **Exchange-rate invariance (a practical benefit for Iran):** I_W and I_C are local-currency amounts divided by X, and I_PL is PPP divided by the USD rate. With weights summing to 1, X cancels out of P = R × F × X. The local price then depends on local wages, local competitor prices and the local price level, not on which official rate is quoted. In the illustration below, the two Iranian rates give 4,220,860 and 4,233,549 rial **[derived]**. The small difference comes from the EUR/USD cross rate implied by each source.

## (c) Service labour (book 3) versus software (books 1–2, 4–5)

| | Software (books 1, 2, 4, 5) | Services (book 3) |
|---|---|---|
| Cost structure | Near-zero marginal cost, mostly global inputs (servers, AI) | Human hours: the real cost (`2026-12-10-pricing-proposal.fa.md` §1, **[assumed]** until measured) |
| Price formula | R × F(m) × X(m), bounded by floor and ceiling | **hours(task, delivery level D1–D5) × loaded hourly cost(delivering team) ÷ (1 − service margin)**, checked against the local alternative (what a local agency or freelancer charges) |
| Market adjustment | The market factor F | Comes in through the **local alternative**, not through F. If the local alternative is cheaper than our cost, we don't offer that service there, or we standardise it into the product |
| Margin | 70–80% to test (P-8) | Separate and lower (P-8 says calculated separately); 40–60% **[assumed]** |
| Where delivered matters | No | Yes. Remote delivery from Iran into the UAE has Iranian costs but UAE alternatives. The gap is margin, and the risk is perceived unfairness (§g). Disclose the delivery location |

**Labour cost benchmarks found (not Karbaft's rates):**

| Market | Office admin / receptionist (monthly) | Web or software developer (monthly) | Notes |
|---|---|---|---|
| Iran (large cities, 1404 received, net) | 19 million toman (p25 15, p75 24) | PHP mid-level 25 million toman (p25 20, p75 33); React mid-level 25 | `src:jobvision-salary-1405` pp. 176, 203, 455; self-reported; 1405 asks are 25 and 36–38 |
| UAE | AED 3,252 (Indeed, 2.2k reports) | AED 3,850 (Indeed, 203 reports) | `src:indeed-ae-*`, low confidence; the developer figure looks junior-skewed (agency guides seen in search say 10,000–25,000, not verified) |
| Germany | EUR 3,804 gross (ISCO-08 group 4, 2022) | EUR 6,301 gross median (Softwareentwickler/in, 2025) | `src:ilostat-api`; `src:entgeltatlas-online-43414` |

## (d) Worked illustration: three markets, one solution

> **ILLUSTRATIVE ONLY. Not prices, not recommendations, not for publication.** Inputs mix years (2022–2026), the reference price is the founder addendum's *hypothesis*, and several inputs are **[assumed]** or low-confidence. The point is to show the mechanics and where the data is missing.

**Solution:** dental clinic at tier T3 (Interactive): site, online booking, SMS reminders, CRM. One location, one instance. **Reference (hypothesis):** R = €39 a month, setup "from" €249 (`price-book-reference.csv`, `ref.tier.T3`). AI and SMS are consumption from the wallet (FD-20) and sit outside R.

**Indices** (Germany = 1; weights 0.2 / 0.4 / 0.4) **[derived]**:

| Index | Iran (free-market rate) | Iran (CBI rate) | UAE | Germany |
|---|---|---|---|---|
| I_PL: price level, 2025 PPP ÷ rate | 0.075 | 0.105 | 0.785 | 1 |
| I_W: admin wage at X (Iran €61 and €88; UAE €784; Germany €3,804) | 0.016 | 0.023 | 0.206 (low) | 1 |
| I_C: booking SaaS entry tier (Iran median of 6 entry paid tiers, 224,500 toman; Germany SimplyBook.me Basic €13.9) | 0.052 | 0.075 | **unknown**. Case A: 1.0 **[assumed]** (global vendors bill the UAE in USD list prices, as Shopify does for countries without a local price list); case B: omitted | 1 |
| **F(m)** | **0.035** | **0.050** | **A: 0.51 · B: 0.32** | **1** |

**Monthly software unit** (R × F × X):

| | Iran | UAE | Germany |
|---|---|---|---|
| Illustrative result | ≈ **4.2 million rial** (≈ 423,000 toman) with either rate, + 10% VAT | A: ≈ €19.7 ≈ **AED 82**; B: ≈ €12.6 ≈ **AED 52**; + 5% VAT | **€39**, + 19% VAT |
| PPP alone, for comparison | €2.91 ≈ 9.0 million rial at the free-market rate | €30.6 ≈ AED 127 | €39 |
| Triangulation | Pioneer dental anchor 5,000,000 rial a month (`sites/karbaft.ir/pack.json`, draft) **[measured]**; Iranian booking SaaS 99,000–3,990,000 toman (pass 2) | No UAE booking competitor data yet | SimplyBook.me €11.9–59.9 (pass 1) |
| **Floor check** (75% target) | Server share V ÷ 20 **[unknown]**. With 1 h of included support a month at about 171,000 toman per loaded hour (Jobvision PHP mid-level net median ÷ 190 h × 1.3 on-cost **[assumed]**), the floor is ≈ 684,000 toman + 4 × (V ÷ 20): **above the illustrated price.** At 15 minutes of support, the floor is ≈ 171,000 toman + 4 × (V ÷ 20) | Depends on where support is delivered from **[unknown]** | Germany-based support would cost far more per hour (≈ €46 loaded, **[assumed]** on-cost 21% on €6,301 ÷ 167 h), so 1 h would break €39 |
| **Ceiling check** (price ≤ 20% of value, **[assumed]**) | Value must reach ≥ 2.1 million toman a month. If a clinic with 300 appointments a month recovers 15 (a 5-point fall in no-shows, the pooled non-dental result below, **[assumed]** to transfer), each recovered visit must contribute ≥ 141,000 toman | Value ≥ AED 410 (A); 15 visits → ≥ AED 27 each | Value ≥ €195; 15 visits → ≥ €13 each |

**Setup (book 3), illustrative:** with 10 hours of setup **[assumed]** (`asm:setup-hours-dental-basic` is **[unknown]**) and a 50% service margin **[assumed]**: Iran ≈ 10 × 171,000 ÷ 0.5 ≈ 3.4 million toman (the pioneer anchor is 3 million toman, 30,000,000 rial); Germany-delivered ≈ 10 × €46 ÷ 0.5 ≈ €910, far above the addendum's "from €249". If setup is delivered remotely from Iran, the German price is set by the **local alternative** (agency rates **[unknown]**), not by the Iranian cost.

**What the illustration teaches:**
1. Iran's market-derived figure lands near the existing pioneer anchor, which supports the anchor's order of magnitude, but it **cannot absorb included human support**. Support should be self-service by default, with paid support in book 3 (P-4 already makes professional setup paid).
2. The UAE result swings by 60% on one unknown index (competitors). The wage index there reflects a receptionist labour market that is cheap relative to clinic revenue. **For clinics, value is driven by chair time (dental fees), which we have not measured.** The UAE needs competitor and dental-fee data before any book.
3. Germany shows the opposite risk: software at €39 is comfortably above the floor only if no German-cost human time is included.

## Value evidence for digitalisation (priors, not promises)

| Claim | Evidence | Generalisability limits |
|---|---|---|
| SMS reminders cut no-shows | Meta-analysis of 21 studies: no-shows 15% vs 21%, risk ratio 0.75 (0.68–0.82); attendance 67% vs 54% (`src:robotham-2016-bmjopen`) | Mostly hospital and outpatient clinics in high-income countries; search ended in 2015; no effect in the mental health subgroup. **A pediatric dental RCT (JADA 2011, seen via search only, not verified) found voice reminders beat SMS (8.2% vs 17.7% no-shows)**, so the dental effect is uncertain. Several reminders work better than one (same review). |
| Administrative work is costly | US academic system: billing and insurance work costs $20.49 and about 13 minutes per primary care visit, 14.5% of primary care professional revenue (`src:tseng-2018-jama`) | US billing complexity is unusual. Says nothing about appointment-booking time in Iranian clinics. **Admin time saved per booking is [unknown]: measure it in pilots.** |
| Fast lead response converts better | HBR 2011 (Oldroyd, McElheran, Elkington) is the usual citation (`src:hbr-2011-lead-response`) | Only the abstract was readable. The widely quoted "5 minutes / 21×" figures come from a 2007 InsideSales/MIT study, per secondary sources, **not verified**. US B2B sales leads, not clinic patients. Use as direction, not as a number. |

## Iran specifics

- **Inflation:** CPI 42.2% in 2025 (`src:wb-wdi-api`). Türkiye's is 34.9%. Every Iranian book needs an effective date and a review date (standard §8), and contracts need an indexation clause (pricing proposal §4.9).
- **Rial vs toman:** books store integer rial with a currency code and display toman (ADR 0003). Competitor data uses `IRT` for toman (pass 1).
- **Multiple rates:** the IMF classifies Iran as "other managed" and records multiple currency practices (`src:imf-areaer-2023`). The legacy official rate in WDI is 42,000 rial per USD (2023), which is unusable. Live rates: CBI remittance 2,031,442 and free market 2,865,000 rial per USD (December 2026), a 41% gap. The model above is invariant to this choice for the market factor. **Costs paid abroad** (AI, foreign hosting) should be floored at the rate Karbaft actually pays, which is probably free-market-linked **[assumed]**.
- **How Iranian SaaS publishes prices:** annual prepaid plans in toman, often with installments and renewal discounts. Monthly billing is the exception. Prices are shown "+10% VAT" (Hesabfa, Melli Payamak, Didar; passes 1–2). VAT for 1405 is 10%; the bill's 12% was not enacted (`src:zharfban-vat-1405`, medium). The minimum wage for 1405 is 5,541,850 rial a day plus a 22,000,000 rial monthly household allowance (`src:economicsgate-minwage-1405`).
- **Sanctions shape the competitor set:** Iranian-issued cards cannot pay abroad, and people use prepaid-card intermediaries with steep fees (`src:aljazeera-2019-iran-cards`, 2019). US authorities penalised SAP partly for not geo-blocking Iranian users (`src:dechert-sap-2021`), so vendors block Iran. GitHub's 2021 licence is an exception (`src:github-iran-2021`). **Consequence:** in Iran the competitor index uses local vendors only. The flip side is a risk for Karbaft's foreign lane: collecting EUR or AED as an Iran-linked business needs legal review (ADR 0029: no foreign payment adapter yet).

## (e) Flexible and non-monetary value exchange

| Option | Seen in practice | When it fits Karbaft | Risks and guardrails |
|---|---|---|---|
| **Pilot or pioneer pricing** | Reservkade 30% launch discount; the karbaft.ir pioneer dental plan (passes 1–2; pack.json) | The first clinics in each market, time-boxed (P-14) | Anchors future prices low. State the list price and the end date, and version it. Never below the floor without an approved subsidy |
| **Outcome or revenue share** | Marketplaces charge per booking (Pedra 80,000–420,000 rial per booking, pass 2); commerce platforms take a share of sales (pass 1) | Units where value is countable (bookings made, recovered visits) | Attribution disputes, revenue volatility, and the need for trusted data. Medical advertising rules may limit per-patient fees (pricing proposal §4.8). Needs a legal check |
| **Referral credits** | Common wallet credits (Karbaft has a prepaid wallet, FD-20) | Clinic-to-clinic referrals in the dental network | Credits are a liability on the books. Cap them, give them an expiry, and keep them out of cash |
| **Barter or in-kind** (for example a case study, testimonials, data for product improvement, a demo site we may show) | Widespread in agency practice **[unverified]** | The first reference customers | It must be written down with a value. Patient data is never part of it (H0 rule, pricing proposal §4.3). Tax treatment of barter is **[unknown]** |
| **Equity-like partnerships** (a revenue share for a reseller or a partner clinic group, or co-ownership of a vertical pack) | Partner and agency pricing is deferred (P-17) | Later, for a local partner who brings a market | Governance, dilution and conflict of interest. Founder decision; legal review first |
| **Annual prepay and installments** | Iranian norm (pass 1) | Iran, to protect against inflation | Inflation erodes prepaid value for Karbaft unless the price is set high enough; refund terms are needed |

## (f) Data still needed and how to collect it

| Gap | Method | Owner / issue |
|---|---|---|
| Server price V, CPU per site under load, storage | ArvanCloud bill; load test | founder, #526 (infrastructure costs) |
| Setup and support hours per solution | Time log for the first 3–5 clinics (the pricing proposal asks for the first 3 months) | #530 (customer validation) |
| AI and SMS cost per clinic per month | Wallet ledger (`asm:ai-cost-per-message` is measured at 45 toman) | #527 (AI and agent costs) |
| Value per clinic: no-show rate before and after, appointments per month, contribution per visit, receptionist minutes per booking | Pilot baseline for 4 weeks, then 8 weeks with reminders, with the same clinic as its own control (#393). Record dental fee ranges from the clinic, not from the patient | #393 (no-show outcome trial) |
| Willingness to pay | **Interviews** (at least 5 clinics per market, as the pricing proposal suggests): current spend on software, receptionist cost, no-show cost, alternatives. **Survey** once there are 30 or more respondents per market **[assumed]**: Van Westendorp's four questions ("too cheap", "cheap", "expensive", "too expensive") for the T3 bundle described in local terms, then Gabor-Granger at 3–5 price points inside the range found, asked separately, with order effects noted. **Conjoint** only for packaging decisions with a much larger sample later | #530 (customer validation) |
| UAE and GCC competitors for booking and clinic software; agency rates for website setup in Iran, the UAE and Germany | Extend #525 (pass 3) | #525 (competitor pricing database) |
| Exchange-rate rule | The founder chooses the rate per purpose: display, costs, foreign quotes | founder |
| Salaries for the other 17 markets; reputable SMB software market sizes | National statistics and salary surveys; market sizes stay `unknown` unless a reputable public figure exists | #529 (regional books) |

## (g) Risks

| Risk | Why it matters | Mitigation |
|---|---|---|
| **Currency volatility** | Iran 42% inflation; Türkiye 35% (`src:wb-wdi-api`). Prices erode within months | Effective and review dates on every book; review every 6 months or on a stated CPI trigger; consumption (AI, SMS) stays metered, not bundled |
| **Multiple Iranian rates** | One price can look 41% different depending on the rate | Use the invariant market factor; name the rate in `fx_source_id`; floor imported costs at the rate actually paid |
| **Arbitrage between regional prices** | A UAE or German business buys the Iranian book | Price by the customer's **market of operation** (business address, tax ID, payment currency, phone country), not by language or IP. Entitlements are signed per market (#200). Iranian books are payable only through Iranian gateways |
| **Perceived unfairness** | A German clinic learns an Iranian clinic pays 3–5% as much; a UAE client learns the work is done remotely from Iran | Publish the principle ("prices reflect local economics and local delivery costs") and not each country's discount. Disclose where services are delivered from |
| **Underpricing in low-price markets** | A market-derived price below the floor becomes the anchor | The floor rule (standard §5); fix the product, not the price |
| **Overfitting weak data** | Several indices rest on one source or low-confidence data (UAE wages, one European booking competitor) | Show the confidence of each index; don't publish a book with an index at `low` without the founder's sign-off |
| **Sanctions and payments** | Collecting foreign currency as an Iran-linked business | Legal review before any foreign-lane price list (ADR 0029) |

## Coverage of `economics.csv`

246 of 328 rows are known. Complete for all 20 markets: GDP per capita (nominal and PPP), PPP factor, exchange rate (Afghanistan to 2020 only; Iran's is the legacy rate), inflation, de facto rate regime (IMF, as of April 2023), VAT (three markets low or medium confidence). Minimum wage: 19 of 20 (none for the UAE). ILO average earnings: 16; clerical and professional earnings by occupation: 9 each. Role-specific salaries (office admin, web developer): Iran, UAE, and Germany for developers only. **SMB software market size: unknown in all 20.**
