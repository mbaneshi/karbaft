# Techniques for a rich, animated, colourful site builder (Rust + MiniJinja + SQLite + Svelte 5 islands), as of 2026-12-17

Method notes for the writer:
- Browser support versions come from the `web-features` dataset (the data behind Baseline), downloaded 2026-12-17.
- "bp" means a Bundlephobia figure: the whole package entry, minified + gzipped, not tree-shaken. Real island cost is often lower, and peer dependencies are not included.
- KB below means kilobytes of gzipped transfer unless stated.
- Local context: the UI catalog spec (`docs/superpowers/specs/2026-12-08-ui-catalog-design.md`, FD-27) requires: public blocks complete without JS; at most 2 KiB gzipped auto-loaded decorative JS; heavy features only on visitor request; reduced-motion and touch variants; only MIT/Apache-2.0/BSD/ISC code; theme derivation once in Rust; conformance across 3 brands x light/dark x 360/1280 px x motion none/full. The founder accepts raising the 2 KiB limit.

## 1. Which CSS platform features are now usable, including on older Android in Iran?

### Takeaway
Most of the "rich site" toolkit (container queries, `:has`, cascade layers, OKLCH, `color-mix`, `@property`, view transitions, popover, `@starting-style`, scroll-driven animations) is usable today with progressive enhancement. The floor that matters in Iran is Chrome 138 (frozen on Android 8-9, about 3.7% of Android phones), with under 1% on Android 7 or older.

