# UI Primitives Stage 5e: the Proof Site, Implementation Plan

> **Number (2026-12-27):** where this plan names `docs/adr/0041-the-proof-site.md`, the record was filed as `docs/adr/0045-the-proof-site.md`; 0041 is the catalogue.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The founder's acceptance test for the UI primitives program (decision U11): the storefront theme package's home, blog list and product list, and houshkar.ir's home, About and Contact pages, rebuilt **from data alone** (pieces, layout containers, twins, bindings, the site's scales) on a server with **no theme package**, judged side by side against what they look like today, with a content test per page, a reported pixel-difference number per page (not a gate, L15), and an honest list of what data cannot do yet.

**Architecture:** No new kernel line (decision E2). The proof is data (two packs under `crates/server/tests/fixtures/proof/`, one neutral storefront overlay fixture, `sites/houshkar.ir/pack.json` at version 2), two small changes outside the kernel that real sections need (public source fields that a repeat can show: E4; `justify` on a box: E5), tests, one e2e spec and one local comparison tool. A repeat over a public source can already show a list on a page (stage 4 sources, 5c repeats, `expand::unroll` in `render_page_in`); what it cannot do today is build a link, an image address or a formatted price from an item, because a path replaces a whole value and is never spliced into text. The sources therefore hand out those values ready made, server side, which is also the generative-UI rule that facts come only through Binding.

**Tech Stack:** Rust 2024, serde_json, minijinja; SvelteKit 2 with Svelte 5 runes, vitest, Playwright; the existing `tools/pixel-check` (bun, `sharp`, headless Chrome over CDP). No new dependency.

