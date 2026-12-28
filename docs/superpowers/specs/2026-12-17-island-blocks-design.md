# Island blocks: interactive pieces inside the page budget

**Date:** 2026-12-17 · **Status:** draft for the founder (issue #445, NC-22); a kernel change, so it needs the `core-change` label to merge
**Builds on:** `2026-12-17-theme-engine-design.md` §5 (FD-51 tiers), `2026-12-17-native-coverage-design.md` §3.1 and §4.3, `2026-12-17-module-sections-design.md`, ADR 0026 (no script from a module), ADR 0027 (app mounts), `2026-12-08-ui-catalog-design.md` (entries declare facts).

## 1. Intent
An owner or a pack should be able to place an interactive piece (a before/after slider, a zoom view, a map, a calculator) on a page without breaking the page budget and without a foreign host. Each piece declares what it costs, loads only when needed, and shows a still when script is off or not yet loaded.

## 2. Today (checked on dev at 20b6703 unless marked)
- Script on public pages is two inline blocks in `themes/default/base.html` (a colour-mode read at line 15, a chrome script at line 252). No external `.js` file is served by any theme (`grep` over `themes/` and `crates/server/src/public.rs` found no `src=`). The analytics beacon is the only other script.
- The test `public_chrome_icon_switch_and_script_budget` (`crates/server/tests/public.rs:263`) sums inline script bytes minus the beacon and asserts under 2048 bytes. It measures bytes, not gzip, and knows no tier.
- `BlockDef` (`crates/core/src/site/blocks.rs:49`) has `type_, label, hint, icon, group, description, schema, variants, slot`. No size, trigger or still field. The #414 looks PR did not add size accounting (its theme code has no size field; unverified beyond a grep of `site/theme.rs`).
- ADR 0026 allows no script from a module. ADR 0027 serves a built app to signed-in members only, so it cannot carry a public page piece.
- No Content-Security-Policy header was found in `crates/server/src` (unverified: it may be set in a layer the grep missed).
- The theme spec (§5) already says: heavy parts load on tap or when visible with a still fallback and their own cap; each entry declares its size; CI fails above the cap; the 2 KiB test stays until accounting exists. This design fills in that sentence.
- Parked: `PARKING.md` line 27 names "interactive island blocks" for the engines site, to return when a karb site needs one. Sample customer 1 is that second consumer.
- Double-work check: no open PR or branch for islands; issue #445 is the only match; nothing in specs, plans or ADRs designs it.

## 3. What the sources really need (measured)
Gzipped sizes from `~/content/site/assets`: `map.js` 21,101 B (7,316 gz), `atlas.js` 10,485 B (3,784 gz), `common.js` 13,991 B (5,173 gz), `theme.js` 679 B (359 gz).
- Sample customer 1's "map" is **not a geographic map**. `map.js` is a data object (the founder's concept map, Persian and English text) with no tiles or provider URL; `atlas.js` builds one discipline's page from `atlas-data.js` (17.5 MB raw, 4.0 MB gzipped). So the need of sample customer 1 is a **structured explorer over data the server already holds** (NC-20b/c), not a script plus a data blob. Spec §4.3 calls it a "map" loosely.
- Sample customer 3: drag slider and lightbox (coverage §3.1: dropped, left to NC-11).
- A real geographic map has no consumer in the sources checked. Maps on clinic sites today are embeds (sample customer 3: "map embed dropped"). Unverified: whether any site wants a tile map.

## 4. Approaches
| | How | Trade-off |
|---|---|---|
| A | **CSS-first, then a vendored script per block.** NC-11 patterns (slider with `<input type=range>` and a CSS variable, zoom with `:target` or `<dialog>`) ship as ordinary blocks with 0 B script. Pieces that need script ship one small vendored file per block, loaded on trigger | Most pieces cost nothing; script stays small and reviewable; each script has to be written and kept |
| B | Web components, one custom element per island, all in a shared loader | Neat declaration (`<karb-map>`), upgrade on visible comes free; a shared loader costs bytes on every page and the benefit over A is small for 3 or 4 pieces |
| C | App mount in an iframe (ADR 0027) | Isolates big apps; but signed-in only, no public path, an extra document, hard to size-account, bad for SEO and keyboard flow |
| D | No script ever | Fails the calculator and any tile map |

