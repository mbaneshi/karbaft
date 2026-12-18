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
| `cta` | next step for the reader | `demo`, `quote`, `consult`, `trial`, `read-next` |
| `priority` | when to write it | `P0` (first batches) … `P3` |
| `status` | editorial status | `planned` → `briefed` → `drafted` → `reviewed` → `approved` → `published` |
| `notes` | anything a writer must know (sensitivity, evidence needed) | |

The detailed outline, research list, internal links and FAQ are written into a **brief** when a row is scheduled (status `briefed`), not up front.

## Rules for every row

1. **Distinct.** No two rows may differ only in the industry, country or language name. Each row answers a different question.
2. **Honest.** `claim_status` follows the feature registry. Anything about T5–T8 (automation, agents, autonomy) is `coming` or `vision` unless the capability is built. The visitor and patient assistant is `coming` (FD-47).
3. **No fabrication.** No invented statistics, customers, testimonials or case studies. Keywords are hypotheses until measured.
4. **Regulated topics** (health, legal, finance) stay administrative: no clinical, legal or financial advice, and no medical records.
5. **Comparisons** are fair and factual, with sources checked at writing time. No raw competitor material goes into the public repo (master reference §16).
6. **Market ≠ language.** `market` and `languages` are set separately.
7. **Persian first** for `geo:ir` rows. Rows for other markets list their own languages first.

## Coverage, v0 (2026-12-18)

All 1,000 rows are written, and `python3 -I tools/content-plan/validate.py data/business/content-plan/*.csv` passes. The validator checks ids, enums, slugs, duplicate titles, `cap:` ids against `matrix.csv` and the ref formats.

| | |
|---|---|
| Claim status | 476 `available` · 431 `coming` · 93 `vision` |
| Priority | 90 P0 · 258 P1 · 405 P2 · 247 P3 |
| Markets | 809 Iran (`geo:ir` and provinces) · 60 global · 30 UAE · 10 Iraq · the rest across 15 other countries |
| Solutions | 33 `sol:` ids (`sol:wholesale-distribution` added for archetype A6) |

**Before any row is written up**, check the rows whose `notes` say "verify" or "confirm in the registry" against the feature-availability registry (#520 W4). Several capabilities are assumed rather than confirmed: per-dentist schedules, file upload in request forms, draft and preview, FAQPage markup, low-balance wallet alerts, booking outside clinics, and the export scope. The ISO 3166-2 codes for Iranian provinces also need checking.
