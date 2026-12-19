# Competitor pricing, pass 1 (2026-12-18)

**Status:** draft, part of #525 (competitor pricing database) under #520 (opportunity program tracking). Planning data only. This file holds public facts with links, plus labelled interpretations. It holds no Karbaft prices, margins or internal economics (pricing standard §5, master reference §16).

**Files:** `competitors.csv` (36 rows), `price-history.csv` (176 rows), `sources.csv` (37 rows appended after the 3 seed rows). Every row has a `src:` id and was checked on 2026-12-18.

## Method and limits

- One read of each vendor's public pricing page with a fetch tool. No sign-ups, no logins. Facts were recorded, not page text.
- **Region:** pages were read from outside Iran. Several showed a regional currency: Squarespace, Shopify, Notion and n8n showed EUR, and Odoo showed CAD. Each row states the currency the page showed. Prices for other regions may differ.
- **No FX conversion.** `amount_monthly_norm` is in the original currency (`fx_rate=1`). It divides annual totals by 12, or by the term length for Mixin. Cross-currency comparison needs a rate source first.
- `IRT` means Toman, which is 10 IRR. It is not an ISO 4217 code. It is used because Iranian pages price in Toman. Kavenegar's line prices are in IRR, as the page shows them.
- **Promotions:** where a page showed a list price and a discount, the list price is recorded and the discount goes in `notes`. Webzi is the exception: its discounted figure is recorded and flagged.
- **Terms not checked:** `robots_allowed` and `automated_ok` are `unknown` on every new source. Under the README, no further automated or scheduled reading should happen until those are checked.

## Coverage

| Result | Count | Competitors |
|---|---|---|
| Prices verified from the vendor page | 30 | Portal, Webzi, Shopfa, Sazito, Mixin, ParsPack, Didar, Reservkade, Kavenegar (plan and line fees only), WordPress.com, Wix (vendor blog), Squarespace, Webflow, Shopify, WooCommerce, HubSpot (Free and Starter), Zoho (Free and CRM Plus "from" only), Bitrix24, Odoo (garbled text, medium), Calendly (billing toggle unclear), SimplyBook.me, Zapier, Make, n8n, Notion, Umami, Hetzner, DigitalOcean, Zid, Lindy |
| Low confidence | 1 | Salla. The page returned 403; figures come only from a search snippet of the official page |
| Unknown | 5 | Vitrin (404), ArvanCloud (redirect notice only), Nobat.ir (no public practitioner tariff), Pipedrive (403), Relevance AI (Enterprise, contact sales) |

## Price ranges by category (entry paid tier to top published tier)

Monthly figures are per month. "y" means billed yearly. All figures come from `price-history.csv`.