**Recommendation: A**, with C kept for whole applications (CAD) and B rejected for now. Rule: a piece is CSS-only if it can be; script only when interaction needs state CSS cannot hold.

## 5. Design (A)
**Declaration.** `BlockDef` gains `island: Option<IslandDef>`; blocks without it are unchanged. `IslandDef { script: &'static str (asset name), script_gz: u32, tier_min: Tier, trigger: Tap | Visible | Idle, still: StillKind, extra_gz: u32 (data fetched later), own_cap_gz: u32 }`. A CSS-only block sets `island: None` and a `css_gz` figure. Module blocks (module-sections design) may declare an island only for assets the module ships inside its crate; ADR 0026's "no script from a module" is amended to "no script except a declared island of a module block, vendored and hashed like the core's". Needs ADR 0026 amended (founder).
**Vendoring.** Script is `include_bytes!`'d into the binary and served at `/_karb/i/<name>.<sha256-8>.js`, immutable cache, same origin. No CDN, no font or tile host in the script. CI fails if an island asset names an `http(s)://` host not in the approved provider list (§7).
**Load triggers.** `Tap`: the page shows the still and a button; the click loads the script then the data. `Visible`: `IntersectionObserver` with a 200 px margin. `Idle`: `requestIdleCallback`, only for Lively and Showcase. A 1.5 KB loader (inline, counted toward the page's own script) reads `data-island` attributes; it is the only always-on script an island adds. Phone: default trigger `Tap` for anything over 8 KB gz; desktop may use `Visible`. Reduced data (`Save-Data`) forces `Tap`.
**Still fallback.** Every island renders a server-side still inside the block (an image with alt text, or the two before/after images, or a plain table for a calculator's result list). With JavaScript off, or before load, the still plus a link to the plain version is the whole block; nothing is hidden behind script.
**Accessibility.** The control is a real element (`<button>`, `<input type=range>`) reachable by keyboard before script loads; the slider keeps arrow keys, Home and End; focus is never trapped; every island has a text label and a described result (`aria-live=polite` for calculators). `prefers-reduced-motion` disables auto-pan and animated transitions; the loader reads it and passes `data-reduced`. RTL: the slider's start edge follows `dir`; sliders do not flip the images' meaning (before stays the owner's "before").
**Size accounting (theme-engine step 4).** `core` computes, per rendered page, `inline script gz + loader + sum of island script_gz whose trigger is not Tap` (Tap islands are counted against their own cap, per the spec). The server exposes it as a response header `X-Karb-Script-Gz` in debug builds only (unverified choice) and in a test helper. The page's tier is the site theme's tier; a block whose `tier_min` is above the site's tier is not offered in the picker and is dropped at render.
**CI cap.** A new test renders each island at its largest fixture and asserts: script gz <= tier cap (Calm 10 KB, Lively 35 KB, Showcase 100 KB), each island <= `own_cap_gz`, declared `script_gz` equals the measured gzip of the asset (so a declaration cannot lie), and no pre-load script exceeds the cap with every block on one page. The 2 KiB inline test is kept as the Calm floor until the above lands, then folded in (matches the theme spec's wording).
**CSP.** Inline scripts become hashed (`script-src 'self' 'sha256-...'`), islands are same-origin files; no `unsafe-inline`, no foreign `connect-src` except the declared provider. First step: add the header in report-only mode (unverified that no existing page breaks).
**JS off, phone vs desktop.** Covered by the still; phones load on tap; desktop on visible. Data an island fetches (a list, a GeoJSON) comes from a server JSON route under the same page-visibility rules as `REVIEWED_PUBLIC_PAGES` (`h0_safety.rs`): a new public route must be added with a reason.

## 6. First consumers
| Piece | Needs | Script |
|---|---|---|
| Before/after slider (sample customer 3, sample customer 4) | NC-11 CSS pattern: two images, range input, `clip-path` by CSS variable. A few lines of inline CSS-var update is optional; works with none via `:has()`-free fallback (two images stacked) | 0 B, or about 0.4 KB gz |
| Zoom view (sample customer 3) | NC-11 `<dialog>` or `:target` | 0 B |
| Calculator (estimates like those of sample customer 5, later) | Island with schema-defined formula fields; result in `aria-live` | est. 2 to 4 KB gz (unverified) |
| Knowledge explorer (sample customer 1) | Not a map script: server-rendered faceted lists (NC-20c) plus at most a small client filter; the 4 MB atlas data is not shipped, it stays in the database | est. under 8 KB gz (unverified) |
| Tile map | Only if a site asks. Provider must be Iranian (Balad or Neshan; **neither's terms, API key rules, tile licence or Persian label quality was checked**). Still: a static image rendered at build time. Never Google, never OpenStreetMap's public tiles (foreign host, usage policy) | provider SDK size unknown; likely over the Lively cap if a full SDK |

## 7. Goals, non-goals, anti-goals
**Goals:** pieces declare cost; the CI cap is real; JS-off is whole; two pieces (slider, zoom) ship with zero script.
**Non-goals:** a general plugin script API; owner-written script; WASM; a new frontend framework; porting `map.js` and `atlas.js` as they are.
**Anti-goals:** a piece that loads a foreign host; a still that is a blank box; a cap that tests the declaration instead of the bytes; lifting the 2 KiB rule before the new test exists.

## 8. Constraints
FD-51 tiers (above); no foreign runtime dependency (project rule); ADR 0026 amended as in §5, otherwise unchanged; F20 budget (unverified what F20 states, taken from the brief); rule of two (KERNEL.md): the slider and zoom are NC-11 for two sites, the calculator waits for a second consumer; Iranian providers only for any map or API.

## 9. Acceptance
1. A block can declare an island; the boot check rejects a missing asset, a host in the script text, and a `script_gz` that differs from the measured value.
2. Test: Calm page with every offered block stays under 10 KB script gz; Lively under 35; a Tap island is excluded from the pre-load sum and held to its own cap.
3. Slider and zoom pages: no `<script src>` added; keyboard and no-JS checks pass in a browser test (arrow keys move the slider; stills visible).
4. Reduced-motion and `Save-Data` change the trigger or motion (test on the loader's data attributes).
5. CSP report-only header present; zero reports on the fixture site before enforcing.
6. `REVIEWED_PUBLIC_PAGES` lists any island data route.

## 10. Risks and reversal
Declared sizes can drift: the CI equality check is the guard. A loader bug breaks every island: the stills keep pages whole. CSP hashing can break the existing inline scripts if the theme overrides edit them: report-only first. Reversal: `island` is an optional field; removing it leaves blocks as plain server-rendered ones; the vendored files delete with the feature.

## 11. Open questions for the founder
1. Amend ADR 0026 so a module block may ship a declared island (approach A), or keep islands core-only until a second module needs one?
2. Is a tile map wanted at all now? If yes, which Iranian provider (Balad or Neshan), and who holds the API key under FD-34?
3. For sample customer 1, accept a server-rendered explorer (no map script, no 17 MB data file) as the native result?
4. Phone default: `Tap` for everything over 8 KB gz, or `Visible` everywhere?

## 12. Not verified
Balad or Neshan API terms, tile licence, SDK size; whether any live site wants a geographic map; the F20 budget text; whether CSP is already set elsewhere; calculator and explorer sizes (estimates); that #414 added no size field beyond what grep showed; the `X-Karb-Script-Gz` header choice.
