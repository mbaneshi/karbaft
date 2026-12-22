# Iran Business Index: architecture proposal

**Date:** 2026-12-22 · **Status:** architecture approved by the founder on 2026-12-22, with the daily Iran file as the OSM source. **Parked by the founder the same day, after M1 (see below).** This document is planning only: no code, no data collection, no outreach, no production change.
**Epic:** #745. **Separate from:** #415 (revenue circulation); §9 is the contract between the two.
**Builds on:** `tools/lead-scout` and PR #743 (industry profiles, fail-closed source policy), the private `find-clinic` tool, ADR 0004 (Persian text), 0008, 0020, 0024, 0029, 0031 and 0042 (jobs), FD-24, FD-54, FD-57, FD-58.
**Box (FD-24):** control room. It is a Karbaft operator tool, never part of a customer's site.

## Parked: what M1 found

The founder approved M1 on 2026-12-22. It was built as a local tool and run once on real data: the OSM Iran file of 2026-12-21 and Overture release 2026-12-16.0.

| Surveying offices listed | Fars | All of Iran |
|---|---|---|
| OpenStreetMap | 0 | 36 |
| Overture | 0 | 1 |

The zero is not a reading fault: the same code finds 185 dental practices in Fars in the OSM file. It says nothing about how many surveying offices exist, only that these sources do not list them.

**Why it is parked:** the permitted sources are too thin for the first loop, and widening to other provinces does not help. Running it on a schedule (M2) would refresh the same thin list.

**Reopen when** a professional body or guild gives written permission to use its member list, or paying customers have used up the existing leads. Nothing after M1 is authorised. The rest of this document is kept as designed.

## 1. Intent

Today, finding businesses is a command somebody runs. It answers "who is out there?" once, for one trade, and forgets. The index is a memory that keeps itself current: which businesses exist, how we know, what changed, and which ones a released Karbaft capability could help.

**The index is market knowledge. The CRM is relationships.** The index never contacts anybody.

### Goals
1. A business found once is recognised again, from any permitted source, under one permanent id.
2. Every stored value can say which source it came from and what that source allows.
3. Withdrawing a source removes its influence completely, without rebuilding by hand.
4. A new industry or province is configuration.
5. The service runs, fails, resumes and reports without anybody asking it to.
6. Coverage is a measured number, or is reported as unknown.