| Category | Global | Iran (IRT) | GCC (SAR) |
|---|---|---|---|
| Site builder | WordPress.com Personal $4 (y) to $9; Wix Light $17 (y) to $24, up to Business Elite $159 to $172; Squarespace Basic €12 (y) to €17, up to Advanced €69 to €79; Webflow Basic $15 (y), CMS $25 (y) | Webzi شرکتی 4,188,000 per year, up to ویژه 19,200,000 per year; Vitrin unknown | — |
| Commerce | Shopify Basic €27 (y) to €36, Grow €79 to €105, Advanced €289 to €384, Plus from €2,100; Webflow Ecommerce $29 to $212 (y); WordPress.com Commerce $45 (y) to $70; WooCommerce core $0, with hosting $25–350 per month and extensions $29–299 per year (vendor's ranges) | Portal 4,000,000 to 45,000,000 per year; Webzi store 5,100,000 to 27,600,000 per year; Sazito 11,420,000 to 180,000,000 per year; Shopfa 18,000,000 to 55,000,000 per year; Mixin 3,570,000 per 3 months to 9,780,000 per 14 months, plus a one-time setup fee of 1,500,000 | Zid Starter free, Rise 99 and Growth 299 per month, Pro by contact; Salla Plus 990 and Pro 2,990 per year (low confidence) |
| CRM / business suite | HubSpot Free (2 users), Starter $20 per seat list ($7–10 new-customer promotion); Zoho Free (3 users), paid editions unknown; Bitrix24 Free, then Basic $49 (y) to $69 per organisation (5 users) up to Professional $199 to $289 (100 users); Odoo One App free, Standard CAD 35.20 (y) to 44 per user | Didar 1,140,000 to 2,160,000 per user per month, plus VAT; no monthly payment option | — |
| Booking | Calendly Free, Standard $10 and Teams $16 per seat, Enterprise from $15,000 per year; SimplyBook.me Free (10 bookings), Basic €11.9 (y) to €13.9, up to Premium €49.9 to €59.9 | Reservkade 720,000 to 3,590,000 per month list (30% launch discount); Webzi booking 9,880,000 to 27,600,000 per year; Nobat.ir unknown | — |
| Automation and agents | Zapier Pro $19.99 (y) to $29.99 (750 tasks), Team $69 to $103.50; Make Core $11 (10,000 credits) to Teams $36; n8n Starter €20 (y, 2,500 executions), Pro €50, Business €667 (self-hosted); Lindy Team $49.99 per seat (5,000 credits); Relevance AI unknown | — | — |
| Hosting / infra | DigitalOcean $4 (512 MiB); Hetzner CPX02 €5.49 excl. VAT (Helsinki), €6.49 in Germany; Umami Free, Pro $20, Business $200 | ParsPack WordPress 1,100,000 to 3,870,000 per month (two unlabelled price sets); ArvanCloud unknown | — |
| Collaboration | Notion Plus €9.50, Business €19.50 per seat (billing period not labelled) | — | — |
| Messaging | — | Kavenegar plan fee: Standard free, Advanced 600,000 per year, Ultra 1,200,000 per year; per-SMS rate not published; lines 650,000 to 2,625,000,000 IRR | — |

## Pricing units seen

| Unit | Who uses it |
|---|---|
| Per site or store, flat | WordPress.com, Wix, Squarespace, Webflow (site plans), Shopify, Zid, Salla, all Iranian builders |
| Per seat or user | HubSpot, Zoho, Odoo, Didar, Calendly, Notion, Lindy, Webflow (workspace seats) |
| Per organisation, with user bands | Bitrix24 (5, 50 or 100 users, then 250 to 10,000) |
| Per task, credit or execution | Zapier (tasks), Make (credits), n8n (executions), Lindy (credits); AI credits also at Webflow, Squarespace and Notion |
| Per event or booking band | Umami (events), SimplyBook.me and Reservkade (bookings per month) |
| Share of sales | WordPress.com 10% down to 0%; Squarespace store fee 2% on Basic; Webflow 2% on Standard; Shopify third-party gateway fee 2% down to 0.2% |
| Per server-hour, capped monthly | Hetzner, DigitalOcean, ArvanCloud (pay-as-you-go) |
| Per SMS or per line | Kavenegar, SimplyBook.me ($8 per 100 SMS), Reservkade (from 340 IRT per SMS segment) |
| Per term (prepaid period) | Mixin (3, 6 or 12 months); most Iranian builders bill annually only |

## What the entry tier includes

- **Free tiers with a hard cap** are the norm abroad: WordPress.com (1 GB, 10% commerce fee), Webflow (2 pages, 50 CMS items), HubSpot (2 users, 1,000 contacts), Zoho (3 users), Bitrix24 (2 users, 5 GB), Odoo (one app), Calendly (1 event type), SimplyBook.me (10 bookings), Zapier (100 tasks), Make (1,000 credits), Umami (100K events, 1 site), Zid Starter (no custom domain).
- **Iranian entry tiers are paid**, after a 7- to 15-day trial. They bundle hosting and a free .ir domain. The cheapest store tier is capped by product count: Portal's مبتدی allows 15 products.
- **The first paid tier** usually unlocks a custom domain or payments (Wix Core, Zid Rise, Salla Plus). Abroad, it also lowers or removes the transaction fee.
- **Setup fees are rare** on self-serve pages. The exceptions are Mixin's one-time 1,500,000 IRT and the unpriced managed setup services: Portal VIP, Shopfa Plus and Odoo Success Packs.

## Observations for tier and price-book design (interpretations, not recommendations)

1. **Interpretation:** Iranian buyers are shown annual prepaid prices in Toman, often with 4 installments and renewal discounts. Monthly billing is the exception (Reservkade, ParsPack). Global vendors show monthly prices with 17–34% off for annual billing. A price book serving both markets probably needs term length and installments as first-class attributes, not just a monthly figure. This bears on the prepaid wallet (FD-20).
2. **Interpretation:** Most vendors tier by limits (products, bookings, executions, users, storage), not by different feature sets. Where features do differ, the gate is the domain, payments or tax settings. That fits availability decided per feature × market (FD-53), with limits as the main lever inside one tier.
3. **Interpretation:** Automation and AI vendors have converged on a pooled credit meter. Spend stops at the limit (Zapier pauses at 3×, Lindy pauses actions, Umami pauses collection) instead of running into open-ended overage. That matches budget-and-approval policies for T5–T7 capabilities.
4. **Interpretation:** Global commerce uses a declining sales fee as an upgrade lever. Iranian builders advertise "no commission" instead, and Zid and Salla publish no sales fee. A per-order or share-of-sales unit may not transfer from one market to the other.

## Biggest gaps (for pass 2)

- **Salla** and **Pipedrive** (403), **Vitrin** (404) and **ArvanCloud** (redirect): recheck these by hand in a browser.
- **Zoho paid editions** and **HubSpot Professional and Enterprise** are not in the page text read. The Calendly and Notion billing toggles are ambiguous.
- **Kavenegar's per-SMS rate** is not published. This is the key unit cost for reminders and OTP in Iran.
- **Nobat.ir** has no public practitioner tariff. Iranian booking needs more vendors (for example Nobat Bale, Nobyta, Ravaal; these were seen in search but not fetched).
- **Iranian WordPress hosting** has only ParsPack, with unlabelled price sets. A second host and ArvanCloud are still needed.
- **Terms and robots** are unchecked for every new source. An FX source for normalisation is missing. `competitor-features.csv` has not been started.
