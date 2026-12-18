# Karbaft pricing standard (the "pricing constitution"), v0

**Date:** 2026-12-18 · **Status:** draft for the founder. **No price in this file is approved or offered** (FD-37: final prices are the founder's; FD-47: plans stay drafts). **Box:** 2 (control room: price books, entitlements) and 3 (site: enforcement, wallet).
**Source:** the founder's addendum "Universal Pricing Standard & Commercial Decision Program" (2026-12-18), checked against the repo. Part of #520 (program tracking). Builds on `2026-12-18-product-tiers-proposal.md` (T0–T8), `2026-12-10-pricing-proposal.fa.md` (measured costs, dental draft packages) and FD-20 (prepaid wallet).
**Labels, as in `README.md`:** **[measured]**, **[sourced]**, **[assumed]**, **[unknown]**.

## 1. Purpose

A small set of rules from which any price can be derived: for an industry solution, a single module, one agent, one workflow, a whole business OS, in any market. The goal is one price model, not 1,000 separate pricing decisions.

## 2. What drives price, and what does not

| Dimension | Effect on price | Rule |
|---|---|---|
| Industry | conditional | Charge for specialist requirements (an extra module, compliance work), never for the industry's name |
| Country / market | direct | Local costs, currency, purchasing power, tax, payment availability |
| Language | conditional | Charge for translation and localisation work, never for which language it is |
| Organisation type and size | conditional / direct | Price follows actual users, locations and consumption, not a size label |
| Website / application type | direct | Complexity and scope |
| Modules, features | direct | Entitlements, never charged twice when a tier already includes them |
| AI agents, workflows | direct | Configuration, execution, supervision |
| Integrations, hosting, design, compliance | direct | Effort, consumption, obligations |
| Customer problem / value | indirect | Shapes positioning and value-based checks, not the formula |
| Articles, public demos | none | Acquisition, always free |
| Personalised demo | conditional | Free while it is a sales step (#194, per-prospect demo links); paid only if it becomes a configuration project |

## 3. Independent dimensions (codes)

These are never mixed. A quote names one value on each axis that applies.

| Axis | Codes | Notes |
|---|---|---|
| Capability maturity | **T0–T8** (Community, Static, Dynamic, Interactive, Operational, Automated, AI-Powered, Agentic, Autonomous) | From the tiers proposal. Tiers classify capability; they are not mandatory cumulative subscriptions. An AI research agent can be bought without a website. |
| Organisation scale | **S0–S7** (personal 1 · micro 2–5 · small 6–20 · growing 21–50 · medium 51–250 · large 251–1,000 · enterprise 1,000+ · ecosystem) | For packaging. Charges follow real users and usage. |
| Customisation complexity | **C0–C5** (standard · configured · customised · specialised · bespoke · mission-critical) | |
| Delivery | **D0–D5** (DIY · assisted · done-for-you · managed · fully managed · dedicated) | #170 (done-for-you setup plus maintenance) lives at D2–D3 |
| AI agent maturity | **AG0–AG8** (informational · assistant · specialist · tool-enabled · workflow agent · proactive · coordinating · multi-agent team · goal-driven) | Renamed from the addendum's A0–A8, because A1–A7 are the archetypes in `docs/roadmap/` |
| Workflow complexity | **WF0–WF8** (single action · simple rule · multi-step · conditional · cross-module · cross-system · AI-enhanced · agentic · goal-driven) | Renamed from W0–W8 to avoid the workstream ids in #520 |
| Infrastructure | managed cloud (arvan-box) · onprem mini PC · foreign lane host (ADR 0029) · private / dedicated | Every feature works in both cloud and onprem |
| Assurance and support | standard · professional · dedicated (with response times) | |
| Market | `geo:` + currency + price book | Separate from language (`lang:`) |
| Licence | AGPL-3.0 kernel and server · Apache-2.0 SDK and themes (`CLAUDE.md`) | See §10 |

## 4. Charge categories (shown separately on every quote and page)

1. **One-time:** setup, design, migration, configuration, training.
2. **Recurring:** platform per business instance, modules, agents, support, maintenance.
3. **Consumption:** AI, SMS, workflow runs, storage. **These draw from the business's prepaid wallet** (FD-20), with an included allowance, caps and customer-set limits.
4. **Third-party:** for example Kavenegar's SMS price and Zibal's fee, passed through at cost or with a stated margin.
5. **Taxes and adjustments:** VAT where it applies, approved discounts and credits.

A customer always sees what is paid once, what recurs and what depends on use.

## 5. How a price is set

Five checks, combined:

| Method | Question | Repo input today |
|---|---|---|
| Cost | What does delivery cost us? | RAM 16–17 MB per site at idle, 96 MB cap **[measured]**; about 20 sites per server **[assumed]**; server price V **[unknown]**, the founder to fill it in from the ArvanCloud bill; AI about 45 toman per message (37.5–80) **[measured]**; human time for setup, content and support is the real cost **[assumed]** (`2026-12-10-pricing-proposal.fa.md` §1) |
| Margin | What price keeps it sustainable? | **Price floor = direct delivery cost ÷ (1 − target gross margin)** |
| Competition | What do customers pay for alternatives? | Not yet researched with sources (#522, the atlas and content program; pricing research P1) |
| Value | What economic value does the customer get? | Not measured; the first outcome trial is #393 (fewer missed dental appointments) |
| Willingness to pay | What will customers accept? | Not tested; founder-led dental meetings are the first test (master reference §2) |

Rules:
- **Below the floor is not allowed** unless a subsidy is intentional and approved (for example the pioneer dental price).
- **Gross profit is not net profit.** R&D, marketing and administration come on top.
- **A value-based price below the cost floor** means the product, its positioning or its segment needs to change. The answer is not a cheaper price.
- No invented savings, demand or competitor prices. Every figure carries its label.

Worked example (illustrative only): direct cost €30 a month at a 75% target margin gives a floor of €120 a month.

## 6. Pricing unit registry

`data/business/pricing/units.csv` has one row per product category, giving its primary unit, its secondary unit and the charge categories it uses. The rule against duplicate charges: if a tier includes a module, adding that module costs nothing.

## 7. Reference price book: hypotheses

`data/business/pricing/price-book-reference.csv` holds the addendum's EUR ladder (T0–T8 setup "from" amounts and monthly fees) and its add-on ranges. **Every row has the status `hypothesis` and `publication_allowed = false`.** It is a starting point for research, not a price list.

The Iranian anchor that actually exists is the pioneer dental plan in `sites/karbaft.ir/pack.json` **[measured]**: a setup of 30,000,000 rial and 5,000,000 rial a month for the dental basic site, plus a consultation at 5,000,000 rial and a deposit at 10,000,000 rial. These are drafts under FD-47.

## 8. Regional price books

- **One global reference book plus regional books.** No identical worldwide price, and no unrelated per-country prices invented by hand.
- Per market, consider purchasing power, competition, local operating cost, tax, payment availability, currency volatility, legal limits and support cost.
- **Iran:** prices are stored as integer rial with a currency code and shown in toman (principle 5, ADR 0003). With high inflation, every price book has an effective date and a review date.
- **Foreign lane (ADR 0029):** EUR or AED, but there is no foreign payment adapter yet, so quotes are invoiced manually.
- **Language never sets the price.** A Persian-speaking business in Germany uses the German book.
- A regional adjustment never goes below the delivery floor unless a subsidy is approved.

## 9. AI agents and workflows

- **Agents (AG0–AG8):** the price reflects model use, reasoning effort, tool calls, run frequency, memory, retrieval, monitoring, human supervision and the value of the work done. It is always made of an allowance plus metered use from the wallet, with budget caps. **Unlimited AI or autonomous execution is never sold.** Every agent runs within the engine's budgets and approvals (ADR 0025). External effects need approval unless the founder changes that rule.
- **Workflows (WF0–WF8):** a configuration fee, plus a maintenance fee where it applies, plus a run allowance with a stated overage price.
- Both can be bought on their own, without a platform package.

## 10. Open source and licensing

The kernel and server are AGPL-3.0, so anyone may self-host (T0 Community). Revenue comes from managed hosting, setup, support, packs, premium themes, agents and services. A commercial licence for the AGPL parts would need every contributor's rights to be clear first. **Legal review comes before any commercial-licence offer.**

## 11. Customer-facing packages vs. internal detail

Internally: nine tiers and hundreds of units. On the public pricing page: **four package families**:

| Family | Tiers | Status today |
|---|---|---|
| Presence | T1–T2 | sellable once FD-47 is lifted |
| Business | T3–T4 | partly sellable (booking, catalogue, leads, CRM) |
| Intelligence | T5–T6 | coming |
| AI Workforce | T7–T8 | vision |

A static one-time site remains a separate entry offer. Solution pages may show more specific packages.

## 12. Pricing record (per solution, per tier, per market)

```yaml
id: price.sol.dental-clinic.T3.ir        # price.<solution>.<tier>.<market>
solution: sol:dental-clinic
tier: T3
scale: S1
complexity: C1
delivery: D2
market: geo:ir
currency: IRR                             # stored in rial, shown in toman
book: ir-2026-12                          # price book id with its effective date
charges:
  one_time: {setup: pending}
  recurring: {platform: pending}
  consumption: {ai: wallet, sms: wallet}
  third_party: [kavenegar_sms, zibal_fee]
entitlements: {sites: 1, locations: 1, staff: 3, booking: true, crm: true}
addons: [extra-location, premium-support]
economics: {direct_cost: pending, target_margin: pending, competitor_evidence: pending, customer_validation: pending}
governance: {status: hypothesis, publication_allowed: false, approved_by: null, version: 1}
```

The entitlements block is the commercial side of #200 (feature gates and tiers): the control room signs them and the site enforces them.

## 13. Lifecycle of a price

`hypothesis → researched → cost-validated → customer-tested → proposed → approved → published → revised → retired`

Each step is recorded in the commercial approval register (`data/business/pricing/approvals.csv`, to be created when the first price is approved), with a version, an effective date, the approver, grandfathering and exceptions. **Only `approved` or later may appear on a public page, and only after the founder lifts FD-47 for that page.**

## 14. Research program (the pricing epic's child issues)

1. Competitor pricing database: for each product, the source URL, the date checked, market, currency, model, tiers, entitlements, limits, overages, setup fees and contract terms. Facts and links only, never copied pages (master reference §16).
2. Infrastructure economics: fill in V (server price) and measure CPU per site under load, backups and storage.
3. AI economics: cost per message and per task from the wallet ledger; the cost of the local model.
4. Industry economics: budgets and labour costs for the first families, with sources.
5. Regional economics: the Iran and UAE books first.
6. Customer validation plan: interviews and pilot offers (dental first).
7. Financial model: margins, break-even, MRR, CAC (no forecasts without inputs).
8. Pricing page content standard ("request a quote" until FD-47 is lifted).

## 15. Future engineering (planning only)

Price book store and calculator; quote generator; entitlement signing and gate (#200); wallet allowances per tier and agent (FD-20); run metering for workflows; subscriptions and renewals; foreign payment adapter (ADR 0029); tax handling, including Moadian (#330, when to integrate e-invoicing). None of this is built in this phase.
