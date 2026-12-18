# Proposal: universal product tiers, from Static to Autonomous

**Date:** 2026-12-18 · **Status:** **principles approved in FD-53** (T0–T8 ids and Persian labels; tiers are maturity classes, not cumulative purchases; standalone products and bundles; availability per solution × feature × market; EUR reference currency; FD-47 stands). **No price, entitlement or sellable tier here is approved.** The §2 status column is superseded by `data/business/features.csv`. **Box:** 2 (control room sends entitlements) and 3 (site enforces them).
**Source:** the founder's addendum of 2026-12-18 ("Universal Product Tiers, Pricing Architecture & Commercial Page Factory"), checked against the repo. Part of the opportunity program (`docs/research/2026-12-18-opportunity-program-baseline.md`).
**Rule from `docs/business/README.md`:** every number is marked **[measured]**, **[sourced]**, **[assumed]** or **[unknown]**. Every price below is **[assumed]**, a planning hypothesis and not an offer.

## 1. The idea

Karbaft sells **levels of digital maturity**, not website packages: T0 to T8, from a free sandbox to governed autonomous operations. A tier says *what kind of capability* the customer gets. Industry, size, users, locations, deployment, languages, support and billing are **separate dimensions** that set the final configuration and price. A customer moves up the ladder on the same site, with no migration.

This fits rules that are already approved:
- **FD-22:** industry feature sets are composed from shared capabilities. A tier is one more composition axis.
- **FD-20:** billing is a prepaid wallet per business. Usage charges (AI, SMS, automation runs) draw from the wallet. The tier sets the allowance and the caps.
- **#200 (feature gates and tiers):** the control room signs the entitlements and the site enforces them with one gate. **This issue is the future engineering home of the tier model.** Nothing new is designed here.
- **ADR 0016 / principle 8:** the agent is an operator with an autonomy level per Command. T7 and T8 are **settings of that autonomy**, never a bypass of it.

## 2. The tiers, with what exists today

Status per capability: **built** (in the code, with tests), **partly** (built with limits), **designed** (approved spec, no code), **planned** (an issue, no spec) or **none**. This is a first pass from module names, specs and issues, and the feature-availability registry has to confirm each cell before any page claims it.

