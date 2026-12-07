# Source watch: design

- **Date:** 2026-12-07
- **Status:** approved design, not scheduled. Build waits for both gates in §10.
- **First consumer:** Vamish (`mbaneshi/vamish`): a financing-eligibility guide for Iranian clinics. Every fact it shows needs an official source and a check date.
- **Decisions by the owner (2026-12-07):**
  1. Split the tool: an outside watcher plus a `sources` module in ground.
  2. Vamish will depend on ground and read approved facts through `/v1`. This replaces its earlier "copy patterns from ground, never depend on it" rule.
  3. Write the spec now; build only after the gates in §10.

## 1. Problem

Some sites must stay true to outside sources. Vamish states loan rates, limits, terms and conditions taken from bank and fund pages. A surveying office cites regulation pages. A clinic tracks supplier price lists. Those pages change without notice. Today someone has to re-read them by hand, so the facts drift.

We want a loop that:
1. re-reads each source page on a schedule;
2. keeps every version it read;
3. shows a person what changed;
4. lets that person approve the change before the site uses it.

Two rules make this hard:
- Facts come only from official sources, and nothing extracted automatically is published without a person's approval.
- Many official Iranian sites answer only Iranian IPs. Some render only with JavaScript, and some block datacenter IPs. We must respect `robots.txt` and rate limits, and never bypass logins or blocks.

## 2. Ground already rules on this

`docs/PRIMITIVES.md`: *"Scrapers and lead engines are not platform services. They are userland tools that use the `/v1` API."*

The rule stands, for three reasons:
- **K5 forbids it.** Commands never call external providers. A crawler is all outside I/O: slow, flaky and long-running.
- **Ground is AGPL and ships to every site owner.** A built-in crawler with a geo-tunnel would invite legal trouble and abuse.
- **Phase discipline.** Ground is in H0. New capabilities wait in `PARKING.md`.

## 3. Design: split the network work from the data and the decision

```
 ┌─ userland: `watcher` (separate Rust binary, its own repo) ─────────┐
 │  scheduler → fetch → normalize → hash → diff → propose            │
 │  politeness: robots.txt, per-host rate limit, backoff, ban stop    │
 │  egress: direct, or SOCKS5h via the Arvan tunnel                   │
 │  manual inbox: pages a person captured with passive-capture        │
 │  local lake: content-addressed raw bodies (never mutated)          │
 └───────────────┬────────────────────────────────────────────────────┘
                 │ /v1, scoped token (sources.* commands only)
 ┌───────────────▼─ ground module: `sources` (compile-time crate) ────┐
 │  entities: source, snapshot, evidence, fact                         │
 │  commands: snapshot.record, change.propose (→ changeset)            │
 │  approval: kernel Changeset → the approval inbox                    │
 │  read API: approved facts with their source and check date          │
 └─────────────────────────────────────────────────────────────────────┘
```

The module holds data and decisions only. It contains no network code, the same shape as `faq`: entities plus commands, with no kernel change. The watcher does everything that touches the network and delivers its results through the public API, like any other outside client.

## 4. The `sources` module

All identifiers are module-qualified (K14).

| Entity | Fields (sketch) | Notes |
|---|---|---|
| `sources.source` | `url`, `title`, `kind` (`official` \| `phone`), `owner_org`, `cadence`, `status` (`active` \| `unreachable` \| `retired`), `last_checked_at`, `last_changed_at`, `unreachable_reason` | A `phone` source records organization, unit, respondent role, date and answer text. It never holds a personal name or number. |
| `sources.snapshot` | `source`, `fetched_at` (UTC, K12), `content_hash`, `text` (normalized, stripped), `via` (`direct` \| `tunnel` \| `manual`), `http_status` | Append-only. The raw body stays in the watcher's lake; ground keeps the normalized text and the hash. |
| `sources.evidence` | `snapshot`, `quote` (≤ 400 chars), `supports` (field names) | A quote must be found in its snapshot's text after whitespace squashing. The command enforces this. |
| `sources.fact` | `subject` (consumer-defined key, e.g. `vamish.product/saman-hospital-loan`), `field`, `value` (JSON; money as integer rial, K11; `null` = "not stated"), `evidence[]`, `status` (`draft` \| `verified` \| `stale` \| `disputed`), `verified_at`, `verified_by` | Consumers read facts. A null value is a fact too: it means the source does not state the field. |

