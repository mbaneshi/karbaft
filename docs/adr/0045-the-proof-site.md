# 0045: The proof site: the storefront and houshkar.ir rebuilt from data alone, compared with today, and what data cannot do yet · two-way

**Status.** Accepted 2026-12-21 with the UI primitives program (#670; stage 5 index `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md`, part 5e, decisions U11, L15, L16; plan `docs/superpowers/plans/2026-12-21-ui-primitives-stage5e-proof.md`, decisions E1 to E14), built in part 5e. Not a kernel change: `crates/core/src`, `crates/core/migrations` and `crates/core/Cargo.toml` are untouched, so it needs no `core-change` label. The number is the next free one across `dev` and the stacked branches at the time of the pull request (0041 is part 5a's, renumbered on `feat/ui-catalogue-out`).

**Context.** The founder's acceptance test for the program (U11): take the one site that needed a developer theme package to look different (the storefront: home, blog list, product list) and one of his own sites (houshkar.ir: home, About, Contact), rebuild them from data alone on the new primitives (containers, leaves, twins, pieces, bindings, the site's scales) with no theme package, put them beside what they look like today, and write down honestly what data still cannot do.

**Decision.**

1. **Today's storefront is the generic package with a neutral overlay (E3).** `crates/server/tests/fixtures/storefront-overlay/` is a site overlay for `themes/storefront/` (a generic furniture workshop; no client text; nothing from any client's private overlay was read) whose pack uses every block and convention the package styles. Its `leakcheck.txt` holds four of the overlay's own words; a test runs `build.py`'s rule with them against the package and refuses any e-mail, host or phone number but the placeholders.
2. **The storefront from data** is `crates/server/tests/fixtures/proof/storefront/pack.json`: the overlay's facts (theme, chrome, categories, products, posts) with pages `home`, `journal` and `catalogue`, one section of data per section of today's home in the same order (E8). `/blog` and `/products` stay code routes (E7).
3. **houshkar.ir at version 2 is a test fixture** (`crates/server/tests/fixtures/proof/houshkar/pack.json`), made from `sites/houshkar.ir/pack.json`, which is the live site's data and is not edited (the founder's session changed E6). Same pages, block ids, props, chrome, plans and settings in a skeleton of its own (E9), and houshkar's first library piece, `lib_form_panel@1` (a muted box whose one slot accepts a form; the form draws its own title, so the piece has no props), placed on the home and on Contact.
4. **Facts through Binding (E4).** `site.posts` hands out `href`, `date` (as the posts block shows it: the Jalali day on a Persian page, the ISO day elsewhere) and `excerpt`; `shop.products` hands out `href`, `image`, `price` (Toman text) and `stock_note`, each made on the server from fields the source already exposes and absent when there is nothing to show, so an absent value leaves its node out. No path grows into an expression. Every product name, price, stock note, post title, day and excerpt on a proof page comes from a source; none is written in the pages (`every_fact_on_a_proof_page_comes_from_a_source`). The fields are reviewed in `h0_safety.rs: public_sources_are_reviewed`.
5. **A box places its content on the block axis (E5):** `box` takes `justify`. The step, the field and the CSS rule existed; only the box's catalogue entry (blocks crate) changed.
6. **Same content is proved by code (E10).** `crates/server/tests/proof_site.rs` reduces `<main>` of today's page and of the data page to text runs, links, images with alt and heading levels, and compares them after one table of known differences per site (`STOREFRONT_KNOWN`, `HOUSHKAR_KNOWN`), each row with its reason. The renders are pinned in `fixtures/golden/proof.txt`.
7. **The look is judged by the founder (L15, E12 to E14).** `web/dashboard/e2e-site/proof.spec.ts` shows the six pages at light and dark × 360 and 1280 (right to left, no sideways scroll, axe, offline, script budget; 12 baselines). `tools/pixel-check/proof.sh` builds the package, serves four local sites, shoots today and data side by side and writes `$TMPDIR/karb-proof/shots/index.html` with a number per page, mode and width. The number is a report, never a gate.

**What the proof showed (pixel-check, 360 and 1280 px, light and dark; percent of pixels differing by more than 24/255, plus rows one side lacks).**