### Cited Findings
Iran device and browser mix:
- Iran mobile Android versions, Nov 2026: Android 16 19.21%, 13 17.36%, 14 15.49%, 15 13.47%, 12 11.48%, 11 10.65%, 10 4.09%, 17 3.70%, 9 2.01%, 8.1 0.98%, 8.0 0.66%, 6 0.33%, 7.0 0.22%, 7.1 0.14%, 5.1 0.12% (so Android 9 or older is about 4.5%) — [StatCounter Android versions, Iran](https://gs.statcounter.com/android-version-market-share/mobile/iran)
- Iran mobile browsers, Nov 2026: Chrome 87.06%, Samsung Internet 5.93%, Safari 4.17%, Opera 1.44%, Firefox 1.12%, UC 0.17%. Safari was 9.18% in Sep and 7.53% in Oct, so it swings between months. Samsung Internet 30 is 2.5% and 31 is 1.2%, with a long tail of old versions — [StatCounter browsers, Iran](https://gs.statcounter.com/browser-market-share/mobile/iran)
- Android is about 90.7% of Iran mobile OS share (Oct 2026), iOS about 9.3% — [StatCounter OS, Iran](https://gs.statcounter.com/os-market-share/mobile/iran)
- Chrome 138 is the last Chrome for Android 8 and 9; Chrome 139+ requires Android 10 — [Chromium PSA](https://groups.google.com/a/chromium.org/g/chromium-dev/c/vEZz0721rUY), [9to5Google](https://9to5google.com/2025/06/26/google-chrome-android-versions-no-longer-supported-2025/)
- Chrome 119 is the last Chrome for Android 7 — [Chromium PSA](https://groups.google.com/a/chromium.org/g/chromium-dev/c/B9AYI3WAvRo), [gHacks](https://ghacks.net/2023/11/04/google-chrome-120-wont-run-on-android-7-nougat-devices/)
- Samsung Internet engine mapping: SI 22 = Chromium 111, 23 = 115, 24 = 117, 25 = 121, 26 = 122, 27 = 125, 28 = 130, 29 = 136, 30 = 143, 31 = 148 — [MDN browser-compat-data](https://raw.githubusercontent.com/mdn/browser-compat-data/main/browsers/samsunginternet_android.json)

Feature support. Format: Chrome Android / Firefox / iOS Safari minimum version; Baseline status. All from [web-features data](https://unpkg.com/web-features/data.json):

| Feature | Chrome / Firefox / iOS | Baseline | Chrome 138 (Android 8-9) |
|---|---|---|---|
| Container size queries | 105 / 110 / 16 | widely (2023-02) | yes |
| Container style queries | 111 / 151 / 18 | newly (2026-05) | yes |
| Scroll-state container queries | 144 / none / none | no | no |
| `:has()` | 105 / 121 / 15.4 | widely | yes |
| Cascade layers | 99 / 97 / 15.4 | widely | yes |
| Nesting (full) | 120 / 117 / 17.2 | widely | yes |
| `@scope` | 143 / 146 / 26.4 | newly (2026-03) | no |
| Subgrid | 117 / 71 / 16 | widely | yes |
| OKLab/OKLCH, `color-mix()` | 111 / 113 / 15.4-16.2 | widely (low date 2023-05) | yes |
| Relative colour syntax | 125 / 128 / 18 | newly (2024-09) | yes |
| `light-dark()` | 123 / 120 / 17.5 | widely/high | yes (not Android 7) |
| `contrast-color()` | 147 / 146 / 26 | newly (2026-04) | no |
| `@property` | 85 / 128 / 16.4 | newly (2024-07) | yes |
| `@starting-style`, `transition-behavior` | 117 / 129 / 17.5 | newly (2024-08) | yes |
| `linear()` easing (springs in CSS) | 113 / 112 / 17.2 | widely | yes |
| Popover | 116 / 125 / 18.3 | newly (2025-01) | yes |
| Invoker commands | 135 / 144 / 26.2 | newly (2025-12) | yes |
| Same-document view transitions | 111 / 144 / 18 | newly (2025-10) | yes |
| Cross-document view transitions | 126 / 162 / 18.2 | newly (2026-12-08) | yes |
| Scroll-driven animations | 115 / 159 / 26 | newly (2026-10-27) | yes |
| Anchor positioning | 157 / 162 / 27 (full feature as tracked) | newly (2026-12-08) | partial, see Gaps |
| `content-visibility` | 108 / 130 / 26 | newly (2025-09) | yes |
| `sibling-index()/count()` (stagger) | 138 / 154 / 26.2 | newly (2026-08) | yes (not SI 29 or older) |
| `interpolate-size` / `calc-size()` | 129 / none / none | no | enhancement only |
| `::scroll-marker`, `::scroll-button` (CSS carousels) | 135 / none / none | no | enhancement only |
| `if()` | 137 / none / none | no | enhancement only |
| `corner-shape` | 139 / none / none | no | no |
| Customisable `<select>` | 135 / none / 27 | no | enhancement only |
| CSS masonry / grid-lanes | only Safari 27.2 (grid-lanes) | no | no |
| AVIF | 85 / 113 / 16.1 | widely | yes |
| WebGL2 | 58 / 51 / 15 | widely | yes |
| WebGPU | 121 / none / 26 | no | device dependent |
| Speculation rules | 109 / none / none | no | yes |

- Interop 2026 focus areas include anchor positioning, scroll-driven animations and cross-document view transitions — [WebKit](https://webkit.org/blog/17818/announcing-interop-2026/), [Mozilla Hacks](https://hacks.mozilla.org/2026/02/launching-interop-2026/)

### Inferences
- A good support line: target Chrome/WebView 111+ for the designed look and treat everything newer as an enhancement behind `@supports`. Samsung Internet 22+ and Chrome 138 both meet it.
- Because block content is complete HTML from MiniJinja, a missing animation feature degrades to a static page. Prefer CSS scroll-driven animations (`animation-timeline: view()`) with no JS fallback: unsupported browsers just see the final state. This adds motion with 0 KB of JS and fits the current FD-27 budget.
- Ship computed colour values from the Rust derivation and avoid relative colour syntax, `light-dark()` and `contrast-color()` in critical styles. That keeps Android 7 (Chrome 119) readable.
- Cross-document view transitions suit a server-rendered multi-page site: page-to-page morphs with a few lines of CSS (`@view-transition { navigation: auto; }`) and no SPA router.
- Heavy effects (backdrop blur, large WebGL, many simultaneous scroll animations) are a CPU/GPU risk on low-end phones even where the syntax is supported.

### Gaps
- StatCounter does not give Chrome *version* shares for Iran (Chrome is one bucket), and in-app WebViews (for example Bale) are not separable. First-party logs from Karbaft sites would answer this.
- web-features lists Chrome 157 for anchor positioning. Core anchor positioning is widely reported as shipping since Chrome 125 ([ecorpit guide](https://ecorpit.com/interop-2026-web-platform-developer-guide/), secondary source). I did not verify which sub-features moved the number to 157. Treat anchor positioning on Chrome 125-156 as "core only, unverified".
- UC Browser and old Opera feature support was not checked (both are under 2%).

## 2. Which motion, carousel, 3D, video, chart and map libraries are usable?

### Takeaway
A fully permissive, self-hostable set exists: Motion (mini) or CSS for animation, Embla for carousels, media-chrome or native `<video>`, Chart.js or LayerChart/uPlot, Leaflet or MapLibre, and three/OGL/model-viewer for on-demand 3D. Avoid GSAP and ApexCharts in a builder because their licences restrict exactly this kind of product.

### Cited Findings
Licence and version from the npm registry; size from Bundlephobia (bp), checked 2026-12-17.

| Library | Version | Licence | gzip (bp) | RTL note |
|---|---|---|---|---|
| [motion](https://bundlephobia.com/package/motion) | 15.0.3 | MIT | 71.8 full | direction is author-controlled |
| [gsap](https://bundlephobia.com/package/gsap) | 3.15.1 | proprietary "no charge" | 27.4 | see below |
| [animejs](https://bundlephobia.com/package/animejs) | 5.1.0 | MIT | 45.6 full | - |
| [lenis](https://bundlephobia.com/package/lenis) (smooth scroll) | 1.3.31 | MIT | 6.3 | - |
| [@formkit/auto-animate](https://bundlephobia.com/package/@formkit/auto-animate) | 0.11.0 | MIT | 4.1 | - |
| [canvas-confetti](https://bundlephobia.com/package/canvas-confetti) | 1.9.4 | ISC | 4.3 | - |
| [lottie-web](https://bundlephobia.com/package/lottie-web) | 5.13.0 | MIT | 76.8 | - |
| [@lottiefiles/dotlottie-web](https://bundlephobia.com/package/@lottiefiles/dotlottie-web) | 0.84.0 | MIT | 32.4 JS (WASM extra, not measured) | - |
| [@rive-app/canvas-lite](https://bundlephobia.com/package/@rive-app/canvas-lite) | 2.60.0 | MIT | 62.3 JS (WASM extra, not measured) | - |
| [embla-carousel](https://bundlephobia.com/package/embla-carousel) | 8.6.0 | MIT | 6.9 | `direction: 'rtl'` |
| [keen-slider](https://bundlephobia.com/package/keen-slider) | 6.8.6 | MIT | 5.9 | `rtl: true` |
| [@splidejs/splide](https://bundlephobia.com/package/@splidejs/splide) | 4.1.4 | MIT | 15.8 | `direction: 'rtl'` |
| [swiper](https://bundlephobia.com/package/swiper) | 14.5.0 | MIT | 20.6 | built-in RTL |
| [photoswipe](https://bundlephobia.com/package/photoswipe) | 5.4.4 | MIT | 16.9 | no RTL code found |
| [three](https://bundlephobia.com/package/three) | 0.187.0 | MIT | 185.7 | - |
| [ogl](https://bundlephobia.com/package/ogl) | 1.0.11 | Unlicense | 34.2 | - |
| [@threlte/core](https://registry.npmjs.org/@threlte/core/latest) (Svelte + three) | 8.7.0 | MIT | not measured | - |
| [@google/model-viewer](https://bundlephobia.com/package/@google/model-viewer) | 4.4.0 | Apache-2.0 | 73.4 (three probably extra, unverified) | - |
| [plyr](https://bundlephobia.com/package/plyr) | 3.8.5 | MIT | 33.2 | no RTL code found |
| [media-chrome](https://bundlephobia.com/package/media-chrome) | 4.19.5 | MIT | 42.2 | no RTL code found |
| [vidstack](https://bundlephobia.com/package/vidstack) | 1.15.7 | MIT | 58.2 | not checked |
| [hls.js](https://bundlephobia.com/package/hls.js) | 1.7.5 | Apache-2.0 | 178.7 | - |
| [chart.js](https://bundlephobia.com/package/chart.js) | 4.6.3 | MIT | 73.6 full | `rtl` option for legend/tooltip |
| [uplot](https://bundlephobia.com/package/uplot) | 1.6.32 | MIT | 21.9 | no RTL code found |
| [echarts](https://bundlephobia.com/package/echarts) | 6.1.0 | Apache-2.0 | 368 full | no native RTL |
| [layerchart](https://registry.npmjs.org/layerchart/latest) (Svelte) | 2.17.0 | MIT | not measured | little RTL code; test |
| [apexcharts](https://bundlephobia.com/package/apexcharts) | 8.10.1 | custom | 286 | - |
| [leaflet](https://bundlephobia.com/package/leaflet) | 1.9.4 | BSD-2 | 42.7 | no RTL code (tiles carry labels) |
| [maplibre-gl](https://bundlephobia.com/package/maplibre-gl) | 6.22.0 | BSD-3 | 306.6 | Arabic/Hebrew labels built in since 6.9.0 |
| [ol](https://bundlephobia.com/package/ol) | 10.11.0 | BSD-2 | 85.9 | - |
| [pmtiles](https://bundlephobia.com/package/pmtiles) | 4.5.0 | BSD-3 | 7.7 | - |

RTL columns for carousels, charts and video players come from a text search of each published npm package on 2026-12-17 (a signal, not a behaviour test).

- Tree-shaken Motion imports, measured locally (bun build --minify, gzip -9, motion 15.0.3): `animate` from `motion/mini` 3.6 KB; `scroll` 4.3 KB; `inView` 0.5 KB; hybrid `animate` from `motion` 32.8 KB — [package](https://www.npmjs.com/package/motion)
- GSAP's standard licence prohibits use "in tools that allow users to build visual animations without code" where that competes with Webflow's animation features; use on ordinary websites is permitted, and the FAQ invites builders who are unsure to contact GSAP — [GSAP standard licence](https://gsap.com/community/standard-license/)
- ApexCharts: free tier only for organisations under US$2M; shipping it inside a hosted product where users build or configure charts needs an OEM/redistribution licence (listed at US$14,999 per application per year) — [ApexCharts licence](https://apexcharts.com/license/), [OEM page](https://apexcharts.com/license/oem/)
- MapLibre GL JS 6.9.0 draws Arabic and Hebrew labels correctly without the RTL text plugin and deprecates `setRTLTextPlugin` — [MapLibre changelog](https://github.com/maplibre/maplibre-gl-js/blob/HEAD/CHANGELOG.md)
- Apache ECharts lacks native RTL rendering (tracked as apache/echarts issue #16419) — [Wikimedia Phabricator report](https://phabricator.wikimedia.org/T375575) (secondary; current status not re-checked)
- Protomaps basemap code is BSD-3-Clause and its style design CC0; PMTiles allows self-hosted single-file vector maps — [Protomaps licence](https://github.com/protomaps/basemaps/blob/HEAD/LICENSE.md)

### Inferences
- Default motion stack: CSS first (scroll-driven, view transitions, `linear()` springs), then a tiny catalog-owned island using `inView` + `motion/mini` (about 4 KB). Lenis-style scroll hijacking is optional and should be off on touch.
- Carousel: CSS scroll-snap baseline for no-JS, Embla (about 7 KB) as the enhancement. It matches the FD-27 rule that blocks work without JS.
- Video: native `<video controls>` with a poster by default; add a custom player or hls.js only when a site actually streams HLS, loaded on click.
- Charts on public pages: render SVG server-side in Rust/MiniJinja where possible (0 KB, full RTL control). Use Chart.js or LayerChart in dashboard islands. Set axis direction and Persian digits/Jalali labels yourself.
- Maps: a static map image or link to Neshan/Balad by default; interactive Leaflet or MapLibre only on tap.
- 3D: static poster first, model-viewer or OGL/Threlte on request.
- MIT, BSD, ISC and Apache-2.0 are generally compatible with an AGPL-3.0 product (general knowledge, not re-verified here); keep licence notices with vendored assets.

### Gaps
- No real-device runtime cost (INP, memory) measured for any library.
- RTL behaviour not tested in a browser; package text search only.
- WASM payloads of dotLottie and Rive not measured. Self-hosting them requires configuring the WASM path, since both can default to a public CDN (from training knowledge, unverified).
- Sizes of bits-ui, threlte and layerchart islands not measured.
- MapLibre 6 worker/CSP behaviour with strict CSP was reported problematic in one [project PR](https://github.com/koala73/worldmonitor/pull/8224); not verified.

## 3. Theme engine for many styles from one system; variable and Persian fonts

### Takeaway
Keep one semantic token set derived in Rust (already decided) and express "styles" as token presets plus block variants and motion presets, optionally using the DTCG 2025.10 format. Vazirmatn and Estedad are OFL variable Persian fonts safe to vendor and redistribute; IRANSans and similar FontIran fonts need a purchased licence.

### Cited Findings
- The Design Tokens Community Group released its first stable specification, 2025.10, on 2025-10-28, covering theming and modern colour spaces; it is a Community Group report, not a W3C Standard — [W3C announcement](https://www.w3.org/community/design-tokens/2025/10/28/design-tokens-specification-reaches-first-stable-version/)
- It has separate Format and Resolver modules; the Resolver module is the theming-related one — [Format](https://www.w3.org/community/reports/design-tokens/CG-FINAL-format-20251028/), [Resolver](https://www.w3.org/community/reports/design-tokens/CG-FINAL-resolver-20251028/)
- Vazirmatn: SIL OFL 1.1 — [OFL.txt](https://github.com/rastikerdar/vazirmatn/blob/HEAD/OFL.txt)
- Estedad: SIL OFL 1.1, 9 weights plus a variable `wght` axis — [repo](https://github.com/aminabedi68/Estedad)
- Sahel, Parastoo: SIL OFL 1.1 — [Sahel](https://github.com/rastikerdar/sahel-font), [Parastoo](https://github.com/rastikerdar/parastoo-font)
- Shabnam (includes Roboto glyphs, Apache-2.0), Samim (Open Sans, Apache-2.0), Gandom (Noto Serif, Apache-2.0): OFL 1.1 plus those parts — [Shabnam](https://github.com/rastikerdar/shabnam-font), [Samim](https://github.com/rastikerdar/samim-font), [Gandom](https://github.com/rastikerdar/gandom-font)
- Tanha and Nahid: not OFL; Bitstream Vera/DejaVu-derived permissive terms plus public-domain changes — [Tanha](https://github.com/rastikerdar/tanha-font), [Nahid](https://github.com/rastikerdar/nahid-font)
- OFL allows redistribution and bundling with software, including sold software, but not selling the font by itself; Reserved Font Names restrict renaming of modified versions — [OFL text as shipped with Vazirmatn](https://github.com/rastikerdar/vazirmatn/blob/HEAD/OFL.txt)
- IRANSans requires rights obtained from FontIran (stated by a third-party repo) — [akiarostami/iransans](https://github.com/akiarostami/iransans)
- File sizes: Vazirmatn variable full woff2 111 KB, non-Latin variable about 48 KB ([vazirmatn npm 33.0.3](https://www.npmjs.com/package/vazirmatn)); Fontsource Arabic-subset variable 46 KB, Latin 35 KB ([@fontsource-variable/vazirmatn](https://www.npmjs.com/package/@fontsource-variable/vazirmatn)); Noto Sans Arabic variable weight subset 166 KB ([Fontsource](https://www.npmjs.com/package/@fontsource-variable/noto-sans-arabic))
- Variable fonts via `font-variation-settings` are supported since Chrome 62 — [web-features](https://unpkg.com/web-features/data.json)

### Inferences
Suggested layering for "many styles from one system":
1. Primitive tokens: OKLCH ramps generated in Rust from brand colours, emitted as static values with contrast checked by the existing cargo gate.
2. Semantic tokens: the fixed contract every block reads (surface, text, accent, band schemes, gradient stops, radius, border, depth, spacing, type scale, motion duration/easing).
3. Style preset ("glass", "editorial", "playful", "brutalist", "luxury"): a named bundle of values for border, depth, radius, type pair, gradient/pattern decoration and motion preset. The spec already reserves border, depth and icon style as dimensions 6-8.
4. Block variants: layout only.
5. `@layer reset, tokens, blocks, style, overrides` plus `data-style` / `data-motion` attributes; use `@property` to animate gradient colours and angles.

This keeps one conformance matrix. Each new preset multiplies the screenshot matrix, so test presets against a representative page set rather than every block x every preset.
- Font pairs to offer from free families: Vazirmatn (neutral UI/body), Estedad (geometric headings), Sahel/Samim (friendlier), Parastoo/Gandom (serif-like editorial). Ship subsetted variable woff2 and preload one.

### Gaps
- Official FontIran webfont terms (per-domain, site-builder/SaaS use) for IRANSansX, YekanBakh etc. were not found. Assume they cannot be bundled without a written agreement (unverified).
- Display/decorative Persian-capable OFL families (for example Lalezar, Markazi Text, Mirza, Amiri) were not checked here for Persian glyph coverage or licence.
- Style Dictionary and other tools' support for DTCG 2025.10 resolver not checked.

## 4. Which ReUI-like / shadcn-svelte / Bits UI sources are legally reusable inside a builder?

### Takeaway
MIT sources (Bits UI, shadcn-svelte, shadcn-svelte-extras, ReUI, Magic UI, Inspira UI, Skeleton, Flowbite Svelte, daisyUI) can be vendored into a builder with the copyright notice kept. Svelte Bits / React Bits (Commons Clause) and Aceternity should be treated as visual reference only.

### Cited Findings
| Source | Framework | Licence | Builder use |
|---|---|---|---|
| [Bits UI](https://github.com/huntabyte/bits-ui/blob/HEAD/LICENSE) | Svelte | MIT | yes |
| [shadcn-svelte](https://github.com/huntabyte/shadcn-svelte/blob/HEAD/LICENSE.md) | Svelte | MIT | yes |
| [shadcn-svelte-extras](https://github.com/ieedan/shadcn-svelte-extras/blob/HEAD/LICENSE) | Svelte | MIT | yes |
| [SikandarJODD/animations](https://github.com/SikandarJODD/animations/blob/HEAD/LICENSE) | Svelte | MIT | yes |
| [Skeleton](https://github.com/skeletonlabs/skeleton) | Svelte | MIT | yes |
| [Flowbite Svelte](https://github.com/themesberg/flowbite-svelte/blob/HEAD/LICENSE) | Svelte | MIT | yes |
| [daisyUI](https://github.com/saadeghi/daisyui/blob/HEAD/LICENSE) | CSS | MIT | yes |
| [ReUI](https://github.com/keenthemes/reui/blob/HEAD/LICENSE.md) (public repo) | React | MIT | yes, port needed |
| [Magic UI](https://github.com/magicuidesign/magicui/blob/HEAD/LICENSE.md) (public repo) | React | MIT | yes, port needed |
| [Inspira UI](https://github.com/unovue/inspira-ui/blob/HEAD/LICENSE) | Vue | MIT | yes, port needed |
| [Svelte Bits](https://github.com/DavidHDev/svelte-bits/blob/HEAD/LICENSE.md) | Svelte | MIT + Commons Clause | no redistribution of components, "alone, in a bundle, or as a ported version" |
| [React Bits](https://github.com/DavidHDev/react-bits/blob/HEAD/LICENSE.md) | React | MIT + Commons Clause | same |
| [Aceternity UI](https://ui.aceternity.com/licence) | React | proprietary | no source redistribution; no themes/templates/derivatives for marketplaces |

- Vendors differ on builders specifically: Tailwind Plus explicitly permits a "website builder" where end users build sites with its components, while Shadcnblocks prohibits it (both from search excerpts) — [Tailwind Plus licence](https://tailwindcss.com/plus/license), [Shadcnblocks licence](https://www.shadcnblocks.com/license)

### Inferences
- Public blocks are MiniJinja + CSS, so component libraries matter mostly for dashboard/editor UI and islands. For public blocks, take design ideas from MIT sources and rewrite them as HTML/CSS; keep a NOTICE file for anything copied.
- MIT licences cover the public repositories only. Paid "Pro" blocks from the same vendors (ReUI Pro, Magic UI Pro) have separate terms (unverified; read before buying).
- Aceternity's text does not name website builders, but the redistribution ban makes bundling it unsafe.
- MIT does not cover third-party assets (demo images, fonts, 3D models, logos) inside a repo; check separately.

### Gaps
- Licences of Pro tiers not read. Git history of relicensing not checked: pin the commit you copy from.

## 5. Performance budgets and a tier scheme against Core Web Vitals

### Takeaway
Gate on field Core Web Vitals (LCP <= 2.5 s, INP <= 200 ms, CLS <= 0.1 at p75) and enforce per-page byte budgets in CI. A three-tier scheme (about 10 / 35 / 100 KB of auto-loaded JS) sits well inside published budgets.

### Cited Findings
- Core Web Vitals "good": LCP <= 2.5 s, INP <= 200 ms, CLS <= 0.1, at the 75th percentile, split mobile/desktop — [web.dev](https://web.dev/articles/vitals)
- Alex Russell 2026 critical-path budgets (P75: 9 Mbps down, 3 Mbps up, 100 ms RTT, Galaxy A24 4G class, two TLS connections): 3 s target JS-light about 2.0 MiB total with about 0.3 MiB JS; JS-heavy about 1.2 MiB with about 635 KiB JS. 5 s target: about 3.7 MiB / 2.3 MiB. Four connections cut the 3 s budget to about 1.5 MiB — [The Performance Inequality Gap, 2026](https://infrequently.org/2025/11/performance-inequality-gap-2026/)
- Shopify theme guidance: minified JS bundle 16 KB or less; Theme Store needs average Lighthouse performance >= 60 across home, product and collection pages — [Shopify performance docs](https://shopify.dev/docs/storefronts/themes/best-practices/performance)

### Inferences
Proposed tiers (my recommendation, not an industry standard; transfer sizes, gzip/brotli, mobile, first view):

| Tier | Auto-loaded JS | CSS | Fonts | Initial total incl. images | What it allows |
|---|---|---|---|---|---|
| Calm | <= 10 KB | <= 30 KB | <= 60 KB (1 file) | <= 350 KB | CSS motion, view transitions, a few tiny behaviours |
| Lively (default) | <= 35 KB | <= 50 KB | <= 110 KB | <= 800 KB | Embla, motion/mini, inView, lightbox on demand |
| Showcase | <= 100 KB | <= 70 KB | <= 150 KB | <= 1.5 MB | one signature effect (OGL/Lottie) after LCP, with poster |

- On-demand modules (map, 3D, video player, charts) load on tap or visibility, each with a declared cap (for example map <= 350 KB, 3D <= 300 KB plus model, player <= 60 KB) and a static fallback.
- All tiers must pass the same Core Web Vitals; tiers change bytes, never the pass mark.
- Per block, declare `js_bytes`, `css_bytes`, and `needs_island` in the catalog description; the server sums them per page, warns the owner in the editor, and CI fails above the tier cap. This replaces the flat 2 KiB rule with a measurable one that fits FD-27.
- Lab gate: Lighthouse/WebPageTest with a low-end profile; field gate: a small self-hosted web-vitals beacon (the `web-vitals` library is a few KB; size not measured here).
- Keep heroes LCP-safe: never animate the LCP element from `opacity: 0`; reserve dimensions for media to protect CLS.
- Iranian mobile networks are likely worse and more variable than Russell's assumed 9 Mbps / 100 ms, so his figures are a ceiling rather than a target (unverified).
- Lively is about twice Shopify's 16 KB theme guidance; Calm is below it.

### Gaps
- No published Wix/Squarespace/Framer/Webflow numeric per-page budgets were found or researched.
- No reliable Iran-specific network-speed or CrUX data gathered.
- HTTP Archive 2026 page-weight medians not fetched.

## 6. Integrations small businesses need, with Iranian options

### Takeaway
Payments (Zibal), SMS (Kavenegar plus a second gateway), maps (Map.ir/Neshan or self-hosted tiles), and video (ArvanCloud) all have domestic routes; chat and video calls should be in-house karb modules per the project's own rules. A new Shaparak IP-registration rule matters for a multi-site platform.

### Cited Findings
Payments:
- From 15 Shahrivar 1405, Shaparak accepts transaction creation only from the merchant's registered IPs; up to 5 outbound IPs per gateway, not increasable; register the server's outbound IP, not the CDN's — [Zarinpal blog](https://www.zarinpal.com/blog/%D8%AB%D8%A8%D8%AA-ip-%D8%AF%D8%B1-%D8%AF%D8%B1%DA%AF%D8%A7%D9%87-%D9%BE%D8%B1%D8%AF%D8%A7%D8%AE%D8%AA-%D8%B2%D8%B1%DB%8C%D9%86%D9%BE%D8%A7%D9%84/)
- Zibal gateway: amount in rials; `callbackUrl` domain must match the registered site; server-side verify is mandatory; split payment (تسهیم) is supported via `multiplexingInfos` — [Zibal API docs](https://help.zibal.ir/ipg/), [split-payment guide](https://help.zibal.ir/article/multiplexing-guide/), [pdocs](https://pdocs.zibal.ir/IPG/API)

SMS:
- Sending links by SMS depends on the line type and approval; unapproved sends via web service can fail (error 14 on Melipayamak) — [Melipayamak guide](https://www.melipayamak.com/blog/posts/send-link-via-sms/) (vendor source, current policy unverified)
- There have been reported restrictions/disruptions on business service SMS — [Zoomit](https://www.zoomit.ir/iran-news/458250-union-virtual-businesses-urges-cyberspace-council-to-lift-sms-restrictions-to-customers/) (date not confirmed)
- Project decisions: Kavenegar plus a second SMS gateway, smsgate (founder's phone) merged, Zibal for payments, AvalAI for LLM, ArvanCloud for hosting/CDN/storage — local file `.claude/CLAUDE.md`

Maps:
- Map.ir offers web SDK and APIs with tariff plans limited by daily requests — [corp.map.ir plans](https://corp.map.ir/map-services/plans/) (page appears old; current prices unverified)
- Self-hosted option: Leaflet/MapLibre + PMTiles + Protomaps basemap, all BSD/CC0 code and styles — [Protomaps licence](https://github.com/protomaps/basemaps/blob/HEAD/LICENSE.md)

Chat:
- Iranian hosted chat widgets: Goftino and Raychat (both have WordPress plugins; Raychat advertises an AI bot) — [Goftino plugin](https://wordpress.org/plugins/goftino/), [Maktabkhooneh comparison](https://maktabkhooneh.org/mag/best-wordpress-live-chat-plugins/)

Video:
- ArvanCloud has a VOD platform with its own player — [news coverage](https://ecoiran.com/fa/tiny/news-17846) (details from search excerpt, not verified against ArvanCloud docs)
- Self-hostable video-call engines: LiveKit (Apache-2.0 SFU) and Jitsi (Apache-2.0) — [Forasoft guide](https://www.forasoft.com/blog/article/jitsi-alternatives)

### Inferences
- Shaparak IP rule: route all payment requests through a small fixed set of egress IPs (the customer-sites host, up to 5). Moving servers requires re-registering every merchant gateway; `onprem` installs behind dynamic IPs will need a static IP or a relay. This should appear in the builder's payment setup checklist. Confirm with Zibal that it applies the same way.
- Builder integration blocks: pay button/checkout, OTP and order SMS, "location" block (static image plus deep links to Neshan/Balad/Google), chat button (Bale/WhatsApp deep link costs 0 KB; in-house chat later), video embed with click-to-load facade, plus e-namad badge and مودیان e-invoicing for commerce.
- Third-party chat widgets conflict with the project's FD-41 "build in-house" rule and add unbudgeted third-party JS; offer at most as an owner-added, lazy, clearly labelled option.
- Aparat embeds are Iranian, so not foreign, but are still third-party iframes: use a facade.

### Gaps
- Neshan web SDK/API terms and pricing: no usable source returned.
- Aparat embed terms/API: not found.
- Zibal-specific statement on the Shaparak IP rule: not found (the rule source is Zarinpal). `docs.zibal.ir` did not resolve.
- Kavenegar and sms.ir current 1405 template/link policy: not found.
- ArvanCloud VOD/live pricing and embed API: not checked.
- WebRTC/TURN reachability on Iranian mobile networks for video calls: no source.
- e-namad and مودیان integration requirements were not researched here.
