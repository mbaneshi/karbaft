# The 1,000-topic editorial plan (v0)

Part of #520 (opportunity program tracking), workstream W5. Ids and statuses: `../README.md`.
These are **canonical topics before translation**: a translation is a variant, not a new topic. A row is a plan, not an article. Writing, review and publishing happen in batches, and publishing waits for the founder's go.

## Allocation (founder, 2026-12-18: the prompt's allocation)

| File | Category | Rows | Ids |
|---|---|---:|---|
| `01-industries.csv` | Industries and sub-industries | 200 | `art:0001`–`art:0200` |
| `02-agents.csv` | AI agents and digital workers | 150 | `art:0201`–`art:0350` |
| `03-workflows.csv` | Workflows and business automation | 150 | `art:0351`–`art:0500` |
| `04-features.csv` | Features and capabilities | 100 | `art:0501`–`art:0600` |
| `05-countries.csv` | Countries and regional markets | 100 | `art:0601`–`art:0700` |
| `06-web-types.csv` | Website and application types | 75 | `art:0701`–`art:0775` |
| `07-organisations.csv` | Organisations and departments | 75 | `art:0776`–`art:0850` |
| `08-business-models.csv` | Business and revenue models | 50 | `art:0851`–`art:0900` |
| `09-comparisons.csv` | Competitive alternatives and comparisons | 40 | `art:0901`–`art:0940` |
| `10-integrations.csv` | Integrations and infrastructure | 30 | `art:0941`–`art:0970` |
| `11-localisation.csv` | Languages and localisation | 30 | `art:0971`–`art:1000` |
| `global-expansion-backlog.csv` | Proposed new topics for markets and languages outside Iran (not canonical) | 191 | `art:x0001`–`art:x0191` |

## Columns (the same in every file, in this order)

| Column | Meaning | Values |
|---|---|---|
| `id` | stable id | `art:0001` |
| `category` | file category | `industries`, `agents`, `workflows`, `features`, `countries`, `web-types`, `organisations`, `business-models`, `comparisons`, `integrations`, `localisation` |
| `cluster` | topic cluster inside the category; a hub page per cluster | kebab-case, for example `health-dental` |
| `title_fa` | working title in Persian | |
| `title_en` | working title in English | |
| `slug` | proposed slug (Latin, kebab-case; the engine slugs Persian titles itself) | |
| `subject` | the one thing the article is about | |
| `atlas_refs` | related records, `;`-separated | `fam:dental;pack:dental;arch:A2;cap:booking;geo:ir` |
| `persona` | who reads it | for example `clinic owner`, `office manager` |
| `market` | target market | `geo:ir`, `geo:ae`, … or `global` |
| `languages` | target languages, in order of the roadmap | `fa;en;ar` |
| `stage` | customer-journey stage | `awareness`, `problem`, `education`, `solution`, `evaluation`, `comparison`, `demo`, `pricing`, `purchase`, `onboarding`, `adoption`, `expansion` |
| `intent` | search intent | `informational`, `commercial`, `transactional`, `navigational` |
| `keyword_fa` | primary keyword **hypothesis** (no volumes; nothing is measured yet) | |
| `keyword_en` | primary keyword hypothesis | |
| `problem` | the customer's problem, in their words | |
| `solution` | the commercial destination | `sol:dental-clinic` |
| `tiers` | maturity tiers it speaks to | `T1;T2;T3` |
| `claim_status` | what the article may promise | `available`, `coming`, `vision` |
| `capabilities` | `cap:` ids from `docs/roadmap/matrix.csv` | `cap:booking;cap:crm` |
| `cta` | next step for the reader | `demo`, `quote`, `consult`, `trial`, `read-next`, `waitlist` (for `vision` rows: nothing can be tried or demoed yet) |
| `priority` | when to write it | `P0` (first batches) … `P3` |
| `status` | editorial status | `planned` → `briefed` → `drafted` → `reviewed` → `approved` → `published` |
| `notes` | anything a writer must know (sensitivity, evidence needed) | |
| `products` | commercial units the article refers to, beyond the solution; empty for `awareness` rows | `prod:` ids from `../pricing/units.csv`, `;`-separated |
| `evidence` | the features the article's product claims rest on (and `src:` ids for market or legal facts) | `feat:` ids from `../features.csv`; filled for every `available` and `coming` row, empty for `vision` rows |
| `demo` | a live demo the reader can open | `demo:dental`, `demo:salon`, `demo:mobile-shop`, `demo:handicrafts` (linked from karbaft.ir `/demo`; Persian only, so set only on `geo:ir` rows) or empty |
| `review` | maintenance policy | `stable` (yearly) · `product` (when a cited feature changes) · `market` (6 months) · `price` (on every price change) · `law` (3 months) |
| `persona_id` | the pilot persona the free-text `persona` maps to | `persona:` ids from `../pilots/*.md` §3, or empty |
| `problem_id` | the pilot problem the row's `problem` matches | `prob:` ids from `../pilots/*.md` §3, or empty |

