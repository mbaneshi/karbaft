# Monetization options for a personal assistant in Iran (مدل‌های درآمدی)

**Status: PROPOSAL and scenario analysis. No price, plan or forecast here is decided or validated.** Prices are the founder's call (FD-20 chose a prepaid wallet for metered usage; pricing tiers for businesses are in `docs/business/2026-12-10-pricing-proposal.fa.md`). The hold on #380 (personal assistant that becomes your software) and #344 (personal-assistant proposal) stands; this file only prepares the decision.

Evidence tags: [VERIFIED] measured in Karbaft or read on the vendor page, [SECONDARY] relayed by news or third party, [INFERENCE] my reasoning, [HYPOTHESIS] needs validation. Where a number is missing the text says NOT FOUND or unverified. Every worked example is **illustrative, not forecast**.

## 1. Facts we can lean on

| Fact | Value | Tag and source |
|---|---|---|
| AI cost per assistant message, gpt-4o-mini via AvalAI | 37.5 to 80 toman, average about 45 | [VERIFIED] wallet ledger of the dental-clinic assistant, markup 0 (`2026-12-10-pricing-proposal.fa.md` section 1). **Not a consumer workload**: message length, memory and tool use will differ |
| Assistant messages per month per clinic | 300 to 1,000 | [HYPOTHESIS] assumption in the same file, not measured |
| Persian text tokenisation | Arabic script about 2x tokens per character vs Latin on cl100k | [VERIFIED] for Arabic (arXiv 2510.12389); Persian figure NOT FOUND, [INFERENCE] similar; measure our own corpus (research B section 4) |
| GapGPT reseller tiers | Eco 219,000, Plus 539,000, Pro 1,699,000 toman per month; ProMax price not stated | [VERIFIED] gapgpt.ir/pricing, fetched 2026-12-20 (research B). Dated; reseller prices move |
| GapGPT earlier prices | Plus 400,000, Pro 1,170,000 toman (Apr 2026) | [SECONDARY] Digikala Mag. Plus up roughly 35 percent in about 8 months [INFERENCE from two sources] |
| Hooshang | 500,000 toman per month, 1,350,000 per 3 months | [SECONDARY] Digikala Apr 2026 |
| Bale AI | 17.5M monthly users, more than 400,000 subscriptions, more than 1M questions per day; subscription price NOT FOUND | [VERIFIED as company-reported] Zoomit, 3 Aban 1405. Ratio 400k / 17.5M is about 2.3 percent, but "subscriptions" and "monthly users" are different definitions: order-of-magnitude anchor only [INFERENCE] |
| Global anchors (USD per month) | ChatGPT Go 8, Plus 20; Claude Pro 20; Gemini AI Plus 4.99, AI Pro 19.99 | [VERIFIED] Notebookcheck, 1 Nov 2026. No sourced USD to toman rate, so no conversion is given here |
| Inflation | 91 percent point-to-point (SCI, Nov 2026) vs 74.5 percent (Central Bank urban series): sources conflict | [SECONDARY] research A section 3 |
| Mobile data | about US$2.25 per 30 GB in Tehran (May 2026); rial price list NOT FOUND | [VERIFIED news] research A section 4 |
| Zibal limits and fee | 50M toman per transaction, 100M per day per national code; fee 1 percent, minimum 1,000, maximum 8,000 toman | [SECONDARY] third-party (rade.ir) cited in `docs/business/2026-12-10-catalog-zibal-readiness.fa.md`; code constant `MAX_PRICE_RIAL` matches the 50M cap; verify with Zibal |
| Plans | one-off purchase with a duration; no auto-renew | [VERIFIED] code audit, CAP-042 |
| Wallet | prepaid, per site, not per person | [VERIFIED] CAP-041, #446 (per-user wallet) open |
| Hold | default 5,000 toman per hold, 15 minute expiry | audit note on CAP-043 (`wallet.rs`); I did not re-verify the constant |
| Kavenegar | OTP template service only on the "advanced" plan (600,000 toman per year per the pricing proposal); per-SMS price unknown | [SECONDARY] kavenegar.com/pricing.html as read on 2026-12-10 |
| SMS market reference | 14.8 to 23.4 toman per Persian SMS part, by operator | [SECONDARY] Melipayamak table, revised 6 Aban 1405; it is a competitor's price, not Kavenegar's |
| SMS price inflation | three to four increases in under a year, including 45 percent (Shahrivar 1405) and 40 percent (Aban 1405) | [SECONDARY] Melipayamak blog (pricing proposal section 4) |

