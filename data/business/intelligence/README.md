# `data/business/intelligence/`: market intelligence registries (v0)

**Status:** draft, part of #520 (opportunity program tracking). Planning data only: the engine does not read these files. Strategy: `docs/business/2026-12-18-market-intelligence-strategy.md`. Workflow, change detection and freshness: `docs/business/2026-12-18-intelligence-workflow-spec.md`.

**This folder is public.** Facts and links only. No copied competitor pages, text or images; no personal data; no private price reasoning (master reference §16). Raw teardowns stay in the operator's private notes.

## Files

| File | Holds | Id prefix | State |
|---|---|---|---|
| `agents.csv` | intelligence agent catalog (design only) | `agent:intel.` | 22 rows, all `proposed` |
| `sources.csv` | source and evidence registry | `src:` | header + 3 seed rows |
| `observations.csv` | observations, signals, opportunity signals, change log | `obs:` | header only |
| `competitors.csv` | competitor and alternative registry (#525's schema) | `cpt:` | header only |
| `competitor-features.csv` | feature presence per competitor plan | `cf:` | header only |
| `price-history.csv` | dated price observations, append-only | `ph:` | header only |
| `comparisons.csv` | generic comparison record | `cmp:` | header only |
| `country-matrix.csv` | per-country facts for comparison | `geo:` (atlas) | header only |
| `industry-matrix.csv` | per-industry facts for comparison | `ind:` / `fam:` (atlas) | header only |
| `monitoring.csv` | what is watched, how often, by which agent | `mon:` | header + 1 example row |

Same conventions as `../README.md`: UTF-8, comma-separated, every field quoted, Persian in Persian script, ids never change once merged, lists `;`-separated. Dates are ISO 8601 (`2026-12-18`) in these files, because they are compared by tools; pages show Jalali.

## Shared fields and values

| Field | Values |
|---|---|
| `evidence_class` | `observation`, `verified_fact`, `interpretation`, `hypothesis`, `approved_decision` (strategy §4.1) |
| `confidence` | `high`, `medium`, `low`, `unknown` (strategy §4.2) |
| `tier` (sources) | `T1` official or primary, `T2` reputable secondary, `T3` community, `T4` unverified (strategy §4.3) |
| `materiality` | `none`, `minor`, `material`, `critical` (workflow spec §3.3) |
| `source_ids` / `evidence_ids` | `src:` or `obs:` ids, `;`-separated; never a bare URL in place of an id |
| `checked_on` | date a person or agent last confirmed the value at its source |

Rule for every file: a row without a source id and a `checked_on` date is a question, not a fact; it gets `confidence=unknown`.

## `sources.csv`

`id,name,publisher,url,tier,kind,domains,language,access,terms_checked_on,robots_allowed,automated_ok,sanctions_note,freshness_days,last_checked,status,notes`

- `kind`: `standard`, `vendor-page`, `vendor-docs`, `statute`, `regulator`, `statistics`, `press`, `research`, `community`, `internal-private`.
- `access`: `public`, `login`, `paid`, `private`. A `private` source is listed by name only (no URL) and its content stays out of the repo.
- `robots_allowed`, `automated_ok`: `yes`, `no`, `unknown`, `n/a`. Automated reading is never allowed while either is `no` or `unknown`. Divar is always `automated_ok=no`.
- `sanctions_note`: free text when the source or its service may exclude Iranian users; do not sign up or accept terms on such a service.
- `status`: `active`, `degraded`, `retired`.

## `observations.csv`

`id,kind,evidence_class,subject_id,field,value,unit,statement,source_id,source_section,observed_on,checked_on,confidence,materiality,change_key,supersedes,superseded_by,agent,verified_by,related_ids,issue,notes`

- One row per thing seen at a source on a date. Append-only: a new value is a new row with `supersedes`; the old row gets `superseded_by` and is not otherwise edited.
- `kind`: `competitor`, `price`, `feature`, `country`, `industry`, `business-model`, `workflow`, `regulation`, `technology`, `ai-model`, `integration`, `infrastructure`, `localisation`, `demand`, `customer`, `cost`, `economy`, `opportunity`.
- `kind=opportunity` rows are **opportunity signals**: always `evidence_class=hypothesis`, `related_ids` lists the observations they combine.
- `statement`: our own words, one sentence. A quote, if any, is at most one short sentence.
- `change_key`: workflow spec §3.4; a matching key means "attach, don't add".
- `issue`: an existing GitHub issue the row belongs to (reuse before creating).
- `kind=customer` rows are aggregated and anonymised; no names, no identifiable detail.

## `competitors.csv`

`id,name,vendor,kind,family,source_url,date_checked,market,languages,currency,model,tiers,entitlements,limits,overages,setup,contract,deployment,source_ids,confidence,related_issues,notes`

- Columns follow #525 (competitor pricing database): source URL, date checked, market, currency, model, tiers, entitlements, limits, overages, setup and contract. If #525 settles a different column order, #525 wins and this file follows.
- `kind`: `direct`, `substitute` (social commerce, marketplaces, WordPress), `prior-art` (#281), `provider` (a supplier that is also an alternative).
- `family`: the families in master reference §3 (website-design, commerce, crm-marketing, integrated-business, collaboration, scheduling, automation, data-infra, ai-ontology, iran-ai-infra).
- `market`: `geo:` ids where the product is **observed** to be sold; not where it is assumed to work.
- `model`: `subscription`, `one-time`, `freemium`, `commission`, `usage`, `open-source`, `services`, `mixed`.
- `deployment`: `managed`, `self-hosted`, `both`.
- Prices themselves go to `price-history.csv`; `tiers` holds plan names only.

## `competitor-features.csv`

`id,competitor_id,plan,feature_ref,feature_label,value,limit_detail,source_id,checked_on,confidence,notes`

- `feature_ref`: a `feat:` or `cap:` id from the feature registry (#520 W4) or `docs/roadmap/matrix.csv`; `feature_label` only when no id exists yet.
- `value`: `present`, `absent`, `limited`, `add-on`, `unknown`. Absence needs a source that says so; silence is `unknown`.
- Seeds come from the WordPress gap research (#298–#316) and #169's private teardown, as facts with links.

## `price-history.csv`

`id,subject_id,plan,amount,currency,billing_period,tax,unit,entitlements_ref,market,amount_monthly_norm,norm_currency,fx_rate,fx_source_id,fx_date,source_id,observed_on,evidence_class,confidence,supersedes,notes`

- `subject_id`: a `cpt:` id, or a provider (for example AvalAI, ArvanCloud) recorded as `cpt:` with `kind=provider`.
- `billing_period`: `month`, `year`, `one-time`, `usage`. `tax`: `included`, `excluded`, `unknown`.
- `unit`: what the price buys (`per site`, `per user`, `per 1M tokens`, `per SMS`, …).
- Normalisation: `amount_monthly_norm` in `norm_currency` with the rate, its source and date. The original amount and currency are never overwritten.
- Karbaft's own prices are **not** here; they live in `../pricing/` and the founder's register.

## `comparisons.csv`

`id,kind,left_id,right_id,dimension,left_value,right_value,norm_currency,tax_basis,billing_period,entitlements_basis,usage_limits_basis,availability_basis,verified_on,comparable,comparable_reasons,evidence_ids,evidence_class,confidence,used_by,review_by,notes`

- `kind`: `country`, `market`, `industry`, `organisation`, `competitor`, `karbaft-vs-alternative`, `feature`, `price`, `business-model`, `workflow`, `manual-vs-automated`, `human-vs-ai-assisted`, `static-vs-autonomous`, `local-vs-cloud-ai`, `self-hosted-vs-managed`.
- `left_id`, `right_id`: any record ids (`geo:`, `ind:`, `cpt:`, `feat:`, `bm:`, `wf:`, `prod:` …). For `karbaft-vs-alternative`, the Karbaft side is a `prod:` or `feat:` id whose maturity comes from the feature registry; `coming` and `vision` are never compared as if available (FD-47).
- Normalisation fields (`norm_currency` to `availability_basis`) state the basis both sides were brought to. `availability_basis` names the markets both are observed in.
- `comparable`: `true`, `partial`, `false`. `partial` and `false` need `comparable_reasons` (for example "different billing period not convertible", "entitlements differ: one includes hosting", "not sold in the same market", "different verification dates beyond the interval"). A page may show a `false` comparison only as "not directly comparable", with the reasons.
- `used_by`: `art:` and page ids that show this comparison; `review_by`: the date from the freshness policy.

## `country-matrix.csv`

`geo,name_en,name_fa,languages,currency,calendar,script_direction,payment_access,providers_available,internet_note,tax_einvoice,privacy_law,opportunity_status,source_ids,checked_on,confidence,notes`

- `geo`: ISO 3166-1 alpha-2 (atlas convention). `currency`: ISO 4217 code. `languages`: BCP 47.
- `opportunity_status` uses the atlas scale (`catalogued` → `researched` → `targeted` → `available`). `available` needs providers, payments, language and law in place, with sources.
- Do not bulk-fill from memory; each row is filled from its sources.

## `industry-matrix.csv`

`ind,fam,name_en,name_fa,isic,regulator,licence_needed,typical_buyer,key_workflows,budget_signal,seasonality,markets,opportunity_status,source_ids,checked_on,confidence,notes`

- `ind` and `fam` follow the atlas; `isic` follows #283's choice of version. `key_workflows` holds `wf:` ids. `budget_signal` only with a source (pricing research #528, industry economics, if numbered in order).

## `monitoring.csv`

`id,target_id,section,what,agent,owner,frequency_days,trigger_events,materiality_threshold,last_checked,next_check,status,failures,method,notes`

- One row per watched thing. `target_id`: a `src:` or record id. `agent`: an `agent:intel.` id. `owner`: the person who gets the alert (a role, not a personal contact).
- `method`: `manual` now; `scheduled` and `event` are future engine modes. `status`: `active`, `paused`, `unreachable`, `degraded`, `proposed`.
- `materiality_threshold`: blank means the default in the workflow spec.

## Global content expansion backlog (method)

The content plan (`../content-plan/`) is mostly Iran: counted on 2026-12-18, 824 of the 1,000 rows have a `geo:ir` market (country or province), 60 are `global` and the rest are spread over a few markets (`geo:ae` 30, others 10 or fewer). 837 rows list `fa` first. That matches the first commercial focus; under the founder's global scope for planning (baseline §5), gaps are found and proposed this way:

1. **Count.** Group rows by `market` and by first language in `languages`, then by `category` × `market`. Record the counts as an observation (`kind=demand`, `evidence_class=observation`), not in the plan.
2. **Find gaps.** A gap is a market or language whose `country-matrix.csv` row is `researched` or better and that has no row in a category where the market has evidence of need (an observation or a demand measurement). A market at `catalogued` produces no content rows yet; it needs research first.
3. **Check the engine.** A new row's first publishing language must be one the engine can publish (`fa` now; `en` and `ar` after #484, blog posts in a second language). Others go in `languages` as roadmap order only.
4. **Prefer variants to new topics.** If an existing topic fits the market, propose a market variant (a note on the row), not a new canonical row: a translation or a localisation is a variant (content-plan README).
5. **Propose.** New rows go in a PR to the right category file with ids after the last used, `status=proposed`, `claim_status` from the feature registry, the evidence ids in `notes`, and the gap observation id. The founder approves rows by batch (FD-37).
6. **No invented demand.** Keywords stay hypotheses until measured (`agent:intel.search-demand`).