| Page | 360 light | 1280 light | 360 dark | 1280 dark | Heights today/data, 360 · 1280 (px) |
|---|---|---|---|---|---|
| storefront home | 58.90% | 65.98% | 83.72% | 88.21% | 6922/6374 · 4003/3323 |
| storefront blog (/blog against /journal) | 53.64% | 35.86% | 81.68% | 84.08% | 1352/1087 · 1039/989 |
| storefront products (/products against /catalogue) | 58.44% | 58.90% | 99.57% | 99.84% | 2309/1329 · 1626/900 |
| houshkar home (v1 against v2) | 41.10% | 46.63% | 41.99% | 47.69% | 3207/3751 · 2079/2396 |
| houshkar about | 11.39% | 2.48% | 11.63% | 2.58% | 900/903 · 900/900 |
| houshkar contact | 8.75% | 2.85% | 8.54% | 2.83% | 1242/1294 · 900/900 |

How to read it: the storefront numbers measure a different design system on the same content (no video or gradient, no edge-to-edge hero, the default header and footer, no product photos on the data side, the package's English route strings), not a fault; its dark numbers are high because the package has no dark look of its own (E14: its dark shot is a light page). houshkar's home measures the redesign; About and Contact are the same text in a new frame.

**What data cannot do yet.**

| # | Cannot yet | Seen on | Goes to |
|---|---|---|---|
| ~~G1~~ | ~~An edge-to-edge section image (a backdrop wider than the page's measure)~~ | storefront home | **Done 2026-12-22** ([ADR 0670](0670-full-width-section.md)): `width: full` on a section, +5 kernel lines. The proof pack adopts the step in a later data change |
| G2 | Background video | storefront home | a `video` leaf (code, later) *(lifted, 28 December 2026, FD-80)* |
| G3 | Gradients (the hero's dark gradient; houshkar's candy gradient) | storefront home | rung 3 or the fenced hatch (RFC stage 0) *(lifted, 28 December 2026, FD-80)* |
| G4 | A header that floats over the hero and turns solid on scroll; a contact column and localized strings in the footer | every storefront page | the chrome as nodes (L16, later) |
| G5 | Free colour tokens (the package's six) | every storefront page | not planned as free values; more roles are a theme decision *(lifted, 28 December 2026, FD-80)* |
| G6 | Letter spacing and upper case (eyebrows, headings) | storefront home | a `tracking` step in the type scale |
| G7 | A list inside a repeated card (option chips) | storefront home | not planned until a second consumer (`repeat.nested` keeps the node count bounded) |
| G8 | A whole card as one link, hover lift | storefront home and lists | a box `href` (one more key) |
| G9 | Product specs and «also in this tier» lists | storefront home | product fields in the shop module |
| G9a | A pack cannot seed a product photo: a product's `photos[].image` takes a bare media id, and the pack's media rewrite gives `/media/<id>`, which the pattern refuses; the proof's products have no photos, the package draws its own from `static/` | storefront home and product list | the pack's seed rule for media in the shop module (or a bare-id form of the rewrite) |
| G10 | `/blog` and `/products` as data | blog and product lists | a server change with its own snapshot (E7 (b)) |
| G11 | All posts, paging, a category from the address, the current category marked, breadcrumbs | blog and product lists | record pages and keyed reads (L13) |
| G12 | The product page and the post page | linked from the lists | record pages (L13) |
| G13 | Spliced text in a link or a formatted number from a raw field | every repeat | not planned: sources hand out ready values (E4) |
| G14 | Icons in buttons, the list variant's numbers, quote marks | through the twins | as ADR 0040 lists |
| G15 | Module pages (`/plans`, the shop's pages) as nodes | houshkar `/plans` | module pages on nodes (later) |
| G16 | A web font other than the vendored pairs | every storefront page | a developer task per family |
| G17 | A publish-time check that a heading over a photo stays readable | storefront home | the publish-time check (later) |

**Found while building, outside the proof's own scope (for the founder).**
- The default header's call-to-action button takes the menu's text colour (`.site-nav a` is more specific than `.btn` in `themes/default/base.html`), so its text can miss contrast on the accent fill (axe at 360 px on both proof sites, today's side included). The fix changes every existing page's bytes, so it is its own change; the proof spec names the exception.
- houshkar.ir's About and Contact have no h1 (their text opens with `##`), today and in version 2.
- The compact form overflows its own frame by a few pixels when its column is narrower than about 600 px (houshkar's home and Contact at 1280 in the form's wider column). A form template change.

**Consequences.**
- No page stored before this part changes: every golden, snapshot and screenshot of the earlier stages passes unchanged; the named refreshes are `layout_catalogue.json`, the page half of `schemas.json` and the reviewed source list.
- Two public reads carry seven more fields, derived from fields already public.
- Back-out: revert the pull request. No live site applied anything; a page an owner bound to the new fields after the merge would show those nodes empty, which leaves them out.