| Tier | Name | Customer gets | Today in Karbaft | Pricing model (proposal) |
|---|---|---|---|---|
| T0 | Community / Free (رایگان / جامعه کاربری) | A demo or trial site, explore mode, self-hosted community edition (AGPL) | Demo sites through «ساخت دمو» (FD-48) **built**; explore mode #263 (visitors walk a demo's admin without signing up) **planned**; trial sign-up #195 (landing and self-serve trial) **designed** | Free, time-limited |
| T1 | Static | Informational site: services, portfolio, contact, SEO | Pages, menu, sitemap, Persian SEO **built** | One-time setup |
| T2 | Dynamic | CMS, blog, forms, dashboard, analytics, more languages | Blog, dashboard, bazdid analytics **built**; lead forms **built**; pages in `ar`/`en` **built** (slices 2a, 2b); blog posts in other languages #484 (blog posts in a second language) **planned** | Subscription |
| T3 | Interactive | Bookings, inquiries, payments, customer portal | Clinic booking (`appointments`) **built**; shop catalogue + request form **built**; Zibal provider **built** (plans on karbaft.ir); shop online checkout **none** (FD-42); visitor accounts / portal #198 (customer's own dashboard) **on hold** | Subscription + modules |
| T4 | Operational | CRM, projects, inventory, finance, staff | `crm`, `leads` **built**; licences, knowledge **built**; invoices, stock, books #329 (sale and purchase invoices, stock, simple books) **designed**; Moadian #330 (when to integrate e-invoicing) **open question**; projects, HR **none** | Modular subscription |
| T5 | Automated | Rules, schedules, reminders, notifications, integrations | Booking reminders and owner alerts **built**; scheduler and outbox **built**; generic workflow/rules engine **none** (master reference §9: later) | Subscription + run allowance |
| T6 | AI-Powered | Assistants, document processing, content generation | Dashboard assistant (changesets, approval) **partly**; visitor assistant **"later"** everywhere (FD-47); content engine #361 (each site plans, writes and publishes its content) **designed**; multimodal #359 **planned** | Subscription + AI from the wallet |
| T7 | Agentic | Specialised agents, memory, tool use, coordination | Engine: durable runs, roles, budgets, approvals **built but idle** (#326); per-skill autonomy **parked** | Agent packages + consumption |
| T8 | Autonomous | Goal-driven, proactive, governed operations | Goals and background agent #326 (the AI pursues the owner's goals, a human approves) **planned**; first outcome trial #393 (fewer missed dental appointments) **planned** | Custom + consumption |

**What this means for selling now:** T1 to T3 can be offered today, within FD-47. T4 can be offered in part (CRM and leads). T5 to T8 are **"coming" or "vision"** on every page, and no plan sells them.

## 3. Rules for the tier model

1. **Tiers are cumulative by default, but modules stay configurable.** A T3 clinic can add CRM without buying T4 as a whole. The tier is a bundle and a label, not a wall.
2. **Not every tier fits every solution.** A static portfolio has no T7. Mark it `n/a` rather than inventing content.
3. **Tier is independent** of organisation size, deployment (cloud, onprem), licence and support level.
4. **Autonomy is never unlimited.** T7 and T8 work only through Commands, policy, budgets and the approvals in ADR 0025. External effects (SMS, payments, publishing) need approval until the founder changes that rule. A clinic's T8 covers non-clinical administration only, as the master reference §2 already says.
5. **Every claim comes from the registry.** A tier page lists only features whose status is `built` or higher. Anything else shows as "coming" with its issue.

## 4. Pricing dimensions (proposal)

The tier is one row in this table. The other rows adjust the configuration and the price:

| Dimension | Values | Charge type |
|---|---|---|
| Maturity tier | T0 … T8 | recurring |
| Industry | general, specialised, regulated | recurring add-on |
| Organisation size, users, locations | individual … enterprise; seats; branches | recurring |
| Deployment | managed cloud (arvan-box), onprem mini PC, foreign lane (ADR 0029), private | recurring or one-time |
| Languages | base only, + `ar`/`en`, fully localised | recurring add-on |
| Design | template, premium theme, custom | one-time |
| Modules | CRM, shop, booking, … | recurring per module |
| Automation, AI, SMS | runs, tokens, messages | **usage, from the prepaid wallet (FD-20)** |
| Support | standard, professional, dedicated | recurring |
| Setup and services | done-for-you setup #170 (pricing rework), content, migration | one-time |
| Commercial model | direct, agency, reseller, white-label | discount or revenue share |

One-time, recurring, usage, third-party (for example Kavenegar's SMS price) and tax charges are always shown on separate lines.

## 5. Price ladder: hypotheses only

The addendum proposes a ladder in EUR for planning: T1 €99–299 one-time, T2 €9–29, T3 €29–59, T4 €59–149, T5 €99–249, T6 €149–399, T7 €299–999 and T8 €999+ per month. All of these are **[assumed]**.

- For **Iran**, prices are in toman on screen and integer rial in storage (principle 5, ADR 0003). The only real anchors are the pioneer dental prices already in the karbaft.ir pack, **[measured: in `sites/karbaft.ir/pack.json`]**: a 30,000,000 rial setup and 5,000,000 rial a month for the dental basic site, plus a 5,000,000 rial consultation and a 10,000,000 rial deposit. These sit at T1–T2 and stay drafts under FD-47.
- For the **foreign lane**, EUR or AED would apply, but no foreign payment adapter exists (foreign-lane RFC §1).
- **Market ≠ language ≠ currency.** An English page for a Dubai client uses UAE pricing; a German-language page does not imply German pricing. Every price record carries `market`, `locale` and `currency` separately.
- Cost floors come from the existing pricing proposal: about 16–17 MB of RAM per site **[measured]**, AI about 45 toman per message **[measured]**, and human time as the real cost **[assumed]**.

## 6. The same tiers for four industries

The tier names stay fixed, and what each tier contains changes with the industry. Cells marked *coming* are not sold.

| Tier | Dental clinic (pack `dental`) | Surveying / engineering (`engineering`) | Restaurant (`restaurant`) | Small manufacturing (no pack) |
|---|---|---|---|---|
| T1 | Clinic site, services, doctors, contact | Portfolio and contact | Menu, location, hours | Company site and product catalogue |
| T2 | Editable site, dental blog, gallery | Project gallery, articles, services | Editable menu, offers | Editable catalogue, documents |
| T3 | Online booking, inquiries | Quote requests | Reservations (booking), order request form | RFQ form (request form) |
| T4 | Leads and CRM | Clients and leads; projects *coming* | Orders, stock *coming* | Inventory, procurement *coming* |
| T5 | Reminders (built), follow-ups *coming* | Notifications *coming* | Reminders *coming* | Workflows *coming* |
| T6 | Clinic information assistant *coming* (FD-47) | Document and knowledge assistant *coming* | Customer assistant *coming* | Document intelligence *coming* |
| T7 | Booking and marketing agents *vision* | Proposal and research agents *vision* | Purchasing agent *vision* | Procurement agent *vision* |
| T8 | Governed non-clinical admin *vision* (#393) | Project monitoring *vision* | Routine operations *vision* | Approved workflows *vision* |

## 7. Commercial product types (beyond tiers)

Customers can also buy a single product: a site, a landing page, a store, one module, an assistant, one agent configuration, an industry pack, a theme, a language pack, a geography pack, an integration, hosting, setup, content, custom development or an enterprise licence. Each product gets a stable id (`prod.<family>.<name>`), a pricing unit, its dependencies, the tiers it applies to, an availability status and an approval status. The registry is a file in the program's data folder, not a database.

## 8. Pages

- **One solution page per solution**, not one per article. Many articles link to the same solution (many-to-many).
- Each solution has these sub-pages: overview, features, pricing (or "request a quote"), demo, agents, workflows, compare and configure. **Tier pages** (`/static/`, `/automated/`, …) exist only where they say something distinct, and the rest are not built or are `noindex`.
- URLs follow the engine: `fa` at the root, `/en/…` and `/ar/…` (ADR 0028). This differs from the addendum's `/en/solutions/…` everywhere, because Persian has no prefix.
- While FD-47 holds, no pricing page goes live. Pages show "request a quote" and record a lead with consent, as the landing strip already does (FD-44).

## 9. Questions for the founder

1. ~~Adopt T0–T8 and Persian names~~ **Approved (FD-53):** رایگان / جامعه کاربری، ایستا، پویا، تعاملی، عملیاتی، خودکار، هوشمند، عامل‌محور، خودگردان.
2. ~~Cumulative?~~ **Approved (FD-53):** not mandatory cumulative purchases; bundles and standalone products both exist.
3. **Approved approach (FD-53):** availability per solution × feature × market, never a whole tier. Candidates: T1–T2 now (after verification); T3–T4 as verified configurations only; T5–T6 as limited verified capabilities or pilots; T7 a roadmap or controlled pilot; T8 vision.
4. **Approved (FD-53):** EUR is the reference price-book currency; local currencies are separate (Iran: rial for accounting, toman for display); the final accounting currency needs validation.
5. Should the existing pioneer dental prices become the T1/T2 anchor for dental?
6. Does #200 (feature gates and tiers) become the engineering home of the tiers, with this file as its commercial spec?

## 10. Future engineering (planning only, not built in this phase)

Entitlement gate and signed entitlements (#200); pricing calculator and quote page; a demo per tier (#257, #262); wallet allowances per tier (FD-20); usage metering for automation runs; foreign payment adapter (ADR 0029); per-tier upgrade without restart (#200). These are recorded here and in the tracking issue, not built.
