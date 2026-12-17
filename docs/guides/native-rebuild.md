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
7. **Preview** on arvan-box as `<name>.karbaft.ir`, noindex, with the override removed. The founder looks at the screenshots before anything else happens.
8. **Cut-over** is a separate step with the founder's go for that site (#429).

## Pilot: taban (2026-12-17)

The native pack of 2026-12-12 (6 pages, 4 posts, 6 galleries) renders inner pages at full coverage. The home page covers 72 % of the frozen home's lines (13 of 47 missing), all of them deliberate or cosmetic: the clinic video (no video block, founder decision), "online booking" wording (replaced by a booking request form), and a gallery that shows different cases on each load. Missing pieces for a closer match: a video block; a "random from gallery" option; a page-background colour (not planned, by design).