Structure of cost [INFERENCE from the registry]: 127 of 171 needs list at least one capability marked `metered` and 11 list a `paid` one (CAP-001 chat, CAP-016 document understanding and the like are metered). So almost every need has a variable inference cost, and any free tier has to be a **quota**, not "unlimited".

## 2. Options evaluated

| Model | How it works here | Fits | For | Against / Iran-specific risk | Proposal |
|---|---|---|---|---|---|
| Free tier | Small monthly quota of messages; core organisation (reminders, notes, calendar) free because it is cheap and deterministic | everyone; essential for IND-01, IND-03, IND-20 with low willingness to pay | Acquisition; trust features (NEED-002, NEED-334) should not be paywalled; 42 of 63 capabilities are `free` in the registry | Abuse and SMS-OTP cost per signup; Bale AI and some resellers have free tiers, so free is the baseline expectation (research B) | Keep, as a hard quota with a visible meter |
| Monthly subscription | Fixed toman per month | IND-17, IND-08, IND-12 where value is recurring | Predictable revenue; matches reseller market (GapGPT 219k to 1.7M) | No auto-renew in the platform today (CAP-042); 91 percent inflation makes a fixed price decay fast; Zibal cap 50M is not binding at these prices | Possible only with a renewal-reminder flow (manual renew) until recurring payment exists; verify recurring options with the payment provider (NOT FOUND) |
| Prepaid wallet | Top up, spend per use | all segments, especially variable income (ATT-INC-02) and low confidence in subscriptions | Already the platform's chosen model (FD-20); cost-aligned; no failed renewals | Balance erodes in real terms (see 5.4) so users top up small amounts and pay the minimum fee share; per-site wallet, no per-person wallet yet (#446) | Core for metered use; needs per-person wallet |
| Pay-per-use | Price per document, per OCR, per voice minute | document-heavy needs: NEED-212 (understand official or medical documents), NEED-129 | Clear value per action; "pay-per-document plausible" in `needs.csv` | Price must be quoted in toman at point of use; re-quote often because costs move with the rate | Same engine as wallet; show cost before action (NEED-334) |
| Premium packs | Pack-level purchase (Konkur, migration, finance) | IND-02, IND-05, IND-08 (`wtp_H` 3 to 5) | Matches `high` willingness-to-pay needs (NEED-014, NEED-032, NEED-212, NEED-025) | Needs packs to exist; seasonal demand (Konkur) | Strong candidate for early revenue tests; one-off plan purchase fits the current `plans.rs` |
| Student plan | Discounted tier with verification | IND-03, IND-02, IND-01 | Segment is large and AI-ready (`ai_adoption_H` 4 to 5) | `wtp_H` is 1 to 2; verification costs effort; teenage minors need parental payer | Test as price tier only after evidence of usage; decide payer (student vs parent) first |
| Family plan | One payer, several seats, shared household space | IND-17, IND-16, IND-19, IND-20 (paid by adult child) | `needs.csv` notes "paid by family" for caregiver needs | Shared-device privacy (ATT-DEV-04); child data sensitivity; wallet per person missing | Hypothesis; test with the parent as payer (VAL-18) |
| Professional plan | Higher tier with business tooling | IND-08, IND-10, IND-11, IND-12, IND-09 | Highest `wtp_H` (IND-08 and IND-12 are 4); bridges to Karbaft Business | Overlaps the business pricing tiers (9M to 99M toman packages in memory notes); avoid cannibalising; compliance (professional confidentiality) | Offer via the business bridge, not a separate price book |
| Hybrid | Free quota + wallet for metered use + one-off packs + optional subscription | all | Matches how the platform already bills (wallet) and how Iranian competitors price | Complexity of explaining; four prices in toman at once | **Working proposal:** free quota, prepaid wallet as the default, packs as one-off plans, subscription only after renewal exists |

## 3. Mapping to segments

`wtp_H` and `ai_adoption_H` are manual 1 to 5 hypotheses from `data/prioritization-segments.csv`, not measurements.

| Segment | wtp_H | ai_adoption_H | Likely payer | Candidate model (proposal) | Notes |
|---|---|---|---|---|---|
| IND-12 content creator and online seller | 4 | 4 | self | wallet + professional plan (bridge to shop) | Overlaps Karbaft Business; revenue may sit on the business side |
| IND-05 migration and study abroad | 5 | 5 | self or family | premium pack (one-off) + wallet | "high, no price evidence" in `needs.csv`; sanctions friction for foreign steps |
| IND-17 parents | 3 | 3 | self | subscription or family plan + wallet | Children's data is highest sensitivity |
| IND-08 small-business owner | 4 | 3 | self (business) | professional plan, via Karbaft Business | Time-poor; invoicing and follow-up needs |
| IND-03 undergraduates | 2 | 5 | self, tight budget | free quota + low wallet top-ups; student tier later | Largest adoption, lowest `wtp_H` |
| IND-02 Konkur candidates | 3 | 4 | parent | seasonal premium pack | Many are minors: parent pays and consents |
| IND-11 freelancers | 3 | 4 | self | wallet + invoicing pack | Foreign income payment friction (NEED-040, NEED-301) |
| IND-20 retired | 2 | 1 | adult child | family plan or free | Voice-first; stress case |
| IND-14 tradesperson | 2 | 2 | self | pay-per-use, wallet | Voice-first; cash economy; stress case |

