# Pricing decisions for the founder (register)

**Date:** 2026-12-18 · **Status:** every row is **proposed**. Once the founder approves a row, it moves into `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md` with a number. Standard: `2026-12-18-pricing-standard.md`.
"Default" means the addendum's recommended policy, adjusted where the repo already decided something.

| # | Decision | Options | Default | Why, and what already binds it | Status |
|---|---|---|---|---|---|
| P-1 | Commercial positioning | affordable mass market · premium professional · enterprise · several segments | **Several segments**, entering with affordable professional (SMB) | Master reference §2: five paying dental clinics first; VISION Horizon 2 is SMB | proposed |
| P-2 | Open-source monetisation | hosting and services · commercial licence · hybrid | **Hosting, services, packs and agents**; commercial licence only after legal review | Kernel is AGPL-3.0; contributor rights unverified | proposed |
| P-3 | Primary platform unit | per user · per business instance · per module · hybrid | **Per business instance**, plus modules and seats where they apply | One SQLite and one process per business (FD-24); RAM per site is the measured cost | proposed |
| P-4 | Setup | always free · always paid · DIY free, professional paid | **DIY free, professional (D2+) paid** | #170 (done-for-you setup and maintenance); human time is the real cost | proposed |
| P-5 | AI consumption | bundled unlimited · fully metered · allowance + overage | **Allowance + metered overage from the wallet, with caps** | FD-20 prepaid wallet; engine budgets (ADR 0025) | proposed |
| P-6 | Workflow pricing | per workflow · per run · configuration + runs | **Configuration + run allowance** | No generic workflow engine yet, so this rule is future | proposed |
| P-7 | International pricing | identical worldwide · regional books · per-country books | **Regional books** derived from one reference, with country books where needed (Iran, UAE) | Founder's global scope (2026-12-18); foreign lane ADR 0029 | proposed |
| P-8 | Target gross margin (software) | 50 · 60 · 70 · 75 · 80% | **Test 70–80%**, and set it per product once costs are measured | Server cost V unknown | proposed |
| P-9 | Public package count | 3 · 4 · 8 · fully configurable | **4 families** (Presence, Business, Intelligence, AI Workforce) over the 9 tiers | Keeps the public page simple | proposed |
| P-10 | Industry pricing | fixed industry premium · identical · by specialist requirement | **By specialist requirement only** | FD-22: features are composed from shared capabilities | proposed |
| P-11 | Public price visibility | all public · all by quote · standard public, custom by quote | **Standard public, custom by quote**, but **only after FD-47 is lifted** for each page; until then "request a quote" | FD-47: plans stay drafts | proposed; conflicts with FD-47 until lifted |
| P-12 | Autonomous operations pricing | fixed · usage · base + usage + assurance | **Base + usage + assurance**, with hard caps | Governance constraints; no unlimited autonomy | proposed |
| P-13 | Free and community offer | none · self-hosted community · free sandbox · both | **Both**: AGPL self-hosted and a time-limited trial site | #195 (landing and self-serve trial), #263 (explore mode) | proposed |
| P-14 | Discounts | none · annual · pioneer · partner | **Annual + pioneer (time-boxed) + partner**; each discount versioned | The pioneer dental price is already "locked 1405/9/21" | proposed |
| P-15 | Enterprise | public price · contract | **Contract** | — | proposed |
| P-16 | Managed services | not offered · offered at D3–D5 | **Offered** (D3 managed first) | Master reference §1: service-led | proposed |
| P-17 | Partner and agency pricing | none · discount · revenue share · white-label | **Later**; record as future work | No partner programme yet | proposed |
| P-18 | Currency per lane | — | **Iran: rial stored, toman shown; foreign lane: EUR or AED**, invoiced manually until a payment adapter exists | Principle 5, ADR 0003, ADR 0029 | proposed |

**How to answer:** reply "approve all defaults", or give the row numbers to change. Approved rows get FD numbers, and the standard's status changes to match.
