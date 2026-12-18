# Pricing decisions for the founder (register)

**Date:** 2026-12-18 · Standard: `2026-12-18-pricing-standard.md` · Approved principles: **FD-53** (tiers, modular architecture, pricing principles, EUR reference currency; no monetary price approved) and **FD-20** (prepaid wallet).
**Reconciled on 2026-12-18 against FD-53, FD-20, FD-47 and master reference §1.** A row counts as **resolved** only where an approved decision already says it. **Every number stays unapproved.**

## Resolved by an existing decision

| # | Decision | Resolved as | By |
|---|---|---|---|
| P-5 | AI consumption | Usage is charged separately, through the prepaid wallet, with caps. An included allowance plus metered overage fits both decisions; the size of each allowance is a price, so it is still open. | FD-20, FD-53 |
| P-6 | Workflow pricing | Configuration (one-time) and runs (usage) are separate charges. | FD-53 (charges kept separate) |
| P-7 | International pricing | Shared price books: a EUR reference book plus market books with their own currencies. | FD-53 |
| P-10 | Industry pricing | No industry premium; a price follows real requirements. | FD-53 |
| P-16 | Managed services | Offered: Karbaft is service-led and product-enabled. | master reference §1 (D) |
| P-18 | Currency per lane | EUR reference; Iran keeps rial for accounting and toman for display; foreign lane in local currency; the final accounting and contract currency needs validation. | FD-53 |
| — | Bundles vs standalone | Both; tiers are not cumulative purchases; nothing is charged twice. | FD-53 |

## Still open: needs the founder

| # | Decision | Options | Recommendation | Why it matters |
|---|---|---|---|---|
| P-1 | Commercial identity and first customer | software platform · agency · AI automation company · **hybrid platform + services**; first customer: micro and small businesses, or all with priorities | **Hybrid platform + professional services; micro and small businesses first** (dental, then the other packs) | It sets what the landing pages lead with and who the pilots are for |
| P-2 | Open-source monetisation | free core + paid services · commercial licence · paid extensions · hybrid | **Free core + paid hosting, setup, packs and agents**; no commercial licence before legal review | The kernel is AGPL-3.0; any licensing change is the founder's (FD-54) |
| P-3 | Primary platform unit | per user · **per business instance** · per module · hybrid | **Per business instance**, with seats and modules on top | One process and one SQLite per business (FD-24) |
| P-4 | Setup for DIY customers | DIY free, professional paid · always paid | **DIY free, professional (D2+) paid** | Human time is the real cost (pricing proposal §1) |
| P-8 | Target gross margin | 50–80% | **Test 70–80%**, and set it per product once the server cost is known | Needs the server price V (#526, infrastructure costs) |
| P-9 | Public package families | 3 · **4** · 8 · configurable | **4: Presence (T1–T2), Business (T3–T4), Intelligence (T5–T6), AI Workforce (T7–T8)** | Persian names to be chosen with them, for example حضور دیجیتال، کسب‌وکار دیجیتال، کسب‌وکار هوشمند، نیروی کار هوش مصنوعی |
| P-11 | Public price visibility | all public · all by quote · **standard public, custom by quote** | Standard public **only after FD-47 is lifted page by page**; until then, request a quote | FD-47 |
| P-13 | Free and community offer | AGPL self-hosted · a time-limited trial · both | **Both** | Licensing and trial terms (#195, landing and self-serve trial) |
| P-14 | Discounts | annual · pioneer · partner | **Annual + time-boxed pioneer**, each versioned | The pioneer dental price is already "locked 1405/9/21" |
| P-19 | Requests for features that don't exist yet | reject · roadmap · paid custom work · **evaluate: roadmap or paid** | **Evaluate each one**: roadmap if reusable (FD-22), paid custom work otherwise, never a promise of a date | It protects the order of work (FD-42, FD-43) |

## Consolidated recommendations for final approval (2026-12-18)

These combine this register's defaults with the consultant's review of 2026-12-18. **Approving them approves policies only; every monetary amount stays unapproved (FD-53).**

| # | Exact recommendation |
|---|---|
| P-1 | Karbaft is a **software platform plus professional services**. The first customers are **micro and small businesses**, starting with dental and the existing packs. |
| P-2 | **Hybrid open-source model:** an AGPL core that anyone may self-host, plus paid hosting, setup, packs, premium themes, agents and services. Any commercial licence or licence change needs legal review and the founder's approval first. |
| P-3 | The platform unit is **one business instance**. Seats, modules and consumption are charged on top. |
| P-4 | **Self-service setup is free where the product makes it possible** (D0). Professional setup (D1–D5) is paid and priced from book 3 (services). |
| P-8 | Software targets a **70–80% gross margin**, to be tested. Human services have their own margin, calculated separately. The floor is direct cost ÷ (1 − margin). |
| P-9 | **Four customer-facing families over the nine technical tiers:** Presence · Business · Intelligence · AI Workforce (حضور دیجیتال · کسب‌وکار دیجیتال · کسب‌وکار هوشمند · نیروی کار هوش مصنوعی). Solution pages may show more specific packages. |
| P-11 | **Standard prices public, custom work by quote.** Each price goes public only after it is approved **and** the founder lifts FD-47 for that page. Until then, every page says "request a quote". |
| P-13 | **The community edition (self-hosted AGPL), plus public demos and a trial with stated limits** (duration, quotas; synthetic data on demos). |
| P-14 | **One standard discount policy** based on commitment (annual), volume, market and real cost. A time-boxed pioneer price is allowed. Every discount is versioned, and no discount goes below the delivery floor without an approved subsidy. |
| P-19 | **Requests for features that don't exist:** evaluate their general value. If reusable, the feature goes on the roadmap (FD-22, FD-42 order); if not, paid custom development. Never promise a date. |

## Deferred: not needed until the tier or partner exists

P-12 (autonomous operations: base + usage + assurance, hard caps), P-15 (enterprise by contract), P-17 (partner and agency pricing).

**How to answer:** reply "approve the recommendations", or give the P numbers to change. Approved rows join FD-53 as an amendment or get their own FD number.