Needs with `high` or `medium-high` willingness to pay in `needs.csv` (hypotheses): NEED-014 Konkur plan, NEED-018 language, NEED-024 coding, NEED-025 licensed professionals, NEED-032 migration pipeline, NEED-212 documents, NEED-213 credentials, NEED-318 delegation with approval, NEED-320 build a small tool, NEED-327 national-network fallback. Distribution over all 171 needs: medium 68, low 63, low-medium 18, unknown 12, high 8, medium-high 2.

## 4. Affordability, inflation and payments

1. **Real value of a fixed price decays.** [INFERENCE] 91 percent a year is about 5.5 percent a month; 74.5 percent is about 4.7 percent a month (monthly equivalent = (1 + annual rate)^(1/12) - 1). A toman price set today is worth roughly 5 percent less every month, and the vendor's own costs may be linked to the exchange rate (AvalAI price to toman link: not verified). Prices need a stated review period (the business proposal already says every 6 months).
2. **Small top-ups pay a high fee share.** With the Zibal fee [SECONDARY] of 1 percent, min 1,000, max 8,000 toman: top-up T gives fee share = max(1,000; min(8,000; 0.01 T)) / T. Examples (illustrative): T = 20,000 gives 5.0 percent; T = 50,000 gives 2.0 percent; T = 100,000 gives 1.0 percent; T = 800,000 gives 1.0 percent; T = 2,000,000 gives 0.4 percent. Together with inflation, users will prefer small, frequent top-ups. A minimum top-up is a design choice to test.
3. **Cap.** One purchase above 50M toman cannot go through one transaction (relevant for annual or multi-seat professional plans, not for monthly consumer prices).
4. **No auto-renew.** Subscriptions need a "renew now" reminder through SMS or Bale; each reminder costs SMS money and conversion. [INFERENCE]
5. **Reseller exposure.** Iranian aggregators wrap foreign APIs and degrade in shutdowns (research B headline 3); a hybrid with a local model is differentiating, but local inference capacity cost per user is NOT FOUND.
6. **International context.** Global price anchors are USD 5 to 20 per month (section 1). Iranian reseller prices are in toman and rose within months; I did not source an exchange rate or income data (household income deciles NOT FOUND, research A), so no affordability ratio is computed. Do not assume a global price transfers.

## 5. Scenario formulas (illustrative, not forecast)

Named variables:

- `M` messages per user per month; `c` toman cost per message (measured 37.5 to 80); `k` consumer-workload multiplier on `c` (unknown, `k` at least 1; Persian tokens and memory may push it above 1)
- `S` OTP or reminder SMS per user per month; `s` toman per SMS (unknown for Kavenegar; competitor reference 14.8 to 23.4)
- `P` plan price per month; `g` gateway fee share (section 4.2); `m` markup on usage (the business proposal suggests 20 to 30 percent as a proposal; current `ai_markup_percent` = 0)
- `Q_f` free message quota per month; `p` share of free users who become paying

**5.1 Variable cost per active user per month:** `C = k * M * c + S * s + V_share`, where `V_share` = server cost per user (business model is server price / 20 sites, price unknown; for the personal product the per-user share is not computed).

Worked example (illustrative): M = 300, c = 45, k = 1: 13,500 toman. M = 1,000, c = 80, k = 1: 80,000 toman. Same with k = 2 and c = 45: 27,000 (M = 300) and 90,000 (M = 1,000).

**5.2 Usage price with markup:** `price_per_message = k * c * (1 + m)`. Example: c = 45, k = 1, m = 25 percent: 56 toman per message. Gateway fee comes on top at top-up time (section 4.2).

**5.3 Free tier cost:** `C_free = Q_f * k * c`. Example: Q_f = 30, c = 45, k = 1: 1,350 toman per free user per month.

