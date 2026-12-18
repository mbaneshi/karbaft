# Commercial ontology, readiness model and price books (v0)

**Date:** 2026-12-18 · **Status:** draft. The principles come from FD-52, FD-53 and FD-54; the details are proposed. **Box:** none (planning data).
**Purpose:** 1,000 articles must not turn into 1,000 inconsistent products. Every commercial object has one id and one record, and pages, articles, demos and quotes **refer** to records instead of copying them. Ids and statuses follow `data/business/README.md`.

## 1. Objects

| Object | Id | Is | Is not | Record lives in |
|---|---|---|---|---|
| Industry | `ind:`, `fam:` | a kind of economic activity (ISIC; the Iranian licence families) | a price driver by itself (FD-53) | `industries.csv` (later), `data/licenses/families.json` |
| Archetype | `arch:` | how a business operates (A1–A7) | an industry | `docs/roadmap/README.md` |
| Market | `geo:` | where something is sold, with its law, tax, payments and providers | a language | `countries.csv` (later) |
| Locale | `lang:` (BCP 47) | language + script + region for content and display | a market or a currency | `languages.csv` (later) |
| Currency | ISO 4217 | the unit of a price book | a market (UAE pages may quote EUR) | price book |
| Organisation type | `org:` | structure and governance (solo, multi-branch, cooperative) | size | `organisations.csv` (later) |
| Scale | `S0`–`S7` | size, used for packaging | a tier | pricing standard §3 |
| Persona | `persona:` | the reader or buyer (clinic owner, office manager) | an organisation | `personas.csv` (later; the plan's free-text `persona` maps to it) |
| Customer problem | `prob:` | a need in the customer's words | a feature | `problems.csv` (later) |
| Business goal | `goal:` | an outcome with a metric (fewer no-shows) | a workflow | the goals spec (#326, goals and background agent) |
| Capability | `cap:` | a family of functionality (booking) | a crate or a screen (master reference §4) | `docs/roadmap/matrix.csv` |
| Feature | `feat:` | one verifiable function (SMS reminder) | a promise | `data/business/features.csv` |
| Module | crate id | the compiled unit that delivers features (`appointments`) | a product | `crates/modules/*` |
| Workflow | `wf:` | a process that runs across features (appointment to service) | a module | `workflows.csv` (later) |
| AI skill | `skill:` | a versioned procedure an agent can use | an agent | engine roles (ADR 0025) |
| AI agent | `agent:` | a role with skills, tools, a budget and authority | an employee or a licensed professional | `agents.csv` (later), `intelligence/agents.csv` |
| Product | `prod:` | something sellable on its own (CRM module, AI agent configuration) | a solution | `data/business/pricing/units.csv` → `products.csv` |
| Solution | `sol:` | a **definition**: problems + capabilities + features + workflows + agents + products for a segment | something you can buy as such | `solutions.csv` (pilots first) |
| Tier | `T0`–`T8` | capability maturity (FD-53) | a bundle, a plan or a size | tiers proposal |
| Bundle | `bundle:` | a set of products sold together (Presence, Business…) | a tier | price books |
| Offer | `offer:` | **a purchasable configuration**: solution + tier + entitlements + delivery level + market + price reference | a solution | `offers.csv` (none until a price is approved) |
| SKU | `sku:` | an exact offer variant (monthly or annual, a number of locations) | an offer family | `offers.csv` |
| Entitlement | `ent:` | what an offer switches on, and its quotas | a feature (it **grants** features) | the offer, enforced later by #200 (feature gates and tiers) |
| Pricing unit | `prod:` row in `units.csv` | what is counted (per instance, per run) | a price | `units.csv` |
| Price | `price:` | an amount in a price book, with an effective date and approval | a hypothesis | price books (§4) |
| Demo | `demo:` | a reproducible demonstration of a solution and tier | an offer | demo catalog (#257, #340) |
| Article | `art:` | educational or commercial content | a product page | `content-plan/*.csv` |
| Landing page | `page:` | a public page for a solution, feature, tier or market | an article | page inventory (#520 W9) |

### Relationships, the ones that matter

```
problem ─┐
goal ────┼─> solution ─ needs ─> capability ─> feature ─(evidence)─> module
persona ─┤      │                      └────── workflow ─ agent ─ skill
industry ┘      │
market ─────────┼─> offer = solution × tier × entitlements × delivery × market × price-ref
locale ─────────┘      └─> sku
article ─(many-to-many)─> solution ─> landing page ─> demo · features · pricing · quote
```

Rules:
1. **A solution is not for sale and an offer is.** No offer exists until it has an approved price (FD-47 and FD-53). Until then a page shows the solution and "request a quote".
2. **A tier is not a plan.** A plan, bundle or offer *uses* tiers to describe its capability level.
3. **The market is not the language, and the language is not the currency.** An article has a subject market (`market`) and publication languages (`languages`), set independently. A German-language article about Germany may be published in Persian first.
4. **Features are granted by entitlements and proven by evidence**, never by the page that describes them.

### Missing relationships, to add when each registry is built
- persona and problem as ids (they are free text in the plan today): add them with the pilot packages;
- solution → products → offers: there are no `solutions.csv` or `products.csv` yet (pilots first);
- article → evidence: claims point to `feat:` ids today, and still need to point to `src:` evidence for market facts (the intelligence registry);
- feature → market availability (for example SMS reminders work only through Iranian gateways today).

## 2. Readiness: internal dimensions and the public label

The plan's `claim_status` (`available` · `coming` · `vision`) **stays as the public editorial label**. Internally, readiness has independent dimensions:

| Dimension | Scale | Kept on |
|---|---|---|
| Technical | proposed · designed · planned · in-development · built | feature |
| Testing | untested · unit-tested · tested on a demo or staging site · production-proven | feature |
| Commercial | unavailable · pilot · by quote · generally available | offer |
| Geographic | unassessed · restricted · supported | feature × market, offer × market |
| Localisation | none · machine draft · reviewed · native-reviewed | page × locale |
| Demo | concept · storyboard · prototype · working | demo |
| Pricing | hypothesis · researched · cost-validated · customer-tested · proposed · approved · published | price |
| Editorial | planned · briefed · drafted · reviewed · approved | article, page |
| Publication | unpublished · noindex preview · published · retired | article, page |

**Mapping to the public label** for a claim about feature *f* in market *m*:
- **available:** technical ≥ built, **and** testing ≥ tested, **and** geographic(f, m) = supported. For a *sales* claim (rather than a description), commercial must be ≥ pilot as well.
- **coming:** technical is designed, planned or in-development **and** an issue tracks it; or the feature is built but not yet supported in that market.
- **vision:** everything else.

A built feature is not automatically sellable, and something sellable in Iran is not automatically sellable in Germany.

## 3. The content plan's metadata: review

The plan already covers: a stable id (doubling as the canonical topic id; translations are variants of the same `art:`), category (primary dimension), atlas refs, persona, market (the subject market), languages (publication), stage (funnel), intent, problem, solution, tiers, claim status, capabilities, CTA, priority and status.

**Add, and only these**, as columns once the feature registry has landed and the pilot packages have proven the shape:

| Column | Why | Values |
|---|---|---|
| `products` | the article's commercial references beyond the solution | `prod:` ids, `;`-separated |
| `evidence` | where the product and fact claims are backed | `feat:` and `src:` ids |
| `demo` | the demo destination | `demo:` id or empty |
| `review` | maintenance policy | `stable` (yearly) · `product` (on feature change) · `market` (6 months) · `price` (on every price change) · `law` (3 months) |

Not added, because they belong to records rather than articles: `offer_id` and `pricing_ref` (the solution leads to its offers and prices); `localization_status` (it lives per page × locale); `research_status` (tracked with `status` = `briefed`). Persona and problem ids come with the pilot packages.

## 4. Seven price books

Every price comes from exactly one book. A solution's price list is **composed** from these books and is never written by hand.

| # | Book | Holds | Units (`units.csv`) | First inputs |
|---|---|---|---|---|
| 1 | **Platform and licensing** | instance per tier, core entitlements, community and trial terms | `prod:site.*`, `prod:enterprise` | P-2, P-3, P-13 |
| 2 | **Modules and products** | CRM, booking, shop, projects, knowledge, packs, themes | `prod:module.*`, `prod:pack.*`, `prod:theme` | the feature registry |
| 3 | **Services** | setup, design, content, migration, training, customisation, managed services D1–D5 | `prod:services.*`, `prod:support` | delivery hours (#526, infrastructure costs; #530, customer validation) |
| 4 | **AI** | assistants, agents AG0–AG8, skills, allowances, overage | `prod:ai.*` | wallet ledger costs (#527, AI and agent costs) |
| 5 | **Automation** | workflows WF0–WF8: configuration, maintenance, runs | `prod:workflow`, `prod:automation.runs` | — (no generic engine yet) |
| 6 | **Infrastructure** | hosting per deploy target, storage, backups, domains | `prod:hosting` | the server price V (#526) |
| 7 | **Markets** | currency, rounding, tax, local adjustments, pass-through third-party prices | `prod:sms`, `prod:payment` | regional books (#529) |

**Service labour is priced on its own (book 3)**, so a cheap self-serve subscription never hides 20 hours of founder time. For each solution, the quote shows: software (books 1, 2, 4 and 5), services (book 3), infrastructure (book 6) and market adjustments (book 7).

Example of the mechanism (illustrative EUR **hypotheses**, not prices): a dental clinic is platform + CRM + booking + automation allowance + AI + hosting; an engineering office is platform + CRM + projects + documents + automation allowance + AI + hosting. The difference comes from the modules, not from the industry.

File: `data/business/pricing/README.md` lists the books and their files. All books are empty of approved prices.

## 5. The ten pilot commercial packages

The pilots validate this ontology before content is produced at scale (FD-54). The selection follows repo evidence (existing packs, the dental focus, the surveying office as the first real business, the foreign lane):

| # | Pilot | Tests | Repo anchor |
|---|---|---|---|
| 1 | Dental clinic | health administration, booking, FD-47 assistant wording | `pack:dental`, #393 (fewer missed dental appointments), dental plans on karbaft.ir |
| 2 | Surveying and engineering office | A1 professional services, quotes | `pack:engineering`, the surveying office (VISION), `cad` |
| 3 | Restaurant or café | booking + catalogue as a menu | `pack:restaurant` |
| 4 | Online retail: mobile shop | catalogue + request form, no checkout | `pack:mobile-shop`, `mobile.json` |
| 5 | Freelancer / solo professional | the smallest organisation, T1–T2 | `pack:professional` |
| 6 | Small manufacturing workshop | operational complexity, mostly `coming` | archetype A7; no pack |
| 7 | Standalone AI sales assistant | a standalone agent, governance | engine (ADR 0025), #415 (revenue circulation) |
| 8 | Invoice and receipt automation | a standalone workflow, Moadian dependency | #329 (invoices, stock, simple books), #330 (when to integrate Moadian) |
| 9 | German business website | international localisation, a market without availability | language layer, FD-52 |
| 10 | Multilingual export company (handicrafts, carpets) | cross-border, fa/en/ar | `pack:handicrafts`, foreign lane |

Each package contains: a canonical article brief, the problem, the persona, a solution definition (`solutions.csv` row), landing page content, applicable tiers, a feature entitlement matrix (from `features.csv`), readiness per dimension, a pricing hypothesis or quote path, a demo specification, localisation needs, agents and workflows, the conversion path, evidence refs and future engineering dependencies. They go in `data/business/pilots/<n>-<slug>.md`.