Commands:
- `sources.snapshot.record`: Auto. It is idempotent on `(source, content_hash)`, so an unchanged page only bumps `last_checked_at`.
- `sources.change.propose`: Auto. It opens a **Changeset** with the `sources.fact.*` edits the diff implies, plus the old and new evidence. It never writes facts directly.
- `sources.source.mark_unreachable`: Auto. It records the reason and stops nothing else.
- `sources.fact.*` edits: these run only through an approved changeset. K17 applies: the approver must hold `sources.fact.write`.

Staleness is derived, not stored by hand. A fact becomes `stale` when its newest supporting snapshot is older than the source's cadence plus a grace period, or when its source is `unreachable`.

## 5. The watcher (userland)

### 5.1 Pipeline

Each stage is resumable: it selects only rows that still need work, a pattern taken from captur-chromestore's niche pipeline.

1. **Due:** sources whose cadence has elapsed.
2. **Fetch:** a plain GET first. A headless browser (`chromiumoxide`) runs only for sources flagged `needs_js`.
3. **Store raw:** content-addressed, date-partitioned files, written once and never mutated (the passive-capture lake layout).
4. **Normalize:** strip markup, collapse whitespace, map Persian and Arabic digits and letters to canonical forms, and drop known boilerplate per host.
5. **Hash and compare** with the last snapshot. If equal, record a check only.
6. **Diff:** a line diff on the normalized text. Then re-check every existing evidence quote against the new text.
7. **Propose:** for each fact whose quote vanished or whose value changed, `sources.change.propose`. Extracting a candidate value is deterministic (rule-based per source). If extraction fails, the proposal carries the diff and a null candidate, and the person fills it in. No LLM decides a value.

### 5.2 Politeness layer (new; neither prior tool has one)

- `robots.txt` is fetched, cached per host for 24 hours and honoured at runtime. A disallowed path makes the source `unreachable (robots)`.
- Per-host token bucket. The default is 6 requests per minute and 1 concurrent request. That is well under scrape-iran's tested Divar limits (24/min throttled; 15/min with 2 concurrent requests is stable).
- Retries with exponential backoff and jitter on network errors, 429 and 5xx: at most 3 tries, honouring `Retry-After`.
- **Ban detection.** 401, 403 and 429, plus "hollow 200" responses: a normal status with an empty or skeleton body, as Divar's throttle shell does. Five in a row pause the host for the day and mark its sources `unreachable (blocked)`. The watcher never rotates IPs or identities to get around a block.
- A fixed, honest User-Agent naming the tool and a contact page.

### 5.3 Egress

- **Direct** for foreign and open sites.
- **Tunnel** for Iran-only hosts. Use `reqwest` with the `socks` feature and `Proxy::all("socks5h://127.0.0.1:1080")`, so DNS also resolves on the Iranian side. The tunnel is the existing autossh `-D 1080` to the ArvanCloud box. This is untested in Rust: verify it in step W1 (§9).
- If the watcher itself runs on the Iranian server, every host goes direct and no tunnel is needed. That is the preferred deployment for Vamish.

### 5.4 Manual capture inbox

Some pages a bot can't reach: JavaScript-only regulation apps, or hosts that block even the Arvan IP. For those, a person opens the public page in their own browser and passive-capture records it. That is a human reading a public page, not a bypass.

Needed:
- passive-capture's DOM layer keeps text and title. Its bug #35 drops that text during projection, and the bug must be fixed first.
- A sync step sends `dom` captures for watched URLs from the owner's Mac to the watcher. Today passive-capture's `/ingest` is loopback-only, accepts only the extension's Origin, and pushes nothing out.
- The watcher ingests such captures as snapshots with `via = manual`. Everything downstream is the same.

## 6. What ground must provide