**Spec:** the stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` (Part 5e; L6, L7, L8, L9, L11, L13, L14, L15, L16; "Contracts and their tests"); the 5d plan beside it (V6 optional paths, V9 linked cards, V15 packs, V16 frozen copies, V17 baselines); ADR 0039 (compositions), ADR 0040 (twins and packs on pieces); the page-model RFC `docs/superpowers/specs/2026-12-20-page-model-layout-as-data-rfc.md` (§6 stage 2's acceptance test, §7 honest limits); the site theme package design `docs/superpowers/specs/2026-12-18-site-theme-package-design.md` (§6 the pixel check, §12); `.claude-drafts/ui-program/STATE.md` "Decisions as they stand", generative-UI lesson 3.
**Status:** part of the program the founder approved on 2026-12-20 ("go till the end"); the decisions E1 to E14 below are this plan's defaults and wait for his eye. **Issue:** #670 (UI primitives program).
**Code read:** `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-packs` (branch `feat/ui-pieces-packs`, head `724f8dce`: everything up to part 5d-2; kernel 32,123 lines against a limit of 32,128). Reading and `grep` only, nothing compiled. houshkar.ir read with six plain GET requests (`/`, `/plans`, `/about`, `/contact`, `/blog`, `/products`).

## The pull request

| Part | Branch | Base | What it does | Behaviour | Kernel |
|---|---|---|---|---|---|
| 5e Proof | `feat/ui-proof` | the branch of part 5d-2 (`feat/ui-pieces-packs`) | Item fields on two public sources; `justify` on a box; a neutral storefront overlay fixture (today's side); the storefront as a data pack; houshkar.ir's pack at version 2 with its first library piece; the content tests; the proof e2e; the comparison tool and the founder's review page; the list of what data cannot do yet in the ADR | New fields in two public reads (shown by no existing template, so no page changes); a box may take `justify`; nothing changes for any live site (manifests seed) | **No.** `crates/core/src`, `crates/core/migrations` and `crates/core/Cargo.toml` stay untouched, so no `core-change` label (`.github/workflows/core-change.yml`). One fixture under `crates/core/tests/fixtures/` (`schemas.json`) gets a named refresh, which the workflow does not check |

Decision E1 says why one.

## Global Constraints

- **Never merge, never update a branch from `dev`, never run `gh pr update-branch`;** only the session `release-agent` merges. If `feat/ui-pieces-packs` moves, report it; do not rebase a pushed branch. Comments and edits only through `~/.local/share/karbaft-ops/gh-karbaft` (body files under the scratch directory or `.claude-drafts/`).
- **No kernel line.** `find crates/core/src -name '*.rs' | xargs cat | wc -l` stays 32,123 at every commit. A task that finds it needs one stops and records it as a decision for the founder (E2's other options are the ones already known).
- **No live site is touched.** No server, no deploy, no `karb pack apply` against any host, nothing on karbaft.ir, houshkar.ir or arvan-box. Every site in this part is a fresh data directory under `$TMPDIR` or a test's temporary directory. Changing `sites/houshkar.ir/pack.json` changes no live site: a pack is applied only by an operator, and `karb pack apply` adds only what is missing (manifests seed).
- **No client text.** The storefront overlay fixture and the storefront data pack hold neutral text and neutral SVG media only; nothing from the private overlay of the first foreign client (not read for this plan, and not to be read for the build). The overlay fixture carries a `leakcheck.txt` of the package's own generic words, and `build.py` runs it.
- **Behaviour does not change for any page stored today.** At every commit, without `UPDATE_GOLDEN` or `UPDATE_FIXTURES`, these pass with their files untouched: `crates/server/tests/fixtures/golden/home.html`, `page.html`, `not_found.html` (`language_public.rs: persian_site_renders_unchanged`); `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt` (`page_snapshots.rs`); `looks.txt`, `type_pairs.txt`, `choices.txt` (`scale_snapshots.rs`); `bound_blocks.txt`, `form_outcomes.txt` (`binding_snapshots.rs`); `catalogue.json`, `block_errors.txt` (`catalogue_snapshots.rs`); `crates/core/tests/fixtures/derived_css.txt`, `page_ops.json`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/`.
- **Named refreshes, each with its diff read and pasted into the pull request:** `crates/server/tests/fixtures/golden/layout_catalogue.json` and `layout_block_errors.txt` (Task 2: `box` gains `justify` in its style keys, nothing else moves); `crates/core/tests/fixtures/schemas.json` (Task 2: the page half's `x-style` of `box` gains `justify`; the theme half must not change); `crates/server/tests/h0_safety.rs: public_sources_are_reviewed` (Task 1: the reviewed field lists of `site.posts` and `shop.products` gain the new fields; this is the visitor-surface review, so the diff is read line by line). New goldens: `crates/server/tests/fixtures/golden/proof.txt` (Task 7).
- **Rungs 1 and 2 only.** The proof packs hold the same node envelope every page holds: steps, never raw values, raw CSS or raw HTML. No `<script>` is added; the public page keeps the 2 KiB decorative script budget.
- **Facts come through Binding** (generative-UI lesson 3): every product name, price, stock note, post title, date and excerpt on a proof page comes from a public source read at render, never from text in the pack. The pack's literal text is the owner's prose (headings, intros, buttons).
- **The Dockerfile rule** (`deploy/Dockerfile`): nothing new is read at build time from outside `crates/`, `themes/`, `packs/`. The fixtures are read by tests at run time; `tools/pixel-check` is an operator tool that is not in the image.
- Local runs: named test binaries only; `export CARGO_BUILD_JOBS=3`; the shared `export CARGO_TARGET_DIR=/Users/bm/.cache/karbaft-ui-stages-target`; `df -h /` before any build (under 60 GB free: no Rust build, take only the data and dashboard steps and say so; the session recorded 31 GB free on 2026-12-21 02:47, so check first and reuse the warm target); `pnpm -C web/dashboard install --frozen-lockfile && pnpm -C web/dashboard build` before any `karb-server` test in a new worktree. Docker e2e only under the standing lock, as one shell command: `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; <command>; rmdir ~/.local/share/karbaft-ops/e2e.lock`. The comparison tool (Task 9) runs host Chrome, not Docker; it still takes the lock, because it starts two `karb serve` processes on fixed ports.
- zsh is the shell: quote globs (`'packs/*/pack.json'`), use absolute paths. Plain English in code comments and documents, no em dashes. Dashboard wording, if any, in `web/dashboard/src/lib/messages/*.ts` with its English counterpart under `messages/en/`. `pnpm`, never `npm`. Test passwords are made at run time.

## Review Focus

1. **Nothing live moves.** No apply to a host; `sites/houshkar.ir/pack.json` at version 2 on a site that applied version 1 changes no page (`houshkar_v2_on_a_v1_site_changes_no_page`).
2. **The visitor surface grows by named fields only** (Task 1): each new field is derived from fields the source already exposes, is reviewed in `public_sources_are_reviewed`, and leaks nothing unpublished (`unpublished_records_never_appear_in_a_bound_repeat` unchanged, plus a new draft-post and hidden-product check).
3. **Same content, said honestly:** the content tests compare the data pages with today's content after one explicit `KNOWN_DIFFERENCES` table per page, each row with its reason; the list of what data cannot do is complete for these pages, with a destination per item.
4. **The pixel number is a report, not a gate** (L15); the founder judges the look from the side-by-side page.
5. **The kernel stays at 32,123 lines.**

## Decisions this part takes (defaults, for the founder's eye)

The first option is the default. Each was taken on the code of `feat/ui-pieces-packs` as it stands.

| # | Question | Default | Other option(s) | Why the default |
|---|---|---|---|---|
| E1 | One pull request or two | **(a)** One: `feat/ui-proof`, data, tests, two small changes outside the kernel, the tool | (b) Two: 5e-1 the source fields and the box key, 5e-2 the proof | Neither part is a kernel change, so the founder labels nothing; the source fields have no consumer but the proof (two consumers to enter: the storefront and houshkar lists are the first and second), so reviewing them apart would review them without their reason. The cost: the visitor-surface diff (Task 1) sits in a larger pull request; the body puts it first |
| E2 | Kernel lines | **(a)** None. Every gap that needs the kernel is written down with its line estimate and destination, not built | (b) Add `width: full` on a section now (about +6 kernel lines: one `WidthStep` variant and its label, plus a server rule) so the storefront hero can run edge to edge. (c) Also a string-join path form for links (about +40) | The brief puts kernel size first; every other gap the proof finds has a way outside the kernel (E4, E5). (b) is small and the hero's pixel number will show its cost; if the founder wants it, it is one labelled pull request on top |
| E3 | What "today's storefront" is | **(a)** The generic package `themes/storefront/` built by its own `tools/build.py` with a **neutral overlay fixture** written for this part (`crates/server/tests/fixtures/storefront-overlay/`), whose pack uses every block and convention the package styles (the full-bleed hero, the `cards` strip, the photo cards of a `media-` cards block, a band of prose with an eyebrow, `shop_products` by tier, the posts block, inline actions, the gallery, the three-column footer) | (b) The first foreign client's private overlay | The client's overlay is private and its text must never enter this public repository; the package is generic by design (`theme.toml`, `README.md`), so a neutral overlay that exercises the same templates is today's storefront in every way that matters for the proof. The cost: the home's section order is inferred from the package's CSS (`css/look.css`, versions v1 to v21) and templates, not copied from the client's page |
| E4 | Links, images and prices in a repeat over a source | **(a)** The two public sources hand out ready-made values beside their raw fields: `site.posts` gains `href` (`/blog/<slug>`, language prefix included), `date` (the Jalali day, Persian digits) and `excerpt` (the `<!--excerpt: ...-->` first line when present, else absent); `shop.products` gains `href` (`/products/<slug>`, prefix included), `image` (`/media/<photo>?w=640`, absent without a photo), `price` (Toman text with Persian digits, absent when the price is 0) and `stock_note` («ناموجود», absent when in stock). Server and shop module code, reviewed in `public_sources_are_reviewed` | (b) A path form that joins a literal and one item field (`"/blog/" ~ {{item.slug}}`): a kernel change in `ExprPath` and `expand::fill` (about +40 lines). (c) Formatting filters in paths | Facts through Binding: the server owns the price, the stock and the date; no expression language grows (the generative-UI research refuses expression engines wider than paths). An absent field drops the node that shows it (5c's rule: an empty path at a required key leaves the node out; 5d's V6 for optional keys), which gives "show the price only if there is one" and "out of stock only when out of stock" with no conditional in data. Zero kernel lines |
| E5 | The storefront hero's content sits low in a tall panel, a box has no vertical placement (5d-2's builder found it) | **(a)** Add `justify` to `box`'s style keys in `crates/modules/blocks/src/layout.rs`; a box is a flex column, so `justify` places its content along the block axis (start, center, end, between). The step enum, the `Style` field and the CSS rule (`.l[data-justify=..]`, `crates/server/src/style.rs`) already exist | (b) Leave it: the hero text sits at the top | Zero kernel lines (the keys a type takes are its catalogue entry, in the blocks crate since 5a); the second consumer is houshkar's hero panel. The named refreshes are `layout_catalogue.json`, `layout_block_errors.txt` and `schemas.json` (page half) |
| E6 | Where the proof's data lives | **(a)** Storefront: `crates/server/tests/fixtures/proof/storefront/pack.json` (+ `media/`, neutral SVGs) beside today's side `crates/server/tests/fixtures/storefront-overlay/` (site.toml, site/data.html, css/tokens.css, leakcheck.txt, pack/pack.json, pack/media/). houshkar: `sites/houshkar.ir/pack.json` at version 2, with version 1 frozen first under `crates/server/tests/fixtures/proof/houshkar-v1/pack.json` | (b) houshkar version 2 as a test fixture only, `sites/houshkar.ir` left at version 1. (c) The storefront proof as a pack under `packs/` | (a) is the index's choice; houshkar is the founder's own site and its next pack is the data version, applied by him when he chooses. (b) keeps the repo file at version 1 but makes the proof a copy nobody uses. (c) would ship a demo pack to every site builder; the proof is a test, not a product. The frozen copy repeats the published contact text of the version 1 file byte for byte (already public in this repository); nothing new is exposed |
| E7 | `/blog` and `/products` | **(a)** Stay code routes in 5e. The proof's blog list is the page `journal` and its product list the page `catalogue` (free slugs: `blog` is in `page::RESERVED`; `products` is the shop module's public prefix), each a grid bound to the source | (b) Let `/blog` and `/products` read a page document named in settings (a server change plus a settings field; the settings type is kernel, about +15 lines) | The index already says "a small server change listed below, not done here"; (b) changes what two live routes render, which is a decision of its own with its own snapshot. The proof shows the pages can be data; where they are mounted is routing |
| E8 | How the storefront's home section count maps | **(a)** One section of the data pack per section of today's page, same order, arranged inside with containers, twins and leaves; the section keeps its band | (b) Free re-arrangement | Same order makes the content test and the side-by-side comparison readable section by section |
| E9 | houshkar's version 2 design | **(a)** Same pages, ids, texts and props (5d's V15 rule), a skeleton that no longer shares karbaft.ir's: the hero twin in a tall brand panel with its text centred; the trust strip as a row of markers on a muted band; the plans list (services twin, cards) on a light band with its intro beside the heading; the FAQ and the request form side by side in a `start_wide` grid; About in a narrow column with a box; Contact as a two-column grid (text and the form panel). Plus houshkar's **first library piece**, `lib_form_panel` (a box with a heading prop and one slot that accepts `form`), placed on the home and on Contact, pinned to version 1 | (b) Twins and containers only, no library piece | The index (5d V15) names houshkar as the first pack to ship a library piece; the form panel is the one design used on two pages. Fallback written into Task 5: if a `form` in a slot does not post (Task 0 Step 4 checks), the two panels are plain boxes and the pull request says so |
| E10 | The content test | **(a)** For each proof page: the content reducer of `crates/server/tests/common/content.rs` (`reduce`, `main_of`) over `<main>` of today's render and the data render, equal after a per-page `KNOWN_DIFFERENCES` table; for the storefront, today's render is the overlay pack on the **default** theme (the package's extra content, from its `site/data.html` map, is listed separately, E11) | (b) Render the package build inside the Rust test (copy the package, inline the site data as `build.py` does) | (b) re-implements `build.py` in a test and can drift from it; the package build is compared in Task 9 by screenshots and by the same reducer run on the HTML both servers serve (the tool's content line) |
| E11 | Content only the package draws, from its site data map | **(a)** Listed and handled one by one (table below): footer columns and contact lines stay chrome (L16); the hero video is dropped (no video leaf); product specs (`d.specs`: brand, series, dimensions, payload) and the second-tier list (`d.also`) are left empty in the neutral overlay, and their absence on the data side is written as a gap | (b) Move the specs into the data pack as literal text | Specs are product facts; written into a page they would be facts the server does not own (lesson 3). They belong on the product (a shop module field), later |
| E12 | The pixel number | **(a)** The existing `tools/pixel-check` method (a pixel differs when any channel differs by more than 24/255; a height mismatch counts as different; video and `time` masked; animations off), per page, width and mode; reported in a table and on the review page; never a gate (L15) | (b) A new metric (structural similarity) | One method across the program: the site theme package design (§6, §12.4) already reported its numbers this way, so the founder reads one kind of number |
| E13 | Where the review page lives | **(a)** Written by the tool into a local directory outside the repository (`$TMPDIR/karb-proof/`), opened by the founder in his browser; the pull request carries the table of numbers and links nothing private. Optional: the coordinator publishes it as a private artifact if the founder asks | (b) Commit the screenshots | 48 full-page PNGs (8 pages × 2 widths × 2 modes × package and data, plus diffs) would bloat a public repository with images of a neutral site; the e2e baselines of Task 8 are the committed record |
| E14 | Dark mode in the comparison | **(a)** By `prefers-color-scheme: dark` emulation over CDP (`Emulation.setEmulatedMedia`); the default theme follows it (`themes/default/base.html` script reads `matchMedia("(prefers-color-scheme: dark)")` unless the visitor chose) | (b) Click the mode switch | The storefront package hides the mode switch (`look.css` v11 `.site-nav .mode-switch{display:none}`) and has no dark tokens of its own: its dark screenshot is today's truth (a light page), and the pull request says so |