### Non-goals
People, contact persons and mobile numbers. Outreach. Lead scoring (the CRM's job). A public directory. Selling data. Nationwide collection before the first loop has shown value.

### Anti-goals (a failure even if it works)
- A large list nobody uses.
- A second CRM.
- A permission field that lets anything through once somebody types a reason.
- "No website found" presented as "has no website".

## 2. Already decided (founder, 2026-12-22)

| # | Decision | Effect here |
|---|---|---|
| 1 | Sources: OpenStreetMap and Overture Maps only | Every other source starts `blocked` (§5) |
| 2 | A separate tool beside `find-clinic`; revisit after the first loop | §3, §10 |
| 3 | The index owns the market record, the CRM owns the relationship, linked by `source_ref` | §9 |
| 4 | No data-product use for now | §5.3 |
| 5 | First loop: surveying offices, no paid sources | §11 |

FD-57 is unchanged: Fars dental clinics remain the official first market. Surveying is an experiment.

## 3. Where it runs: approaches

| | A. Separate tool (**decided for the first loop**) | B. Module inside karbaft.ir | C. Module in its own `karb` instance |
|---|---|---|---|
| Time to a first result | Shortest: the adapters already exist in TypeScript | Longer: port matching and audit to Rust | Same as B, plus one more instance |
| Jobs, audit log, dashboard | Has none; needs a timer and a run table | Uses the kernel's | Uses the kernel's |
| Effect on karbaft.ir | None | Market data grows the live database and its backups. A long import in the `heavy` lane would hold up the payment check (ADR 0042) | None |
| Later cost | The store and matching may be rewritten | Hard to separate again | None known |

**Recommendation: A now, C if the first loop earns it. Not B.**

What makes the move from A to C cheap is keeping three things portable from day one: the snapshot format (§6.1), the permanent ids (§4.1), and the matching rules as a table of test cases (input pair, expected decision) that any implementation must pass. The collectors stay a separate tool in both, so the network-facing part is never rewritten.

## 4. Data model

```
source ──< source_decision          (what is this source allowed for, since when, who said so)
   │
snapshot ──< source_record ──< claim (one field, one value, one source)
                  │
                match  >── business ──< observation ──< assessment ──< opportunity
```

### 4.1 `business`: the canonical identity
- One row is **one establishment**: a place where a business serves people. Two branches are two rows. The legal entity behind them is a later link, because a national company id identifies the company and not the branch.
- `id` is a permanent random id, written `bizindex:<id>` outside the index. It is never reused. After a merge, the losing id stays as an alias (FD-58).
- Status: `active`, `unconfirmed` (gone from every source), `closed` (evidence of closure), `merged`.
- It holds **no copied business values**. Name, phone and address are derived from claims (§4.3).

### 4.2 `source_record`: identity at the source
Source, source id, adapter version, first and last seen, content hash. A source id identifies a *listing*, not a business. OSM ids can change when a mapper redraws a point as a building, and one business can have several listings.

### 4.3 `claim`: provenance per field
One row per business field, per source record: field, normalised value, source record, first and last seen.

This is the main change from today. PR #743 has to hold back a **whole row** when one of its sources is not permitted, because a merged row does not remember which source supplied which value. With claims:

- The profile of a business is a **projection for a purpose**: "show me this business using only sources allowed for `crm_export`".
- A row with mixed sources needs no special case. Values from sources that are not allowed are simply absent.
- Withdrawing a source means recomputing. Nothing has to be cleaned out of merged rows.

Which claim wins is a fixed, readable rule: allowed for the purpose, then human-verified, then most recently seen, then source order. Disagreements stay visible.

### 4.4 `match`: why two records are one business
Records linked, method, the claims it relied on, automatic or human, when. Every match can be undone.

**A match inherits the limits of its evidence.** If two records were joined only by a phone number from a source that is later withdrawn, the join goes too. Without this rule a withdrawn source would keep shaping the index invisibly.

**People are a source too.** A human correction is a claim from the source `karbaft-review`, which has its own policy record, and it names the evidence the person used. A human match lists the claims the person saw. If none of those is allowed any more, the match goes back to being a candidate. Confirming a value does not launder it: a value seen only in a blocked source cannot be entered by hand.

### 4.5 `observation`, `assessment`, `opportunity`
- **Observation**: something we checked ourselves (DNS, home page), with URL, time and result. Append-only. The result is `yes`, `no` or `unknown`, and `unknown` is never counted against a business.
- **Assessment**: a versioned profile applied to observations. It can be recomputed, so changing a rule never rewrites facts.
- **Opportunity**: business, `capability_id`, the observations behind it, and an expiry date. It is labelled as inference.

## 5. Source registry and permission policy

### 5.1 A permission is a record, not a sentence
PR #743 accepts `--permission <source>=<reference>`. That suits a tool a person runs by hand. It cannot govern a service: nobody checks the reference, it never expires, and it opens the source for every use.

| Field | Meaning |
|---|---|
| `status` | `blocked` (default), `open`, `granted`, `suspended`, `revoked` |
| `uses` | Any of `store`, `match`, `assess`, `crm_export`, `aggregate_public` |
| `fields` | Which fields may be stored |
| `licence`, `attribution` | Licence id and the exact credit line |
| `evidence_id` | An opaque id into a private register. **Never the document, a name or a quotation**, because this value travels into exports |
| `decided_by`, `decided_at` | Only the founder can set `open` or `granted` |
| `review_at`, `expires_at` | Past `expires_at` the source counts as `suspended`: hidden from every use, nothing deleted, restored by a new decision |

Decisions are append-only, so "what were we allowed to do on that day?" has an answer. The check runs at **collection and again at every export**. An unknown source, a missing decision or an expired one means no.

### 5.2 Revocation
Only `revoked` deletes. A missed review date must never destroy data.

1. Collection stops at once.
2. Projections and matches are recomputed without the source.
3. Its records and claims are deleted, unless the terms allow keeping them.
4. The index lists which exported references had relied on it, so a person can handle those in the CRM. The index does not reach into the CRM to delete.
5. A business left with no source keeps only its id and aliases, with no values, so old references still resolve.

### 5.3 Starting register

| Source | Status | Terms read on 2026-12-22 | Duty |
|---|---|---|---|
| OpenStreetMap | `open` | ODbL 1.0. Section 4.5(c): use of a derivative database "internally within an organisation is not to the public", so share-alike does not apply to it [1] | Credit OSM. **Publishing or selling the index would trigger share-alike**, which is why decision 4 matters |
| Overture Places | `open` | CDLA-Permissive-2.0; Foursquare records Apache-2.0; AllThePlaces CC0 [2] | Keep the notices. Store the release number and each record's upstream source |
| A business's own website | Observation only | robots.txt per site | Home page only, slow, stop when refused |
| eNamad public list, guild chambers, professional bodies | `blocked` | No reuse terms found in a first search | Candidates. **Asking for written permission is the route**, not collecting first |
| Google Maps, and directories whose terms refuse reuse | `blocked` | | Not used |

This is a reading of published texts, not legal advice.

## 6. Running continuously

### 6.1 Discovery reads bulk files, not queries
`lead-scout` asks the public Overpass server one question per industry. That does not grow into a service. The main server's stated policy is that using it only to consume OSM data is "strongly discouraged", and that commercial use is against policy "in pretty much all cases" [3].

Geofabrik publishes **all of Iran as one 220 MB file, refreshed daily**, with daily change files [4]. Overture publishes dated releases. So:

- **One download serves every industry and every province.** National OSM coverage costs the same as Shiraz. A new industry is a new filter and one more read of the same file, not a new source.
- Fetching and importing are separate steps joined by a file: `snapshot` = source, version, checksum, record count, adapter version, then one normalised record per line.
- If the foreign host cannot be reached, the index keeps working on its last snapshot and reports its age. The import can run in Iran while the fetch runs elsewhere.
- **A snapshot is filtered**: it holds only the active industries and areas, so nothing is stored nationwide by accident. It can be replayed after a matching or assessment rule changes. A new industry or area needs a fresh read of the source file.
- The adapter keeps only the fields in the source's `fields` list and drops mobile numbers and personal tags **before the snapshot is written**. The downloaded file is a temporary input, deleted after a successful import, and is never the stored raw record.
- OSM ids (`node`, `way` or `relation` plus number) are the same in the file and in Overpass, so records already collected still match.

Weekly is enough to start.

### 6.2 The pipeline

| Step | Trigger | Repeating it is safe because | When it fails |
|---|---|---|---|
| Fetch | Timer | Same version and checksum: nothing to do | Keep the last snapshot, report its age |
| Import | New snapshot | Key is source + source id + content hash | Resume from the last committed batch |
| Match | New or changed records | Decisions are keyed by record pair | The record stays unmatched, never wrongly merged |
| Observe | Due date per business | One result per business, check and day | `unknown`, then a longer wait |
| Assess | New observations | Pure function of observations and profile version | Previous assessment stays |
| Detect | New assessment or capability list | One open opportunity per business and capability | None opened |

- **A sudden drop is an error, not a mass closure.** The guard counts per source, industry and area. If a snapshot holds far fewer records than the last (proposed limit: more than 10% fewer, and at least 5 records), the import stops and asks. For the first snapshot there is nothing to compare, so the fetch checks the published checksum. This guards against a truncated file or an adapter bug marking thousands of businesses as gone.
- **Isolation:** one source, one industry or one bad row never stops the others. Skipped rows are counted by reason.
- **A run is a row:** step, source, cursor, counts, outcome. In the separate tool that is a system timer plus this table: Karbaft's jobs (#702) run only commands registered inside a `karb` instance, so the epic's plan to use them applies only after a move to option C. There, a run is a job (ADR 0031, 0042). Steps are written in batches so they fit a job's 10-minute lease.

### 6.3 Changes as events
Each change is written to an ordered `change` table in the same transaction as the change itself: `business.created`, `business.changed`, `business.merged`, `asset.changed`, `opportunity.opened`, `opportunity.expired`, `source.decision_changed`. A consumer remembers the last number it read.

This needs no message broker and does not wait for kernel event subscriptions (primitives stage 3b), which can read the same table later. Entries hold ids and field names, never values.

## 7. Matching

| Evidence | Decision |
|---|---|
| Same source and same source id | Same listing: update |
| Same landline **and** a compatible name | Merge automatically |
| Same own domain **and** a compatible name **and** the same city | Merge automatically |
| Same landline alone | Candidate. Offices in one building share lines |
| Same name and city, or same name nearby | Candidate |
| A shared platform address (Instagram, a booking site) | Not evidence |

- "Compatible name" uses ADR 0004 normalisation plus noise words per industry (clinic, office, engineering, surveying). A name made only of noise words identifies nothing.
- **A wrong merge is worse than a duplicate.** A duplicate is untidy; a wrong merge attributes one business's facts to another.
- **Candidates are reviewed only when needed**: when one of the pair is about to be exported. At national scale, reviewing every candidate would cost more human time than everything else here combined.
- **Gate before automatic merging is switched on:** at least 200 hand-labelled pairs, including hard ones, with 98% or more of the automatic merges correct. Until then every cross-source match is a candidate.

## 8. Taxonomy, coverage, assessment

### 8.1 Industry profiles
A profile grows from PR #743's `src/profiles.ts` and stays data: a stable id, Persian and English names, source filters, noise words, an assessment profile, compatible capabilities, and an optional ISIC code.

ISIC is a **mapping, not the key**. Iran has a national classification based on ISIC Rev.4, which would let us compare with official statistics. Secondary sources disagree on its size, so the official list must be read before codes are stored. A business can belong to several industries.

Places use our own stable ids for province, county and city, mapped to official codes. A business with no resolvable city is stored with the city unknown, not guessed.

### 8.2 Coverage must be measured
A listing count is not a market size. As a scale check, the Fars guild chamber reported 68,673 licensed guild units in Shiraz alone [5], and professional offices such as clinics and engineers may be licensed by other bodies and not counted there.

Each industry and area therefore reports:
- **Found**, with the source mix.
- **Reference total**: an official figure with its source and date, or `unknown`.
- **Coverage**: found ÷ reference total, only when both count the same thing.
- **Spot check**: from a list built independently of the index (for example, one street walked), how many are in it.

A business that is missing from the index is never reported as not existing.

### 8.3 Digital assets and assessment
Reuse `find-clinic`'s audit: ten checks, robots.txt respected, `unknown` never penalised. Clinic wording and the two clinic-specific checks move into the assessment profile. The assessment stays separate from the CRM's lead score.

Re-checks are spaced by how useful they are: monthly for businesses in an active industry, quarterly otherwise, and longer after each unchanged result.

### 8.4 Opportunities
An opportunity may name only a capability **the production build ships today**, from an allow-list tied to a release. When a capability leaves the build, its opportunities expire. Each one shows its evidence: what we saw, where, when.

### 8.5 AI
None in the first loop. Later uses are suggesting an industry for an unclear listing, explaining findings in Persian, and ranking match candidates. AI proposes and a rule or a person decides. Names of sole practitioners count as personal data and are redacted before any call.

## 9. Contract with the CRM (#415)

| Direction | What crosses | How, first | How, later |
|---|---|---|---|
| Index → CRM | Business fields allowed for `crm_export`, `source_ref`, credit line, assessment summary | The existing CSV import with its preview, run by a person | A least-privilege API credential, which needs its own design |
| CRM → Index | `source_ref` and one of `won`, `lost`, `declined`, `wrong_data`, `closed`, `do_not_contact` | A small file | The same API |

1. **No automatic push.** A person chooses which businesses enter the CRM.
2. **The CRM's decision to stop is final.** A `do_not_contact` business is never offered again, even if a source lists it again under a new id. The index keeps only the id and the flag; the reason stays in the CRM.
3. **No contact data flows back.** Not names, mobiles or message text.
4. **Existing references keep working.** The CRM treats only an identical `source_ref` as a certain duplicate, so a business already stored as `osm:…` or `find-clinic:…` would be imported twice if it arrived as `bizindex:…`. The index keeps a **crosswalk** and exports the reference the CRM already has. Stored references are never rewritten (FD-58).
   - Its input is a list of the `source_ref` values the CRM holds, exported by a person before each import (later, read through the API). Without a current list, the export stops.
   - If the CRM already holds one business under two references, the row is flagged for a person. The index does not pick one.
   - `find-clinic:<id>` is a row number in one local database. Its mapping to source ids is built once, before that database is ever rebuilt, and only for rows whose records all come from allowed sources. Every other row is flagged for a person. The mapping is a pointer: it supplies no values and is never evidence for a match.
5. **`wrong_data` is the most useful feedback**: it becomes a human-verified claim and a new matching test case.

## 10. Growing from the first loop

| Stage | What it adds | Go on only if |
|---|---|---|
| **M1** Inventory | Snapshot, source registry, claims, matching as candidates, drop guard, a run table for runs started by hand, crosswalk from a file, deletion on request; surveying and dental profiles. **The export stops at a dry run** | The §11 checks pass |
| **M2** Continuous | Timer, resume after failure, change table, alert on failure | Four weekly runs in a row with no manual repair |
| **M3** Opportunities | Website observation, assessment profiles, capability allow-list | A person agrees with at least 8 of 10 sampled opportunities |
| **M4** CRM link | API credential, live crosswalk, feedback | Businesses from the index are being worked in the CRM |
| **Review** | Stay a separate tool, or move the store into its own `karb` instance (option C) | See below |
| **M5, M6** | Acquisition loop; more industries and provinces | One industry has produced paying customers, or a clear reason why not |

**Move to option C when any two hold:** a second person needs to see the index; it needs approvals or an audit trail; the CRM link needs live updates; keeping timers and alerts working outside Karbaft costs more than porting would.

### Cost
Figures marked *assumed* are planning assumptions, to be replaced with M1 measurements.

| Item | Estimate |
|---|---|
| OSM download | 220 MB per weekly refresh, deleted after import |
| Storage | About 5 GB for 1 million businesses (*assumed*: 5 KB each with claims and history) |
| Website checks | 100,000 sites a month at 2 requests each is about one request every 13 seconds. Up to 50 GB a month if every page reached the 512 KiB cap |
| Paid services | None |
| Human review | The real limit. If 5% of 1 million businesses needed 30 seconds each (*assumed*), that is about 400 hours. Hence §7: review only what is about to be used |

## 11. The first loop

**Surveying offices in Fars, from OSM and Overture, up to 100 businesses.** The number is an engineering benchmark, not a cap: every listing that matches in Fars is stored. If fewer are listed, that is a finding: widen to the next province before considering a new source.

Done when:
1. Importing the same snapshot twice changes nothing.
2. For any exported value, one command shows its source, licence and date.
3. Withdrawing one source on a copy leaves none of its values and no match that rested only on it.
4. A wrong merge can be undone and both original ids still resolve.
5. An export with an unknown, blocked or expired source is refused.
6. No mobile number or contact person is stored, including inside raw records.
7. A snapshot cut in half stops the import.
8. Dental runs through the same code with only a different profile, on invented records.
9. In a CSV dry run against an invented CRM export, every business already there under a mapped older reference is recognised as the same one. After a simulated import, a second pass offers nothing new. Businesses with no mapped reference are listed for a person.
10. The report states counts found, skipped by reason, and coverage or `unknown`.

Tests and these checks use invented data only, apart from the one real Fars read that produces the counts. No real CRM data is needed in M1.

M1 starts from a copy of the profile and policy code in PR #743 (industry profiles).

## 12. Privacy

- The index stores businesses, not people. But the trading name of a sole practitioner **is** a person's name, so such rows are treated as personal data: kept out of logs, events and AI calls, and deleted on request.
- A listing gone from every source for 24 months is deleted. The period is a proposal, matching the CRM's contact retention.
- Deletion on request leaves only a one-way fingerprint of the source ids, so the next import does not bring the business back.
- Iran's personal data protection bill was approved by the cabinet in 1403 [6]. I found no evidence that parliament has passed it. A legal reading is needed before M4.
- Generated data never enters this repository.

## 13. Risks

| Risk | Response |
|---|---|
| Too few surveying offices are mapped | Known within M1, at low cost. Interviews continue regardless |
| Open sources rarely carry a phone or website | Measure per field in M1. This decides whether a permission request is worth making |
| The index becomes a project of its own and delays sales | Each stage has a gate. Nothing in #415 waits for it |
| Matching is rewritten if we move to option C | Portable test cases (§3) |
| The foreign download is unreachable from Iran | Fetch and import are separate (§6.1). Not yet tested from our servers |

## 14. Decisions for the founder

1. **Approve this architecture** as the outcome of M0. **Approved 2026-12-22.**
2. **Start M1**, as cut in §10 and §11. **Approved and built 2026-12-22; then parked.** M1 needs a name and a GitHub account for its private repository.
3. **Read OSM from the daily Iran file** instead of the Overpass server. **Approved 2026-12-22.**
4. **Permission requests.** **Not decided; a granted request is a reason to reopen.** Should we ask any Iranian body in writing for its list? Recommended: wait for M1's field counts, then ask one.

Written as my call, to correct if wrong: one row per establishment; the 98% merge gate; the 10% drop limit; weekly refresh; 24-month deletion; no AI in the first loop; suspension hides and only revocation deletes; M1 stops at a dry run.

Two records follow: an ADR for the permanent id and `source_ref` format, and an M1 plan. The ADR must be accepted before the first real import, because the format is a one-way door once the CRM stores it.

## Sources

Read on 2026-12-22 unless noted.

1. Open Data Commons, [ODbL 1.0](https://opendatacommons.org/licenses/odbl/1-0/), section 4.5(c).
2. Overture Maps, [Attribution and Licensing](https://docs.overturemaps.org/attribution/).
3. OpenStreetMap Wiki, [Overpass API](https://wiki.openstreetmap.org/wiki/Overpass_API), usage policy of the main instance.
4. Geofabrik, [Iran extract](https://download.geofabrik.de/asia/iran.html).
5. Mehr News, [Fars guild chamber on licensed units in Shiraz](https://www.mehrnews.com/news/6534156/). One official's statement, not a statistical release.
6. Shargh, [cabinet approval of the data protection bill](https://www.sharghdaily.com/%D8%A8%D8%AE%D8%B4-%D9%81%D9%86%D8%A7%D9%88%D8%B1%DB%8C-298/936913-%D8%AF%D9%88%D9%84%D8%AA-%D9%84%D8%A7%DB%8C%D8%AD%D9%87-%D8%AD%D9%81%D8%A7%D8%B8%D8%AA-%D8%A7%D8%B2-%D8%AF%D8%A7%D8%AF%D9%87-%D9%87%D8%A7%DB%8C-%D8%B4%D8%AE%D8%B5%DB%8C-%D8%B1%D8%A7-%D8%AA%D8%B5%D9%88%DB%8C%D8%A8-%DA%A9%D8%B1%D8%AF). Dated 23 Tir 1403.
