# Native coverage: what KarBaft must gain so every site can be rebuilt natively

**Date:** 2026-12-17 · **Status:** draft for the founder. **Child of:** `2026-12-17-experience-program-design.md`, workstream 5 ("Own sites, natively"). **Tracking:** epic #421.
**Builds on, and does not repeat:** theme engine (`2026-12-17-theme-engine-design.md`, PR #414), module sections (`2026-12-17-module-sections-design.md`, branch `feat/section-contract`), composer (PR #416), language layer (ADR 0028, PR #412), app mounts (ADR 0027, branch `feat/cad-app-mount`), licences module (PR #419), the parked knowledge-site archetype (`PARKING.md`).

## 1. The rule (founder, 2026-12-17)
Treat each of our sites as a paying customer. If a site cannot be reproduced natively, that is our fault, not the site's. The answer is a KarBaft feature, not a frozen copy and not a "keep it elsewhere" exception. Before any item starts, the branches and PRs are checked so nothing is built twice.

## 2. What "native" means
Content in pages, blocks, posts and records the owner edits in the dashboard; the same structure, addresses and brand colours; shown in KarBaft's look. Pass: at least 95 % of the original's text lines present (tool: `scripts/site-parity.cjs`, guide `docs/guides/native-rebuild.md`, PR #431), every missing line explained, no `themes/active/page.html` that embeds an original page as raw HTML. Pixel identity is not the goal: a look never changes a colour, and the brand colours carry the identity.

## 3. Evidence
Five read-only investigations of the real sources (2026-12-17), plus a measured render of the sample customer 4 and sample customer 1 packs. Counts are from the sources; items marked *unverified* were not checked.

| Site | What it really is | Native today |
|---|---|---|
| Sample customer 4 | dental clinic, 6 pages, 4 posts | inner pages at full coverage; home 72 % (video, rotating gallery, booking wording) |
| Sample customer 3 | periodontist, 4 pages + `nobat` | pack applies with existing blocks; drag slider, lightbox, map embed, gradient dropped |
| Sample customer 5 | education and lead site, 18 topic pages, FAQ, 1 article | 6 linked cards lost (a `cards` item has no link, verified), 5-step upload form lost, redirects missing |
| aiautobiz | personal brand and service site, 3 blog posts, an 11-chapter book | the pack has one page with one text block; posts not imported |
| houshkar | landing page for a caption product; the product is login + payment + AI caption | landing is covered; `~/houshkar-dashboard` is **not** the product (a CLI that pulls Aparat and Bale statistics); the real product repo is unknown |
| Sample customer 10 | large-file sharing SaaS (up to 50 GB, plans, share links), Go + Postgres + Redis + S3 | landing covered; the product is not expressible |
| Sample customer 1 | bilingual knowledge library: 282 static pages (177 course chapters, 91 papers, 3 capability cards), 1,014 discoveries, 171 institutions, 86 disciplines, 17.5 MB of data scripts, an interactive map | a 16-page stub (about 6 %) |
| Sample customer 7 | licence catalogue, 4,902 types, 163,888 items | own design and PR #419 (stage 1) |

Facts checked on `dev` for this spec: the block catalogue has 19 types and no video block; markdown is `pulldown-cmark` with tables only; `robots.txt` and `sitemap.xml` exist, while per-page SEO fields, canonical, Open Graph, JSON-LD and hreflang were not found; there is no redirect table for old page addresses (only app-mount and booking redirects); site settings have `logo_file` and `favicon_file`, but a pack cannot name a logo because it needs a media id after apply; no custom head tags.

### 3.1 Stage 0 results (2026-12-17)
Native packs were built from the real sources with the 19 blocks that exist, applied to scratch sites, and measured with the parity tool (content coverage against the current preview). Packs are in a private folder outside the repository, one per site, each with a `REPORT.md`. Nothing was applied to a server.

| Site | Home | Other pages | Left over |
|---|---|---|---|
| Sample customer 4 | 72 % (13 of 47 lines; video, rotating gallery, booking wording) | inner pages 100 % | NC-10, NC-11, NC-1 |
| Sample customer 3 | 94 % (2 lines, both explained) | about, services, contact 100 % | NC-11 slider and zoom, NC-1; hero eyebrow |
| Sample customer 5 | 94.6 % (7 lines, all explained) | 10 sampled pages 97–98 % | NC-12 linked tiles, NC-13, NC-14, multi-step upload form (NC-23) |
| aiautobiz | 97 % **against the source folder** | 14 posts: 92–100 %; blog index 27 % | NC-12, 15, 16, 17, 19, 24; see the discrepancy below |
| houshkar | landing 100 % effectively | none | NC-1, NC-15 |
| Sample customer 10 | 100 % | 6 legal pages 86–94 % (compared with the live site; the preview has none) | NC-3, NC-1, NC-15 |
| Sample customer 1 | 98 % (193 of 196 lines), home only | the old 14 place pages unchanged | NC-12 (no links to the 14 places), NC-3, NC-19, NC-20 |

**Discrepancy to settle.** The live aiautobiz.ir and its preview show the "put your shop online" offer page. The source folder `~/aiautobiz.ir/site` (last committed in August) is a different site: the "ای‌آی‌اتوبیز, smart systems" brand with the n8n book and 14 posts. The pack was built from the folder. Which one is current decides what native means for this site (§7).

Coverage runs the same on both widths. The tool treats a line that one page splits in two (a footer note and its credit) as present (fix in PR #431).

## 4. Gap register
"Covered by" names the in-flight work that owns it: **WS2** module sections, **WS3** theme looks, **WS4** composer, **LANG** language layer, **MOUNT** app mounts, **LIC** licences module. For those the work here is an acceptance check on a real site, not new code. Size is S (days) / M (a week or two) / L (several weeks).

### 4.1 Covered by work already under way (accept against real sites)
| ID | Need | Seen on | Covered by | Acceptance on a real site |
|---|---|---|---|---|
| NC-1 | Page look: background, shapes, gradient, motion, derived from the brand colours | sample customer 4, houshkar, aiautobiz, sample customer 3 | WS3 | sample customer 4 reads as sample customer 4 in its blue; houshkar's candy gradient without raw HTML |
| NC-2 | Per-record Persian and English, paired addresses, hreflang | sample customer 1 | LANG | one sample customer 1 document in both languages with hreflang (hreflang itself *unverified* in ADR 0028) |
| NC-3 | A module adds page sections (pricing from plan data, record detail pages, listings) | sample customer 10, sample customer 1 | WS2 | a pricing section fed by data, not hand-typed |
| NC-4 | Edit with live preview, drag to reorder | all | WS4 | an owner rebuilds a home page without a developer |
| NC-5 | Importer, search, compare, record pages | sample customer 7, sample customer 1 | LIC | reuse its patterns for NC-20 |
| NC-6 | A built app served to signed-in members | houshkar, sample customer 10 | MOUNT | see NC-30 to NC-32: its limits do not fit |

### 4.2 New: small blocks and fields (no new capability class)
| ID | Need | Seen on | Size |
|---|---|---|---|
| NC-10 | **Video block**: loads on tap, a still image first, its own size cap (the theme spec's page budget already expects it) | sample customer 4 | S–M |
| NC-11 | **Gallery behaviours** without script: a rotating or shuffled set, zoom view (CSS target), before/after slider in CSS | sample customer 4, sample customer 3 | M |
| NC-12 | **Linked cards**; a small eyebrow line above a hero title; markdown in card bodies; a second line in a card title; several buttons in a hero (one allowed) and in an actions block (four allowed). Anchors already work: a block id renders as an anchor | sample customer 5, aiautobiz, sample customer 3, sample customer 1, sample customer 10 | S |
| NC-13 | A pack can set the logo and favicon by file name | sample customer 4, sample customer 5 | S |
| NC-14 | **Redirects for old addresses**, editable, with a bulk import; blocks every cut-over | all | S–M |
| NC-15 | **Page SEO**: title, description, canonical, Open Graph per page; JSON-LD (Organization, Service, FAQ, Article); head verification tags and a trust-seal slot (the enamad seal is tied to a domain and is re-issued at cut-over) | aiautobiz, sample customer 1, houshkar | M |
| NC-16 | **Rich content in posts and pages**: callouts, table of contents with anchors, footnotes, inline LTR isolation, code blocks with CSS-only colouring, MathML passthrough, very long documents (50–350 KB) | aiautobiz, sample customer 1 (250 formulas on one page) | M |
| NC-17 | **Post series**: chapters, previous and next, progress ("5 of 11") | aiautobiz, sample customer 1 (6 courses, 177 chapters) | M |
| NC-19 | **Posts and the blog index**: an excerpt, tags and a signer line in the list block (the posts block shows a title and a date only, so a list with summaries reached 85 % on sample customer 1); an editable heading and intro on the blog index; a "hide from list" flag (series chapters); slugs that may nest or contain a dot (or redirects, NC-14) | aiautobiz (blog index 27 %), sample customer 5 (signer line), sample customer 1 (discoveries) | M |
| NC-18 | **Provenance fields per page**: licence, source, translator, "machine-translated, not reviewed" notice, rendered the same everywhere | sample customer 1 | S–M |

### 4.3 New: a library for knowledge sites (sample customer 1)
The parked archetype, now with a real consumer. It follows the licences module's shape (own tables, importer, public pages, search) and uses WS2 and LANG. Staged:
| ID | Slice | Size |
|---|---|---|
| NC-20a | Documents: the 268 chapters and papers, with maths, language, provenance, series | L |
| NC-20b | Concepts, places, disciplines, technologies, institutions, with typed relations and numbered citations (`[S1]`, `free`, `checked`) | L |
| NC-20c | Faceted listing and search over 1,014 discoveries, 171 institutions and the library | L |
| NC-23 | **Multi-step form with checkboxes, a select, radios and a photo or scan upload** (the lead form has plain fields) | sample customer 5 (5-step evaluation form) | L |
| NC-24 | **SVG media**, sanitised (uploads accept JPEG, PNG, WebP and GIF only; the packs rasterised logos) | aiautobiz | S |
| NC-21 | Content importer from a markdown or JSON repository (also serves aiautobiz posts) | M |
| NC-22 | **Island blocks** (map, atlas, slider) inside the page-budget tiers; needs WS3's size accounting | L |

### 4.4 New: product capabilities (need the founder's decisions, §7)
| ID | Need | Seen on | Size |
|---|---|---|---|
| NC-30 | **Member tool run**: charge before, run, refund on failure; a wallet per end user; result history | houshkar caption product | L |
| NC-31 | **Large file sharing**: resumable multipart upload to the bucket up to 50 GB; member-created public links with expiry; download log and traffic quota; subscription periods with grace and retention deletion; abuse tools (disable a file or user, rate limits) | sample customer 10 | L |
| NC-32 | A branded public sign-in page for end users that gates a member area | houshkar, sample customer 10 | M |

ADR 0027's member limits (10 MiB a file, 100 MiB a member, no share links) are right for a CAD editor and wrong for sample customer 10. Loosening the mount is not the answer; NC-31 is its own module with its own ADR.

### 4.5 Not gaps: authoring jobs
Rebuild each home from the blocks that exist: sample customer 4 (works section, ready in a copy), aiautobiz (hero, services, cards, text; import 3 posts), sample customer 3 and sample customer 5, houshkar and sample customer 10 landings as real hero and cards blocks (the packs hold one flattened text block), sample customer 1 home. Content survives a later look change (nothing an owner chose deletes content), so this starts now.

## 5. Order
| Stage | Content | Starts when |
|---|---|---|
| 0 | Authoring jobs of §4.5; parity runs; every site gets a readiness line | now (no kernel change) |
| 1 | NC-10 to NC-14; acceptance of NC-1 on sample customer 4 | WS2 and WS3 are merged (new blocks go through the module seam, not the kernel, ADR 0026) |
| 2 | NC-15 to NC-18 | after stage 1 |
| 3 | NC-20a, NC-21, then NC-20b, NC-20c; NC-22 last | LANG slice 2 and LIC are merged |
| 4 | NC-30 to NC-32 | founder decisions in §7 |

A site is ready for cut-over when every NC item it needs is done or explicitly accepted, its parity report is approved, and its redirects (NC-14) are in. Cut-over itself needs the founder's go per site (#429).

| Site | Needs before cut-over |
|---|---|
| Sample customer 4, sample customer 3, sample customer 5 | NC-1, 10, 11, 12, 13, 14; consent for patient photos |
| aiautobiz | NC-1, 14, 15, 16, 17, 21 |
| houshkar | NC-1, 14, 15; the product: NC-30, 32 |
| Sample customer 10 | NC-1, 14; the product: NC-31, 32 |
| Sample customer 1 | NC-2, 14, 15, 16, 17, 18, 20a–c, 21 (22 for the map) |
| Sample customer 7 | LIC stages 1–4, NC-14, 15 |

## 6. Avoiding double work
Before an item starts: `git fetch`; `gh pr list`; `git branch -a --sort=-committerdate`; search `docs/superpowers/specs` and `plans` on `dev` and on the open branches; read the issue comments. An item names its lane and the in-flight piece it depends on. Kernel changes need the `core-change` label and the F20 budget; new blocks wait for the module seam. The owner of each in-flight piece is asked before touching it. The ledger of who does what is the epic #421.

## 7. For the founder
1. **houshkar:** which repository is the real product (login, payment, captions)? Without it NC-30 cannot be specified.
2. **Sample customer 10:** build it as a KarBaft module (NC-31, its own ADR)? It is the largest item.
3. **Sample customer 1:** build the library module in the stages of §4.3? Serving the static files unchanged would break the native rule; use it only as a stopgap if you want the site on the server first.
4. **Sample customer 1 licences:** pages mix BY-SA and NC material and the brief forbids mixing them in one artifact; the per-page notice (NC-18) must carry this. Who checks it?
5. **Which looks matter first** for sample customer 4, houshkar and aiautobiz (WS3 order).
6. **aiautobiz:** which is the real site, the live offer page or the source folder's newer brand site and book (§3.1)?
7. **Previews:** may the native packs replace the frozen previews on the host, one site at a time (private, noindex)? The three dental sites carry patient photos whose consent must cover the new host first.

## 8. Not verified
Whether hreflang is in ADR 0028; whether the markdown renderer's raw-HTML handling would allow MathML; how `cards` and `gallery` behave with 50 items; the size of sample customer 10's bucket and user counts; the real houshkar product; the sample-customer-3.example original (it timed out); the English half of sample customer 1's library.
