# Sample customer 7 on KarBaft: full import and design

**Date:** 2026-12-17 · **Status:** approach B approved by the founder on 2026-12-17

## 1. Intent
Move sample-customer-7.example onto KarBaft (Rust core, SQLite, dashboard, Arvan) with its content, addresses and look, then switch the domain. The founder made this a top priority on 2026-12-16.

## 2. What exists today
Source: `~/source` (Next.js, React, SQLite).

| Part | Size or note |
|---|---|
| Licence catalogue | 4,902 types, 163,888 items, 1,931 families, 81 authorities |
| Pages | home, licences (list, detail, compare), 20 sectors, 151 articles, about, support, stats, review |
| Guided flow | assessment, roadmap, requirement detail, journeys; rule engine in TypeScript; progress in the browser |
| Services | sign-up, help, Bale bot, event tracking |
| Look | one `globals.css`, about 300 lines |

KarBaft already holds a mojavez.ir snapshot in `data/licenses/mojavez.jsonl` (4,904 rows). It is a list, not the detailed items.

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | Import everything as CMS pages | No new code, but thousands of pages nobody can edit, and no search or compare |
| **B (recommended)** | A `licenses` module: its own tables, an importer, public pages (ADR 0026), sitemap and search | Real work, but it is our stack and reusable for demos and packs (#257, #264) |
| C | Run the Next.js app in a container behind KarBaft | Fastest, but not on KarBaft |

## 4. Design (approach B)
- **Data:** an operator command imports from `sample-customer-7.sqlite` into the site's database. Re-running it updates and never duplicates. Licence data is public; no user data is copied.
- **Addresses:** keep today's paths (`/licenses`, `/licenses/{id}`, `/licenses/compare`, `/sectors/{slug}`, `/articles/{angle}/{slug}`) so search rankings and shared links survive.
- **Pages:** server-rendered templates from the module. Search, filters and compare work through the query string, with no script.
- **Articles:** imported as posts; old addresses redirect if they cannot be kept (to be checked).
- **Look:** a theme override for this site, ported from `globals.css`. Persian, RTL, Vazirmatn, light and dark.
- **Guided flow:** last, and rebuilt. ADR 0026 allows no module script, so it becomes server-rendered forms, or a Svelte widget if the founder wants browser-saved progress.

## 5. Stages
Each stage ends on the preview site, checked before the next starts.

1. Module, importer, licence list and detail, sitemap. Check: counts match the source; 20 sampled licences match the old site.
2. Search, filters, compare, sectors, authorities. Check: same top results for 10 sampled queries.
3. Articles, static pages and the look. Check: every old sitemap address answers or redirects.
4. Guided flow (assessment and roadmap). Check: the TypeScript rule tests, ported.
5. Cut-over, on the founder's go: final import, DNS switch, old site kept for rollback.

## 6. Not included unless the founder asks
Bale bot, sign-up, event history and the stats page. `data/events*.sqlite` may hold personal data and is not copied.

## 7. Open points
- Stage 1–3 give a usable site without the guided flow. Is that enough to switch the domain?
- The catalogue's age: import the current snapshot, or re-collect from mojavez.ir first?
- A new public page needs a reviewed entry in `crates/server/tests/h0_safety.rs`.

## 8. Unverified
RAM and page speed with this data on the host; whether search needs a Persian-aware full-text index; how much of the look can be done by theme override alone.
