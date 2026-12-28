# Knowledge library for sample-customer-1.example (NC-20, #443)

**Date:** 2026-12-17 · **Status:** draft for the founder; needs an ADR before code; no kernel change planned (so no `core-change` label) · Part of port epic #421 and #423
**Builds on:** `2026-12-17-native-coverage-design.md` §3, §3.1, §4.3; PARKING.md "Knowledge-site archetype"; ADR 0026 (module public pages); `2026-12-17-module-sections-design.md` (module blocks); ADR 0028 (language layer); `2026-12-17-theme-engine-design.md` §5 (page budget); the `licenses` module (the pattern to copy).

## 1. Intent
Sample customer 1's site `sample-customer-1.example` is a bilingual library of cited knowledge, not a set of pages. The native site must hold its documents, its concepts and institutions with typed links between them, numbered sources, and a faceted search, inside one karb binary, in Persian first, with no script beyond the page budget. The stub today covers about 6 % (native-coverage §3).

## 2. Today (verified on `origin/dev` 20b6703 and the read-only source `~/content-repo`)
- **Double-work check:** no branch, open PR or issue other than #443 covers a library module. Open PRs: #462, #455, #405, #403, #401, #362, #278, none related. `feat/licenses-module` and `feat/language-layer-translations` are merged. #423 is the sample customer 1 port parity issue.
- **`crates/modules/knowledge`** (`lib.rs`, `store.rs`, `chunk.rs`, `normalise.rs`): an agent-retrieval store. `kb_source` entities hold verbatim text with a source kind and a verification state; chunks go to FTS5 `knowledge_chunk_fts`; `retrieve` returns ranked chunks marked untrusted. No public page, no relations, no language, no series. Persian normalisation is in `normalise.rs` (letter variants, harakat, digits, half-space joined form).
- **`crates/modules/licenses`** (`lib.rs`, `import.rs`, `pages.rs`, `templates/`): side tables created by `m.setup(SETUP)`, a batch `licenses.import` command, public pages `/licenses` and `/licenses/{id}` (30 per page), `m.sitemap`, templates named `licenses/…`. Its search is not built yet (no FTS in it).
- **Module blocks are on dev** (`crates/core/src/module.rs` has `block()`, `check_module_block`, `register_module_block`): a module can offer `library_*` blocks.
- **Markdown** (`crates/server/src/markdown.rs`): `pulldown-cmark`, raw HTML is escaped (test `raw_html_is_escaped`), unsafe link schemes dropped, tables on. No maths.
- **Language layer** (ADR 0028): `Lang` = fa, ar, en; translations are side rows per target, language and field path; second-language pages may hold only hero and text blocks for now; posts are slice 3 (not built). F20 is raised to 26,060 lines.
- **Page budget (FD-51):** script per page Calm 10 KB, Lively 35 KB, Showcase 100 KB gzipped; first load 350 KB, 800 KB, 1.5 MB.
- **Source (measured on disk, 2026-12-17):** `site/` is 282 HTML files, 65 MB; the library holds 271 `.html` under `site/library` (6 courses under `site/library/c/`, concept cards under `k/`). `site/assets/` is 20 MB; `atlas-data.js` alone is 17.5 MB, then `details.js` 1.5 MB, `data.js` 0.7 MB, `concepts-data.js` 0.5 MB, `disciplines-data.js` 0.3 MB. Markdown sources under `docs/courses` total about 16 MB in 688 files (includes non-chapter files). Course shelves: `main-sa` (CC BY-SA family, e.g. dive-into-deep-learning) and `_noncommercial` (MIT OCW, CC BY-NC-SA, "permanently non-monetized", the content repository's brief §3). The brief says the two shelves must not be mixed in one artifact. The repo has a schema file (Postgres, proposed, never applied): sources with `license`, `license_quote`, `shelf`, `accessed_at`; nodes with `title_fa`, `title_en`, review tier L0–L2. It is a useful field list, not a design to port.
- **English tree:** `~/content-repo/site` has no `site/en` (the English pages are built at deploy time), but the live site answers `https://sample-customer-1.example/en/` (200) and its sitemap lists 104 `/en/` URLs (checked 2026-12-17). Which library pages exist in English is not yet checked.
- Build scripts to be replaced by the importer: `scripts/build-library` (pandoc over `docs/`), `build-concepts`, `build-atlas`, `build-institutions-data`, `build-static`, `build-seo`.

## 3. Approaches
| | How | Trade-off |
|---|---|---|
| A | Extend `knowledge` (add documents, relations, pages) | One module, but it mixes two jobs: private agent retrieval (untrusted text, verification, no public face) and a public cited library. A site that wants only the agent store would ship public pages and 6 more tables; the pages need `h0_safety` review on every site. |
| **B (recommended)** | New `library` module, side tables like `licenses`, one import command, public pages, own FTS5 index | Matches the proven pattern and keeps `knowledge` untouched. Cost: duplicates Persian normalisation (the boundary test forbids depending on another module), unless it moves into the SDK (§9 Q3). |
| C | Documents as posts, relations as one thin table | Cheapest, but posts are not built (language layer slice 3), a post has no series, licence shelf or maths, and 268 long chapters in the page table would crowd the owner's dashboard. |

Recommendation: B. `knowledge` stays the agent's memory; `library` may later offer an "index my library into knowledge" step, which is out of scope.

## 4. Design (B)
**Module** `library` (manifest id `library`, label «کتابخانه»), tables prefixed `library_`, created by `m.setup`. Side tables, not entities: thousands of rows need no dashboard editing (as `licenses`). Content is owned by the git repo; the dashboard owns only the module on/off switch.

**Entities (one row type, many kinds, to avoid 6 near-identical tables):**
- `library_entry (id, kind, slug, lang, title, summary, body_md, body_html, series_id, ord, shelf, licence, licence_url, author, origin_url, retrieved_at, checked, updated_at)`. `kind` is one of `chapter, paper, card, concept, place, discipline, technology, institution, discovery`. `body_md` is the kept original; `body_html` is the safe render (below). `slug` is unique per kind; the address keeps the old `/library/c/<course>/<chapter>` shape where the source has one.
- `library_series (id, title, lang, shelf, licence, licence_url, author, origin_url)`: a course or a paper collection; chapters point to it with `ord`.
- `library_facet (entry_id, facet, value)`: country, city, field, level, status; filterable columns for slice c (e.g. institution country, discovery year, technology family).
- **Relations:** `library_relation (from_id, rel, to_id, note)` with `rel` from a closed list in code (`part_of, mentions, uses, located_in, bridges, cites_item`; the final list is set from the 146 concept-to-item links and 9 map bridges during slice b). Both directions are indexed, so a concept page shows "items" and an item shows "concepts". No generic graph queries; one hop only.
- **Citations:** `library_source (id, n, title, url, licence, free, checked, accessed_at)` with `n` the number the reader sees (S1…). `library_cite (entry_id, field, source_id, marker)` ties a field (`body`, `summary`, or a facet) to a source. In `body_md` the marker `[S1]` stays as typed; the importer checks that each marker has a row, and the page links it to `#S1` in a source list at the foot. A `free=false` source shows its title and link only, never an excerpt.
- **Provenance and licence** are per series and per entry (an entry inherits the series unless it names its own): `shelf` is `main` or `noncommercial`, plus licence text, URL, author, origin URL, retrieval date. Each page prints them.
- **Licence mixing:** a site holds one shelf per artifact. The importer refuses a run that writes `main` and `noncommercial` rows into the same site, and a library on a monetised site refuses `noncommercial` rows. Where each shelf lives (two sites, or two paths) is Q1.

**Maths.** Raw HTML stays escaped (do not weaken `markdown.rs`). The importer converts `$…$` and `$$…$$` in the git repo to safe MathML at import time, with a pure-Rust converter, stores it in `body_html`, and the page serves it as pre-rendered markup: no script, no font download. MathML is allowed through a fixed element allow-list in the library's own renderer (not in the shared markdown). 17 of 200 sampled chapter files contain `$` signs, so the share needing maths is real but not universal (unverified for the full set). Fallback if the converter chokes: show the TeX source in a `<code>` block with a flag on the report.

**Import path.** One batch command `library.import` (same shape as `licenses.import`, autonomy Ask, permission `library:write`) takes a manifest plus entries; the sample customer 1 repo gets a small exporter (the existing `build-*` scripts become exporters of JSON/Markdown with front matter, no HTML). The command is idempotent on `(kind, slug)`, runs in one transaction per series, writes a parity report (counts, missing markers, unconverted maths, entries over a size cap), and never deletes what the repo no longer has unless `prune` is set. Also serves NC-21 (importer for aiautobiz posts) if the manifest format stays generic.

**Public pages** (ADR 0026; each new page is pinned in `REVIEWED_PUBLIC_PAGES` with a reason): `/library` (series and kinds), `/library/{series}` (contents), `/library/{series}/{slug}` (a chapter), `/papers`, `/papers/{slug}`, `/concepts`, `/concepts/{slug}`, `/institutions`, `/institutions/{slug}`, `/disciplines`, `/technologies`, `/places`, `/sources` (the numbered list), `/discoveries` and `/search`. Listing pages page 30 at a time like licences. Sitemap entries for all. Old sample customer 1 addresses that differ get a redirect table in the importer report (the kernel has none: NC-gap, Q5).

**Search and facets (slice c).** One FTS5 table `library_fts(title, summary, body_norm)` with a Persian-normalised copy, same rules as `knowledge/src/normalise.rs` (ي ك → ی ک, harakat, digits, half-space joined form). Facets are plain `WHERE` filters on `library_facet` plus a count query, URL-driven (`/search?q=…&kind=institution&country=…&page=2`); no script. 1,014 discoveries and 171 institutions are short rows; search works on `body_norm` only for documents. Sorting is bm25, ties by title.

**Languages.** The base is Persian. The English parts (titles, summaries, glossary) are stored as translations (`translation` rows, ADR 0028) or, where a whole English chapter exists, as its own entry with `lang = en` and the same `slug`. The language layer limits apply: a second-language page may hold only hero and text blocks today, so the module's own pages are rendered by module templates (outside that limit) but the site chrome and home are what a language needs before it is "on". Switch and hreflang are the language layer's slice 3, not ours.

**Interactive parts.** Atlas, map and concept explorer stay out (§8). Each of the 14 places and 9 bridges becomes a plain page with links; a still image per map may be added later.

**Size and RAM.** Budget per site: Calm tier for text pages (HTML plus CSS only; zero script); first load under 350 KB gzipped, a chapter page includes its body, so a 100 KB chapter must be split by heading into pages (rule: split at 60 KB of body, importer reports). Search needs no script. Database: the 16 MB of Markdown plus HTML copies plus FTS is estimated at 60–90 MB of SQLite (unverified). RAM per site stays a measured metric (`docs/metrics.md`): the exit test of slice a records RSS before and after import on the real data; the 17.5 MB atlas data is never loaded as one blob. Public pages read on the `query_only` pool, so no write lock at view time.

## 5. Staged delivery (each stage is one PR, one exit test)
- **a. Documents.** Tables for series, entry, source, cite, FTS; `library.import`; pages `/library…` and `/papers…`; maths conversion; provenance block. **Exit:** the 268 chapters and papers import with a parity report (every chapter's text lines present, every `[S]` marker resolved, maths converted or flagged), 5 sampled pages byte-checked against the source, page weight under the Calm tier, boot checks and `h0_safety` pass, RSS recorded.
- **b. Concepts and relations.** Kinds concept, place, discipline, technology, institution; `library_relation`; concept pages list related items, item pages list concepts; the numbered source list `/sources`. **Exit:** all 146 concept-to-item links and 9 bridges present both ways; every institution shows its sources; link check finds no dead internal link.
- **c. Facets and search.** `library_facet`, `/search`, `/discoveries`, `/institutions` with filters. **Exit:** 1,014 discoveries and 171 institutions filterable by at least country and field; a search typed with Arabic letter variants or without the half-space finds the same entry; no script on any page; p95 search under 100 ms on the full data (target, unverified).

## 6. Goals, non-goals, anti-goals
- **Goals:** native, cited, Persian-first library; one importer fed by the git repo; licence shelf per page; no script.
- **Non-goals:** the interactive map and atlas; an editor in the dashboard; vector search; user accounts, comments, highlights; automatic translation of chapters.
- **Anti-goals:** weakening markdown escaping; loading a 17 MB data file in a page; mixing the two licence shelves; leaving a source excerpt in the page when `free=false`; porting the Postgres schema as is; adding kernel code for what a module can own.

## 7. Constraints
ADR 0026 (pages, templates `library/…`, reserved prefixes, `h0_safety` list). F20: no kernel growth planned; if a hook is missing (Q4) it is a separate small PR. Module code uses only `karb_core::sdk`. Public pages read-only; the only write is the `library.import` command, audited, Ask. Page budget: Calm for documents. Personal data: none (institutions are organisations; an author name is a credit, not a data subject record; Unverified: the 91 papers' author lists). Licences: two shelves, never in one artifact. Both deploy targets: SQLite only, no foreign dependency, the maths converter is pure Rust and vendored.

## 8. Out of scope
The interactive map and atlas (NC-22 island blocks); the git-sync background job (the import is run by a person or the agent); a redirect table in the kernel; the English chapter tree.

## 9. Acceptance
Spec and ADR approved; the three exit tests above pass on the real sample customer 1 data; parity report committed per slice; `cargo test` for module, boundary and `h0_safety` green; the sample customer 1 preview shows the library with the licence shelf correct on every page; the 16-page stub is replaced only on the founder's go (port epic rule).

## 10. Risks and reversal
- **Size:** 268 long chapters make heavy pages (split rule, report). **Maths converter:** wrong output is silent (flag count in the report, TeX fallback). **Licence:** a wrong shelf is a legal fault (importer refuses mixed runs; the founder reads the shelf mapping once). **Relations list:** the closed list may need a kernel-free migration (it is data, add a value). **Scope:** three L slices; stage a is shippable alone.
- **Reversal:** the module is additive: switch it off, drop `library_*` tables (no other table refers to them), remove `library` from `modules/all`. The language layer rows (`translation`) for library targets are the only outside trace and can be deleted by target prefix.

## 11. Open questions for the founder
1. Licence shelves: one site for `main` only and the non-commercial MIT courses on a separate, non-monetised site, or one site that never earns money? (Decides the importer's refusal rule.)
2. Is English wanted for chapters, or only for titles, summaries and a glossary?
3. May the Persian normaliser move into `karb_core::sdk` (a few dozen kernel lines) so `knowledge` and `library` share one copy, or do we accept a second copy in the module?
4. May the sample customer 1 repo keep its own exporter scripts (the repo owner is outside this project)?
5. Old sample customer 1 addresses: do they need to keep working (a redirect table is a kernel gap), or do we change them?

## 12. Not verified
Which library pages exist under `/en/` on the live site; the maths share across all 688 files; the SQLite size and search latency on full data; that a pure-Rust LaTeX-to-MathML crate handles the course notation (candidate crate not chosen); the exact link and relation counts beyond the 146 and 9 quoted from the earlier investigation; whether the 91 papers carry personal data; whether `modules/all` boot checks allow 15 public pages for one module; how the site chrome treats a module page when the language is not the base.
