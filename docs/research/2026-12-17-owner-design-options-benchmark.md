# Offer few choices, build many looks

KarBaft should give owners a small set of safe, reversible choices (industry kit, look, brand colour, font pair, layout per section and motion level) on top of **one theme engine**, not dozens of separate themes. The research found **56 usable styles** in 9 families, 13 of them Iranian, and most are the same design settings with different values. Start with about **12 looks**, CSS-first effects and data-bound business sections, then add Iranian motif packs, and add 3D or heavy effects last. Replace the flat 2 KiB script limit with three measured tiers (**10, 35 and 100 KB** of automatic JavaScript), all held to the same speed pass mark. A larger budget helps with carousels, galleries and one "signature" effect, but most of the value does not need it: a local demo showed a turning 3D vessel, glaze colour theming, filter and sort cards, a carousel and scroll animation in **1.4 KB of gzipped script**. The demo figure was given to this report and was not measured again. The style recipes, industry fits, tiers and phases below are our own judgement; no Iranian owners have tested them.

## One engine can carry all 56 looks

A "token" is a named design value, such as a colour, a corner radius or a shadow. KarBaft's catalog spec already derives theme tokens once, in Rust, from brand colours, type pair, roundness, density and motion, and it reserves border, depth and icon style for later (local spec: `docs/superpowers/specs/2026-12-08-ui-catalog-design.md`). A **look is therefore a named bundle of token values**. It needs no new templates.

The catalog below uses four build engines. **S (surface)** changes only CSS variables: palette, radius, border, shadow, fonts, spacing, texture. **M (motif)** adds an Iranian or era pack: palette, SVG frame, repeating pattern, divider and heading font. **L (layout)** is a section arrangement that works with any look. **X (extra module)** needs real new code and stays off by default.