The six columns from `products` to `problem_id` were added on 2026-12-18 from the pilot lessons (`../pilots/README.md`, A) and ontology §3. `persona_id` and `problem_id` are named so to keep the free-text `persona` and `problem` columns unchanged (a CSV cannot hold two columns of the same name).

The detailed outline, research list, internal links and FAQ are written into a **brief** when a row is scheduled (status `briefed`), not up front.

## Claim rule (2026-12-18), checked by the validator

A row's `claim_status` may not be higher than the best `claim_status` of its `evidence` features in `../features.csv` (available > coming > vision). An empty `evidence` allows only `vision`. The one exception is a row whose `notes` contain `no product claim` (a method, language or business-model article that promises nothing about Karbaft); it may stay `available`.

- Applying the rule downgraded 30 rows (29 `coming` → `vision`, 1 `available` → `coming`); each carries `claim rule 2026-12-18` in `notes` with the features that decided it. Five rows carry `no product claim`.
- The ten `drafted` rows (`../articles/`) keep `available`; their `evidence` is the claims list of their brief.
- The rule takes the *best* feature, so a row that mixes an available and an unbuilt feature passes (for example `art:0553`, colours and stock). Writers still check every claim against the registry; the note on such a row says what not to claim.
- The rule is market-blind: a row about Dubai passes on `feat:lang.pages` although the forms refuse +971 numbers. Check `../features-markets.csv` for any row whose market is not `geo:ir`.
- How `evidence` was filled: a script matched each row's title, subject and capabilities to the registry, and 26 rows were set by hand where the match picked the alternative being discussed (Instagram, Divar) rather than the claim. Check the list at brief time (`status` = `briefed`).

## Solutions and hub pages

`solution` must be an id in `../solutions.csv` or one of six **hub ids**, which are categories, website types or lanes, not solutions: `sol:professional-site`, `sol:ai-workforce`, `sol:business-os`, `sol:multilingual-site`, `sol:automation`, `sol:foreign-lane-site`. A hub id gets a hub page that links to the solutions under it; a row stays on a hub only when it has no narrower destination (524 rows today). The hub list lives in `tools/content-plan/validate.py`. `sol:professional-site` is both a hub and the solution of pilot 09 (a market slice is an offer, ontology rule B1).

On 2026-12-18, 65 rows moved to a narrower solution, each with `sol was …` in `notes`: the 34 rows the pilots list (two of them, `art:0050` and `art:0783`, from a segment solution rather than a hub), 2 `geo:de` rows to their segment's solution (`art:0647` already pointed there; `art:0153` waits for its brief, as pilot 09 says), 9 industry rows with a clear segment, 6 more for the pilot solutions, and 14 agent rows to two new solutions, `sol:ai-support-assistant` and `sol:ai-marketing-assistant` (`status` = `proposed`). The 21 solutions the plan used without a record now have a `proposed` row in `../solutions.csv`, derived from their plan rows; `articles_count` is recounted for all.

