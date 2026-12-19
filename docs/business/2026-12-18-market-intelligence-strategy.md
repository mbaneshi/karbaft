# Continuous market intelligence: strategy (v0)

**Date:** 2026-12-18 · **Status:** draft for the founder, nothing approved · **Box:** none in this phase (planning data and documents); future runs: box 1 (engine) inside karbaft.ir's own space (box 3)
**Source:** the founder's brief on continuous market intelligence (2026-12-18), checked against the repo. Part of #520 (opportunity program tracking); links to #521 (product tiers and pricing), #522 (atlas and content program), #523 and the AI-native business OS design (`docs/superpowers/specs/2026-12-17-ai-native-business-os-design.md`).
**Companions:** `2026-12-18-intelligence-workflow-spec.md` (workflow, change detection, freshness, future engine), `data/business/intelligence/` (agent catalog and registry schemas).

---

## 1. Purpose

Karbaft makes claims and decisions that depend on the outside world: what competitors offer and charge, which countries and languages it can serve, what a law requires, what an AI model costs, which topics people search for. Today each of these is researched once, in a separate issue, and goes stale without anyone noticing.

This workstream gives that research one shape: every finding is a record with a source, a date, an evidence class and a confidence, stored in shared registries that pricing, content, the atlas and the roadmap all read. When a source changes, the records and pages that depend on it are found and an **update proposal** is drafted for a person to approve.

It is a widening of what exists (§9), not a new system. In this phase it is manual research plus registries and methods. Persistent monitoring is future engineering (§11).

## 2. Scope: the domains watched