Persian script decides which ideas survive. Browsers must not letter-space joined script if that would break the joins ([W3C CSS Text 3](https://www.w3.org/TR/css-text-3/)), and splitting text into single letters for animation breaks them too ([GSAP helper](https://gsap.com/docs/v3/HelperFunctions/helpers/splitArabicText)). Italic direction and drop caps are poorly controlled for Arabic script ([W3C gap analysis](https://www.w3.org/TR/alreq-gap/)). The engine should therefore set letter spacing to zero, ban italics, use generous line height, use logical CSS (start and end, not left and right), and mirror arrows, shadows and horizontal motion, but never logos, photos or maps. Build hierarchy with weight, size, colour and rules. Use Nastaliq only for short headings or ready-drawn SVG titles; Naskh or sans is the normal text style ([W3C ALReq](https://www.w3.org/TR/alreq/)).

## The catalog: 56 styles in nine families

"Best-in-class" is not proven here. Award galleries filter by only a few style-like tags ([Awwwards](https://www.awwwards.com/websites/)), and no style can honestly be called award-winning. A linked name points to the school or motif, not to proof of a good web page. No live Persian example was verified for any Iranian style. RTL marks: **G** works with a Persian font, **A** needs changes, **B** the main device breaks and needs a substitute. A star marks a first-release look.

### Clean and editorial looks

| # | Style (Persian) | How to build | Fits | RTL |
|---|---|---|---|---|
| 1★ | [Minimal](https://en.wikipedia.org/wiki/Minimalism_(computing)) (مینیمال) | S: near-mono plus one accent, much space, fades | clinics, consultants | G |
| 2 | [Swiss](https://en.wikipedia.org/wiki/International_Typographic_Style) (سوئیسی) | S: strict grid, big type, square corners, red accent | architects, B2B | A |
| 3 | [Flat](https://en.wikipedia.org/wiki/Flat_design) (تخت) | S: solid fills, simple icons, no shadow | services | G |
| 4 | [Material-like](https://m3.material.io/) (متریال) | S: tones from one seed colour, layered shadows | shops | G |
| 5★ | [Civic plain](https://design-system.service.gov.uk/) (رسمی و ساده) | S: black, white, blue, clear focus ring, large text; best for weak networks | clinics, schools | G |
| 6★ | Soft SaaS (نرم و مدرن) | S: pale washes, 16–24 px radius, soft shadow | courses, software | G |
| 7★ | Dark premium (تیره‌ی لوکس) | S: near-black, one glowing accent | gyms, barbers, auto | G |
| 8★ | [Editorial magazine](https://www.siteinspire.com/websites) (مجله‌ای) | S: paper colour, Naskh headlines, hairlines | lawyers, publishers | A |
| 9 | Big-type (تایپوگرافیک) | S: display headline at 10–18% of screen width | agencies, events | G |
| 10 | [Kinetic type](https://en.wikipedia.org/wiki/Kinetic_typography) (تایپ متحرک) | X: animate words or lines, never letters | launches, music | B |
| 11 | Technical monospace (فنی) | S: use tabular digits and rules instead of fixed-width letters | engineering | B |
| 12★ | Luxury serif (لوکس) | S: ivory, black, gold, elegant Naskh, slow fades | jewellery, hotels | A |

### Layout, depth and raw looks

| # | Style (Persian) | How to build | Fits | RTL |
|---|---|---|---|---|
| 13★ | [Bento](https://bentogrids.com/) (بنتو) | L: CSS grid of mixed-size cards, one column on phones | menus, features | G |
| 14 | Broken grid (شبکه‌ی شکسته) | L: offsets and overlaps; keep reading order correct | studios, fashion | A |
| 15 | Poster full-bleed (پوستری) | L: one large image or block per screen | restaurants, property | G |
| 16 | Card catalogue (فروشگاهی) | L: dense product tiles, sticky buy button | shops | G |
| 17 | Horizontal gallery (گالری افقی) | L: CSS scroll-snap with RTL arrows | portfolios, tourism | A |
| 18 | [Glass](https://en.wikipedia.org/wiki/Glassmorphism) (شیشه‌ای) | S: background blur, thin edge; check contrast | tech, beauty | G |
| 19 | [Liquid glass](https://developer.apple.com/documentation/technologyoverviews/liquid-glass) (شیشه‌ی مایع) | X: add refraction to glass; mostly Chromium ([Frontend Masters](https://frontendmasters.com/blog/liquid-glass-on-the-web/)) | premium demos | G |
| 20 | [Neumorphism](https://en.wikipedia.org/wiki/Neumorphism) (نئومورفیسم) | S: twin shadows; weak contrast, never a default | smart home | G |
| 21 | [Claymorphism](https://hype4.academy/tools/claymorphism-generator) (خمیری) | S: very round, inner and outer shadows | kids, pet shops | G |
| 22 | [Tactile](https://en.wikipedia.org/wiki/Skeuomorph) (واقع‌نما) | S: paper or leather textures, bevels | crafts, cafés | G |
| 23 | [Frutiger Aero](https://en.wikipedia.org/wiki/Frutiger_Aero) (آبی براق) | S: gloss, sky blue and green, a few images | water, cleaning | G |
| 24 | Aurora gradient (گرادیان مه‌گون) | S: 3–4 blurred colour fields, grain, little motion | wellness, startups | G |
| 25 | [Immersive 3D](https://lusion.co/) (سه‌بعدی) | X: WebGL on request, still image first | showcase products | A |
| 26 | [Parallax story](https://en.wikipedia.org/wiki/Parallax_scrolling) (روایت اسکرولی) | X: CSS scroll animation, off for reduced motion | tourism, brand story | A |
| 27 | [Brutalism](https://brutalistwebsites.com/) (بروتالیسم) | S: raw blue links, 1 px boxes | art studios | A |
| 28★ | [Neo-brutalism](https://www.nngroup.com/articles/neobrutalism/) (نئوبروتالیسم) | S: 2–3 loud colours, thick border, mirrored hard shadow | cafés, youth brands | G |
| 29 | [Maximalism](https://www.figma.com/resource-library/web-design-trends/) (ماکسیمال) | S: saturated, patterned; limit fonts | food, toys | A |
| 30 | [Collage](https://en.wikipedia.org/wiki/Collage) (کلاژ) | M: tape, torn-paper edges, cut-out images | florists, events | G |
| 31 | Hand-drawn (دست‌نویس) | M: wobbly SVG lines; needs a licensed Persian hand font | tutors, home bakers | A |
| 32 | [Risograph](https://en.wikipedia.org/wiki/Risograph) (چاپ ریسو) | S: two inks, grain | galleries, bookshops | G |

### Era looks

| # | Style (Persian) | How to build | Fits | RTL |
|---|---|---|---|---|
| 33 | [Art Deco](https://en.wikipedia.org/wiki/Art_Deco) (آر دکو) | M: black, gold, emerald, stepped frames | hotels, dining | G |
| 34 | [Art Nouveau](https://en.wikipedia.org/wiki/Art_Nouveau) (آر نوو) | M: earth colours, flowing SVG plants | salons, florists | G |
| 35 | [Bauhaus](https://en.wikipedia.org/wiki/Bauhaus) (باوهاوس) | S: primary colours, circles and squares | furniture, design | G |
| 36 | [Memphis](https://en.wikipedia.org/wiki/Memphis_Group) (ممفیس) | M: squiggle patterns, clashing colours | events, toys | G |
| 37 | [Mid-century](https://en.wikipedia.org/wiki/Mid-century_modern) (میانه‌قرن) | S: mustard, teal, walnut | furniture, cafés | G |
| 38 | [Y2K](https://en.wikipedia.org/wiki/Y2K_aesthetic) (کرومی) | S: chrome gradients; needs Persian display face | fashion, beauty | A |
| 39 | [Synthwave](https://en.wikipedia.org/wiki/Synthwave) (نئون غروب) | S: magenta and cyan, perspective grid | gaming, music | G |
| 40 | [Cyberpunk](https://en.wikipedia.org/wiki/Cyberpunk) (سایبرپانک) | S: dark neon panels; glitch whole words, no flashing | game clubs | A |
| 41 | [Pixel](https://en.wikipedia.org/wiki/Pixel_art) (پیکسلی) | M: pixel art; no verified Persian pixel font | game shops | B |
| 42★ | [Nature distilled](https://en.wikipedia.org/wiki/Japandi) (طبیعی و خاکی) | S: clay, olive, sand, grain, soft shapes | organic food, spas | G |
| 43 | [Psychedelic](https://en.wikipedia.org/wiki/Psychedelic_art) (سایکدلیک) | S: warm swirls; never warp Persian text | juice bars | A |

### Iranian looks

| # | Style (Persian) | How to build | Fits | RTL |
|---|---|---|---|---|
| 44★ | [Haft-rang tile](https://www.worldhistory.org/Persian_Seven-Colored_Tiles/) (کاشی هفت‌رنگ) | M: turquoise, cobalt, yellow; pointed-arch frames | restaurants, sweets | G |
| 45★ | [Girih](https://en.wikipedia.org/wiki/Girih) (گره‌چینی) | M: SVG star lattice, optional line drawing | architecture, education | G |
| 46★ | [Orosi light](https://solarlits.com/jd/pdf/12-441.pdf) (ارسی) | M: coloured-glass lattice and soft light pools | boutique hotels, cafés | G |
| 47 | [Mirror-work](https://en.wikipedia.org/wiki/Ayeneh-kari) (آینه‌کاری) | M: faceted CSS gradients, accent only | jewellery, wedding halls | G |
| 48 | [Brick and banna'i](https://en.wikipedia.org/wiki/Banna%27i) (آجرکاری) | M: brick patterns; square Kufic as ornament only | builders, bakeries | G |
| 49 | [Persian garden](https://en.wikipedia.org/wiki/Persian_gardens) (باغ ایرانی) | M: four-part grid, water line, cypress | property, lodges | G |
| 50 | [Nastaliq](https://en.wikipedia.org/wiki/Nastaliq) (نستعلیق) | M: SVG titles on paper and gold; font choice unverified | culture, stationery | G |
| 51 | [Illumination and miniature](https://en.wikipedia.org/wiki/Persian_miniature) (تذهیب) | M: lapis and gold borders; check artwork rights | publishers, gifts | G |
| 52 | [Carpet, kilim, termeh](https://en.wikipedia.org/wiki/Termeh) (فرش و ترمه) | M: woven borders, madder and indigo | carpet, handicraft | G |
| 53 | Ghalamkar (قلمکار) | M: block-print motifs on cream | craft, clothing | G |
| 54 | [Qajar](https://en.wikipedia.org/wiki/Qajar_art) (قاجاری) | M: oval frames, flower-and-bird | salons, teahouses | G |
| 55 | [Saqqakhaneh](https://en.wikipedia.org/wiki/Saqqakhaneh_movement) (سقاخانه) | M: layered folk signs; treat religious imagery with care | galleries | G |
| 56 | [Modern Iranian poster](https://rgd.ca/articles/a-journey-through-tradition-and-modernity-in-persian-graphic-design) (پوستر مدرن) | M: flat shapes, drawn lettering with alt text | culture, events | G |

Dark mode, high contrast, a lite (low-data) mode and motion level are switches across all looks. They are not counted as styles.

## Give owners six choices, not a blank canvas

Mature builders share one shape: global style settings, then pages made of ordered sections, with a ready colour scheme picked per section. Shopify does this with palettes and schemes ([Shopify](https://help.shopify.com/en/manual/online-store/themes/theme-structure/color-scheme)), and Squarespace turns five colours into ten section themes ([Squarespace](https://support.squarespace.com/hc/en-us/articles/205815278-Changing-colors)). WordPress 7.0 now defaults to editing content only in patterns, so users cannot break the structure by accident ([WordPress](https://make.wordpress.org/core/2026/03/15/pattern-editing-in-wordpress-7-0/)). Users often complain that changing a Wix template means starting again ([Capterra](https://www.capterra.com/p/169007/Wix/reviews/)). KarBaft can answer that directly: **changing the look never deletes content**.

| Owner choice | What the owner sees | What the system does |
|---|---|---|
| 1. Industry kit | "Dental clinic", "shop", "lawyer" | Builds on industry packs: pages, section order, variants, look, sample Persian text |
| 2. Look | About 12 previews using their own content | Applies a token preset or motif pack |
| 3. Brand colour | One or two colours, or from the logo | Generates 4–6 schemes and blocks unreadable contrast; owner picks one per section |
| 4. Font pair and density | 3–6 pairs; compact, normal, airy | Loads self-hosted, trimmed fonts |
| 5. Section variant | 2–4 layouts per section | Same content fields, so switching loses nothing |
| 6. Motion | None, calm, lively | Sets one motion preset; the visitor's reduced-motion setting wins |

Around these, give live phone preview, undo, draft and publish, history, and reset per section or site. Phone layout should be automatic; allow only "hide on phone", image focus point and a phone variant. AI should work **through the same controls**: write or fix text, suggest sections and schemes, and check contrast, alt text and empty sections before publishing. It always shows a preview, asks for approval and never invents business facts. Your spec already requires the agent to compose catalog entries and never write code.

**Colour** should be calculated in OKLCH, a colour model that keeps lightness even, and sent to the browser as fixed values so old phones still read them. **Motion** should feel short, usually 100–500 ms ([NN/g](https://www.nngroup.com/articles/animation-duration/)), play once, and never hide body text while it loads ([NN/g](https://www.nngroup.com/articles/scroll-animations/)). Calm means hover, press and page transitions. Lively adds scroll reveals, staggered cards and user-controlled carousels.

For fonts, **Vazirmatn** (body) and **Estedad** (headings) are free under the OFL licence and variable, meaning one file holds many weights ([Vazirmatn](https://github.com/rastikerdar/vazirmatn/blob/HEAD/OFL.txt), [Estedad](https://github.com/aminabedi68/Estedad)). Sahel and Parastoo are also OFL ([Sahel](https://github.com/rastikerdar/sahel-font), [Parastoo](https://github.com/rastikerdar/parastoo-font)). The Arabic subset of Vazirmatn is about 46 KB ([Fontsource](https://www.npmjs.com/package/@fontsource-variable/vazirmatn)). Do not bundle IRANSans without a purchased licence ([note](https://github.com/akiarostami/iransans)).

## Features: ship the useful ones, make the showy ones optional

Awwwards scores design 40%, usability 30%, creativity 20% and content 10% ([Awwwards](https://www.awwwards.com/about-evaluation/)). No source showed that awards measure sales. A studio that sells such sites measured 12 recent winners at **1.4 to 20.9 MB on first load** ([Dappasol](https://dappasol.com/guides/award-winning-websites/)). Copy their typography and restraint, not their weight.

The evidence on harm is clear. Taking over the scroll confuses people ([NN/g](https://www.nngroup.com/articles/scrolljacking-101/)), auto-moving carousels annoy them ([NN/g](https://www.nngroup.com/articles/auto-forwarding/)), and endless scroll makes items hard to find again ([NN/g](https://www.nngroup.com/articles/infinite-scrolling-tips/)). On the helpful side, shoppers need to see which filters are on ([Baymard](https://baymard.com/blog/how-to-design-applied-filters)). One vendor case study reports doubled conversion with prerendering (loading the next page early) ([web.dev](https://web.dev/case-studies/rayban-speculation-rules)); it works in Chromium browsers and uses extra mobile data. 3D and AR figures, such as 27% more orders, compare people who chose to use them with people who did not, so they do not prove cause ([Shopify](https://www.shopify.com/case-studies/rebecca-minkoff)).

Verdicts: **Core** = in the standard blocks, **Option** = owner or kit can turn it on, **Later** = only for a real customer need, **No** = do not build. Script sizes are our estimates or whole-library gzip sizes ([Bundlephobia](https://bundlephobia.com/)). "CSS" means no script.

### Scroll, type and visual effects

| Feature | How to build | Verdict |
|---|---|---|
| Scroll reveal once | CSS `animation-timeline: view()` | Option |
| Pinned step-by-step story | `position: sticky`, small observer, about 1 KB | Option |
| Sticky stacking cards | CSS sticky | Option |
| Reading progress bar | CSS `scroll()` timeline | Option |
| Cross-page image morph | CSS view transitions | Core |
| Parallax | CSS scroll timeline, off for reduced motion | Later |
| SVG path or map drawing | `stroke-dashoffset` | Later |
| Image-sequence product turn | canvas, many MB of frames | Later |
| Sticky grid zoom | GSAP-style code, about 33 KB | No |
| Full-screen scroll-jacking; horizontal hijack | pinned script | No |
| Smooth inertial scroll | Lenis, 6 KB | No |
| Endless loop gallery | script, footer becomes unreachable | No |
| WebGL page curtain | Three.js, about 180 KB | No |
| Intro loader | 0–2 KB, delays content | No |
| Large display headline | CSS `clamp()` | Core |
| Bento and editorial grids | CSS grid | Core |
| Brand palette, dark mode | CSS variables | Core |
| Variable-font weight on hover or scroll | CSS plus font file | Option |
| Kinetic words or lines | CSS or under 5 KB; never letters | Option |
| Glass surfaces; slow gradient background | CSS; pause when off screen | Option |
| Ticker | CSS with pause button, moves left to right | Option |
| Background video | native video, still image on phones | Later |

### Touch, play and 3D

| Feature | How to build | Verdict |
|---|---|---|
| Button and state feedback | CSS | Core |
| Second product photo, swipe with dots | CSS | Core |
| Before/after slider | range input plus `clip-path`, 0.5 KB | Option |
| Number counters with Persian digits | 0.5 KB | Option |
| Success confetti or check | canvas-confetti, 4 KB, on action only | Option |
| 3D tilt or glow cards | 0.5 KB, not on touch | Option |
| Hover image distortion | CSS; tap equivalent | Later |
| Rive or Lottie vector animation | 62–77 KB plus assets | Later |
| Custom cursor; magnetic buttons | 1–2 KB, useless on touch | No |
| Ambient sound; physics toys; game-like navigation | heavy and slows the task | No |
| 3D product viewer; AR in room | model-viewer, about 73 KB plus 3D engine and models, on tap | Later |
| Configurator with live price | layered images, 2–5 KB | Option (shops) |
| Real-time 3D hero; virtual showroom; 3D gallery | Three.js or OGL on tap, still image first | Later |
| Activity globe | static SVG, or 7 KB library | No |
| Live availability, stock or price | server events or fetch, 1 KB | Option |
| Data charts | SVG drawn by Rust | Option |
| Try-the-product demo | custom per product | Later |

### Navigation, content and commerce

| Feature | How to build | Verdict |
|---|---|---|
| Sticky header and section menu | CSS | Core |
| Full-screen or mega menu | native dialog or popover, 0–2 KB, opens from right | Core |
| Skeleton loading | CSS | Core (dashboard, slow panels) |
| Prerender next page | Speculation Rules | Option |
| Load more, not endless scroll | 1 KB, keeps position | Core |
| Carousel the user controls | CSS scroll-snap; Embla, 7 KB | Core |
| Auto-advancing hero carousel | none | No |
| Image zoom gallery | dialog 2 KB, or PhotoSwipe 17 KB on tap | Core |
| Thumbnail expands to detail | view transitions | Option |
| Instant search; command palette | server search about 3 KB; normalise Persian ی and ک | Option / Later |
| Filters with visible chips; sort and price range | server pages with URL parameters, 2 KB | Core |
| Variant and colour swatches (the glaze demo) | labelled swatches swap images, 1 KB | Core |
| Sticky buy bar; slide-in mini cart | sticky CSS; dialog 2 KB | Core |
| Quick view | dialog; visual goods only ([Baymard](https://baymard.com/blog/ecommerce-quick-views)) | Option |
| Product comparison | table, two items on phones; users struggle with it ([Baymard](https://baymard.com/ecommerce-design-examples/39-comparison-tool)) | Later |
| Guided "which one?" quiz | server steps, 3 KB | Option |
| Multi-step booking with live summary | forms 3 KB, Jalali calendar | Core |

### Integrations and enhancements

Iranian builders compete on payments, instalments, marketplace feeds and setup help, and their public pages say little about design control ([Portal](https://www.portal.ir/packages), [Mixin](https://mixin.ir/pricing), [Wepido](https://wepido.ir/Plans.aspx)). This looks like KarBaft's opening, but no one has tested their editors by hand.

| Integration or enhancement | How to build | Priority |
|---|---|---|
| Payments | Zibal, verified on the server ([Zibal](https://help.zibal.ir/ipg/)) | Core |
| SMS for codes and orders | Kavenegar plus second gateway; templates need approval | Core |
| Persian basics | Jalali dates, Persian digits, toman display, mixed-direction text | Core |
| Location | still map image plus Neshan and Balad links; live map on tap with Leaflet (43 KB) and self-hosted [Protomaps](https://github.com/protomaps/basemaps/blob/HEAD/LICENSE.md) tiles | Core / Option |
| Chat | Bale or WhatsApp link, no script; own chat module later | Core / Later |
| Video | native player with poster; ArvanCloud or Aparat behind click-to-load | Option |
| Trust and tax | eNamad badge; سامانه مودیان e-invoices for commerce (rules not researched) | Core for shops |
| Sales channels | Torob and Emalls feeds, SnappPay/TorobPay instalments, card-to-card, marketplace import | Later |
| Business data blocks | services, prices, staff, hours, gallery: edit once, show everywhere | Core |

One payment risk matters for architecture. From 15 Shahrivar 1405, Shaparak accepts payment requests only from registered server IPs, **at most 5 per gateway** ([Zarinpal](https://www.zarinpal.com/blog/%D8%AB%D8%A8%D8%AA-ip-%D8%AF%D8%B1-%D8%AF%D8%B1%DA%AF%D8%A7%D9%87-%D9%BE%D8%B1%D8%AF%D8%A7%D8%AE%D8%AA-%D8%B2%D8%B1%DB%8C%D9%86%D9%BE%D8%A7%D9%84/)). Route payments through a few fixed addresses, and check how on-premise boxes with changing IPs will work. Confirm the rule with Zibal.

## Raise the budget in three measured tiers

The speed pass mark should not change with the tier: main content visible within **2.5 s**, response to a tap within **200 ms**, and layout shift at most **0.1**, for 75% of visits ([web.dev](https://web.dev/articles/vitals)). For comparison, Shopify asks theme makers to keep bundled script at 16 KB or less ([Shopify](https://shopify.dev/docs/storefronts/themes/best-practices/performance)). The tiers below are a proposal. Sizes are compressed, first view, on a phone, and count **all automatic script**, not only decoration.

| Tier | Auto JavaScript | CSS | Fonts | Total first load | Allows |
|---|---|---|---|---|---|
| Calm | ≤ 10 KB | ≤ 30 KB | ≤ 60 KB | ≤ 350 KB | CSS motion, transitions, tiny behaviours |
| Lively (default) | ≤ 35 KB | ≤ 50 KB | ≤ 110 KB | ≤ 800 KB | Embla, small animation helpers |
| Showcase | ≤ 100 KB | ≤ 70 KB | ≤ 150 KB | ≤ 1.5 MB | one signature effect, loaded after the main content |

Heavy parts load only on tap or when scrolled into view, each with a still fallback and its own cap: map 350 KB, 3D 300 KB plus model, video player 60 KB. Each catalog entry should declare its script and CSS size; the server adds them per page, warns the owner, and CI (the automatic test run) fails above the cap. Never fade in the main image or headline from invisible. Real Iranian network data was not found, so test on a cheap phone profile and collect your own speed figures from live sites.

**Old phones are manageable.** Chrome 138 is the last version for Android 8 and 9 ([Chromium](https://groups.google.com/a/chromium.org/g/chromium-dev/c/vEZz0721rUY)). Android 9 or older is about 4.5% of Iran's Android phones ([StatCounter](https://gs.statcounter.com/android-version-market-share/mobile/iran)). Container queries, OKLCH, view transitions, popover and scroll-driven animation all work there ([web-features](https://unpkg.com/web-features/data.json)). Design for Chrome 111 and later, and treat newer features as extras. Pages are complete HTML, so a missing animation only means a still page.

For libraries, use Motion's small entry (3.6 KB for `animate`, measured locally) and Embla (MIT, RTL support, [6.9 KB](https://bundlephobia.com/package/embla-carousel)). Avoid GSAP: its licence restricts no-code visual animation tools that compete with Webflow ([GSAP](https://gsap.com/community/standard-license/)). Avoid ApexCharts, which needs a paid licence for this kind of product ([ApexCharts](https://apexcharts.com/license/oem/)). Copy code from MIT sources such as [Bits UI](https://github.com/huntabyte/bits-ui/blob/HEAD/LICENSE) and [shadcn-svelte](https://github.com/huntabyte/shadcn-svelte/blob/HEAD/LICENSE.md). Use [Svelte Bits](https://github.com/DavidHDev/svelte-bits/blob/HEAD/LICENSE.md) and [Aceternity](https://ui.aceternity.com/licence) only as visual ideas.

## Build in four phases

| Phase | Build | Done when |
|---|---|---|
| 0. Decide and measure | Record the new tiers as a founder decision replacing the 2 KiB rule; add size fields and the CI check; save the demo in the repo and re-measure it | A page over its cap fails the build |
| 1. Owner basics | Six choices, about 12 starred looks (bento as a layout), content-safe switching, undo and history, core commerce and booking features, calm and lively motion | Trial owners build and change a site without help |
| 2. Iranian identity | Motif engine; grow tile, girih and Orosi with garden, carpet, illumination, Qajar and more, each tied to a kit; option features | A designer or native user approves each pack on a phone |
| 3. Showcase | Configurator, 3D viewer, one signature effect per page, self-hosted maps, AI suggestions through the same controls | A named customer needs it and the page still passes speed |

Looks have a test cost. The current rule renders every entry in three brands, light and dark, two widths and two motion levels. If all 56 looks were crossed with about 25 blocks, two modes, two widths and two motion levels, that is **11,200 screenshots**; 12 looks give 2,400. Test each new look on a few sample pages, and keep the full matrix for blocks.

## What not to build

| Do not build | Why |
|---|---|
| 56 separate themes | Same settings copied many times; every block change must be checked everywhere |
| Free drag-anywhere canvas, per-element colours, per-breakpoint editing | Breaks phone and RTL layouts and contrast; hard for non-designers |
| Owner-facing CSS classes, variables or custom code | More support work and broken sites; keep expert tools for developers |
| Unlimited AI layout or code generation | Wix users and reviewers report shifted layouts and repeated designs ([review](https://www.busigner.com/post/wix-harmony-review-limitations)) |
| Scroll-jacking, auto carousels, intro loaders, sound, custom cursors | Evidence of harm for the first two; the others add cost with no evidence of benefit |
| Letter-by-letter Persian animation, letter spacing, fake italics | Breaks or damages Persian script |
| A third-party app store or chat widgets by default | Adds uncontrolled script and conflicts with the build-in-house rule |
| Foreign fonts, CDNs or analytics | Project rule: they can be filtered in Iran |
| Timeline animation editor, A/B testing | Large effort, little value for small sites at this stage |

## Conclusion

The main lesson is that variety and safety do not conflict if variety lives in data. Looks, motif packs and layouts can multiply while content, accessibility and speed rules stay fixed. The clearest space to be different is not more effects. It is **good Persian typography, honest Iranian motifs and business sections that work**, with a promise that changing the design loses nothing.

Three questions remain open. Do Iranian owners want Iranian ornament, or do they prefer a plain modern look? Which Chrome versions and in-app browsers, such as Bale's, do their visitors use? And how do Portal and Mixin editors really work? Five or six trial owners, first-party site logs and two competitor trial accounts would answer these before Phase 2.