**5.4 Break-even conversion of free users:** a paying user yields `margin = P * (1 - g) - C_paid`. One paying user covers `margin / C_free` free users, so need `p >= C_free / (margin + C_free)`. Example using the GapGPT Eco price only as a reference value for `P` (not a recommendation): P = 219,000, g = 1 percent, C_paid = 45,000 (M = 1,000, c = 45), margin = 216,810 - 45,000 = 171,810; p >= 1,350 / (171,810 + 1,350) = 0.78 percent. If `k` = 2: C_paid = 90,000, margin = 126,810, C_free = 2,700, p >= 2,700 / 129,510 = 2.1 percent. The point is the sensitivity to `k` and `M`, not the figure.

**5.5 Abuse exposure:** each fake account costs about `Q_f * k * c + s`. Example: Q_f = 30, c = 45, s = 20 (inside the competitor range): about 1,370 toman; 1,000 fake accounts cost about 1.37M toman per month. Defences are throttles per phone and device, verified phone, and quota only after verification (check list below).

**5.6 Hold vs per-message cost:** hold size `H` = 5,000 toman (audit note) covers `H / (k*c)` messages: 133 at c = 37.5, 111 at c = 45, 62 at c = 80 (k = 1). A user with 3,000 toman could afford more than 37 messages yet may be blocked if a hold must be reserved up front. [INFERENCE: depends on how holds are applied to chat; the hold should be sized per call, not per session, to avoid blocking small wallets.]

**5.7 Family plan, seat price:** `P_family = P_1 * (1 + (n - 1) * d)` with `d` the incremental seat share. Example (illustrative): P_1 = 219,000, n = 4, d = 0.4: 481,800. No evidence that families pay this; test before offering (VAL-18).

## 6. Commercial checks required before any price is published

| Check | Why | Status |
|---|---|---|
| AvalAI resale terms | Can we meter and resell its models to consumers at markup? | Unverified (pricing proposal risk 4) |
| Kavenegar resale and OTP terms and per-SMS price | OTP cost per signup; template approval; plan fee | Price NOT FOUND (page refers to sales); OTP plan 600,000 toman per year as read |
| SMS cost per signup | `s` in 5.1 and 5.5; competitor 14.8 to 23.4, three to four hikes per year | Needs a quote |
| Free-tier abuse | See 5.5; per-phone and per-device throttles; quota after phone verification | Design needed |
| Hold size vs per-message cost | 5,000 toman default vs 37.5 to 80 per message (5.6) | Audit note; verify and tune |
| Per-person wallet | #446; wallet is per site today | Not built |
| Recurring payments | No auto-renew; provider option unverified | NOT FOUND |
| Enamad, CRA licensing, VAT and e-invoicing of our own sales | Needed for gateways and legal sales | NOT FOUND for consumer AI (research D gap) |
| Consumer refund and complaint rules | Prepaid balance and refund policy | NOT FOUND |
| Local model per-user capacity cost | Needed to price the cutoff-resilient tier | NOT FOUND (research B gaps) |
| Reseller price drift | GapGPT moved 35 to 45 percent in 8 months | Re-check before each decision |

## 7. Experiments

Pricing hypotheses are tested in `validation-plan.md`: VAL-16 (Van Westendorp), VAL-17 (price ladder), VAL-18 (family payer), VAL-19 (wallet top-up size), VAL-20 (free quota abuse and cost), VAL-22 (cost per active user). No price is proposed here; prices come from those tests plus cost data.

## Open questions

- Is the product's unit of price a message, a task, a document, or a monthly bundle? (Affects `M` and complexity.)
- Does recurring payment exist with Iranian gateways for subscriptions, or do we stay one-off plus wallet?
- Which wallet scope (per person, per household, per business) should the bridge use? See `business-personal-bridge.md`.
- Who pays for minors (IND-01, IND-02, IND-23): parent wallet or separate sub-wallet?
- Does the founder want revenue from this product to sit on the personal brand or on the business tier (IND-12, IND-08 overlap)?
- What is the real consumer `k` (messages longer, memory attached, voice)? Needs a measured pilot, see VAL-22.

## Sources

- `docs/business/2026-12-10-pricing-proposal.fa.md` (measured AI cost, SMS references, risks).
- `docs/business/2026-12-10-catalog-zibal-readiness.fa.md` (Zibal limits and fee, third party).
- Research B (competitors, pricing, tokenisation), 2026-12-20: GapGPT pricing page, Digikala Mag Apr 2026, Zoomit Bale report, Notebookcheck 1 Nov 2026.
- Research A section 3 and 4 (inflation, data price), research D gaps (licensing), research E (macro).
- `data/capabilities.csv` (CAP-041, CAP-042, CAP-043 audit notes), `data/needs.csv` (willingness_to_pay), `data/prioritization-segments.csv`.
