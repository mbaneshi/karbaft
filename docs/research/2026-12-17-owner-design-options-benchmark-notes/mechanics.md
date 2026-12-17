# Award-winning website features, interaction mechanics and motion (2024 to late 2026)

Researched 2026-12-17. Companion to `docs/ui-five-year-features.md` (that file is a roadmap; it does not inventory mechanics). `gh issue view 292 --comments` printed nothing, so nothing was carried over from it.

## What do Awwwards, FWA, CSS Design Awards and Webby actually reward?

### Takeaway
Awwwards weights design 40, usability 30, creativity 20, content 10. CSSDA judges UI, UX and innovation. Webby lists functionality, accessibility and low-bandwidth users among its criteria. No source found shows any of them measuring conversion, and recent Awwwards winners are often very heavy, so an award is evidence of craft, not of business results.

### Cited Findings
- Awwwards weights: Design 40%, Usability 30%, Creativity 20%, Content 10%. At least 18 jurors; the 3 scores furthest from the average are dropped; Honorable Mention needs 6.5+; Developer Award goes to Site of the Day winners scoring above 7 from the developer jury; Site of the Month winners feed Site of the Year. The page states no mobile-specific criteria. — [Awwwards evaluation](https://www.awwwards.com/about-evaluation/)
- Annual winners as listed: Site of the Year Lando Norris (also Users' Choice), Developer Site of the Year Messenger, E-commerce of the Year Scout Motors, Agency Immersive Garden, Studio Malvah, Independent Louis Paquet. — [Awwwards annual winners](https://www.awwwards.com/annual-awards/winners). The fetched page showed no year; secondary sources date these to 2025. One secondary source puts Scout Motors in 2026. — [Locomotive case page](https://locomotive.ca/en/work/scout-motors)
- Sites of the Month, newest first: Grids/Obys (Nov 2026), Santioni Spirits (Oct), Why Zero (Sep), ERA Residence (Aug), Lama Lama (Jul), Son Daven (Jun), Floema (May), Oryzo AI (Apr), GQ & AP The Extraordinary Lab (Mar), Shopify Renaissance Edition (Feb), Bruno Simon (Jan 2026), MindMarket (Dec 2025), Ponpon Mania (Oct 2025), Terminal Industries (Sep), Cartier W&W 2025 (Aug), Getty Tracing Art (Jul), Montfort (Jun), Anime.js (May), Navigate (Apr), Siena Film (Mar), Dropbox Brand (Feb), Immersive Garden (Jan 2025), David Whyte Experience (Dec 2024), The Line Studio (Nov), Kriss.ai (Oct), Watson (Sep), Zentry (Aug), Slosh Seltzer (Jun), Inkfish (May 2024). — [Awwwards Sites of the Month](https://www.awwwards.com/websites/sites_of_the_month/)
- CSS Design Awards: UI 40%, UX 30%, Innovation 30%; Website of the Day needs a judge average above 8.0. Secondary source. — [coroboros research note](https://github.com/coroboros/research/blob/main/articles/award-winning-websites-2025-2030/award-winning-websites-2025-2030.md)
- FWA: described as rewarding experimental work and new technology more aggressively than Awwwards; no official numeric rubric found. Secondary source. — [same note](https://github.com/coroboros/research/blob/main/articles/award-winning-websites-2025-2030/award-winning-websites-2025-2030.md)
- Webby website criteria: Content ("Good content takes a stand"), Structure and Navigation (predictable), Visual Design (need not be trendy; inclusive of low-vision and cognitive disabilities), Functionality (loads quickly, cross-platform, accommodates limited bandwidth and access needs), Interactivity (includes search, e-commerce, live feedback, and use of AI/LLMs), Overall Experience. — [Webby judging criteria](https://www.webbyawards.com/judging-criteria/)
- Webby 2026 examples: [Affinity Studio website](https://winners.webbyawards.com/2026/websites-and-mobile-sites/features-design/best-visual-design-function/373954/affinity-studio-website) (People's Voice, Best Visual Design, Function, per search result) and [X, The Moonshot Factory](https://winners.webbyawards.com/2026/websites-and-mobile-sites/features-design/best-practices/375143/x-the-moonshot-factory) (Best Practices entry; the award tier was not confirmed).
- A studio's measurement of 12 recent winners (desktop 1440x900 and a 390x844 phone pass, 12 Nov 2026): page weight on load ranged from 1.4 MB (MindMarket) to 20.9 MB (Lama Lama); ERA Residence 27 MB after scroll and 38.4 MB on the phone pass; no site sent more than 1.7 MB of JavaScript; reduced motion was not tested. Publisher sells award-grade builds, figures not independently verified. — [Dappasol measurements](https://dappasol.com/guides/award-winning-websites/)
- A Greenspector analysis of Awwwards mobile nominees, as quoted secondhand: 400+ requests and 12+ MB on full scroll, unlazied 1 MB+ videos, 20+ font requests. Original not read. — [coroboros note](https://github.com/coroboros/research/blob/main/articles/award-winning-websites-2025-2030/award-winning-websites-2025-2030.md)
- Stacks on winners: Lando Norris uses Three.js, Rive, Draco GLB on Webflow (5.5 MB on load, 3D also drawn on phone); ERA Residence uses GSAP ScrollTrigger, Lenis and 8 videos with no WebGL; MindMarket uses Rive on 2D canvas with Astro (1.2 MB on phone); Dropbox Brand uses a variable font without WebGL. — [Dappasol](https://dappasol.com/guides/award-winning-websites/)

### Inferences
- Because usability is 30% and design plus creativity is 60%, a heavy immersive site can win while being poor for task-focused visitors.
- For karbaft (small-business sites, Iranian networks, RTL), the winners worth borrowing from are the light ones (typography, editorial layout, restrained reveals), not the WebGL ones.
- The dominant 2025-26 winner recipe is GSAP + Lenis + Three.js/OGL or Rive + heavy video. Much of the reveal and transition layer can now be done with native CSS.

### Gaps
- No primary FWA or CSSDA rubric was read; no FWA winners were verified.
- Awwwards developer guidelines and jury score sheets were not read.
- The December 2026 Site of the Month was not listed.
- Source conflict: Dappasol calls Messenger "Site of the Year 2025"; the Awwwards page lists it as Developer Site of the Year and Lando Norris as Site of the Year. Trust Awwwards.

## Which patterns have evidence of harming usability (and which of helping)?

### Takeaway
The clearest harm evidence is against scroll-jacking, auto-forwarding carousels, scroll-triggered text reveals, parallax on task-focused pages, and infinite scroll where people need to return. The clearest help evidence is for speed (prerendering), visible applied filters, visible carousel indicators and more product images. Vendor numbers for 3D/AR are correlational.

### Cited Findings
- **E1 Scroll-jacking:** most test participants were at least mildly disoriented; some left or refreshed. Worst when speed and direction change while users read; horizontal hijack lost users; worse on mobile. Short ones that add context (BBC) were tolerated. NN/g: "more user pain than benefits"; keep it short, below the fold, little text, not on mobile. — [NN/g Scrolljacking 101](https://www.nngroup.com/articles/scrolljacking-101/)
- **E2 Scroll-triggered text animation:** slowed and annoyed users ("I hate that it has to load every single section"); delays read as slowness. Play once, not on body text, avoid on task-focused sites. (2017) — [NN/g](https://www.nngroup.com/articles/scroll-animations/)
- **E3 Parallax:** users scroll fast and miss content or see blank areas; testers were largely indifferent; vestibular discomfort. Keep to leisure browsing and peripheral images. (2019) — [NN/g](https://www.nngroup.com/articles/parallax-usability/)
- **E4 Auto-forwarding carousels/accordions:** annoy users and cut visibility; advance only on request. — [NN/g](https://www.nngroup.com/articles/auto-forwarding/)
- **E5 Animation duration:** generally 100-500 ms depending on size and distance. — [NN/g](https://www.nngroup.com/articles/animation-duration/)
- **E6 Skeleton screens:** make waits feel shorter; header/footer-only "frame" skeletons are not recommended. — [NN/g](https://www.nngroup.com/articles/skeleton-screens/)
- **E7 Infinite scroll:** users may lose their place, refinding is hard, screen-reader users may see only the first chunk; consider pagination or Load More. — [NN/g](https://www.nngroup.com/articles/infinite-scrolling-tips/)
- **E8 Quick view:** helpful for visually driven products, to be avoided for spec-driven ones. — [Baymard](https://baymard.com/blog/ecommerce-quick-views), [Baymard](https://baymard.com/blog/mobile-desktop-quick-views)
- **E9 Filtering:** show an overview of applied filters; lack of one caused slowdowns and disorientation. — [Baymard](https://baymard.com/blog/how-to-design-applied-filters). 78% of leading mobile sites have mediocre or poor product-list UX (search snippet, full report paywalled). — [Baymard](https://baymard.com/blog/current-state-product-list-and-filtering)
- **E10 Comparison tools:** users had severe difficulty selecting items and comparing specs in tested implementations. — [Baymard design examples](https://baymard.com/ecommerce-design-examples/39-comparison-tool)
- **E11 Thumbnails and gallery:** 1-2 images are often not enough; indicators must be visible by default on mobile. — [Baymard](https://baymard.com/blog/secondary-hover-information)
- **E12 Prerendering:** Ray-Ban reported doubled conversion on prerendered product pages and 13% lower exit rate (vendor case study, Jan 2025). — [web.dev](https://web.dev/case-studies/rayban-speculation-rules). Monrif: +8.9% engagement, -17.9% LCP. — [web.dev](https://web.dev/case-studies/monrif-cwv)
- **E13 View transitions:** redBus reported 7% more sales from view transitions together with INP work, so not attributable to transitions alone. — [Chrome case studies](https://developer.chrome.com/blog/view-transitions-case-studies)
- **E14 3D/AR:** Rebecca Minkoff: shoppers who interacted with 3D were 27% more likely to order, 65% with AR. Engaged-versus-not, so association only. — [Shopify](https://www.shopify.com/case-studies/rebecca-minkoff). Gunner Kennels: +40% order conversion, -5% returns, not controlled. — [Shopify](https://www.shopify.com/case-studies/gunner-kennels)
- **E15 Motion accessibility:** interaction-triggered motion (scroll, hover) should be disableable (WCAG 2.3.3, AAA), honouring `prefers-reduced-motion`. — [W3C 2.3.3](https://w3.org/WAI/WCAG21/Understanding/animation-from-interactions). Auto-starting motion falls under 2.2.2 Pause, Stop, Hide (Level A). — [W3C 2.2.2](https://www.w3.org/WAI/WCAG22/Understanding/pause-stop-hide)
- **E16 Speed:** Agrofy's LCP work cut load abandonment from 3.8% to 0.9%. — [web.dev](https://web.dev/case-studies/agrofy). "Good" thresholds LCP <= 2.5 s, CLS <= 0.1, INP <= 200 ms (quoted in the [coroboros note](https://github.com/coroboros/research/blob/main/articles/award-winning-websites-2025-2030/award-winning-websites-2025-2030.md)).
- **E17 Arabic-script text splitting:** per-character spans break cursive joining; GSAP ships a `splitArabicText()` helper. Persian uses the same joining behaviour. — [GSAP helper](https://gsap.com/docs/v3/HelperFunctions/helpers/splitArabicText), [forum](https://gsap.com/community/forums/topic/24953-gsap-3-splittext-right-to-left-language-support/)
- **E18 Platform support:** scroll-driven animations became Baseline Newly available with Firefox 159 (Chrome 115, Safari 26). — [web.dev Oct 2026](https://web.dev/blog/web-platform-10-2026). Same-document view transitions reportedly Baseline since Oct 2025 (Firefox 144); cross-document support uneven. Secondary. — [bootstrap.build](https://bootstrap.build/articles/web-design-trends-2027/)

### Inferences
- Safe defaults: CSS-only reveals that play once, content visible without JS, no scroll hijack, no auto-advance, reduced-motion path for everything.
- Intro loaders delay the first content and probably the LCP; no direct study was found (see gaps).

### Gaps
- No direct research found on preloaders/intro loaders, custom cursors, bento grids, kinetic type, dark mode, sound, or configurator conversion. Do not claim evidence for or against these.
- E5-E7 rest on search summaries of the NN/g pages, not full reads. Parallax and scroll-animation studies are 7-9 years old.
- No Baymard finding on autoplay carousels, zoom or free-shipping bars was retrieved.

## Inventory of features, mechanics and motion patterns (70)

### Takeaway
70 patterns follow. Most can be built with CSS or under about 10 KB of JS; the expensive ones (WebGL, globes, Rive/Lottie runtimes, video) are the ones with the least evidence of visitor benefit.

### Cited Findings
How to read the tables:
- **Example**: [S] = a cited source above or in the row says the site uses it. [K] = from the researcher's background knowledge, NOT checked on the live page; treat as unverified. On 2026-12-17 a curl check returned HTTP 200 for the linked sites unless a note says otherwise (this proves the URL resolves, not that the feature is there). Sites not on an award list are "well-known", not award winners.
- **Ev**: keys E1-E18 above. "none" = no evidence found. + helps, - harms, ± conditional.
- **Weight**: gzip size of the whole library from [bundlephobia](https://bundlephobia.com/) (queried 2026-12-17; e.g. [gsap](https://bundlephobia.com/package/gsap@3.15.1) 26.8, [three](https://bundlephobia.com/package/three) 181, [lenis](https://bundlephobia.com/package/lenis) 6.2, [motion](https://bundlephobia.com/package/motion) 70, [swiper](https://bundlephobia.com/package/swiper) 20, [embla](https://bundlephobia.com/package/embla-carousel) 6.8, photoswipe 16.5, model-viewer 72, canvas-confetti 4.2, animejs 45, ogl 33, lottie-web 75, @rive-app/canvas 92, globe.gl 546, cobe 7.3, fuse.js 9.2, split-type 4.2, nouislider 9.1). Tree-shaking lowers some. "0" = CSS/native. Own-code figures are estimates. Assets (video, models, fonts) are extra.
- **Build, mobile, RTL** columns are engineering judgement (inference), not sourced, except where an E-key applies.
- karbaft context: decorative JS budget is 2 KiB gz per public page, so anything with weight above that conflicts unless it is functional.

#### A. Scroll and page motion
| # | Pattern: what it does | Example | Ev | Build / weight | Mobile / RTL |
|---|---|---|---|---|---|
|1|Pinned scrollytelling: graphic stays while story steps advance|[S] [Terminal Industries](https://terminal-industries.com); [K] [Pudding](https://pudding.cool)|±E1|position:sticky + IntersectionObserver, 0-1 KB; or ScrollTrigger ~27+|Good if native scroll; RTL swap columns|
|2|Scroll-jacked full-screen sections: cinematic pacing|[K] [Apple AirPods Pro](https://www.apple.com/airpods-pro/) (scroll-linked)|-E1|GSAP pin/snap 27+|Avoid on mobile|
|3|Scroll-scrubbed video or image sequence: product turns as you scroll|[K] [Apple](https://www.apple.com/airpods-pro/); [S] [Lando Norris](https://landonorris.com) (GSAP scroll sequences)|±E1,E3|canvas frames or video.currentTime; MBs of frames|Data-heavy; mirror direction only if it implies reading order|
|4|Scroll reveal (fade/slide in once)|[K] [Stripe](https://stripe.com)|-E2 on text|CSS animation-timeline: view() 0 (E18)|Fine; slide from inline-start in RTL|
|5|Parallax layers: depth|[S] [Siena Film](https://siena.film)|-E3,E15|CSS scroll timeline 0|Weak on touch; disable for reduced motion|
|6|Smooth/inertial scroll: eased wheel feel|[S] [ERA Residence](https://www.era-residence.com) (Lenis)|none; alters native scroll, see E1|Lenis 6.2|Usually off on touch|
|7|Horizontal scroll section driven by vertical scroll|[K] [Lusion](https://lusion.co)|-E1|sticky + transform|Use native swipe on phones; RTL direction must flip|
|8|Sticky stacking cards: sections pile up|[K] [Linear](https://linear.app)|none|position:sticky 0|Good; logical properties|
|9|Sticky grid zoom/reveal|[S] [Codrops tutorial](https://tympanus.net/codrops/2026/03/02/sticky-grid-scroll-building-a-scroll-driven-animated-grid/)|none|GSAP+Lenis ~33|Simplify on phones|
|10|Scroll progress bar: shows position in long read|[K] [NYT Snow Fall](https://www.nytimes.com/projects/2012/snow-fall/index.html) style long-reads|none|animation-timeline: scroll() 0 (E18)|transform-origin right in RTL|
|11|SVG path drawing / map journey on scroll|[S] [Codrops SVG map](https://tympanus.net/codrops/2026/05/21/creating-scroll-driven-svg-map-animations-with-gsap/)|none|stroke-dashoffset, 0-27|Good; never mirror maps|
|12|Infinite seamless loop page/gallery|[S] [Codrops](https://tympanus.net/codrops/2026/05/28/the-never-ending-story-building-a-seamless-infinite-scroll-experience-with-gsap-lenis/)|-E7|GSAP+Lenis ~33|Footer unreachable|
|13|Cross-page view transitions: images morph into next page|[S] [redBus case](https://developer.chrome.com/blog/view-transitions-case-studies)|+E13|CSS @view-transition 0; progressive enhancement|Good; check slide direction in RTL|
|14|Shader/curtain page transitions|[S] [Codrops WebGL gallery](https://tympanus.net/codrops/2026/02/02/building-a-scroll-revealed-webgl-gallery-with-gsap-three-js-astro-and-barba-js/)|none; adds delay (E5)|Barba ~7 + Three 181|Heavy on low-end phones|
|15|Intro loader/percentage preloader: hides asset load|[S] [Santioni Spirits](https://santionispirits.com) has an age gate; loader itself [K] on WebGL winners such as [Bruno Simon](https://bruno-simon.com)|none direct; E16 speed|0-2 KB|Worst on slow networks|

#### B. Typography and visual layout
| # | Pattern | Example | Ev | Build / weight | Mobile / RTL |
|---|---|---|---|---|---|
|16|Oversized display type as hero|[S] [FlowFest](https://www.flowfest.co.uk) (chunky type; site did not respond on 2026-12-17)|none|CSS clamp() 0|Persian needs looser line-height|
|17|Kinetic type: letters/words animate|[S] [Codrops dual-wave](https://tympanus.net/codrops/2026/01/15/building-a-scroll-driven-dual-wave-text-animation-with-gsap/)|±E2,E17|SplitText/split-type 4+|Persian: split by word/line only (E17)|
|18|Variable-font weight/width responding to scroll or hover|[S] [Dropbox Brand](https://brand.dropbox.com) (variable font; 1.86 MB TTF)|none|font-variation-settings 0 + font file|Vazirmatn has variable weight [K]; subset|
|19|Marquee / ticker|[K] [Obys](https://obys.agency); [RTL demo](https://codepen.io/yasingencnet/pen/qBLaWeo)|-E15 2.2.2 if not pausable|CSS keyframes 0|Persian ticker should move left-to-right|
|20|Bento grid: scannable feature tiles|[S] [Anime.js](https://animejs.com)|none|CSS grid 0|Collapse to 1 column; grid mirrors automatically|
|21|Editorial / broken grid|[S] [Siena Film](https://siena.film)|none|CSS grid 0|Good with logical properties|
|22|Two-colour or tokenised palette identity|[S] [Terminal Industries](https://terminal-industries.com), [FlowFest](https://www.flowfest.co.uk)|none|CSS variables 0|Neutral|
|23|Dark mode / theme toggle|[K] [Linear](https://linear.app)|none|light-dark() ~0.5|Neutral|
|24|Glass / blur / depth surfaces|[K] [Apple](https://www.apple.com/airpods-pro/)|none; contrast risk|backdrop-filter 0|GPU cost on cheap phones|
|25|Animated gradient / mesh background|[K] [Stripe](https://stripe.com)|E15 if continuous|small WebGL 2-10 or CSS|Pause off-screen|
|26|Full-bleed background video|[S] [Terminal Industries](https://terminal-industries.com) (4 videos), [Lama Lama](https://lamalama.com)|-E16 weight; E15|video 0 JS; many MB|Poster image on mobile data|

#### C. Pointer, micro-interaction and playful
| # | Pattern | Example | Ev | Build / weight | Mobile / RTL |
|---|---|---|---|---|---|
|27|Custom cursor / follower with labels|[K] [Obys](https://obys.agency)|none|1-2 KB|No effect on touch|
|28|Magnetic buttons|[K] [Lusion](https://lusion.co)|none; moving targets|~1 KB|Touch: none|
|29|Hover image reveal / distortion on lists|[K] [Active Theory](https://activetheory.net)|none|CSS or OGL 33|Needs tap equivalent|
|30|3D tilt cards / spotlight glow|[K] [Linear](https://linear.app)|none|CSS vars + pointer ~0.5|Skip on touch|
|31|Secondary image on product hover|[K] [Allbirds](https://www.allbirds.com)|+E11|CSS 0|Touch: swipe + visible dots|
|32|Button press/state micro-feedback: confirms action|[K] [Stripe](https://stripe.com)|E5|CSS 0|Good|
|33|Animated number counters|[K] [Stripe](https://stripe.com)|none|~0.5|Persian digits, tabular figures|
|34|Success celebration (confetti/check draw)|[K] [Linear](https://linear.app) / checkout flows|none|canvas-confetti 4.2|Respect reduced motion|
|35|Vector state-machine animation (Rive/Lottie)|[S] [MindMarket](https://mindmarket.com) (Rive), [Lando Norris](https://landonorris.com)|none|Rive 92 + wasm; Lottie 75|RTL art may need a mirrored variant|
|36|Opt-in ambient sound|[S] [Cartier](https://cartier-waw-0225.dev.60fps.fr) (gated, HTTP 401), [Floema](https://www.floema.com/en) (MP3s)|none|Web Audio; audio MBs|Never autoplay|
|37|Physics toys / draggable objects|[S] [Ponpon Mania](https://ponpon-mania.com) (Matter.js)|none|physics lib tens of KB|Touch works; heavy|
|38|Game-like navigation (drive/walk the site)|[S] [Bruno Simon](https://bruno-simon.com)|none; task cost|Three 181 + physics|Needs touch controls and plain alternative|
|39|Drag/before-after slider|[K] [Affinity](https://www.affinity.studio)|none|input[type=range] + clip-path ~0.5|Good; flip "before" side in RTL|

#### D. 3D, immersive and live data
| # | Pattern | Example | Ev | Build / weight | Mobile / RTL|
|---|---|---|---|---|---|
|40|Real-time 3D hero scene|[S] [Lando Norris](https://landonorris.com), [Why Zero](https://why.zero.university)|none; weight E16|Three 181 / OGL 33 + assets|Winners do draw it on phones; battery|
|41|3D product viewer (orbit, zoom)|[K] [IKEA](https://www.ikea.com)|+E14 (correlational)|model-viewer 72 + Three; GLB MBs|Pinch/drag; load on tap|
|42|AR "view in your room"|[K] [IKEA](https://www.ikea.com)|+E14|model-viewer AR (Quick Look / Scene Viewer)|Phone only; Android path may depend on Google services (check in Iran)|
|43|Product configurator: change options, see render and price|[S] [Scout Motors](https://www.scoutmotors.com); [K] [Nike By You](https://www.nike.com/nike-by-you)|none|layered images 2-5 KB, or 3D|Sticky price bar; good in RTL|
|44|Virtual showroom / 3D rooms|[S] [Cartier](https://cartier-waw-0225.dev.60fps.fr) (gated)|none|WebGPU/Three 181+|Needs fallback|
|45|Explorable 3D/scroll camera gallery|[S] [Codrops](https://tympanus.net/codrops/2026/07/07/building-a-scroll-driven-3d-gallery-using-a-blender-camera-path-with-three-js-and-gsap/)|±E1|Three+GSAP ~210|Heavy|
|46|Interactive globe / world map of activity|[K] [globe.gl](https://globe.gl), [GitHub](https://github.com/home)|none|cobe 7.3; globe.gl 546|Use cobe or a static SVG on phones|
|47|Live data widgets (status, stock, prices, availability)|[K] [Stripe](https://stripe.com)|none|SSE/fetch ~1|Jalali dates, bidi isolation for numbers|
|48|Interactive data journalism charts|[K] [Pudding](https://pudding.cool)|none|SVG; D3 tens of KB|Time axis direction is a deliberate RTL choice|
|49|Editable live demo on the page (try the product)|[S] [Anime.js](https://animejs.com) (scroll scrubber demos)|none|product-dependent|Simplify on phones|

#### E. Navigation, search and content
| # | Pattern | Example | Ev | Build / weight | Mobile / RTL|
|---|---|---|---|---|---|
|50|Command palette / keyboard search|[K] [Linear](https://linear.app)|none|dialog + fuse.js 9|Needs a visible button on phones; Persian ی/ک normalisation|
|51|Instant search with suggestions|[K] [IKEA](https://www.ikea.com)|none retrieved|server + ~3|Full-screen sheet on phones|
|52|Full-screen overlay menu with large type|[K] [Obys](https://obys.agency)|overlay disorientation noted by NN/g glossary|dialog ~1|Drawer from right in RTL|
|53|Mega menu|[K] [IKEA](https://www.ikea.com)|none retrieved|popover 0-2|Accordion on phones|
|54|Sticky header / section nav (recovery aid)|[K] [Apple](https://www.apple.com/airpods-pro/)|+E1,E3|sticky 0|Keep it visible on mobile|
|55|Skeleton loading|[K] [GitHub](https://github.com/home)|+E6|CSS 0|Shimmer direction right-to-left|
|56|Prerender on hover/viewport: instant next page|[S] [Ray-Ban](https://web.dev/case-studies/rayban-speculation-rules) (site blocks curl, 403)|+E12|Speculation Rules JSON 0; Chromium|Watch mobile data|
|57|Load more / infinite list|[K] [Allbirds](https://www.allbirds.com)|-E7 for infinite; Load more better|~1|Restore scroll position|
|58|Carousel, user-controlled|[K] [Apple](https://www.apple.com/airpods-pro/)|±E11|CSS scroll-snap 0; Embla 6.8; Swiper 20|Set dir=rtl|
|59|Auto-advancing hero carousel|common pattern, no award example claimed|-E4|same|Worst on mobile|
|60|Lightbox / image zoom gallery|[K] [Siena Film](https://siena.film) filmstrip [S slider]|+E11 (images)|PhotoSwipe 16.5 or dialog ~2|Swipe direction flips|
|61|Flip/shared-element expand from thumbnail to detail|[S] [Codrops](https://tympanus.net/codrops/2026/07/30/building-an-infinite-gsap-scroll-gallery-with-parallax-and-flip-transitions/)|E13|View Transitions 0|Good|

#### F. Commerce mechanics
| # | Pattern | Example | Ev | Build / weight | Mobile / RTL|
|---|---|---|---|---|---|
|62|Faceted filtering with applied-filter chips|[K] [IKEA](https://www.ikea.com)|+E9|server + URL params ~2|Bottom sheet on phones|
|63|Sorting and price-range slider|[K] [IKEA](https://www.ikea.com)|none specific|native select; noUiSlider 9|Slider min on the right in RTL|
|64|Quick view|[K] [Allbirds](https://www.allbirds.com)|±E8|dialog ~2|Often better to skip on phones|
|65|Product comparison table/tray|[K] [Apple](https://www.apple.com/airpods-pro/) compare section|±E10|~3|Sticky first column on the right; limit 2 on phones|
|66|Colour/variant swatches that swap image|[K] [Allbirds](https://www.allbirds.com)|+ per [Baymard](https://baymard.com/blog/ecommerce-ux-best-practices) (snippet)|~1|Label each swatch|
|67|Sticky add-to-cart / buy bar|[K] [Allbirds](https://www.allbirds.com)|+ Baymard recommends it (snippet, [product page research](https://baymard.com/research/product-page))|sticky 0|Avoid covering content|
|68|Slide-in mini cart with fly-to-cart motion|[K] [Allbirds](https://www.allbirds.com)|E5|dialog ~2|Drawer from left in RTL|
|69|Guided finder quiz: answers narrow to a recommendation|[K] [Warby Parker](https://www.warbyparker.com) (403 to curl)|none retrieved|~3|One question per screen|
|70|Multi-step reservation/booking flow with live summary|[S] [Scout Motors](https://www.scoutmotors.com) (reservation flow)|none retrieved|forms ~3|Jalali calendar, RTL stepper|

### Inferences
- Lowest-risk, highest-value set for karbaft sites: 13, 16, 20, 31, 32, 55, 56, 58, 62, 66, 67, 70 (all 0-3 KB, evidence positive or neutral).
- Offer as opt-in variants with reduced-motion fallback: 1, 4, 8, 10, 39.
- Keep out of defaults: 2, 7, 12, 15, 38, 59, and heavy WebGL (40, 44, 45).
- Iran/self-hosting: vendor every library and asset; test AR hand-off (42) without foreign services.

### Gaps
- Rows marked [K] need a manual live check before being presented as "site X does Y"; no page was opened in a browser.
- Script weights are whole-package gzip, not per-feature measurements on the example sites.
- Mobile and RTL columns are judgement; no RTL award winner or Persian/Arabic-specific usability study was found or searched in depth.
- nvg8.io (Navigate) returned HTTP 525, and flowfest.co.uk did not respond on 2026-12-17.