## Rules for every row

1. **Distinct.** No two rows may differ only in the industry, country or language name. Each row answers a different question.
2. **Honest.** `claim_status` follows the feature registry. Anything about T5–T8 (automation, agents, autonomy) is `coming` or `vision` unless the capability is built. The visitor and patient assistant is "later" (FD-47); `features.csv` has `feat:assistant.visitor` as `vision`, so the claim rule made its rows `vision`.
3. **No fabrication.** No invented statistics, customers, testimonials or case studies. Keywords are hypotheses until measured.
4. **Regulated topics** (health, legal, finance) stay administrative: no clinical, legal or financial advice, and no medical records.
5. **Comparisons** are fair and factual, with sources checked at writing time. No raw competitor material goes into the public repo (master reference §16).
6. **Market ≠ language.** `market` and `languages` are set separately.
7. **Persian first** for `geo:ir` rows. Rows for other markets list their own languages first.

## Coverage, v0 (2026-12-18, after the structural pass)

All 1,000 rows and the backlog pass `python3 -I tools/content-plan/validate.py data/business/content-plan/*.csv`. The validator checks ids, enums, slugs, duplicate titles, `cap:` ids against `matrix.csv`, the ref formats, `products` against `units.csv`, `evidence` against `features.csv` (and `src:` against `../intelligence/sources.csv`), `demo` against the live demos, `solution` against `solutions.csv` or the hub list, and the claim rule.

| | |
|---|---|
| Claim status | 424 `available` · 365 `coming` · 211 `vision` |
| Priority | 90 P0 · 258 P1 · 405 P2 · 247 P3 |
| CTA | 498 `read-next` · 277 `demo` · 143 `consult` · 36 `waitlist` · 26 `quote` · 20 `trial` |
| Markets | 809 Iran (`geo:ir` and provinces) · 60 global · 30 UAE · 10 Iraq · the rest across 15 other countries |
| Solutions | 38 `sol:` ids: 32 solutions and the 6 hubs |

**Before any row is written up**, check the rows whose `notes` say "verify" or "confirm in the registry" against `../features.csv`. Several capabilities are assumed rather than confirmed: per-dentist schedules, file upload in request forms, draft and preview, FAQPage markup, low-balance wallet alerts, booking outside clinics, and the export scope. The ISO 3166-2 codes for Iranian provinces also need checking.

## Global expansion backlog (`global-expansion-backlog.csv`)

191 proposed **new** topics for the markets and languages the plan leaves thin (about 82 % of the canonical rows are Iran). Same columns as the plan; ids `art:x0001`–`art:x0191`; `status` = `planned`; none of the 1,000 canonical rows changed. Method: `../intelligence/README.md` (global content expansion backlog).

| Group | Rows |
|---|---:|
| GCC, the foreign lane (UAE 25, Saudi Arabia 12, Qatar 4, Oman 4, Kuwait 4, Bahrain 3) | 52 |
| Diaspora (US, Canada, UK, Germany, Sweden, Netherlands, Australia, France, global) | 31 |
| Afghanistan · Tajikistan | 12 · 8 |
| Iraq (with the Kurdistan Region) | 15 |
| Türkiye | 15 |
| Europe: privacy and self-hosting | 20 |
| English-language global | 38 |

- Claims: 180 `vision`, 11 `coming` (each with the coming feature it waits for). None is `available`: no feature is assessed as supported outside Iran (`../features-markets.csv`).
- Every row's `notes` record the gap, whether the first language can be published (`fa` now; `en` and `ar` after #484 (blog posts in a second language); others are roadmap only), that the market's `country-matrix.csv` row must be researched before a brief, and that keywords are hypotheses. `keyword_fa` is empty: Persian keywords for non-Persian markets need research, not translation.
- The intelligence method proposes rows with `status=proposed`; the plan's status scale has no such value, so they are `planned` and stay outside the canonical files until the founder approves a batch (FD-37).