| Domain | Examples of what changes | Main consumers |
|---|---|---|
| Countries and markets | currency, payment access, provider availability, internet filtering | atlas `geo:`, foreign lane (ADR 0029) |
| Industries | regulation per industry, typical budgets, seasonality | atlas `ind:`, `fam:`, packs |
| Organisations and business models | how a type of business is run and paid | atlas `org:`, `bm:`, `wf:` |
| Competitors and products | new products, plans, positioning, market exits | competitor registry, comparisons, #525 |
| Features | what alternatives ship, what Karbaft ships | feature registry (#520 W4), comparisons |
| Pricing | list prices, tiers, limits, overages, setup and contract terms | price history, pricing standard §14 |
| AI models and agents | models offered by AvalAI, local model options, per-token cost | engine model classes, unit economics |
| Workflows | how work is done manually vs with software or agents | `wf:` records, articles |
| Infrastructure and hosting | ArvanCloud and foreign-lane host prices and limits | unit economics (server cost V) |
| Integrations and APIs | provider APIs, official API status of channels | `docs/roadmap/integrations.csv`, ADR 0023 |
| Laws and regulation | e-invoicing (Moadian), privacy, consent, e-trust (eNamad), payment rules | content claims, compliance notes |
| Languages and localisation | locale data, calendar, script and RTL support | language layer (ADR 0028), `lang:` |
| Customer needs and demand | interview findings, search demand, support questions | content plan, priorities |
| Economic conditions and costs | exchange rates, inflation, labour costs | pricing, regional books (P-7) |
| Opportunities | gaps found by combining the above | opportunity signals, roadmap proposals |

## 3. Principles

1. **One registry, many readers.** A fact is recorded once (a source and an observation) and referenced by id from articles, comparisons, prices and roadmap items. No copy of a fact lives in a page.
2. **Every finding is classed.** The five evidence classes (§4) are never blurred; an interpretation is never presented as a fact.
3. **Sources and dates, always.** No row without a source reference and a `checked_on` date. Unknown stays unknown.
4. **Propose, never publish silently.** Agents and researchers draft; the founder (or a delegate he names) approves anything published, priced or committed.
5. **No noise.** One finding, one record: duplicates are merged by a key (workflow spec §3.4), and a GitHub issue is opened only when a person must act and no open issue already covers it.
6. **Compare only what is comparable.** Normalise first; mark a comparison `comparable=false` with reasons when it cannot be made fair.
7. **Public repo discipline.** Facts and links only; no raw competitor pages, no personal data, no sensitive operating detail (master reference §16).
8. **Widen what exists.** Reuse the engine, the content engine, goals, the knowledge module, existing research issues and the existing ledgers (§9, §10).

## 4. The evidence model

### 4.1 Evidence classes

| Class | Meaning | May appear on a public page? |
|---|---|---|
| `observation` | something seen at a source on a date, recorded as seen ("pricing page lists three plans") | only as a dated, sourced statement, after verification |
| `verified_fact` | an observation confirmed by the verifier against a primary source, or by two independent sources | yes, with its source and date |
| `interpretation` | a reading of facts ("competitor X is moving up-market") | only as clearly labelled opinion, after approval |
| `hypothesis` | a claim to test ("dental clinics in Fars would pay for booking reminders") | no; it feeds research and experiments |
| `approved_decision` | a decision recorded by the founder (FD ledger, ADR, a register row marked approved) | as the decision states |

A record changes class only forward through the workflow (observation → verified fact) or by the founder (anything → approved decision). An interpretation never becomes a fact by repetition.

### 4.2 Confidence

| Level | Rule |
|---|---|
| `high` | primary source, checked within its freshness interval, nothing contradicts it |
| `medium` | reputable secondary source, or primary but past its interval, or minor contradictions explained |
| `low` | community or single unverified source, or contradictions not resolved |
| `unknown` | no usable source yet; the row exists to record the question |

### 4.3 Source tiers

| Tier | Examples | Rule |
|---|---|---|
| `T1 official` | vendor's own pricing or docs page, statute or regulator site, standards body (ISO, IETF, UN statistics), official API docs | can make a fact on its own |
| `T2 reputable secondary` | established press, analyst reports, academic work | needs a T1 source or a second independent T2 for a fact |
| `T3 community` | forums, reviews, social posts, seller complaints | observations and hypotheses only |
| `T4 unverified` | anonymous or unattributed claims, AI-generated summaries without sources | never more than a hypothesis |

An AI model's answer is not a source. It can point to a source, which is then checked.

## 5. Governance and approvals

| Action | Who may do it | Approval |
|---|---|---|
| Read public sources within their terms; draft observations, comparisons, proposals | researchers, intelligence agents | none |
| Mark an observation `verified_fact` | the verifier role (a person in this phase) | none beyond the verifier's check |
| Change a registry file in the repo | anyone, through a PR | PR review; merged by the release-agent (CLAUDE.md) |
| Publish or change a public claim, article or comparison page | — | founder (FD-37, FD-49 for content) |
| Change an approved price or a price book row | — | founder only; agents may only propose (FD-47, pricing register) |
| Spend money, sign up for paid services, contact a person or company | — | founder |
| Change strategy, roadmap priority or a founder decision | — | founder; agents may recommend |
| Open a GitHub issue or discussion | a person, after the de-duplication check | public repo check (§8) |

Agents may **recommend** changes to pricing, content, feature priorities, strategy and roadmap. They may never publish unverified claims, change approved prices, make financial commitments or override founder decisions. In the future engine these limits are enforced by roles and kernel autonomy, not by prompt text (§9).

## 6. How it links to the rest of the program

| Consumer | What it reads | Link field |
|---|---|---|
| Opportunity atlas (`data/business/`) | country, industry and language facts; opportunity status moves `catalogued → researched` only with source rows | `src:` ids in atlas rows (to add when those registries start) |
| Pricing (`docs/business/2026-12-18-pricing-standard.md` §14, #525–#532) | competitor price history, infrastructure and AI costs, regional economics | `price-history.csv`, `competitors.csv` |
| Content plan (`data/business/content-plan/`) | the evidence behind each claim; freshness dates; gaps for new rows | `evidence` refs per article (to add as a column when batches are written) |
| Feature registry (#520 W4) | competitor features for comparisons; never Karbaft's own status, which comes from code and tests | `competitor-features.csv` |
| Roadmap and priorities (`docs/roadmap/README.md`) | opportunity signals as inputs to the existing priority formula | `observations.csv` `kind=opportunity` |
| Decision ledgers (FD, ADR, registers) | approved decisions only; intelligence proposes, ledgers record | `approved_decision` rows cite the FD or ADR |

## 7. Now versus future engineering

| Done manually now (I0–I2) | Future engineering (I3–I4) |
|---|---|
| Research with the tools available in a session: reading official pages, the repo, the issue export | Scheduled and event-driven engine runs per intelligence role |
| Recording sources, observations, competitors, prices and comparisons in CSV through PRs | A store with snapshots, diffs and history inside karb |
| Diffing by re-checking a source and comparing with the last row | Automatic snapshotting and materiality scoring |
| Freshness review by a dated list (`monitoring.csv`, `next_check`) | Freshness alerts and update proposals in the approval list |
| Update proposals as PRs or issue comments | Update proposals as changesets or engine approvals |
| Agent catalog as a design (`agents.csv`, all `proposed`) | Agent roles, skills and budgets as engine data |

No scheduler, crawler, runtime agent, persistent monitor or new integration is built in this phase.

## 8. Risks and rules

| Risk | Rule |
|---|---|
| Scraping against terms | Read only what a site's terms and `robots.txt` allow. No automated collection where terms forbid it. **Never scrape Divar**; official APIs only for Divar and Torob (ADR 0023 rule 1). No bypassing logins, paywalls, rate limits or geo-blocks. |
| Copying competitor material | Facts and links only; no copied pages, text, images or code (master reference §16, #169's rule). Teardowns and raw extracts stay in the operator's private notes. |
| Personal data | No personal data in the registries: no names of individuals, no reviewer identities, no interview transcripts. Customer intelligence is aggregated and anonymised; interview notes stay private. Lead and customer data rules in CLAUDE.md apply. |
| Sanctions-sensitive sources and services | Do not create accounts, start trials or accept terms on foreign services whose terms exclude Iranian users or where doing so could breach sanctions; record availability as observed from public pages. Sanctions and legal questions are noted as `hypothesis` until a qualified person confirms them; this program gives no legal advice. |
| Public repo | Every file here and every issue is public. Competitor price reasoning, negotiating positions, customer names and private strategy stay in `docs/business/` drafts reviewed before merge, or in private notes. |
| Stale or wrong claims on pages | Freshness policy (workflow spec §4); claims cite evidence ids; a page whose evidence expires is flagged, not silently edited. |
| Noise and duplicate issues | De-duplication keys and the issue rule in workflow spec §3.4–§3.5. |
| Foreign services on the critical path | Future runs use AvalAI or the local model (FD-21). Web search or fetching from abroad is an optional, metered extra, never required (AI-native OS spec, builder's calls). |
| Scope creep | This is a planning workstream; new ideas for engines or tools go to `PARKING.md`, and building follows FD-42 (AI comes last; building starts after the own sites are ported, OS spec §7). |

## 9. Mapping future capabilities onto existing Karbaft parts

| Future capability | Existing part it widens | What changes |
|---|---|---|
| Durable, resumable intelligence runs | Engine durable runs, park and wake, retries, circuit breaker (ADR 0025, `crates/engine`) | New read-only roles (`agents.csv`) as engine role records |
| Spend limits per run and per role | Engine budgets and the prepaid wallet hold (FD-20; OS spec R4, #382) | Each role gets a budget; a run stops when the wallet cannot cover the next call |
| Approval before anything is published or changed | Engine approvals, "the approver executes" (ADR 0025); changesets for pages (ADR 0016) | Update proposals become approvals or changesets in the one "waiting for you" list (OS spec C0) |
| Read-only by default | Kernel autonomy floor and the F1 allowlist (ADR 0025 decision 2, 6) | Intelligence roles hold only `Auto` reads; any write is `Ask` |
| Schedules and event triggers | Workflows: trigger → condition → skill → approval, with a budget cap and an off switch (OS spec C3; `docs/PRIMITIVES.md` rows 10, 11) | Monitoring entries become workflows; nothing on by default |
| Skills per agent | Skills as versioned data (OS spec C1, ADR 0016 point 4) | Each intelligence agent's method is a skill the founder can read and edit |
| Facts with source, date, trust and expiry | Memory "facts" (OS spec C2) and the knowledge module (`modules/knowledge`, FTS5 search) | Observations and sources are knowledge records; expiry is the freshness interval |
| Outside research, cited and read-only | Heartbeat's outside research rule (OS spec A, #326) | The morning brief can include material changes from the registries |
| Goals that use intelligence | Goals with a measure, target and period (#326) | Opportunity signals and market facts inform goal proposals; they never set goals |
| Content updates when evidence changes | Content engine: plan, write, approve, publish, measure (#361, FD-49; slices #387–#391) | A freshness trigger opens a content-engine draft instead of a new pipeline |
| Evaluation of agent quality | Evaluation set per skill (OS spec R, #389) | Each intelligence skill gets fixed cases: expected sources, forbidden actions |
| Finding prospects and markets | Revenue circulation (#415): find, score, demo, outreach | Opportunity signals feed "find"; outreach stays the founder's approval |

## 10. Existing research this reuses (do not duplicate)

| Issue | Covers | Role in this workstream |
|---|---|---|
| #169 (competitor UX and copy teardown) | Iranian site builders' UI and copy | private teardown; public registry gets facts and links only |
| #281 (prior-art radar) | companies, ERPs and open-source projects that model businesses | seed of `competitors.csv` (kind: prior art) |
| #283 (classification backbone), #284 (business profiles), #285 (how global platforms model core and modules), #286 (Iranian SMB software market) | taxonomy and market research | sources and observations for `industry-matrix.csv` and `competitors.csv` |
| #298–#316 (WordPress gap research, tracking #316) | feature gaps against the WordPress ecosystem | seed of `competitor-features.csv` |
| #525 (competitor pricing database) and #526–#532 (pricing research) | competitor prices; infrastructure, AI, industry and regional economics; customer validation | `competitors.csv` and `price-history.csv` follow #525's schema |
| #361 (content engine), #389 (prompt packs and evaluation) | content production | content freshness proposals go through it |
| #326 (goals and background agent) | proactive agent per business | future home of scheduled intelligence runs |
| #415 (revenue circulation) | the sales loop | opportunity signals feed it |
| #280 (business knowledge map) | the atlas | registries join it by id |

## 11. Phases

| Phase | Content | Exit test |
|---|---|---|
| **I0 Method** (now) | this strategy, the workflow spec, the agent catalog, registry schemas with headers | founder reads and approves or amends |
| **I1 First registries** (now, manual) | sources and competitors for the P0 scope: Iranian site builders and dental alternatives (#169, #286), the UAE lane's alternatives (ADR 0029), #525's price rows | every row has a source, a date, a class and a confidence; nothing copied |
| **I2 Evidence-linked content** (manual) | the first ten P0 articles cite evidence ids; `monitoring.csv` holds review dates; one freshness review done by hand | a stale source produces a written update proposal, not an edit |
| **I3 Engine roles on karbaft.ir** (future; after C0–C3 of the OS spec, under FD-42) | read-only intelligence roles as engine data, scheduled by workflows, proposals in the approval list | seven days of runs within budget, no duplicate alerts, every proposal sourced |
| **I4 Customer-facing market watch** (future, needs its own spec) | a business watches its own competitors and market through the same roles | per-business data stays in that business's SQLite |

## 12. Open questions for the founder

1. Who is the verifier in I1: the founder, or a named delegate?
2. Which competitors are in the first set (suggested: the Iranian builders in master reference §3, then the Gulf set for the UAE lane)?
3. May `competitors.csv` with prices sit in the public repo (facts and links only), or should price rows stay in private notes until #525 is reviewed?
4. ~~Parent epic~~ Settled: epic #534 (market intelligence), discussion #535, nested under #520 (program tracking).
5. **FD-21 and foreign web access:** may global monitoring fetch from sources abroad as an optional, metered, server-side extra with an Iranian fallback, never on the critical path?
