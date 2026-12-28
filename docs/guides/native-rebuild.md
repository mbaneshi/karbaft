# Native rebuild of an existing site

How an existing website (one of ours, or a customer's) becomes a native KarBaft site: content in pages and blocks the owner edits in the dashboard, not a captured copy. Issue #422; the port epic is #421.

## What "native" means

- **Same content, same structure, same addresses, same brand colours**, shown in KarBaft's own look.
- **Not identical pixels.** The theme engine changes shape, depth, border and pattern, never a colour, and offers no page-background colour. A site that wants its original look pixel for pixel stays a frozen copy.
- **No `themes/active/page.html` that embeds an original page as raw HTML.** That file is what makes a preview a frozen copy: the pack's blocks sit underneath and are never shown, so editing in the dashboard changes nothing visible. A native site has no such override.

## The path

1. **Capture** the original read-only (1 request a second): pages, posts, images, the address list. Keep the raw files next to the pack.
2. **Map** each section to a default-theme block (`themes/default/blocks`: hero, text, actions, cards, services, gallery, image_text, team, testimonials, faq, posts, contact, hours, booking, form, before_after, footer). Where none fits, write the missing block down.
3. **Write the pack** (`pack.json` and `media/`): `theme` (primary, accent, type pair, roundness), `site`, `chrome`, `pages`, `posts`, `seed`. Keep the old paths so links and rankings survive; list the ones that move and redirect them.
4. **Apply to a scratch site** and serve it:
   ```sh
   karb migrate --config site.toml
   karb pack apply --config site.toml --pack <dir>
   karb serve --config site.toml
   ```
5. **Compare** with the original or the current preview:
   ```sh
   NODE_PATH=web/dashboard/node_modules node scripts/site-parity.cjs \
     <reference-url> http://127.0.0.1:<port> <out-dir> / /about /contact
   ```
   It reports content coverage (the share of the reference's text lines found in the candidate, and which are missing), broken images, status and console errors, and saves screenshots of both sides at 1000 px and 390 px. Pass: coverage of at least 95 %. Height and text length are information; `STRICT=1` turns them into failures when comparing a build with its own frozen copy.
6. **Explain every missing line.** Each is one of: a deliberate decision (written in the pack's report), a missing block (filed or built), or a bug.
7. **Preview** on the host as `<name>.karbaft.ir`, noindex, with the override removed. The founder looks at the screenshots before anything else happens.
8. **Cut-over** is a separate step with the founder's go for that site (#429).

## Pilot: sample customer 4 (2026-12-17)

The native pack of 2026-12-12 (6 pages, 4 posts, 6 galleries) renders inner pages at full coverage. The home page covers 72 % of the frozen home's lines (13 of 47 missing), all of them deliberate or cosmetic: the clinic video (no video block, founder decision), "online booking" wording (replaced by a booking request form), and a gallery that shows different cases on each load. Missing pieces for a closer match: a video block; a "random from gallery" option; a page-background colour (not planned, by design).

## A static course or knowledge site: the importer

`scripts/course_site_to_pack.py` reads such a site over public HTTP (its sitemap, then one page at a time) and writes a pack folder (`pack.json` and `report.txt`). It writes to no server, and running it twice gives the same pack.

```sh
python3 scripts/course_site_to_pack.py --base https://<site> --cache <folder> --out <pack-dir>
python3 -m unittest discover -s scripts -p 'test_course_site_to_pack.py'
```

- **What it brings:** every course chapter and reading page, and every plain page (`/<name>.html`: home, about, concept, place and hub pages) as one page each; the page's headline when the site keeps it in the header; formulas as MathML; the site's name, menu and footer note; an alias for every old address, so `/about.html` and `/library/c/<course>/004.html` keep answering 200; the original title, description, canonical and JSON-LD of each address.
- **What it leaves out, and counts in the report:** pages that are built by their own scripts (the atlas). A link to a page that was left out keeps pointing at the original site, so nothing answers 404 while the rest is moved.
- **English copies (`--english`):** pages under `/en/...` are not imported as pages, because a translation lives beside its page (ADR 0028). With `--english` the importer writes `translations.json` (each plain page, the site name, the menu and the footer note), switches English on in the pack and redirects every old `/en/<name>.html` address. Load it after the pack with `karb translations import`. Search titles and descriptions are not translated.
- **Checked for sample-customer-1.example on 2026-12-24, on a laptop:** 62 English pages; the 61 besides the home page were compared and each answers with at least 99 % of the original's words.
- **What it cannot do:** the look. The result is the same words in KarBaft's own theme, as running text. Card grids, a dark theme, filters and search on a hub page are theme and block work, not import work.
- **Before a preview:** write a `privacy` page (the footer always links to it; the imported site has none), and set `base_url` to the site's own address when comparing canonicals, because a full-address canonical is kept only on the site's own host.

## Pilot: sample customer 1 (2026-12-22)

Run on a scratch site on a laptop; nothing was applied to any server. Of the 479 addresses in the sitemap, 333 were imported (271 library pages and 62 plain pages), 104 are English copies and 42 are atlas pages.

| Check | Result |
|---|---|
| Imported addresses that answer 200 at their old address | 333 of 333 (and all 338 alias rows) |
| Title, description, canonical and JSON-LD equal to the original | 333 of 333 |
| Share of the original page's words found on the new page | 0.99 on average, 0.92 at the lowest |
| Pages that render empty | 0 |
| Broken links between imported pages | 0 (the footer's `/privacy` is the one missing page) |
| Links that still leave for the original site | 84: 45 to the atlas, 39 that are already broken on the original |

The lowest word shares are short chapter title pages, where the original's own contents box (replaced by `[TOC]`) weighs most. `scripts/site-parity.cjs` passes on the home page, about, a concept, a place, the library index and a long chapter; on `disciplines.html` it reports 86 % because of three lines of page chrome (the skip link and a footer text that differs per page on the original).

Still to build for this site: the atlas (island blocks, #445), a look that matches the original (dark theme, card grids), the English text through the language layer (#574), series navigation (#441).