## What each target page shows today, and how data makes it

Legend: **twin** = a block at `version: 2` (5d); **piece** = a library composition (5c); **bound** = a repeat over a public source (stage 4 and 5c, fields from E4); steps are named steps of the site's scales.

### Storefront home (today: package + neutral overlay, E3)

| # | Today (template, class) | Data on this stack | Visible difference that stays |
|---|---|---|---|
| 1 | Full-bleed hero, 92vh, photo with a background video, a dark gradient, white h1, subtitle, one rounded button with its arrow hidden (`blocks/hero.html`, `.hero-full`, look.css v1, v7, v9, v11) | A `box` (`surface: inverse`, `scrim: strong`, `height: screen`, `justify: end` (E5), `pad: {base: l, desktop: 2xl}`, `backdrop: media/hero.svg`) holding `heading` 1, `paragraph` lead, `button` primary | No video; a flat scrim instead of the gradient; the box is as wide as the page's measure, not edge to edge (no `width: full`, E2); the header does not float transparent over it (chrome, L16) |
| 2 | A strip of four short facts on a pale band with rules above and below (`cards` strip, `.cards-strip`, look.css v9) | Section `band: light`; the `cards` twin, variant `strip` | No rule above and below (no border key) |
| 3 | A band of prose with an eyebrow label (`h4`), a heading, two paragraphs and a link (`text`, look.css v9, v13) | Section `band: brand`; a `stack`: `paragraph` marker (the eyebrow), `heading` 2, `text` (the paragraphs and link stay Markdown, as today) | The eyebrow is not upper case with letter spacing (no tracking step) |
| 4 | Photo cards with option chips and a quote link (`cards` with id `media-*`, `.cards-media`, the `"a, b||label|href"` body convention, photos from `d.card_img`) | `grid` `columns {base 1, tablet 2, desktop 4}` of four `box` variant `card`, each: `image`, `heading` 3, `paragraph` muted (the options as one line, «a · b · c»), `paragraph` with `href` (the link) | The chips are one line of text, not pills (a list inside a repeated card would be a repeat in a repeat, refused: `repeat.nested`); only the link text links (5d V9) |
| 5 | Products by tier: a heading and a board grid of product cards (photo, name, price, out-of-stock note), twice, one per category (`shop_products` block, `shop/products_block.html`, `.board-grid`, look.css v18) | Per tier: `heading` 2, then a `grid` bound `{"from": "shop.products", "where": {"category": "<slug>"}, "limit": 8}` `columns {base 2, desktop 4}`, its one child a `box` card: `image` `{{item.image}}` / alt `{{item.name}}`, `heading` 3 `{{item.name}}` href `{{item.href}}`, `paragraph` price `{{item.price}}`, `paragraph` muted `{{item.stock_note}}` | Only the name links, not the whole card; no hover lift; no specs line (E11); the second-tier extras (`d.also`) are gone |
| 6 | The newest posts as cards with excerpts (`posts` block, variant `cards`, theme's `blocks/posts.html`) | `heading` 2, `grid` bound `{"from": "site.posts", "limit": 3}` `columns {base 1, tablet 3}`, child `box` card: `heading` 3 `{{item.title}}` href `{{item.href}}`, `paragraph` `{{item.excerpt}}` | None in content |
| 7 | A closing band: heading and two buttons inline on the inverse band (`actions` inline, `.actions-inline`) | Section `band: inverse`; the `actions` twin, variant `inline` | Every action button has one kind (5d's known difference) |
| 8 | A four-column gallery (`gallery`, look.css v11) | `gallery` stays a template leaf (L10) | None (the same template) |
| 9 | Header (dark bar, transparent over the hero, turns solid on scroll, checkbox burger), three-column footer from `d.footer_nav`, `d.contact`, `d.strings` | The default header `bar` and footer `columns` variants with the pack's chrome settings (menu, CTA, footer note, links) | Chrome is settings and templates (L16): no transparent or scroll-solid header, no contact column, no localized footer strings |

### Storefront blog list (today: `blog.html` of the package at `/blog`)

| # | Today | Data | Difference |
|---|---|---|---|
| 1 | A narrow column (42rem) with an h1 | Page `journal`; section `width: narrow`; `heading` 1 | The address is `/journal`, not `/blog` (E7); the page title in `<title>` is the page's |
| 2 | Every published post: date (ISO day), title as a link, excerpt, a «Read more →» link, a rule under each (`.post-feed`) | A `stack` bound `{"from": "site.posts", "limit": 12}`, its child a `stack`: `paragraph` muted `{{item.date}}`, `heading` 2 `{{item.title}}` href `{{item.href}}`, `paragraph` `{{item.excerpt}}`, `button` quiet «ادامه» href `{{item.href}}`, then `divider` | At most 12 posts (the source's `max_limit`; `/blog` lists all); the date is the Jalali day, not the ISO day (Persian first); no paging |

### Storefront product list (today: `shop/catalogue.html` of the package at `/products`)

| # | Today | Data | Difference |
|---|---|---|---|
| 1 | Breadcrumb, h1 | Page `catalogue`; `heading` 1 | No breadcrumb (it is navigation the route builds) |
| 2 | Category buttons with the current one marked (`aria-current`) | A `stack` `direction: row` of `button` quiet, one per category, href `/products?category=<slug>` (owner-written navigation, the categories are the pack's own) | No «current» mark (no page state in data); the buttons go to the shop's own route |
| 3 | The board grid of every product of the category, paged with «More» | A `grid` bound `{"from": "shop.products", "limit": 24}` as in the home's row 5 | At most 24 (the source's `max_limit`); no paging; no category from the address (record pages, L13) |

### houshkar.ir (today: default theme, the repository's pack version 1; checked by GET on 2026-12-21: `nav.site-nav`, five `section`s on the home, `footer.site-footer` with the eNamad seal)

| Page | Today | Data (version 2, E9) | Difference |
|---|---|---|---|
| Home 1 | `hero` (title, subtitle, CTA to `#start`) | Section `band: brand`; `box` `height: tall`, `justify: center` (E5), `align: center`, `pad: xl` holding the `hero` twin variant `plain` | Twin's known differences (no arrow in the button) |
| Home 2 | `cards` strip `trust` (four facts) | Section `band: muted`; `cards` twin `strip` | None in content |
| Home 3 | `services` cards `plans` (six plans with prices) | Section `band: light`; `services` twin `cards` | Twin's known differences |
| Home 4 | `form` compact `start` | Section `anchor: start`; a `grid` `tracks: start_wide` holding the `faq` (template) and the piece `lib_form_panel` with the `form` in its slot | The FAQ and the form share one band (the FAQ moves up beside the form) |
| Home 5 | `faq` | (moved into row 4) | Order: the content test's table records the move |
| About | `text` (Markdown) | Section `width: narrow`; a `box` (`surface: muted`, `radius: card`) holding the same `text` | None in content |
| Contact | `text` and `form` compact | A `grid` `columns {base 1, tablet 2}`: the `text`, then `lib_form_panel` with the form | None in content |
| `/plans` | The licences module's page (code route, `plans` in `page::RESERVED`) | Unchanged (a module page) | Out of scope: module pages on nodes are later |
| `/blog`, `/products` | Code routes, empty today | Unchanged | Out of scope (E7) |

## What data cannot do yet, item by item

Each row names where it goes and why. "Pixel" says which page's number it moves.

| # | Cannot yet | Seen on | Goes to | Reason |
|---|---|---|---|---|
| G1 | An edge-to-edge section image (a backdrop wider than the page's measure) | Storefront home row 1 | A small kernel change, offered as E2 (b): `width: full` on a section (about +6 kernel lines plus a server rule) | `WidthStep` has one step, `narrow` (`crates/core/src/theme/scale.rs`); `main` has the page's max width (`themes/default/base.html` line 85); a band's colour bleeds by `border-image`, an image cannot |
| G2 | Background video | Storefront home row 1 | A `video` leaf (code, later; the index's "What waits") | No leaf plays video; a video also needs its own script-free poster and reduced-motion rule |
| G3 | Gradients (the hero's dark gradient; houshkar's candy gradient, native coverage NC-1) | Storefront home row 1 | Rung 3 or the fenced hatch (RFC stage 0), not in the program's stage 5 | A gradient is not a colour role; the scrim is one flat colour at 0.55 or 0.75 (`style.rs` `layout_rules`) *(lifted, 28 December 2026, FD-80)* |
| G4 | Header that floats transparent over the hero and turns solid on scroll; a contact column and localized strings in the footer | Every storefront page | The chrome as nodes (L16, later) | The header and footer are settings and two template variants each; their behaviour is CSS the package wrote |
| G5 | Free colour tokens (six in the package: ink, navy, orange, orange-strong, paper, water) | Every storefront page | Not planned as free values; more roles are a theme decision | The theme derives every role from two colours with a contrast check; six free tokens skip that check |
| G6 | Letter spacing and upper case (eyebrows, headings at −0.025em, footer headings) | Storefront rows 3, 9 | A `tracking` step in the type scale (small, theme data plus a server rule) if the founder wants it | No such key or step exists |
| G7 | A list inside a repeated card (option chips) | Storefront home row 4 | Not planned until a second consumer | A repeat inside a repeat is refused (`source.rs: repeat_errors`, `repeat.nested`), which keeps the node count bounded |
| G8 | A whole card as one link, hover lift | Storefront rows 4, 5, 6 | A box `href` (the 5d index open point; one more key, a stretched link) | 5d chose title links (V9) |
| G9 | Product specs (brand, series, dimensions, payload) and «also in this tier» lists | Storefront row 5 | Product fields in the shop module (module work, later) | They live in the package's site data map, not in the product; written as page text they would be facts the server does not own |
| G10 | `/blog` and `/products` as data | Storefront blog and product lists | A server change with its own snapshot (E7 (b)), after the founder decides | Both are code routes; `blog` is reserved in the kernel |
| G11 | All posts, paging, a category from the address, the current category marked, breadcrumbs | Storefront blog and product lists | Record pages and keyed reads (L13, the part right after stage 5) | No visitor value reaches a source (stage 4's rule); a source promises at most 48 items (`MAX_ITEMS`), `site.posts` 12, `shop.products` 24 |
| G12 | The product page and the post page | Out of the three pages, linked from them | Record pages (L13) | One design for every record needs a keyed read |
| G13 | Spliced text in a link (`"/blog/" + slug`) or a formatted number from a raw field | Every repeat | Not planned: E4 hands ready values out instead | A path replaces a whole value (5c P8); a join or a filter is an expression language the program refuses |
| G14 | Icons in buttons, the list variant's numbers, quote marks | Through the twins | As 5d listed (its "What is not hidden") | Twins' known differences |
| G15 | Module pages (`/plans`, the shop's pages) as nodes | houshkar `/plans` | Later ("module pages on Node", the index's table) | They are module templates with server logic |
| G16 | A web font other than the six vendored pairs (the package uses the system stack) | Every storefront page | A developer task per family (RFC §7) | Fonts are vendored and licensed; the closest pair is `vazirmatn-system` |
| G17 | A publish-time check that a heading over a photo stays readable | Storefront row 1 | The publish-time check (index "What waits") | Contrast is held by the scrim, not measured on the photo |

## Contracts and their tests

| Contract | Proved by (file: test) | Task |
|---|---|---|
| Golden files and earlier snapshots | `language_public.rs: persian_site_renders_unchanged`; `page_snapshots.rs` (all six); `scale_snapshots.rs` (all, including `the_storefront_injection_marker_is_kept`); `binding_snapshots.rs: bound_blocks_render_unchanged`, `form_outcomes_are_unchanged`; `catalogue_snapshots.rs: the_catalogue_is_unchanged`, `block_validation_is_unchanged`; `twins.rs` (all); `compositions.rs` (all); `layout_render.rs` (all) | every task |
| Source fields | `crates/server/tests/proof_sources.rs` (create): `posts_give_href_date_and_excerpt`, `posts_in_a_second_language_link_under_its_prefix`, `products_give_href_image_price_and_stock_note`, `a_free_product_has_no_price_field`, `a_draft_post_and_a_hidden_product_never_appear`; `h0_safety.rs: public_sources_are_reviewed` (named refresh) | 1 |
| Facts through Binding in a repeat | `proof_sources.rs`: `a_repeat_shows_a_product_card_from_fields_alone`, `an_out_of_stock_note_appears_only_when_out_of_stock` | 1 |
| A box places its content on the block axis | `layout_render.rs: a_box_justifies_its_content` | 2 |
| Today's storefront fixture | `crates/server/tests/proof_site.rs` (create): `the_overlay_pack_applies_on_the_default_theme`, `the_overlay_has_no_client_text` (every string of the overlay is in an allowed neutral list written in the test) | 3 |
| The storefront from data | `proof_site.rs`: `the_storefront_proof_applies_with_no_theme_package`, `the_storefront_proof_pages_show_todays_content`, `every_fact_on_a_proof_page_comes_from_a_source` | 4, 6 |
| houshkar version 2 | `proof_site.rs`: `houshkar_v2_keeps_every_text_link_and_form_of_today`, `houshkar_v2_on_a_v1_site_changes_no_page`, `houshkar_v2_forms_post_from_the_panel`, `houshkar_v2_ships_one_piece_and_pins_it` | 5, 6 |
| Proof renders stay stable | `proof_site.rs: every_proof_page_renders_stable` (`proof.txt`, new) | 7 |
| On screen | `web/dashboard/e2e-site/proof.spec.ts: every proof page in RTL at 360 and 1280, light and dark` | 8 |
| Comparison | `tools/pixel-check/side-by-side.ts` run (not a test; output reported) | 9 |
| Kernel size and SDK | `crates/core/tests/architecture.rs: f20_core_stays_within_its_line_budget` (32,123 against 32,128, unchanged); `crates/core/tests/sdk_boundary.rs: modules_use_only_the_sdk` | every task |

## File Structure

| File | Responsibility | Task |
|---|---|---|
| `crates/server/src/posts_source.rs` (modify) | `site.posts` fields gain `href`, `date`, `excerpt`; the read fills them (prefix from `q.lang`; date by the same Jalali day `plans::jalali_day` gives; excerpt from the body's first line) | 1 |
| `crates/modules/shop/src/block.rs`, `catalogue.rs` (modify) | `FIELDS` gains `href`, `image`, `price`, `stock_note`; the read fills them (Toman text with `sdk::jalali::persian_digits`, as `plans::toman` does on the server) | 1 |
| `crates/server/tests/h0_safety.rs` (modify) | The reviewed field lists (named refresh) | 1 |
| `crates/server/tests/proof_sources.rs` (create) | The source field tests | 1 |
| `crates/modules/blocks/src/layout.rs` (modify) | `box` takes `justify` | 2 |
| `crates/server/tests/layout_render.rs` (modify) | `a_box_justifies_its_content` | 2 |
| `crates/server/tests/fixtures/storefront-overlay/` (create: `site.toml`, `site/data.html`, `css/tokens.css`, `leakcheck.txt`, `pack/pack.json`, `pack/media/*.svg`) | Today's storefront, neutral | 3 |
| `crates/server/tests/fixtures/proof/storefront/pack.json`, `media/*.svg` (create) | The storefront as data | 4 |
| `crates/server/tests/fixtures/proof/houshkar-v1/pack.json` (create, a byte-for-byte copy first), `sites/houshkar.ir/pack.json` (modify: version 2) | houshkar from data | 5 |
| `crates/server/tests/proof_site.rs` (create), `crates/server/tests/common/content.rs` (modify only if a helper is missing) | Content and apply tests | 3 to 7 |
| `crates/server/tests/fixtures/golden/proof.txt` (create) | Stable proof renders | 7 |
| `web/dashboard/e2e-site/proof.spec.ts` (create), `web/dashboard/e2e-site/serve-proof.mjs` (create), `web/dashboard/scripts/e2e-site-docker.sh` (modify: copy the proof fixtures into the container) | The proof on screen | 8 |
| `tools/pixel-check/pixel-check.ts` (modify: `--mode light|dark`, `--report-only`), `tools/pixel-check/side-by-side.ts` (create), `tools/pixel-check/proof.json` (create: the eight pages, both local ports), `tools/pixel-check/proof.sh` (create: builds both sides, serves, runs, stops), `tools/pixel-check/README.md` (modify) | The comparison and the founder's page | 9 |
| `docs/adr/0041-the-proof-site.md` (create: the next free number; check), `docs/adr/README.md`, `KERNEL.md` (modify: Binding row, the two sources' consumers) | Records | 10 |

## Interfaces (fixed against `feat/ui-pieces-packs`)

```rust
// crates/server/src/posts_source.rs
// fields: &["slug", "title", "body", "published_at", "href", "date", "excerpt"]
// href: "/blog/<slug>" for the base language, "/<lang>/blog/<slug>" otherwise.
// date: the Jalali day of published_at in the site's zone, Persian digits; absent when published_at is null.
// excerpt: the text of a first body line "<!--excerpt: ... -->", trimmed; absent otherwise.

// crates/modules/shop/src/block.rs
// FIELDS gains "href", "image", "price", "stock_note".
// href: "/products/<slug>" (with the language prefix the read is given, if any).
// image: "/media/<photo>?w=640" when photo is set; absent otherwise (the IMG pattern "^(/|https://)" holds).
// price: "<toman> تومان" with Persian digits and a thousands mark when price_rial > 0; absent otherwise.
// stock_note: "ناموجود" when in_stock is false; absent otherwise.
```

An absent field makes `{{item.<field>}}` empty, so `expand::fill_item` leaves that node out (`fill` returns `None` for null or ""), which is how "no price, no price line" works without a conditional.

```json
// One product card, the child of a grid bound to shop.products (storefront home row 5)
{"id": "p", "type": "box", "variant": "card", "style": {"gap": "xs"}, "children": [
  {"id": "img", "type": "image", "props": {"image_src": "{{item.image}}", "image_alt": "{{item.name}}"}},
  {"id": "name", "type": "heading", "props": {"text": "{{item.name}}", "level": 3, "href": "{{item.href}}"}},
  {"id": "price", "type": "paragraph", "variant": "price", "props": {"text": "{{item.price}}"}},
  {"id": "stock", "type": "paragraph", "variant": "muted", "props": {"text": "{{item.stock_note}}"}}]}
```

```json
// houshkar's library piece (pack.json "compositions"), version 1
{"type": "lib_form_panel", "version": 1, "label": "کادر فرم", "region": "page",
 "schema": {"type": "object", "required": ["title"], "properties": {"title": {"type": "string", "minLength": 1, "maxLength": 160, "x-translatable": true}}},
 "slots": [{"name": "form", "label": "فرم", "accepts": ["form"], "max": 1}],
 "variants": [{"id": "default", "body": {"id": "panel", "type": "box", "style": {"surface": "muted", "pad": {"base": "m", "tablet": "l"}, "radius": "card"}, "children": [
   {"id": "title", "type": "heading", "props": {"text": "{{props.title}}", "level": 2}},
   {"id": "form", "type": "slot", "props": {"name": "form"}}]}}],
 "fixtures": [{"title": "پیام بدهید"}]}
```

(The exact piece envelope, slot placement in a body and the `form` block's own title are checked against 5c's `PieceDef` and `check_body` in Task 0 Step 4; if the form block already renders its own title, the piece's title prop is dropped and the slot is the body's only child after the box.)

## Task 0: Build the base, confirm it is green, settle the open facts

No code changes.

- [x] **Step 1: The worktree.** `git fetch origin`; create `/Users/bm/svelte-rust-stack/.worktrees/ui-stage5e-proof` on a new branch `feat/ui-proof` from `origin/feat/ui-pieces-packs`; copy `.sid-identity` and `.envrc`, `direnv allow .`; append `ui-stage5e-proof<TAB>feat/ui-proof` to `~/.local/share/karbaft-ops/lanes.tsv`. Commit this plan as `docs/superpowers/plans/<the day it is committed>-ui-primitives-stage5e-proof.md` as the first commit.
- [x] **Step 2: Confirm the base.** `df -h /` first. `cargo test -p karb-core --test architecture --test composition --test layout --test page_change --test sdk_boundary --test theme_scale && cargo test -p karb-server --test page_snapshots --test scale_snapshots --test binding_snapshots --test catalogue_snapshots --test language_public --test layout_render --test compositions --test twins --test h0_safety --test demo_packs --test cli`. Expected: all pass without `UPDATE_GOLDEN`. A failure is the base's: stop and report.
- [x] **Step 3: Record B (kernel lines) and L (the limit).** This plan read B = 32,123, L = 32,128. Both must be the same at the end.
- [x] **Step 4: Settle the facts this plan could not read, each written into the pull request:**
  1. A `form` placed in a piece's slot posts and shows its errors (5c's `a_form_inside_a_grid_posts_and_shows_its_errors` covers a grid, not a slot): read `composition.rs: check_instance` (slot `accepts`), `expand.rs` (slot fills), `public.rs: bound_data` and the form route `forms::submit` (it finds the block by id after expansion?). If not, E9's fallback.
  2. How a pack's seed row writes a product photo (`pack.rs` media rewriting makes a whole-string `media/<file>` into `/media/<id>`; `catalogue.rs` builds `/media/{{ p.photo }}`, so `photo` must be the bare id): if a seeded photo would hold `/media/<id>`, the `image` field strips a leading `/media/` before building the address, and a test says so.
  3. `catalogue` and `journal` are free slugs (not in `page::RESERVED`, not a module public prefix: grep `PUBLIC_PREFIXES` registrations).
  4. The footer variant name for three columns (`chrome.rs: FooterVariant`) and whether `site-footer-columns` reads `footer_links`.
  5. `python3 --version` is at least 3.11 (`build.py` imports `tomllib`), and Google Chrome is at the path `tools/pixel-check/pixel-check.ts` uses.
  6. Whether `binding_snapshots.rs` hashes HTML only (it must, for `bound_blocks.txt` to stay unchanged when the sources gain fields: the 4-line file read for this plan holds path, status and a hash).

## Task 1: Item fields a repeat can show (no kernel line)

**Files:** Modify `crates/server/src/posts_source.rs`, `crates/modules/shop/src/block.rs` (`FIELDS`), `crates/modules/shop/src/catalogue.rs` (the read that `products` calls; fill the four values per item where it builds `json!({.. "photo": photo, ..})`); create `crates/server/tests/proof_sources.rs` (`#![cfg(all(feature = "leads", feature = "appointments"))]` like the other page tests; boots as `binding_snapshots.rs` does); named refresh in `crates/server/tests/h0_safety.rs: public_sources_are_reviewed`.

- [x] **Step 1: Write the failing tests:**

```rust
#[tokio::test] async fn posts_give_href_date_and_excerpt() {
    // two published posts, one whose body starts "<!--excerpt: کوتاه -->": the bound read of a
    // stack {"from": "site.posts"} gives href "/blog/<slug>", date with Persian digits, excerpt
    // "کوتاه" on the first and no excerpt key on the second.
}
#[tokio::test] async fn posts_in_a_second_language_link_under_its_prefix() { /* /en/<page>: href "/en/blog/<slug>" */ }
#[tokio::test] async fn products_give_href_image_price_and_stock_note() {
    // a product with a photo, price 1500000 rial, out of stock: href "/products/<slug>",
    // image "/media/<id>?w=640", price "۱۵۰٬۰۰۰ تومان", stock_note "ناموجود".
}
#[tokio::test] async fn a_free_product_has_no_price_field() { /* price_rial 0 and in stock: no price, no stock_note keys */ }
#[tokio::test] async fn a_draft_post_and_a_hidden_product_never_appear() { /* not in the bound items, not in the HTML */ }
#[tokio::test] async fn a_repeat_shows_a_product_card_from_fields_alone() {
    // the card of "Interfaces" inside a grid bound to shop.products: one card per product, the
    // name links to /products/<slug>, the image has the name as alt, the price line shows the
    // Toman text; nothing of the card's text is written in the page.
}
#[tokio::test] async fn an_out_of_stock_note_appears_only_when_out_of_stock() {}
```

- [x] **Step 2: Run and see them fail.** `cargo test -p karb-server --test proof_sources`.
- [x] **Step 3: Implement** as the Interfaces say. The Toman text: `persian_digits` of the toman value with «٬» every three digits, then « تومان» (the same output `plans::toman` gives; the shop crate cannot call the server, so it is written once in the shop crate with a unit test that compares a few values with the strings `plans::toman` returns in a server test).
- [x] **Step 4: The named refresh.** Edit the reviewed lists in `public_sources_are_reviewed` by hand (it compares declared fields with a list in the test); read the diff: only the seven new names.
- [x] **Step 5: Run them and the guards.** `cargo test -p karb-server --test proof_sources --test h0_safety --test binding_snapshots --test page_snapshots --test language_public && cargo test -p karb-module-shop`. Expected: pass; `bound_blocks.txt` untouched (no existing template prints the new fields).
- [x] **Step 6: Commit.** `feat(site): public sources give a repeat its links, images, prices and dates ready made (#670)`. Kernel lines: 0.

## Task 2: A box places its content on the block axis (no kernel line)

**Files:** Modify `crates/modules/blocks/src/layout.rs` (`box`'s `container(&[..])` gains `"justify"`, and its description one clause: "justify places its content from the top, in the middle, at the bottom or spread"); test in `crates/server/tests/layout_render.rs`; named refreshes in `catalogue_snapshots.rs` and `theme_scale.rs`.

- [x] **Step 1: Write the failing test** `a_box_justifies_its_content` (a box with `height: tall`, `justify: end`: the element carries `data-justify="end"`, the page's CSS has `.l[data-justify="end"]{justify-content:end}` once; a box without `justify` renders exactly as before: compare with the output of the same box in the test's first half).
- [x] **Step 2: Run and see it fail** (`style.value` or the key refused). **Step 3: Implement.**
- [x] **Step 4: The named refreshes, and nothing else.** `UPDATE_GOLDEN=1 cargo test -p karb-server --test catalogue_snapshots the_layout_catalogue_is_stable` then `git diff`: `box` gains `justify` and the clause; nothing else. `UPDATE_GOLDEN=1 cargo test -p karb-core --test theme_scale the_page_and_theme_schemas_are_unchanged`, `git diff`: the page half's box style gains `justify`; the theme half unchanged. Then without `UPDATE_GOLDEN`: `cargo test -p karb-server --test catalogue_snapshots --test layout_render --test page_snapshots --test twins && cargo test -p karb-core --test theme_scale --test layout`.
- [x] **Step 5: Commit.** `feat(blocks): a box can place its content at the top, middle or bottom (#670)`. Kernel lines: 0.

## Task 3: Today's storefront, as a neutral overlay fixture

**Files:** Create `crates/server/tests/fixtures/storefront-overlay/`: `site.toml` (`theme = "storefront"`, `version = "0.1.0"`), `site/data.html` (the package's stub with neutral values: `photos.base` `/media/`, empty `specs`, `also`, `footer_nav`, `hero_video`; `card_img` mapping the four photo-card titles to `/static/samples/room.svg`; English and Persian strings neutral), `css/tokens.css` (the package's default tokens, unchanged), `leakcheck.txt` (three or four words that must never be in the generic package, chosen neutral: say which in the commit), `pack/pack.json` (the storefront pack: theme, chrome with the `bar` header and the three-column footer, pages `home` with the nine sections of the table above, using `hero`, `cards` strip, `text`, `cards` with id `media-options`, two `shop_products` blocks with `category`, `posts` variant `cards`, `actions` inline, `gallery`; two categories, eight products with neutral names, prices (one 0, one out of stock), three posts with excerpts; `pack/media/*.svg` neutral shapes); create `crates/server/tests/proof_site.rs`.

The content is neutral Persian and English placeholders on a generic subject (for example a furniture maker's range); no place, person, brand or contact detail.

- [x] **Step 1: Write the tests:** `the_overlay_pack_applies_on_the_default_theme` (apply `pack/` to a fresh site with no `themes/active`; the home, `/blog` and `/products` return 200; each section's heading is present); `the_overlay_has_no_client_text` (every string in the overlay's files is either in the pack's own text list or in a small allowed list in the test; the test fails on an e-mail address, a phone number other than `02100000000`, a domain other than `example.com`, or any term of `leakcheck.txt`).
- [x] **Step 2: Run.** `cargo test -p karb-server --test proof_site the_overlay`. A failure is a data bug: fix the fixture.
- [x] **Step 3: Build it once with the package's own tool** to prove the fixture is a valid overlay: `python3 /Users/bm/svelte-rust-stack/.worktrees/ui-stage5e-proof/themes/storefront/tools/build.py --engine-themes <worktree>/themes/default --site <worktree>/crates/server/tests/fixtures/storefront-overlay --out $TMPDIR/karb-proof/package`. Expected: `ok: N files`. Nothing is written inside the repository.
- [x] **Step 4: Commit.** `test(site): a neutral storefront overlay, today's side of the proof (#670)`.

## Task 4: The storefront as data, with no theme package

**Files:** Create `crates/server/tests/fixtures/proof/storefront/pack.json` (+ `media/`): the same theme colours as the overlay's tokens where the derivation allows (`preset: custom`, primary the navy, accent the orange; the type pair `vazirmatn-system`), the same chrome settings, `"layout": true`, pages `home` (nine sections as the table, same order, E8), `journal`, `catalogue`, the same categories, products and posts as the overlay pack (copied, so both sides read the same facts); `proof_site.rs` tests.

- [x] **Step 1: Write the tests:**

```rust
#[tokio::test] async fn the_storefront_proof_applies_with_no_theme_package() {
    // a fresh data dir: no themes/active exists before or after; apply the proof pack;
    // /, /journal, /catalogue return 200; the page HTML holds no class the package defines
    // (hero-full, cards-media, board-grid, post-feed, tf-footer).
}
#[tokio::test] async fn the_storefront_proof_pages_show_todays_content() {
    // for (today, data) in [(/, /), (/blog, /journal), (/products, /catalogue)]: reduce <main> of
    // the overlay pack's render on the default theme and of the proof pack's render; equal after
    // STOREFRONT_KNOWN (a table: (page, what, reason)), e.g. the catalogue's breadcrumb and
    // category marker, the blog's ISO date against the Jalali date, the media cards' chips as
    // one line. A difference not in the table fails, printing both lists.
}
#[tokio::test] async fn every_fact_on_a_proof_page_comes_from_a_source() {
    // no product name, price, stock note, post title, date or excerpt string of the seed rows
    // appears anywhere in the proof pack's pages JSON; each appears in the rendered page.
}
```

- [x] **Step 2: Run and see them fail.** **Step 3: Write the pack.** Count each page's nodes after expansion at the bound limits (home: two product grids at 8, posts at 3) against 400 and the bound count against 8 (`MAX_BOUND`), and put the numbers in the commit message.
- [x] **Step 4: Run** `cargo test -p karb-server --test proof_site the_storefront every_fact && cargo test -p karb-server --test page_snapshots --test language_public`.
- [x] **Step 5: Commit.** `test(site): the storefront's home, blog list and product list as data, with no theme package (#670)`.

## Task 5: houshkar.ir at version 2

**Files:** Create `crates/server/tests/fixtures/proof/houshkar-v1/pack.json` (`cp sites/houshkar.ir/pack.json`, byte for byte, committed first); modify `sites/houshkar.ir/pack.json` (`"version": 2`, `"layout": true`, `"compositions": [lib_form_panel]`, pages `home`, `about`, `contact` arranged as E9, every block id, text and prop kept; `privacy`, `terms`, `refund`, the chrome, the plans and the site settings unchanged); `proof_site.rs` tests.

> **Changed at build time (founder's session, 2026-12-21):** `sites/houshkar.ir/pack.json` is the live site's data and is not edited. Version 2 lives in the test fixture `crates/server/tests/fixtures/proof/houshkar/pack.json`; the repository file itself is version 1, so no frozen copy is made. The form block renders its own title, so `lib_form_panel` has no props (the fallback the Interfaces name).

- [x] **Step 1: Freeze first.** Copy, `cmp`, commit: `test(site): freeze houshkar.ir's pack before it moves to version 2 (#670)`.
- [x] **Step 2: Write the tests:**

```rust
#[tokio::test] async fn houshkar_v2_keeps_every_text_link_and_form_of_today() {
    // for home, about, contact: reduce <main> of v1 and v2; equal after HOUSHKAR_KNOWN
    // (the FAQ moves before the form on the home; the twins' known differences); every form
    // block id of v1 is in v2 with the same target and fields.
}
#[tokio::test] async fn houshkar_v2_on_a_v1_site_changes_no_page() {
    // apply v1, record every site_page row and each page's HTML; apply v2: rows and HTML equal;
    // the only additions are the layout switch (where never saved) and the piece row.
}
#[tokio::test] async fn houshkar_v2_forms_post_from_the_panel() {
    // on a fresh v2 site: POST /f/<slug>/start with a valid body creates one lead; with an empty
    // body the page shows the form's errors inside the panel.
}
#[tokio::test] async fn houshkar_v2_ships_one_piece_and_pins_it() {
    // one composition row lib_form_panel@1; both panels carry version 1; a dry run lists
    // "+ piece lib_form_panel".
}
```

- [x] **Step 3: Write the pack** (or E9's fallback, from Task 0 Step 4.1). **Step 4: Run** `cargo test -p karb-server --test proof_site houshkar && cargo test -p karb-server --test demo_packs --test cli`.
- [x] **Step 5: Commit.** `content(site): houshkar.ir's pack at version 2, its own skeleton and its first piece, same content (#670)`.

## Task 6: The content tests read cleanly

- [x] **Step 1:** Run `cargo test -p karb-server --test proof_site` (all). For every row added to `STOREFRONT_KNOWN` or `HOUSHKAR_KNOWN` while building, check it loses no text, link or image; if one does, fix the data instead. **Step 2: Commit** only if the tables changed: `test(site): the proof's known differences, each with its reason (#670)`.

## Task 7: Stable renders

**Files:** `proof_site.rs: every_proof_page_renders_stable` (status and sha256 of `/`, `/journal`, `/catalogue` of the storefront proof and `/`, `/about`, `/contact` of houshkar v2 into `crates/server/tests/fixtures/golden/proof.txt`, new; the form pages without a submitted state).

- [x] **Step 1:** Write it; `UPDATE_GOLDEN=1 cargo test -p karb-server --test proof_site every_proof_page_renders_stable` once; then without it. **Step 2: Commit.** `test(site): the proof pages' renders, pinned (#670)`.

## Task 8: The proof on screen, in right-to-left

**Files:** Create `web/dashboard/e2e-site/serve-proof.mjs` (in the shape of `serve.mjs`: a fresh data dir, no `themes/active`, apply one of the two proof packs by name, an admin user, serve on a port from `brands.json`'s free range), `web/dashboard/e2e-site/proof.spec.ts`; modify `web/dashboard/scripts/e2e-site-docker.sh` (copy `crates/server/tests/fixtures/proof` and `sites/houshkar.ir` into the container).

- [x] **Step 1: Write the test.** For each of the six proof pages, light and dark × 360 and 1280: `dir` is `rtl`, no horizontal scroll, axe clean, no request to another host, inline script under 2,048 bytes; screenshots at light 360 and light 1280 (12 new baselines, `proof-<site>-<page>-<width>.png`, full page).
- [x] **Step 2: Write the baselines under the lock:** `until mkdir ~/.local/share/karbaft-ops/e2e.lock 2>/dev/null; do sleep 20; done; trap 'rmdir ~/.local/share/karbaft-ops/e2e.lock' EXIT; bash /Users/bm/svelte-rust-stack/.worktrees/ui-stage5e-proof/web/dashboard/scripts/e2e-site-docker.sh proof.spec.ts --update-snapshots; rmdir ~/.local/share/karbaft-ops/e2e.lock`. **Open all 12 and look**: write in the pull request what each shows and every visible fault; fix faults by steps only, never by structure or content.
- [x] **Step 3: Run every site spec without `--update-snapshots`** under the lock: only the 12 new baselines exist; `git status` shows no other PNG changed.
- [x] **Step 4: Commit.** `test(site): the proof pages in right-to-left at 360 and 1280, light and dark (#670)`.

## Task 9: The side-by-side page and the pixel numbers (local, not CI)

**Files:** Modify `tools/pixel-check/pixel-check.ts` (`--mode light|dark` sets `Emulation.setEmulatedMedia` with `prefers-color-scheme`; the output names carry the mode; `--labels today,data` names the two sides in `report.json`; the default behaviour without the new flags stays as it is); create `tools/pixel-check/side-by-side.ts` (reads `report.json`, writes `index.html`: one row per page, width and mode, today's and the data PNG side by side, the diff PNG on demand, the percentage, and the known-differences text of that page from a JSON the script is given; no external asset, no script beyond what the page needs to toggle the diff), `tools/pixel-check/proof.json` (eight pairs: storefront `/`→`/`, `/blog`→`/journal`, `/products`→`/catalogue`; houshkar `/`, `/about`, `/contact` against the v1 and v2 servers), `tools/pixel-check/proof.sh` (under the lock: build the package with `build.py` and the overlay fixture into `$TMPDIR/karb-proof/package`; start server A on a fresh data dir with `themes/active` from that build and the overlay pack applied, server B with no theme package and the storefront proof pack, servers C and D with houshkar v1 and v2; run `pixel-check.ts` for light and dark at 360 and 1280; run `side-by-side.ts`; stop the four servers by their process ids; print the path of `index.html`), `README.md` (one section).

- [x] **Step 1: Write and run** `proof.sh`. Expected: four servers start and stop; `index.html` and `report.json` under `$TMPDIR/karb-proof/`; the repository has no new file from the run (`git status`).
- [x] **Step 2: Look at every row** and write into the pull request a table: page, width, mode, percent different, and one line of what the eye sees (the hero's width and gradient, the header, the footer columns, the chips, the cards' links). The numbers are reported, not judged (L15).
- [x] **Step 3: Content line.** The tool also runs the reducer of `common/content.rs`'s rules, ported to TypeScript in `side-by-side.ts` only if it is under 60 lines; otherwise the row shows the Rust test's verdict by name. Say which.
- [x] **Step 4: Commit.** `feat(tools): pixel-check compares two builds in light and dark and writes a side-by-side page (#670)`.

## Task 10: Records and the draft pull request

- [x] **Step 1: The ADR** `docs/adr/0041-the-proof-site.md` (check the next free number here, on `origin/dev`, and on each `origin/feat/ui-*`): the decision (E1 to E14), what the proof showed (the numbers table), and the list "What data cannot do yet" (G1 to G17) with destinations, so the founder's next choices are one document. `docs/adr/README.md` row. `KERNEL.md`: the Binding row's consumers gain "the proof's repeats over `site.posts` and `shop.products`" (no kernel change).
- [x] **Step 2: The limit.** `find crates/core/src -name '*.rs' | xargs cat | wc -l` equals B (32,123); `git diff --name-only origin/feat/ui-pieces-packs -- crates/core/src crates/core/migrations crates/core/Cargo.toml` is empty: say so (no `core-change` label).
- [x] **Step 3: The Dockerfile rule.** `git diff origin/feat/ui-pieces-packs | grep -n 'include_str!\|include_bytes!'`: none expected.
- [x] **Step 4: The whole set once.** `cargo fmt --all --check`; `cargo clippy --all-targets --locked -- -D warnings`; `cargo clippy -p karb-server --all-targets --locked --no-default-features -- -D warnings`; `cargo test -p karb-core --locked && cargo test -p karb-module-blocks --locked && cargo test -p karb-module-shop --locked && cargo test -p karb-server --locked --no-fail-fast`; `pnpm -C web/dashboard check && pnpm -C web/dashboard test && pnpm -C web/dashboard lint:styles`; both Docker e2e suites under the lock, no `--update-snapshots`.
- [x] **Step 5: Push and open the draft.** `git push -u origin feat/ui-proof`; `gh pr create --draft --base feat/ui-pieces-packs --head feat/ui-proof --title "test(site): the proof site, the storefront and houshkar.ir from data alone (UI primitives stage 5e) (#670)" --body-file <file under .claude-drafts/>`. The body follows `.github/pull_request_template.md`: what and why (U11, the founder's "every site looks the same"), `Part of #670`, the box (customer space: two packs and their fixtures; engine: two source reads and one catalogue key; an operator tool), how it was checked (each run and its result; B and L; the named refreshes with their diffs; the 12 screenshots and what was seen; the pixel table; Task 0's facts), **the visitor-surface diff first**, the list G1 to G17, that it is not a kernel pull request, and that it stacks on #717 (stage 5d-2, the packs on pieces) and below. Report the number with a description in parentheses.

## What the founder looks at

1. The side-by-side page from Task 9 (`$TMPDIR/karb-proof/index.html` on the machine that ran it, or a private artifact if he asks): eight pages, today beside data, light and dark, 360 and 1280, with a number each.
2. The 12 baselines of `proof.spec.ts` in the pull request.
3. The list G1 to G17 with its destinations, and E2 (b) (`width: full`, about +6 kernel lines) if the hero's edge-to-edge look matters to him.
4. Before any of it reaches a live site: whether houshkar.ir should take its version 2 pack (an operator step he starts; the pack changes no page of a site that applied version 1, so a fresh houshkar site or a page-by-page move would be his choice).

## Back-out

Revert the pull request. No live site applied anything; `sites/houshkar.ir/pack.json` returns to version 1 with the revert; the source fields leave with it (no stored page reads them; a page an owner bound to them after the merge would show those nodes empty, which drops them).

## The line estimate

| Area | Lines (estimate) |
|---|---|
| Kernel (`crates/core/src`) | **0** (E2 (b) would be about +6, E4 (b) about +40) |
| Server (`posts_source.rs`) | about +35 |
| Shop module (`block.rs`, `catalogue.rs`, a Toman helper) | about +40 |
| Blocks crate (`layout.rs`) | +2 |
| Tests (`proof_sources.rs`, `proof_site.rs`, `layout_render.rs`) | about +450 |
| Fixtures and packs (JSON, SVG, overlay) | about +1,200 (data) |
| Dashboard e2e (`proof.spec.ts`, `serve-proof.mjs`, the docker script) | about +160 |
| Tool (`pixel-check.ts` flags, `side-by-side.ts`, `proof.sh`, config) | about +200 |

## What is not hidden

- The storefront's "today" is the generic package with a neutral overlay written for this part, not the first foreign client's page (E3); its home's section order is inferred from the package's CSS and templates.
- The storefront hero cannot run edge to edge without a kernel line (G1); its pixel number at 1280 will be large for that reason alone, plus the video and gradient (G2, G3) and the floating header (G4).
- The blog list and product list from data live at `/journal` and `/catalogue`; `/blog` and `/products` stay code (E7, G10), and the lists stop at 12 and 24 items (G11).
- Two public reads gain fields (E4): a visitor-surface change, small, derived from fields already public.
- houshkar's version 2 is a new arrangement of the same content; its pixel number against version 1 measures the redesign, not a fault.
- The storefront package has no dark look of its own (E14): its dark screenshots are light pages.
- The registries are process-wide; `lib_form_panel` is installed in the test processes that apply houshkar v2, so those tests use the name as the pack does and run one at a time where they boot a site holding pieces (as `compositions.rs` and `cli.rs` do since 5d).

## Where the index, the RFC and the code disagreed (the code wins)

1. **Index, 5e table: "92vh full-bleed hero: `height: screen` on a box (100svh) and `width: full`. Done in 5b."** `WidthStep` has one step, `narrow` (`crates/core/src/theme/scale.rs`), `width` is a section key only (`node.rs: SECTION_STYLE`), and `main` has the page's max width (`themes/default/base.html`). Not done; G1, E2 (b).
2. **Index, 5e: "The server runs with `Config` theme override `None`".** There is no such setting: `crates/server/src/app.rs` passes `data_dir/themes/active` to the renderer, which uses it when the directory exists. "No theme package" means a data directory without `themes/active` (Task 4's first test).
3. **Index, 5e: "the product list as a page whose grid is bound to `shop.products`" and "the blog list bound to `site.posts`"** do not say how a card links to its record or shows a price: a path replaces a whole value (`expand.rs: fill`), `photo` is a media id while `image`'s pattern needs `/` or `https://` (`crates/modules/blocks/src/props.rs: IMG`), `price_rial` is a number where `paragraph.text` needs a string, and `in_stock` is a boolean. Without E4 every link, image and price node would be dropped or invalid at render (`props_valid` skips the node).
4. **Index, 5e: `catalogue-page` as the product list's slug.** Any free slug works; this plan uses `catalogue` after Task 0 checks it. `products` cannot be a page slug (the shop's public prefix).
5. **The brief: "`Definition.slots` is `Vec<String>` today".** On this base it is `Vec<SlotDecl>` (`crates/core/src/definition.rs`, since 5c).
6. **The brief: "`KINDS` is ten".** It is twelve (`crates/core/src/site/change.rs`: add, remove, move, set, style, variant, bind, on, unwrap, wrap, pin, detach).
7. **The brief and the index: `action.rs` "`ROOTS` with `item` refused".** Since 5c `item` is a root (`expand.rs: fill` reads `Root::Item`; `source.rs: repeat_errors` accepts `{{item.<field>}}` for a declared field).
8. **The brief: "5d should add as little to `crates/core/src` as it can"** reads as a sentence for 5d; this plan applies it to 5e and adds none.
9. **Index, 5e: "`sites/houshkar.ir/pack.json` (version + 1 on pieces)"** and the 5d plan's "5e's houshkar pack is the first to ship library pieces": kept (E6, E9); the frozen version 1 copy is added so the content test has a reference.
10. **Index, 5e: `proof-compare.mjs` under `web/dashboard/e2e-site/`.** `tools/pixel-check/` already does the comparison by the same method the site theme package design used; this plan extends it (E12) instead of writing a second tool.
11. **Index: "houshkar.ir is already data with no theme package"**: confirmed by GET (default theme markup, `/static/vazirmatn.woff2`, `/admin/favicon.svg`, five sections matching the pack's home). The memory note of 2026-12-19 that houshkar.ir is "not a karbaft instance" is out of date; its own update the same night says the karbaft pack replaced the old app.
12. **RFC §6 stage 2: "within a measured visual distance of the package version"** suggests a threshold; L15 makes it a reported number. This plan follows L15.
13. **RFC §5.2: "14 of 19 block templates can become compositions".** The proof keeps `gallery`, `faq`, `text`, `form` as templates (L10) and still builds every target section.

## How this plan was checked

Read on `feat/ui-pieces-packs` (`/Users/bm/svelte-rust-stack/.worktrees/ui-stage5d-packs`, `724f8dce`), reading and `grep` only, nothing compiled: the stage 5 index and the 5d plan in full; the 5d-1 and 5d-2 pull request bodies; the RFC §5.2, §6, §7; the site theme package design (§1 to §8, §12); `STATE.md` "Decisions as they stand"; `themes/storefront/` (`README.md`, `theme.toml`, `blocks/hero.html`, `cards.html`, `posts.html`, `header.html`, `footer.html`, `blog.html`, `shop/catalogue.html`, `shop/products_block.html`, `site/data.html`, `tools/build.py`, `css/look.css` in full); `tools/pixel-check/` (`README.md`, `package.json`, the head of `pixel-check.ts`, `pixel.example.json`); `sites/houshkar.ir/pack.json` (keys, chrome, site, pages and blocks); houshkar.ir by GET (six pages: markup outline and text); `crates/modules/blocks/src/layout.rs` (the seven entries, `container`), `layout_props.rs` (all), `props.rs: IMG`; `themes/default/blocks/stack.html`, `grid.html`, `box.html`, `heading.html`, `button.html`, `paragraph.html`, `image.html`, `divider.html`, `text.html`; `themes/default/base.html` (`main`'s width, `[data-band]`, the mode script); `crates/core/src/site/node.rs` (`Style`, `SECTION_STYLE`, `BLOCK_STYLE`, `MAX_*`, `style_allowed`); `crates/core/src/theme/scale.rs` (every step enum, `Responsive`); `crates/core/src/site/layout.rs` (all: the backdrop rule); `source.rs` (`SourceDecl`, `MAX_ITEMS`, `MAX_BOUND`, `Bind`, `BindSpec`, `REPEATS`, `repeat_errors`); `expand.rs` (`fill`, `fill_item`, `unroll`); `page.rs: RESERVED`; `change.rs: KINDS`; `definition.rs: Definition.slots`; `crates/core/src/sdk.rs` (`jalali` re-export); `crates/server/src/public.rs` (`public_router`, `render_node`, `render_container`, `render_block`, `render_page_in` and its `unroll`); `style.rs` (all: `layout_steps`, `primitive`, `layout_rules`, `node_css`); `posts_source.rs` (all); `crates/modules/shop/src/block.rs` (`FIELDS`, `products_source`, `products_section`), `catalogue.rs` (the product read), `templates/catalogue.html`, `products_block.html`, `product.html` (photo addresses); `pack.rs` (`Pack` fields, the media rule, the `layout` seed, `check_compositions`); `plans.rs: toman, jalali_day`; `render.rs` (theme override); `app.rs` (`themes/active`); `crates/server/tests/` (`page_snapshots.rs` helpers, `common/content.rs` functions, `h0_safety.rs: public_sources_are_reviewed`, `fixtures/golden/bound_blocks.txt`); `web/dashboard/e2e-site/` (files, the head of `serve.mjs`); `web/dashboard/scripts/`; `crates/core/tests/architecture.rs` (32,128) and the measured kernel count (32,123); `docs/adr/` (0040 is the last).

Not determined: whether a `form` in a piece's slot posts (Task 0 Step 4.1; E9's fallback); how a seeded product photo is stored (Step 4.2); whether `catalogue` is free (Step 4.3); the footer variant names (Step 4.4); the Python and Chrome versions on the build machine (Step 4.5); the private overlay's real section list (not read on purpose, E3); every pixel number (Task 9); the next free ADR number when the part is committed.
