# Visual web design styles for a Persian-first (RTL) small-business builder (late 2026)

## What is the catalog of about 50 styles, grouped into families?

### Takeaway
56 styles in 9 families, 13 of them Iranian-rooted. The names are mostly established; the token recipes, industry fits, risk notes and RTL verdicts are design judgement by the researcher, not sourced facts.

### Cited Findings
- 2026 trend pieces list kinetic/variable type, broken/organic grids, mature glassmorphism, 3D/immersive, micro-interactions, bold "dopamine" colour and accessibility-first design. — [Envato Elements](https://elements.envato.com/learn/web-design-trends)
- Figma's 2026 list adds vibrant palettes, dark mode, neumorphism, retrofuturism, maximalism, collage, neo-brutalism, gamified design and sustainable web design. — [Figma](https://www.figma.com/resource-library/web-design-trends/)
- Neobrutalism: high contrast, blocky layouts, bold colours, thick borders, hard shadows; NN/g advises 2–3 colours and a contrast check. — [NN/g](https://www.nngroup.com/articles/neobrutalism/)
- Frutiger Aero is a glossy skeuomorphic look (bubbles, skies, green/blue/white); a 2026 "Neo-Aero" revival is reported. — [Wikipedia](https://en.wikipedia.org/wiki/Frutiger_Aero), [Fast Company](https://www.fastcompany.com/91651654/what-is-frutiger-aero-and-why-is-the-internet-so-obsessed-with-it)
- Orosi are Persian lattice windows with coloured glass, used to control daylight and solar gain; the practice is linked to the Safavid and especially Qajar eras. — [Journal of Daylighting paper](https://solarlits.com/jd/pdf/12-441.pdf); a contemporary Tehran building reuses the motif: [Dezeen, Orsi Khaneh](https://www.dezeen.com/2016/05/20/keivani-architects-orsi-khaneh-apartment-block-tehran-iran/amp/)
- Ayeneh-kari is Iranian mirror-work: cut mirrors in geometric, calligraphic or foliage forms. — [Wikipedia](https://en.wikipedia.org/wiki/Ayeneh-kari)
- Girih means "knot"; five girih tiles generate Islamic strapwork patterns. — [Wikipedia](https://en.wikipedia.org/wiki/Girih)
- Haft-rang ("seven colour") tiles are painted directly on the tile; Qajar Shiraz work is known for flower-and-bird (gol-o-morgh) motifs. — [World History Encyclopedia](https://www.worldhistory.org/Persian_Seven-Colored_Tiles/) (seen via search; direct check returned 403)
- Saqqakhaneh (1950s–60s Iranian modern art) mixes modernism with calligraphy, talismans, astrolabes, the hand motif and coffee-house painting. It is a fine-art school, not a web style. — [Wikipedia](https://en.wikipedia.org/wiki/Saqqakhaneh_movement)

### Inferences
**How to read the tables.**
- Tokens: C colour, T type, S shape, D depth, X texture, M motion. All token recipes are proposals.
- Build: **CSS** = pure CSS (plus inline SVG/small assets); **S** = small script; **H** = heavy script (WebGL/3D/large libraries).
- RTL: **G** works as is with a Persian font; **A** needs adaptation; **B** core device breaks in Persian script and must be replaced.
- Ref: the link was checked to resolve (HTTP 200) on 2026-12-17 unless marked. A link shows the school or motif; it does not prove the page is a good web implementation. "—" = no verified example (unverified).

**Family 1: Clean / system (engine: "Base")**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 1 | Minimal / مینیمال | Few elements, much space | C near-mono + 1 accent; T one sans, 2 weights; S small radius; D none; X none; M fades | clinics, consultants, studios | [wiki](https://en.wikipedia.org/wiki/Minimalism_(computing)) | CSS | pale grey text contrast | G |
| 2 | Swiss / International / سبک سوئیسی | Strict grid, asymmetry, big sans | C white/black/red; T neo-grotesk, large scale; S square; D flat; X none; M none | architects, B2B, education | [wiki](https://en.wikipedia.org/wiki/International_Typographic_Style) | CSS | low | A (mirror grid; no all-caps or tracking; hierarchy by size/weight) |
| 3 | Flat / تخت | Solid fills, simple icons | C bright solids; T sans; S light radius; D none | services, apps | [wiki](https://en.wikipedia.org/wiki/Flat_design) | CSS | weak button affordance | G |
| 4 | Material-like / متریال | Tonal palettes, elevation | C tonal from seed; T sans scale; S medium-large radius; D layered shadow; M ripple/easing | dashboards, shops | [m3.material.io](https://m3.material.io/) | CSS/S | generic look | G |
| 5 | Civic plain / رسمی و ساده | Public-service clarity | C black/white/blue + focus yellow; T large body; S square; D none | government-like services, clinics, schools | [GOV.UK DS](https://design-system.service.gov.uk/) | CSS | lowest; best low-bandwidth default | G |
| 6 | Soft SaaS / نرم و مدرن | Pastel washes, rounded cards | C pale gradients; T geometric sans; S 16–24px radius; D diffuse shadow | software, courses | — | CSS | sameness | G |
| 7 | Dark premium / تیره‌ی لوکس | Dark surfaces, glowing accent | C near-black + 1 accent; T light-on-dark sans; D tonal layers, glow; M subtle | tech, gyms, barbers, auto | — | CSS | halation, thin text | G |

**Family 2: Editorial / type-led (engine: "Type")**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 8 | Editorial magazine / مجله‌ای | Columns, pull quotes, serif-like headlines | C paper + ink; T Naskh headline + sans; S square; X hairlines | media, lawyers, publishers | [Siteinspire](https://www.siteinspire.com/websites) | CSS | long measure on phones | A (drop caps are weakly specified; drop them) |
| 9 | Big-type typographic / تایپوگرافیک | Headline is the hero | C 2–3 flat; T display 10–18vw; S none | agencies, events, fashion | [Siteinspire "Typographic"](https://www.siteinspire.com/websites) | CSS | overflow, CLS from font swap | G (Persian display faces suit it; no tracking) |
| 10 | Kinetic type / تایپ متحرک | Text moves, stretches, reveals | C high contrast; T variable font; M scroll/hover | agencies, launches, music | [wiki](https://en.wikipedia.org/wiki/Kinetic_typography) | CSS/S | motion sensitivity | **B** for per-letter splitting (breaks joining); animate words/lines |
| 11 | Monospace / technical / فنی | Code-like labels, tables | C mono + signal colour; T monospace; S 1px rules | dev, engineering, surveying | — | CSS | readability | **B** as monospace look (Persian joining resists fixed width); substitute tabular digits + rules |
| 12 | Luxury serif / لوکس | Thin serif, huge imagery | C ivory/black/gold; T high-contrast serif; S sharp; M slow fade | jewellery, hotels, perfume | [Awwwards "Luxury"](https://www.awwwards.com/websites/) | CSS | hairline contrast, heavy photos | A (no thin tracked caps; use elegant Naskh) |

**Family 3: Grid / layout**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 13 | Bento / چیدمان بنتو | Modular cards of mixed size | C tinted cards; S large radius, even gaps; D soft | product features, menus, portfolios | [bentogrids.com](https://bentogrids.com/) | CSS | reading order on mobile | G (grid mirrors) |
| 14 | Broken / organic grid / شبکه‌ی شکسته | Overlaps, offsets | C free; S irregular; M drift | studios, fashion | [Envato examples](https://elements.envato.com/learn/web-design-trends) | CSS | DOM vs visual order | A |
| 15 | Poster / full-bleed / پوستری | One big image or block per screen | T huge; S edge to edge | restaurants, events, real estate | — | CSS | image weight | G |
| 16 | Card catalogue / فروشگاهی | Dense product tiles, sticky actions | C white + accent; S 8–12px; D light | shops, mobile stores | — | CSS | clutter, image weight | G |
| 17 | Horizontal gallery / گالری افقی | Side-scrolling showcase | M scroll-snap | portfolios, tourism | [Awwwards "Horizontal Layout"](https://www.awwwards.com/websites/) | CSS/S | keyboard and discoverability | A (scroll direction and arrows) |

**Family 4: Depth / material (engine: "Surface")**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 18 | Glassmorphism / شیشه‌ای | Frosted translucent panels | C vivid backdrop; S rounded; D blur + 1px edge | tech, beauty | [wiki](https://en.wikipedia.org/wiki/Glassmorphism) | CSS | contrast over moving backdrop; GPU cost on cheap phones | G |
| 19 | Liquid glass / شیشه‌ی مایع | Refracting, lens-like glass | as 18 + refraction, specular; M fluid | premium tech demos | [Apple](https://developer.apple.com/documentation/technologyoverviews/liquid-glass) | CSS+SVG/H | refraction mostly Chromium-only; heavy | G |
| 20 | Neumorphism / نئومورفیسم | Same-colour extruded shapes | C one mid-light tone; D dual shadows | smart-home, calculators | [wiki](https://en.wikipedia.org/wiki/Neumorphism) | CSS | fails non-text contrast easily; do not offer as default | G |
| 21 | Claymorphism / خمیری | Puffy soft 3D | C pastels; S very round; D inner+outer shadows | kids, edtech, pet shops | [generator](https://hype4.academy/tools/claymorphism-generator) | CSS | childish; asset weight | G |
| 22 | Skeuomorphic / tactile / واقع‌نما | Real materials and controls | X leather/paper/metal; D bevels | crafts, cafés, music | [wiki](https://en.wikipedia.org/wiki/Skeuomorph) | CSS + images | texture weight | G |
| 23 | Frutiger Aero / Neo-Aero | Gloss, sky, water, bubbles | C blue/green/white; D gloss | kids, water, cleaning | [wiki](https://en.wikipedia.org/wiki/Frutiger_Aero) | CSS + images | contrast, images | G |
| 24 | Aurora / mesh gradient / گرادیان مه‌گون | Soft blurred colour fields | C 3–4 hues; X grain; M slow | startups, beauty, wellness | — | CSS | text contrast; animated blur drains battery | G |
| 25 | Immersive 3D / سه‌بعدی تعاملی | WebGL scenes, product spin | depth and camera motion | premium product, showcase | [lusion.co](https://lusion.co/), [landonorris.com](https://landonorris.com/) | H | very poor fit for weak networks; fallback needed | A |
| 26 | Parallax storytelling / روایت اسکرولی | Layers and chapters on scroll | M scroll-driven | tourism, brand story | [wiki](https://en.wikipedia.org/wiki/Parallax_scrolling) | CSS/S | motion sickness; needs reduced-motion | A (horizontal reveals mirror) |

**Family 5: Raw / anti-design**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 27 | Brutalism / بروتالیسم | Raw, default-HTML feel | C black/white/link blue; S square 1px | art, studios | [brutalistwebsites.com](https://brutalistwebsites.com/) | CSS | usability; very fast | A (mono cue lost) |
| 28 | Neo-brutalism / نئوبروتالیسم | Thick borders, hard shadow, loud colour | C 2–3 saturated; T heavy; S 2–4px border; D offset shadow | youth brands, cafés, courses | [NN/g](https://www.nngroup.com/articles/neobrutalism/) | CSS | contrast if colours clash; cheap to render | G (offset shadow must mirror) |
| 29 | Maximalism / dopamine / ماکسیمال | Dense, saturated, layered | many hues; T mixed display; X patterns | food, fashion, toys | [Figma](https://www.figma.com/resource-library/web-design-trends/) | CSS | overload, weight | A (limit fonts) |
| 30 | Collage / scrapbook / کلاژ | Cutouts, tape, torn paper, stickers | X paper; S irregular; D drop shadow | crafts, florists, events | [wiki](https://en.wikipedia.org/wiki/Collage) | CSS + images | images, reading order | G |
| 31 | Hand-drawn / دست‌نویس | Sketch lines, doodles | C ink + marker; T handwriting-like; S wobbly SVG | kids, tutors, home bakers | — | CSS/SVG | legibility | A (needs a Persian handwriting face; licence check) |
| 32 | Risograph / print / چاپ ریسو | Spot inks, grain, misregistration | C 2 inks; X grain, halftone | cafés, galleries, bookshops | [wiki](https://en.wikipedia.org/wiki/Risograph) | CSS | overprint lowers contrast | G |

**Family 6: Retro / era (engine: "Era" presets)**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 33 | Art Deco / آر دکو | Symmetry, sunbursts, gold | C black/gold/emerald; S stepped frames | hotels, jewellery, fine dining | [wiki](https://en.wikipedia.org/wiki/Art_Deco) | CSS/SVG | thin lines | G (symmetric) |
| 34 | Art Nouveau / آر نوو | Flowing botanical lines | muted earth; S curves | florists, salons | [wiki](https://en.wikipedia.org/wiki/Art_Nouveau) | SVG | ornament weight | G |
| 35 | Bauhaus / باوهاوس | Primaries and geometry | red/blue/yellow; circles, squares | design schools, furniture | [wiki](https://en.wikipedia.org/wiki/Bauhaus) | CSS | low | G |
| 36 | Memphis / ممفیس | Squiggles, clashing 80s shapes | bright + pattern | events, toys | [wiki](https://en.wikipedia.org/wiki/Memphis_Group) | CSS/SVG | noise | G |
| 37 | Mid-century modern / میانه‌قرن | Warm, simple organic forms | mustard/teal/walnut | furniture, cafés | [wiki](https://en.wikipedia.org/wiki/Mid-century_modern) | CSS | low | G |
| 38 | Y2K / کرومی ۲۰۰۰ | Chrome, bubble type, stars | silver/pink/blue; D gloss | fashion, beauty | [wiki](https://en.wikipedia.org/wiki/Y2K_aesthetic) | CSS + images | legibility | A (chrome display type needs Persian equivalent) |
| 39 | Vaporwave / Synthwave | Neon sunset, perspective grid | magenta/cyan/purple | gaming, music | [wiki](https://en.wikipedia.org/wiki/Synthwave) | CSS | contrast, glow | G |
| 40 | Cyberpunk HUD / سایبرپانک | Dark, neon, glitch panels | M glitch | game clubs, PC shops | [wiki](https://en.wikipedia.org/wiki/Cyberpunk) | CSS/S | flashing (seizure risk) | A (glitch must act on whole words) |
| 41 | Pixel / 8-bit / پیکسلی | Pixel art and stepped edges | limited palette | game shops, kids coding | [wiki](https://en.wikipedia.org/wiki/Pixel_art) | CSS | tiny text | **B** unless a Persian pixel face is verified (none verified) |
| 42 | Nature distilled / طبیعی و خاکی (incl. wabi-sabi, Japandi, solarpunk variants) | Earthy, tactile calm | clay/olive/sand; X grain; organic shapes | organic food, spas, farms, decor | [Japandi wiki](https://en.wikipedia.org/wiki/Japandi), [Solarpunk](https://en.wikipedia.org/wiki/Solarpunk) | CSS | low-contrast earth tones | G |
| 43 | Psychedelic 60s–70s / سایکدلیک | Warped type, vivid swirls | clashing warm hues | festivals, juice bars | [wiki](https://en.wikipedia.org/wiki/Psychedelic_art) | CSS/SVG | readability, vibration | A (warping damages Persian legibility) |

**Family 7: Iranian architecture and ornament (engine: "Motif": palette + SVG frame + pattern)**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 44 | Haft-rang tile / کاشی هفت‌رنگ | Painted polychrome tile, floral | turquoise/cobalt/yellow/white; S pointed-arch frames; X glaze | restaurants, tourism, sweets | [World History](https://www.worldhistory.org/Persian_Seven-Colored_Tiles/) (403 on direct check) | SVG/CSS | busy behind text | G |
| 45 | Girih geometry / گره‌چینی | Strapwork star lattices | 2–3 colours; line patterns; M line-draw | architecture, engineering, education | [wiki](https://en.wikipedia.org/wiki/Girih) | SVG | moiré on small screens | G |
| 46 | Orosi light / ارسی | Coloured-glass lattice and cast light | red/blue/amber/green on wood or plaster; S lattice grid; D light pools | boutique hotels, cafés, craft | [paper](https://solarlits.com/jd/pdf/12-441.pdf), [Orsi Khaneh](https://www.dezeen.com/2016/05/20/keivani-architects-orsi-khaneh-apartment-block-tehran-iran/amp/) | CSS/SVG | colour behind text | G |
| 47 | Mirror-work / آینه‌کاری | Faceted shimmering surfaces | silver/pale; facets; M faint glint | jewellery, wedding halls | [wiki](https://en.wikipedia.org/wiki/Ayeneh-kari) | CSS gradients | glare, noise; use as accent only | G |
| 48 | Brick and banna'i / آجرکاری و خط بنایی | Brick bonds, square Kufic | terracotta + turquoise inlay; square modules | builders, pottery, bakeries | [wiki](https://en.wikipedia.org/wiki/Banna%27i) | CSS/SVG | square Kufic is illegible as body or nav text | G (ornament only) |
| 49 | Persian garden / باغ ایرانی | Four-part symmetry, water axis, cypress | green/turquoise/sand; quadrant grid | gardens, real estate, lodges | [wiki](https://en.wikipedia.org/wiki/Persian_gardens) | CSS/SVG | low | G |

**Family 8: Iranian book, textile and modern schools**

| # | Style / Persian | Description | Tokens | Fits | Ref | Build | Risk | RTL |
|---|---|---|---|---|---|---|---|---|
| 50 | Nastaliq calligraphic / نستعلیق | Calligraphy as hero | ink on paper, gold; T Nastaliq headings only | culture, poetry, music, stationery | [wiki](https://en.wikipedia.org/wiki/Nastaliq), [Noto Nastaliq Urdu](https://fonts.google.com/noto/specimen/Noto+Nastaliq+Urdu) (Urdu-oriented; Persian suitability unverified) | CSS + font/SVG | large font, tall line box, small-size legibility | G, native; subset or use SVG titles |
| 51 | Illumination and miniature / تذهیب و نگارگری | Framed margins, gold, flat scenes | lapis/gold/vermilion; ornate borders | publishers, gifts, heritage tours | [illumination](https://en.wikipedia.org/wiki/Illuminated_manuscript), [miniature](https://en.wikipedia.org/wiki/Persian_miniature) | SVG + images | image weight, rights to artwork | G |
| 52 | Carpet, kilim and termeh / فرش، گلیم، ترمه | Woven motifs and borders | madder/indigo/ivory; stepped geometry or paisley; X weave | carpet, textile, handicraft | [kilim](https://en.wikipedia.org/wiki/Kilim), [termeh](https://en.wikipedia.org/wiki/Termeh), [carpet](https://en.wikipedia.org/wiki/Persian_carpet) | CSS/SVG | pattern noise | G |
| 53 | Ghalamkar / قلمکار | Block-printed cloth | terracotta/black/indigo on cream; print grain | cafés, craft, clothing | — (the only page checked, [Kalamkari](https://en.wikipedia.org/wiki/Kalamkari), covers the Indian craft; Isfahan ghalamkar unverified) | CSS/SVG | low | G |
| 54 | Qajar / قاجاری | Ornate portraits, flower-and-bird | rose/green/gold; oval frames | salons, confectionery, teahouses | [wiki](https://en.wikipedia.org/wiki/Qajar_art) | SVG + images | rights, weight | G |
| 55 | Saqqakhaneh / سقاخانه | Modernist collage of folk symbols and script | earth/black/gold; X rubbed; layered signs | galleries, designers | [wiki](https://en.wikipedia.org/wiki/Saqqakhaneh_movement) | CSS + SVG | religious imagery needs care; script as texture must be hidden from screen readers | G |
| 56 | Iranian modern poster / پوستر مدرن ایرانی | Bold flat shapes with expressive lettering (e.g. Momayez's generation) | 2–4 flat colours; hand lettering | culture, events, bookshops | [RGD article](https://rgd.ca/articles/a-journey-through-tradition-and-modernity-in-persian-graphic-design), [Momayez](https://en.wikipedia.org/wiki/Morteza_Momayez) | CSS + SVG | lettering as images needs alt text | G |

**Family 9 (cross-cutting modes, not counted):** dark/light, high contrast, lite/low-bandwidth, motion calm/lively.

### Gaps
- No verified live Persian website example was found for any of the Iranian-rooted styles.
- Many rows lack a web-implementation example; several refs are encyclopaedia pages for the school or motif.
- Industry fits and risk levels are not backed by user testing.

## Which styles are well documented and award-visible (Awwwards, CSSDA, FWA, Godly, Siteinspire, Land-book)?

### Takeaway
Galleries expose only a few style-like filters (minimal, typographic, grid/unusual layout, retro, flat, 3D, parallax, colourful, luxury). Most "-morphisms", era styles and all Iranian styles have no gallery filter I could verify.

### Cited Findings
- Awwwards has no style filter; its tag filters include Minimal, Clean, Colorful, Flat Design, Retro, 3D, Animation, Parallax, Typography, Storytelling, Horizontal Layout, Unusual Navigation and Big Background Images; categories include Luxury, Experimental and Fashion. — [Awwwards](https://www.awwwards.com/websites/)
- Siteinspire's "popular categories" include Typographic, Minimal, Grid Layout, Unusual Layout, Photography, Portfolio and E-Commerce (the list seen may be incomplete). — [Siteinspire](https://www.siteinspire.com/websites)
- godly.website now answers with a 301 to recent.design, whose filters are by medium (Web, Interface, Branding, Motion, Illustration, Posters, Print), not by style. — [godly.website](https://godly.website/), [recent.design](https://recent.design/)
- An Iranian agency, Dokmeh, has an Awwwards Honorable Mention page. — [Awwwards](https://www.awwwards.com/sites/dokmeh-agency-2)
- Trend-article examples (not awards): Lusion and MindMarket for micro-interaction, Lando Norris for 3D, Sutéra and Beaucoup Studio for broken grids, Jitter for kinetic type. — [Envato](https://elements.envato.com/learn/web-design-trends)

### Inferences
- "Best documented" set: minimal, Swiss, typographic, editorial, neo-brutalism (NN/g), brutalism (dedicated gallery), bento (dedicated gallery), glass/liquid glass (vendor docs), 3D/immersive, kinetic type, retro/Y2K, Frutiger Aero.
- The Envato article cites "Fluid Glass" (fluid.glass) as a glassmorphism example; the page title there is an architectural glazing company, so inspect it visually before reusing it as a reference.
- Award galleries reward motion- and 3D-heavy work that suits poor mobile networks badly; do not use award visibility to pick defaults (judgement).

### Gaps
- CSSDA and FWA were not checked at all.
- Land-book returned HTTP 403, so its filters are unverified.
- No per-style award counts were obtained; no style can be called "award-winning" from this research.
- No Persian RTL award nominee was identified; whether Dokmeh's awarded site is Persian/RTL is unverified.

## Which are really parameter variations of one another (so they can be one theme engine)?

### Takeaway
Most of the catalog is one token set with different values. A practical design is one layout/component layer plus a few optional "effect modules", not 56 themes.

### Cited Findings
- Neo-brutalism differs from brutalism mainly in being more colourful and orderly. — [NN/g](https://www.nngroup.com/articles/neobrutalism/)
- Plain `backdrop-filter` blur is broadly supported, while SVG refraction through it works mainly in Chromium, so liquid glass is a progressive-enhancement layer on glass (practitioner sources, not official compatibility data). — [Frontend Masters](https://frontendmasters.com/blog/liquid-glass-on-the-web/), [DEV](https://dev.to/devyatov/liquid-glass-on-the-web-6-ways-to-build-it-with-css-and-svg-3m07), [WebKit bug](https://bugs.webkit.org/show_bug.cgi?id=313914)
- Scroll-driven animations: reported as on by default in Firefox 159 and hence Baseline newly available; caniuse's snapshot still showed Firefox unsupported (through v155), probably stale. — [InfoQ](https://infoq.com/news/2026/12/firefox-159-scroll-animations), [caniuse](https://caniuse.com/wf-scroll-driven-animations)

### Inferences
- **Engine A, "Surface tokens" (CSS variables only):** rows 1–9, 12, 16, 18, 20–21, 24, 27–28, 35, 37, 42. Axes: palette (derived from one seed), radius, border width, shadow model (none / soft / hard-offset / dual / inset / blur), type pair, type scale, density, texture (none / grain / paper), motion preset.
- Variation clusters: minimal ↔ Swiss ↔ civic plain ↔ flat; brutalism ↔ neo-brutalism; glass ↔ liquid glass ↔ Frutiger Aero; neumorphism ↔ claymorphism (shadow model); Y2K ↔ vaporwave/synthwave ↔ cyberpunk (neon palette + gloss/glow); nature distilled ↔ wabi-sabi ↔ Japandi ↔ solarpunk; Art Deco ↔ Art Nouveau ↔ Qajar (frame and ornament set).
- **Engine B, "Motif packs":** rows 33–36 and 44–56 = palette + SVG border/arch frame + tiling pattern + divider + heading face. One component set serves all 13 Iranian styles.
- **Layout variants (independent of skin):** bento, broken grid, poster, card catalogue, horizontal gallery. Offer as a second axis, so style × layout gives variety without new themes.
- **Separate modules (real extra code):** 3D, parallax/scrollytelling, kinetic type, liquid-glass refraction. Keep them optional and off by default. The project's existing limit of about 2 KiB gzipped decorative JS per public page (FD-27) rules out "heavy" styles there.
- Suggested first release (about 12, judgement): civic plain, minimal, soft SaaS, dark premium, editorial, bento, neo-brutalism, nature distilled, luxury, haft-rang, Orosi, girih.

### Gaps
- Not checked against the karbaft UI catalog spec or code; engine fit is conceptual.
- Cross-document view transitions support in Safari/Firefox was not confirmed.

## Which work well right-to-left with Persian script, and which break?

### Takeaway
Colour, shape, depth and ornament styles carry over cleanly. Styles that depend on letter tracking, per-letter animation, all-caps, monospace or pixel type, or Latin-only display faces break or need a Persian substitute.

### Cited Findings
- CSS Text 3 §7.2.1: if a user agent cannot letter-space cursive text without breaking connections, it "must not apply spacing between any pair of that script's typographic letter units at all". — [W3C CSS Text 3](https://www.w3.org/TR/css-text-3/)
- Arabic-script stretching does not correspond to letter-spacing in other scripts; kashida extends the joins and overuse gives uneven colour. Naskh is the usual typographic default; Nasta'liq remains the preferred style for Persian in Iran. — [W3C ALReq](https://www.w3.org/TR/alreq/)
- Gaps: browser justification of Arabic script relies only on inter-word spacing; italic/oblique slant direction cannot be adequately controlled; initial-letter styling is under-specified; there is no working Nastaliq generic fallback (`generic(nastaliq)` is specified but unsupported). Underline offset is now fixed. — [W3C Arabic and Persian gap analysis](https://www.w3.org/TR/alreq-gap/)
- Vazirmatn is OFL 1.1 with a variable weight axis 100–900. — [GitHub](https://github.com/rastikerdar/vazirmatn)
- Lalezar (a heavy display face) is OFL 1.1. — [Fontsource](https://fontsource.org/fonts/lalezar)
- Estedad is an Arabic-Latin text family listed as OFL 1.1. — [GitHub](https://github.com/aminabedi68/Estedad), [Launchpad](https://launchpad.net/fonts-estedad)

### Inferences
- **Break (B):** per-letter kinetic type (row 10), monospace/technical (11), pixel (41). Also any tracked uppercase eyebrow label, synthetic italic emphasis, drop caps, and outline or gradient effects applied letter by letter.
- **Adapt (A):** Swiss, editorial, luxury, broken grid, horizontal gallery, 3D, parallax, brutalism, maximalism, hand-drawn, Y2K, cyberpunk, psychedelic.
- **Best (G, strongest):** all Iranian styles, neo-brutalism, bento, Art Deco, Bauhaus, glass, nature distilled.
- Engine rules to enforce: `letter-spacing: 0` for Persian text; no `font-style: italic`; larger line-height than Latin; logical CSS properties; mirror directional shadows, arrows and horizontal motion; do not mirror logos, photos or clocks; self-host and subset fonts (no Google Fonts at runtime, per project rules).
- The Persian equivalent of Latin caps/tracking hierarchy is weight, size, colour and rules.
- Nastaliq should be for short headings or pre-outlined SVG only, with Naskh or sans body text.

### Gaps
- No browser testing was done; actual Safari/Chrome/Firefox behaviour with letter-spaced Persian is unverified.
- Persian pixel, monospace, handwriting and Nastaliq web fonts (and their licences and file sizes) were not researched.
- Estedad and Lalezar variable-font availability unverified.
- No Persian-user preference data on any style was found.