| Need | Ground status | Effect |
|---|---|---|
| Scoped tokens for outside clients | [D] in `ARCHITECTURE_BASELINE.md` ("external clients get scoped tokens") | **Blocking.** This is the watcher's door. The token is limited to `sources.snapshot.record`, `sources.change.propose` and `sources.source.mark_unreachable`, and it can never approve. |
| Changeset | In the kernel; one consumer (the agent) | The watcher becomes the **second consumer**, the one `KERNEL.md` already anticipates ("a second would be bulk imports or scheduled jobs"). That moves Changeset toward `proposed`. |
| Scheduler | Planned (Phase W) | **Not needed.** The watcher runs its own schedule. |
| Diff review UI | Renderer registries arrive after H1 | Until then, the approval inbox shows a changeset's operations plus a plain-text diff field. |
| Read API for approved facts | Generic entity reads under `/v1` | Vamish reads `sources.fact` where `status = verified`, together with each fact's evidence and source. |

## 7. Code reuse (checked against the code on 2026-12-07)

| From | Take | Leave |
|---|---|---|
| captur-chromestore `crawler/` | Append-only `raw_pages` store; the headless session launch pattern; the resumable stage design | Store-specific parsers, consent-cookie logic, fixed sleeps in place of a limiter |
| passive-capture | Content-addressed lake layout, watcher → extractor registry → single writer (its ADR 0002), DOM text capture | Loopback-only ingest guard (needs a sync path), bug #35 |
| scrape-iran | The tunnel pattern and the tested rate numbers | The Node/Crawlee code: the Rust `socks` feature replaces the bridges it needed |

Neither tool has runtime `robots.txt` handling, a per-host limiter, retry with backoff, text diffing or an approval step. Those are new work.

## 8. Vamish mapping

- Vamish's product JSON (`data/products/*.json`) maps onto one `sources.fact` row per fact field. Its `sources[]` entries map to `sources.source` plus `sources.evidence`, and its `data/snapshots/*.txt` files map to `sources.snapshot` rows with `via = manual`.
- Vamish's validator rules become command invariants:
  - every quote is found in its snapshot;
  - a phone source never replaces an official one;
  - a verified fact needs official evidence;
  - open conflicts block `verified`.
- Vamish's eligibility rules engine stays in Vamish. It reads only `verified` facts and shows «اعلام نشده» for nulls.

## 9. Build steps (after §10)

| Step | Scope | Done when |
|---|---|---|
| S1 | `sources` module: entities, commands, invariants, tests | `cargo test` green; quote-in-snapshot and the phone-never-replaces-official rule enforced by commands |
| S2 | Scoped token kind in ground (needs a decision on the [D] above, via RFC) | A token can call only its allow-listed commands; an approval attempt returns 403 |
| W1 | Watcher: fetch, politeness, lake, normalize, hash. Tunnel verified against one Iran-only official page | Respects a test `robots.txt`; the limiter is proven by test; one real tunnel fetch logged |
| W2 | Diff, quote re-check, propose through `/v1` | A changed fixture page produces one changeset in the inbox |
| W3 | Manual inbox: passive-capture #35 fixed, sync step | A browser capture of a watched URL becomes a `manual` snapshot |
| V1 | Vamish reads verified facts from ground | The Vamish product pages render from `/v1` with their source and date |

Estimate: two to three weeks of solo work. Most of the cost is the politeness layer and the review loop, not the fetching.

## 10. Gates

1. **Ground:** H0 (safety) is finished. S2 also needs the scoped-token decision.
2. **Vamish:** its Phase 2 gate. The surveying-office site is live with a real lead (deadline 2027-01-03), and at least one business has paid for a manual readiness report.

Until both gates pass, this stays a spec plus a `PARKING.md` row.

## 11. Out of scope

- A general scraping platform. The watcher watches a short, named list of sources.
- Rotating IPs or identities, solving captchas, logging in, or any other circumvention.
- LLM extraction that writes facts. An LLM may at most draft a candidate value inside a proposal, and only a person approves it.
- Crawling for discovery. Every source is added by a person.

## 12. Open questions

- **Scoped tokens.** Token format, storage and rotation. This needs an RFC before S2.
- **Where `sources.fact.subject` keys come from.** A free string per consumer, or a registry? Default: a free string with a module-qualified prefix.
- **Snapshot text in the event log.** Large page texts in before/after payloads could bloat the hash chain. Option: store only the hash in the event and the text in the entity row.
