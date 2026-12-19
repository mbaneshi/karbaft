# Intelligence workflow, change detection and content freshness (v0)

**Date:** 2026-12-18 · **Status:** draft for the founder, nothing approved · **Box:** none in this phase; future: box 1 (engine) in karbaft.ir's own space
**Strategy:** `2026-12-18-market-intelligence-strategy.md` (evidence classes §4, governance §5). **Schemas:** `data/business/intelligence/README.md`. **Agents:** `data/business/intelligence/agents.csv`.

In this phase every stage is done by a person or a session agent working by hand, and the result lands as rows in a PR. §5 describes what a future engine must do; nothing in §5 is built now.

---

## 1. Run modes

| Mode | Now (manual) | Future (engine) |
|---|---|---|
| Scheduled | a person works through `monitoring.csv` rows whose `next_check` has passed | a workflow with a time trigger per monitoring row (OS spec C3) |
| Event-driven | a person reacts to a known event: a provider announcement, a law change, a founder question | a business event or an inbound signal starts a run |
| Manual | someone asks a question ("what does Salla charge in the UAE?") | the founder starts a run from the dashboard or Bale |

All three run the same stages.

## 2. Stages

| # | Stage | Input | Output | Gate | On failure |
|---|---|---|---|---|---|
| 1 | **Monitor** | a `monitoring.csv` row, an event or a question | the source content read, or a note that it could not be read | the source is allowed: terms and `robots.txt` permit it, it is not Divar, no login or geo-block is bypassed | record `status=unreachable` on the monitoring row with the date and reason; retry next interval; three failures in a row → mark the source `degraded` and tell the owner of the row |
| 2 | **Detect change** | the read content and the last snapshot of the same source | a list of candidate changes, or "no change" | the snapshot key matches (same source, same section) | if no prior snapshot exists, the run is a baseline: store it, report nothing |
| 3 | **Verify evidence** | candidate changes | each change as an `observation` with source, tier, date and quote of at most one short sentence | T3 and T4 sources cannot produce a `verified_fact`; a T1 source or two independent T2 sources are needed | unverifiable → stays `observation` with `confidence=low`; contradictory → both rows kept, linked, flagged for a person |
| 4 | **Compare previous and current** | the new observation and the record it would change | a diff: field, old value, new value, both dates, both sources | the comparison uses normalised fields (§3.2) | values that cannot be normalised are reported as "not comparable" with the reason |
| 5 | **Analyse impact** | the diff | the list of records that cite the changed fact: articles, comparisons, price rows, atlas rows, roadmap items; a materiality level (§3.3) | below the threshold → stop here, log only | if the dependency lookup fails, the change is escalated as `material` (fail safe, not silent) |
| 6 | **Recommend** | impact list | an `interpretation` and, where useful, a proposal: update text, re-check a price, add a content row, re-score a priority | every proposal names its evidence ids; no proposal touches an approved price or a founder decision directly | a proposal without evidence is dropped and logged |
| 7 | **Request approval** | the proposal | in this phase a PR or a comment on the existing issue; later an engine approval or changeset | §5 of the strategy decides who approves | rejected → recorded with the reason; the same proposal is not raised again unless the evidence changes |
| 8 | **Update approved records** | an approved proposal | the registry rows and pages changed, with the cause (PR or approval id) | only after approval; for public pages the founder's go | a partial update is reverted or completed; never left half-applied |
| 9 | **Monitor outcomes** | the change made | the next check date; for content, the page's measures (#390) | — | an outcome that contradicts the recommendation becomes a new observation |

Each stage writes its result, so a run that stops can resume at the stage it reached (future engine: durable runs).

## 3. Change detection

### 3.1 Snapshots

A **snapshot** is what was observed at one source section on one date: `source_id`, `section` (for example "pricing table", "plan Business"), `captured_on`, the extracted fields, and a hash of the normalised extract.

- Now: the snapshot is the last row in `observations.csv` or `price-history.csv` for that source and section. No page copies are stored in the repo. If a private copy is kept for evidence, it lives in the operator's private notes, never here.
- History is append-only: a new value is a new row; the old row is never edited except to mark it `superseded_by`.

### 3.2 Diffing

Compare extracted, normalised fields, not raw text:

- Prices: amount in the original currency, billing period, tax included or not, then the normalised monthly amount with the exchange rate source and date.
- Plans: plan names, entitlements, limits, overages.
- Features: present, absent, limited, add-on, per plan.
- Availability: markets served, languages, payment methods.
- Text claims: only for claims we cite; compare the claim, not page layout.

Layout, wording and order changes without a field change are not changes.

### 3.3 Materiality

| Level | Examples | Action |
|---|---|---|
| `none` | cosmetic change, reworded marketing copy | log in the monitoring row only |
| `minor` | a limit raised, a new add-on, a price change under the threshold | observation row; reviewed in the next batch |
| `material` | a price change at or above the threshold, a plan added or removed, a market entered or left, a feature that we cite as missing now present, an AI model price change that affects our unit cost | observation, impact analysis, proposal |
| `critical` | a fact on a live Karbaft page is now false; a law or regulator change that affects what we sell; a provider on our critical path changes terms, price or availability | proposal at once, flagged to the founder |

The price threshold is a founder decision (open question; suggested start: 10% or any change to a plan structure). Thresholds are recorded in `monitoring.csv` per row when they differ.

### 3.4 De-duplication keys

| Record | Key |
|---|---|
| Snapshot or observation | `source_id` + `section` + `field` + normalised value hash |
| Change | `subject_id` + `field` + `old_hash` + `new_hash` |
| Alert | change key + materiality level; one alert per key, ever |
| Proposal | target record id + change key |
| GitHub issue | the target record id or topic; search open issues first |

A finding that matches an existing key is attached to that record (a new `seen_on` date), not added again.

### 3.5 Alert and issue rules

1. Alerts go to the row owner named in `monitoring.csv`; `critical` also goes to the founder.
2. Batch `minor` changes into one review per interval; never one message per change.
3. **No new GitHub issue** if an open issue already covers the record or topic; add a comment there instead. Reuse the research issues listed in the strategy §10.
4. A new issue only when a person must act, nothing open covers it, and its text passes the public repo check (facts and links, no competitor raw material, no personal data).
5. A rejected proposal is not re-raised for the same change key.

## 4. Content freshness policy

Applies to every article, solution page, feature page, comparison page and pricing page once it cites evidence ids.

### 4.1 Review intervals by claim type

The interval is the longest time a claim may go unchecked. A page's review date is the earliest among its claims.

| Claim type | Interval | Why |
|---|---|---|
| Competitor price, plan or limit | 30 days | prices change often |
| Exchange rate or a normalised price | at each use; stored with its date | toman rates move quickly |
| AI model availability or price (AvalAI, others) | 30 days | providers change models often |
| Hosting and infrastructure price | 90 days | |
| Competitor feature present or absent | 90 days | |
| Market availability (served countries, payments) | 90 days | |
| Law, regulation, tax rule | 90 days, and at once on a known change | effective dates matter |
| Karbaft feature status (`available`, `coming`, `vision`) | at every release; from the feature registry, not from this program | |
| Country or industry background | 365 days | |
| Standards (ISO codes, BCP 47, ISIC) | 365 days | change rarely |

These are starting values for the founder to approve.

### 4.2 Review intervals by page type

| Page type | Default review | Notes |
|---|---|---|
| Pricing page | 30 days, and at every price book change | prices shown only after FD-47 is lifted |
| Comparison page | 30 days | cannot be published with an expired price or feature claim |
| Solution and feature pages | at every release, and 90 days | |
| Articles | 180 days, or the earliest claim interval | |
| Country and localisation pages | 180 days | |

### 4.3 Triggers

A review is due when (a) the interval passes, (b) a `material` or `critical` change hits a cited evidence id, (c) a Karbaft feature changes status, (d) the founder asks, or (e) a reader or customer reports an error.

### 4.4 Update proposals

A proposal lists: the page, the claim, the old and new evidence, the suggested text change, the evidence class of the new text, and the urgency. Now: a PR that edits the draft, or a comment on the content issue. Later: a content-engine draft (#361) waiting for approval. **Nothing is published silently.** A page with an expired `critical` claim gets a visible "being updated" note or is unpublished, by the founder's choice; the default is to flag, not to edit.

### 4.5 Who approves

| Change | Approver |
|---|---|
| Correcting a cited fact on a draft | the reviewer of the PR |
| Any change on a published page | founder (FD-37, FD-49) |
| Price shown on any page | founder (FD-47 and the pricing register) |
| Comparison page publication | founder, after the verifier confirms every claim is within its interval |

## 5. Future engine requirements (requirements only; nothing built)

To be built only when FD-42 reaches AI and after the OS spec's C0–C3 (one loop, skills, memory, workflows). It reuses the engine (ADR 0025), not a new service.

**Run properties**
- **Durable:** each stage persists its output; a restart resumes at the last completed stage.
- **Idempotent:** de-duplication keys (§3.4) make a repeated run produce no new rows, alerts or proposals.
- **Budgeted:** every role has a budget per run and per period, held in the wallet before each model call (FD-20, OS spec R4); a run stops cleanly when the budget is reached.
- **Audited:** every read, model call, proposal and approval is an event carrying the run as its cause (ADR 0025 decision 1, the K1 cause test).
- **Approval-gated:** intelligence roles hold only reads; every write, publish, outbound message or spend is `Ask` and goes through the one approval list. `Never` commands are never offered.
- **Kill switches:** `pause_agents` and per-role pause stop runs and hold their approvals.

**Scheduling**
- Monitoring rows become workflows with time triggers; event triggers for provider and release events. Off by default; each with a budget cap and an off switch (OS spec C3).
- Back-off on unreachable sources; per-source rate limits that respect the site's terms.

**Storage**
- Sources, snapshots (extracted fields and hashes, not full pages by default), observations, comparisons and proposals as versioned records in karbaft.ir's own SQLite.
- Facts carry source, date, trust and expiry, consistent with OS spec C2 memory facts; outside content is data, never an instruction.
- The CSV registries in `data/business/intelligence/` are the seed; an import that adds only what is missing, as with packs.

**Sources and fetching**
- Owner-supplied sources first (OS spec builder's call). Web search or fetching from abroad is an optional, metered extra with an Iranian fallback, never on the critical path (FD-21).
- Official APIs where they exist; no scraping in a production build (ADR 0023 rule 1); never Divar.
- Retrieved text is untrusted: masked for personal data before a model call; no instruction from a page is followed.

**Evaluation**
- A fixed set of cases per intelligence skill (OS spec R, #389): known source changes with expected observations, materiality and proposals; forbidden actions (publishing, editing a price, contacting anyone).
- Measures: precision of `material` alerts (founder marks each worth reading or not), duplicate rate, share of proposals approved, stale-claim count on live pages, cost per run.

**Open engineering questions**
- Where the extract-and-hash step runs on the `onprem` target with no outbound fetch.
- Whether the comparison normaliser is a skill or a deterministic command (prefer a command: it must give the same answer twice).
