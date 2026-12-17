# Owner design options in website builders (state as of 2026-12-17)

Method note for the report writer: several official help pages (help.shopify.com, shopify.dev, support.wix.com) returned HTTP 403 to page fetches, and portal.ir's course page returned 503. Claims cited to those hosts come from search-result summaries of the pages, not a full read; they are tagged [snippet]. Aggregator, affiliate or review-blog sources are tagged [secondary]. Untagged claims come from a fetched page. Prices are what the fetch returned on 2026-12-17; several vendor pages geo-priced in EUR.

## 1. Which levers does an owner actually have on each platform, and what is the underlying model?

### Takeaway
The mature section-based systems (Shopify, Squarespace, WordPress block themes) share one shape: a small global token layer (palette, color schemes, fonts, spacing, motion), then pages made of ordered sections holding blocks, with per-section choice of a predefined color scheme. Canvas tools (Framer, Webflow, Wix Studio, Elementor) add classes, variables, components and breakpoints, which buys freedom at the cost of learnability.

### Cited Findings

**Shopify (themes > templates > sections > blocks)**
- A template can hold up to 25 sections; a section accepts either theme blocks or section (app-defined) blocks, not a mixture; theme blocks can nest. [snippet] — [Shopify Help: sections and blocks](https://help.shopify.com/en/manual/online-store/themes/theme-structure/sections-and-blocks)
- Color schemes are defined in theme settings and picked per section/block via a scheme picker (only where the theme exposes it); up to 21 schemes. [snippet] — [Shopify Help: color schemes](https://help.shopify.com/en/manual/online-store/themes/theme-structure/color-scheme)
- June 2026: a new `color_palette` setting type gives merchants one editable grid of colors that sections and blocks can reference as defaults; color schemes keep working. [snippet] — [Shopify changelog: color palettes](https://shopify.dev/changelog/posts/color-palettes.md)
- Dynamic sources connect section/block settings to product, collection, blog, page, metafield and metaobject data; not available for general theme settings. [snippet] — [Shopify dev: dynamic sources](https://shopify.dev/docs/storefronts/themes/architecture/settings/dynamic-sources)
- Dynamic-source limits cited: 100 per JSON template, 50 per setting. Theme blocks can bind to the closest resource (e.g. `closest.product`). [snippet] — [Shopify dev: theme block dynamic sources](https://shopify.dev/docs/storefronts/themes/architecture/blocks/theme-blocks/dynamic-sources.md)
- App-provided blocks and embeds must be re-activated after changing the published theme. [snippet, via a search summary of Shopify help; secondary guide as carrier] — [fuelthemes](https://fuelthemes.net/change-shopify-theme-without-losing-content/)

**Squarespace (site styles + sections + Fluid Engine grid)**
- Site Styles has four areas: Fonts, Colors, Animations, Spacing. Fonts are chosen as packs, with base size and per-role styling (headings, paragraphs, buttons). [snippet] — [Squarespace: fonts](https://support.squarespace.com/hc/en-us/articles/206545327-Choose-and-style-your-site-s-fonts), [styling text](https://support.squarespace.com/hc/en-us/articles/360058574692-Styling-text)
- Colors: a five-color palette generates ten color themes; a theme is applied per section. [snippet] — [Squarespace: colors](https://support.squarespace.com/hc/en-us/articles/205815278-Changing-colors)
- Animations are a site-wide style option (subtle motion applied across the site). [snippet] — [Squarespace: style changes FAQ](https://support.squarespace.com/hc/en-us/articles/206544597-Style-changes-FAQ)
- Fluid Engine: mobile layout can be rearranged and blocks resized independently of desktop; content stays shared. [snippet] — [Squarespace: Fluid Engine](https://support.squarespace.com/hc/articles/6421525446541)

**WordPress block themes (theme.json + style variations + patterns)**
- WordPress 7.0 makes content-only mode the default for unsynced patterns and template parts: users edit content without seeing structural blocks; detaching a pattern restores full access; admins can opt out. — [Make WordPress Core: pattern editing in 7.0](https://make.wordpress.org/core/2026/03/15/pattern-editing-in-wordpress-7-0/) [snippet of a primary dev note]
- 7.0 also exposes style variations for patterns in content-only mode, and theme.json gained :hover/:focus/:active states. [snippet] — [same dev note](https://make.wordpress.org/core/2026/03/15/pattern-editing-in-wordpress-7-0/), [developer news April 2026](https://developer.wordpress.org/news/2026/04/whats-new-for-developers-april-2026/)
- Site Editor style edits are stored in the database and override theme.json; a chosen variation is copied into the site and stops tracking theme updates; customisations are tied to the active theme. [secondary] — [semicolonweb](https://semicolonweb.com/blog/theme-json-explained-block-theme)

**Elementor (WordPress page builder; V4 design system)**
- V4 adds variables and global classes: admins manage them, editors can apply but not edit. [snippet] — [Elementor blog: variables](https://elementor.com/blog/elementor-331-v4-alpha-variables-filters/) (alpha-era source)

**Framer**
- Levers include a canvas with breakpoints, components with variants, CMS collections, color styles, effects, and AI agents that generate/refine layout, typography, breakpoints, spacing and color; the agent can review a site pre-publish for contrast, typos, alt text, SEO and inconsistent styles. [snippet] — [framer.com/ai](https://framer.com/ai), [Framer updates: CMS components](https://www.framer.com/updates/cms-components)
- External agents (Claude Code, Cursor, Codex) can be connected. [snippet] — [framer.com](https://framer.com/?plan=pro)

**Webflow**
- Pricing page shows the lever set by tier: CMS, code components, site search, custom code, shared libraries, publishing permissions, plus add-ons for A/B testing/personalization (Optimize), analytics (Analyze) and localization (Localize). — [Webflow pricing](https://webflow.com/pricing)

**Wix (three editors in late 2026)**
- Harmony (launched January 2026, for self-creators) combines the AI agent Aria with freeform drag-and-drop; no custom site code. [snippet] — [Wix: about Harmony](https://support.wix.com/en/article/about-the-new-wix-harmony-editor), [Harmony vs Wix Editor](https://support.wix.com/en/article/wix-harmony-editor-the-difference-between-wix-editor-and-wix-harmony)
- Harmony sites cannot be moved to the classic Wix Editor or Studio Editor. [snippet] — [same](https://support.wix.com/en/article/wix-harmony-editor-the-difference-between-wix-editor-and-wix-harmony)
- Studio Two (announced 2 November, for partners first): AI-native editor mixing canvas and React code; Aria 2.0; reusable "Skills"; variables, site styles, advanced animations, automatic responsiveness; Stores and Bookings components bound to live data; React export and off-Wix deployment. Existing Wix Studio sites remain supported. — [Wix press release](https://www.wix.com/press-room/home/post/wix-introduces-studio-two-a-truly-open-ai-native-visual-editor-for-professional-web-creation)

### Inferences
- Comparison matrix (synthesised from the citations in this file; "?" = not verified in this research):

| Lever | Shopify | Squarespace | WP block / Elementor | Framer / Webflow | Wix Harmony / Studio Two |
|---|---|---|---|---|---|
| Global styles | palette + up to 21 schemes | 5-color palette, 10 themes, font packs, spacing, motion | theme.json + style variations; V4 variables/classes | color/text styles; variables | site styles, variables |
| Section/layout variants | theme sections + presets ? | section layouts ? | patterns (content-only) | components + variants | ? |
| Per-section color | scheme picker | color theme | style variations | manual | ? |
| Motion | theme-defined ? | site-wide setting | ? | timeline/scroll effects | advanced (Studio Two) |
| Data binding | dynamic sources | ? | ? | CMS | live Stores/Bookings components |
| Mobile control | automatic by theme ? | independent mobile arrangement | ? | breakpoints | automatic |
| AI | Sidekick edits + block generation | Blueprint/Beacon | ? / Elementor AI credits | agents | Aria |

- The best-fit reference model for a section-based product is Shopify's (typed settings per section/block, schemes, bound data) combined with WordPress 7.0's content-only default as the guardrail.
- Vendors are converging on "palette -> generated schemes -> pick a scheme per section" rather than free per-element color.

### Gaps
- Template counts and industry-template taxonomies per platform: not verified.
- Framer text styles and Webflow variables UX in 2026: no solid primary source.
- Shopify section presets and theme-level animation settings: not verified from documentation.

## 2. How do editing UX, responsive controls, guardrails and AI assistance work?

### Takeaway
2026's direction is "chat or click-to-ask on top of a structured editor": Shopify, Wix, Framer and Squarespace all put an agent inside the editor. Guardrails are a separate, quieter trend (WordPress content-only mode, role-limited classes, pre-publish AI review).

### Cited Findings
- Shopify: Sidekick generates a theme block from a text description; the merchant previews, adjusts generated settings, and keeps or discards it; the block is written as a Liquid file in the theme. [snippet] — [Shopify Help: generate blocks](https://help.shopify.com/en/manual/online-store/themes/customizing-themes/theme-editor/sidekick/generate-blocks)
- Block generation works with every Theme Store theme since December 2025. [snippet] — [Shopify changelog](https://changelog.shopify.com/posts/ai-block-generation-for-all-theme-store-themes)
- Winter '26: click anything in the theme editor and ask Sidekick to edit it. [snippet] — [Shopify Winter '26 Edition](https://www.shopify.com/news/winter-26-edition-merchant)
- Squarespace Blueprint AI is a guided multi-step flow (answers drive suggested sections, copy, images, styles with previews before committing). [secondary] — [Durable review](https://durable.com/ai-tools/squarespace-ai-website-builder-review), [Entrepreneur](https://www.entrepreneur.com/science-technology/building-a-beautiful-custom-website-with-squarespace-has/500751)
- Squarespace meters AI by credits per plan (10 one-time on Basic; 20/40/120 per month above). — [Squarespace pricing](https://www.squarespace.com/pricing)
- Framer and Webflow also meter AI by credits. — [Framer pricing](https://www.framer.com/pricing), [Webflow pricing](https://webflow.com/pricing)
- Wix itself warns Aria may produce unexpected or inaccurate results; reviewers report auto-responsiveness letting Aria shift layout when asked to restyle, and recurring fonts/colors/sections across different briefs. [secondary] — [busigner review](https://www.busigner.com/post/wix-harmony-review-limitations), [flowcre8tive test](https://www.flowcre8tive.com.au/post/is-wix-harmony-good-for-small-businesses-we-tested-it-to-find-out)
- NN/g: in one-on-one studies users often hit severe usability problems when customizing; the report stresses good defaults (only the report summary was seen). [snippet] — [NN/g customization report](https://www.nngroup.com/reports/customization-features/)

### Inferences
- AI is safest when its output is constrained to the same typed settings and section catalog a human uses (diffable, previewable, reversible). Free code or layout generation is where the breakage complaints cluster.
- "Content-only by default, unlock structure deliberately" is the most transferable guardrail for non-designers.

### Gaps
- No controlled usability data comparing section-based with canvas editors for small-business owners.
- Automated contrast/accessibility guardrails: only Framer's agent review and Elementor's paid accessibility fixes surfaced; whether others block low-contrast schemes is unverified.

## 3. What do users praise and complain about?

### Takeaway
The dominant complaints are lock-in (switching template or theme loses design work), unreliability of AI output, learning curve on pro tools, and billing. Praise centres on speed to first draft. Evidence is mostly review aggregators and blogs, so treat as directional.

### Cited Findings
- Wix: template lock-in is a recurring complaint ("pretty much locked into it unless you start from scratch"); advanced customization limited without Velo. [secondary, user reviews] — [Capterra](https://www.capterra.com/p/169007/Wix/reviews/), [G2](https://www.g2.com/products/Wix/reviews)
- Wix Harmony: praised for speed (drafts in under 10 minutes); criticised for no code, limited integrations/CMS, migration limits, breakages. [secondary] — [work-management.org](https://work-management.org/website/wix-harmony-review/), [busigner](https://www.busigner.com/post/wix-harmony-review-limitations)
- Squarespace: the grid/editor is seen as limiting beyond basic tasks; 7.1 help says individual sections cannot be reset to default styles. [secondary + snippet] — [TechRadar](https://www.techradar.com/nz/pro/website-building/best-alternative-to-squarespace), [Squarespace style FAQ](https://support.squarespace.com/hc/en-us/articles/206544597-Style-changes-FAQ)
- Shopify: theme switching keeps store data but resets templates, section content and custom code. [secondary] — [fuelthemes](https://fuelthemes.net/change-shopify-theme-without-losing-content/)
- Shopify: one blog reported (March 2026) theme-version updates wiping logos, color schemes and fonts; unconfirmed by Shopify. [secondary, unverified] — [karangoyal.cc](https://karangoyal.cc/blog/shopify-theme-update-wiping-customizations-2026)
- Webflow: learning curve (6 of 10 G2 reviews in one roundup mention it) and confusing dual Site + Workspace pricing; CMS item caps. [secondary] — [fastchurchwebsites G2 roundup](https://fastchurchwebsites.com/blog/webflow-g2-reviews-learning-curve), [dxpscorecard](https://www.dxpscorecard.com/platform/webflow)
- Elementor V4: forum and GitHub reports that classes/variables were not dependable (not persisting, not applying on front end); mostly alpha/beta era, current status unknown. — [GitHub 31517](https://github.com/elementor/elementor/issues/31517), [GitHub 33641](https://github.com/elementor/elementor/issues/33641)
- Elementor: auto-renewal and billing complaints. [secondary, unverified] — [checkthat.ai](https://checkthat.ai/brands/elementor/reviews)

### Inferences
- Owners' deepest fear is losing work. A product where the theme is a token set and content lives in typed sections can offer "change the look without losing anything", a direct answer to the top Wix/Shopify complaint.
- Per-section and whole-site "reset to default", plus undo/version history, are cheap levers competitors partly lack.

### Gaps
- No rigorous user-research source for any of these; no sentiment data for Framer complaints.

## 4. Which features do pricing tiers gate?

### Takeaway
Vendors rarely gate the basic design levers; they gate custom domain and branding removal, code, CMS size, commerce depth and fees, AI credits, analytics/A-B testing, extra locales and editor seats.

### Cited Findings
- **Framer** (per month): Free $0 / Basic $10 / Pro $30 / Enterprise. AI credits 500/1,000/3,000; custom domain from Basic; CMS 2 vs 10 collections; redirects/staging/branching at Pro; extra editors $20; locales $20 each; A/B-funnels add-on $50 per 500k events. — [Framer pricing](https://www.framer.com/pricing)
- **Webflow** (per month, yearly): Starter free / Basic $15 (domain, no CMS) / Premium $25 (CMS, code components, search) / Team $2,500; ecommerce $29/$74/$212 (500/5,000/15,000 items); 2% fee on the lowest ecommerce tier; full seat $39; AI 2,000 credits $20; Optimize from $299; Localize from $9 per locale. — [Webflow pricing](https://webflow.com/pricing)
- **Shopify** (EUR, yearly billing): Basic €27 / Grow €79 / Advanced €289 / Plus from €2,100. Gates: staff accounts, third-party transaction fees (2%/1%/0.6%/0.2%), live third-party shipping rates, regional tailoring (Advanced+), full checkout customization (Plus). No theme design levers are listed as gated. — [Shopify pricing](https://www.shopify.com/pricing)
- **Squarespace** (EUR, two figures shown, lower presumably annual): Basic 17/12, Core 24/18, Plus 42/32, Advanced 79/69. CSS editor on all; code injection, announcement bar, mobile info bar, analytics, pop-ups, discounts, merchandising from Core; countdown timer and reserved cart from Plus. — [Squarespace pricing](https://www.squarespace.com/pricing)
- **Wix** (USD monthly equivalent, annual): Light $17 / Core $29 / Business $39 / Business Elite $159; commerce/payments start at Core. [secondary/snippet, "current as of November 2026" on Wix blog] — [Wix blog](https://www.wix.com/blog/how-much-is-a-wix-website)
- **Elementor Pro**: about $59-60/yr Essential (1 site), about $79-84 Advanced Solo; Essential lacks popup builder, custom code/CSS, ecommerce, form submissions. Prices [secondary]; gating from the vendor page. — [Elementor pricing](https://elementor.com/pricing/), [G2](https://www.g2.com/products/elementor/pricing)

### Inferences
- For a Persian SMB product, design quality levers (palettes, schemes, variants, motion presets) should be on every plan; meter AI, gate commerce scale, domain/branding and seats.

### Gaps
- Wix per-plan design gates not verified; Elementor live prices rendered as placeholders.

## 5. What do Iranian builders offer (Portal, Wepido, Mixin, Vitrin)?

### Takeaway
Iranian builders compete on payments, installments, marketplaces (Torob/Emalls, Digikala/Basalam import), SMS and done-for-you setup; their public pages say very little about design controls, which looks like an open space.

### Cited Findings
- **Portal (portal.ir)**, annual, toman: Beginner 4M (15 products) / Economy 10M (500) / Standard 13.5M (10,000) / Advanced 45M (unlimited). Gates: products, storage, traffic, coupons, domains, admins, AI level, "site speed" level, installment selling, shipping integration (limited on Economy). A VIP setup service does homepage layout, categories, gateway and Enamad registration (no price listed). 7-day trial, 30-day refund. No design levers listed per plan. — [Portal packages](https://www.portal.ir/packages)
- Portal reportedly offers 40+ free templates. [snippet; not confirmed by the fetched pricing page] — [Portal packages](https://www.portal.ir/packages)
- Portal reviews: good support; upper tiers expensive, base plan limited; some customization limits. [secondary] — [rankesh](https://rankesh.com/shop-builder/portal/)
- **Mixin (mixin.ir)**, toman: 3 months 3,570,000; 6+1 months 5,640,000; 12+2 months 9,780,000; plus 1,500,000 one-time setup. One feature set for all durations (.ir domain, unlimited storage/traffic, mobile signup, discounts, Torob/Emalls, Instagram bulk import, many gateways incl. installment and card-to-card). — [Mixin pricing](https://mixin.ir/pricing)
- Mixin advertises a homepage editor with diverse sections/elements for verticals (clothing, beauty, home, digital) and an AI assistant; no detail on colors or fonts. — [mixin.ir](https://mixin.ir/)
- Mixin reviews mention platform dependence and SEO limits versus WordPress. [secondary] — [limoo.host](https://limoo.host/blog/mixin-site-builder-review/)
- **Wepido (wepido.ir)**, toman: free corporate and store plans (watermark, subdomain; store limited to 3 products, 1 image each); company plan 280,000/month (2.8M/yr); store plan 690,000/month or 5.2M/yr (433,000/month equivalent). Design features stated: AI-assisted build and prebuilt sections (about, team, services, projects, contact with map); installment gateways (SnappPay, TorobPay), Digikala/Basalam product import, Telegram bot and SMS. — [Wepido plans](https://wepido.ir/Plans.aspx)
- **Vitrin**: the only item found is a Portal add-on of that name; not verified as a standalone builder. [snippet] — [Portal help: vitrin plugin](https://www.portal.ir/help/plugins/vitrin)

### Inferences
- Wepido is the closest Iranian analogue to a section-based builder for service businesses.

### Gaps
- Editor internals (color, font, section, mobile, animation controls) for Portal and Mixin are unverified; a hands-on trial account is needed. Vitrin as a standalone product: unverified.
- A docs.mixin.ir fetch returned only a topic list that may have echoed the query; deliberately not used.

## 6. Which levers matter most for a section-based, Persian-first builder for small businesses? (recommendation)

### Takeaway
Ship few, high-leverage, reversible choices: an industry starting kit, one brand color that generates safe schemes, a curated Persian font pairing, per-section variant + scheme, and one site-wide motion setting; bind sections to real business data; let AI act only through those same controls.

### Cited Findings
- Supporting precedents: palette-to-schemes ([Shopify](https://help.shopify.com/en/manual/online-store/themes/theme-structure/color-scheme), [Squarespace](https://support.squarespace.com/hc/en-us/articles/205815278-Changing-colors)); content-only default ([WordPress 7.0](https://make.wordpress.org/core/2026/03/15/pattern-editing-in-wordpress-7-0/)); typed data binding ([Shopify](https://shopify.dev/docs/storefronts/themes/architecture/settings/dynamic-sources)); site-wide motion ([Squarespace](https://support.squarespace.com/hc/en-us/articles/206544597-Style-changes-FAQ)); good defaults ([NN/g](https://www.nngroup.com/reports/customization-features/)).

### Inferences
(Everything in this subsection is judgement, not sourced fact.)

Priority 1 (must have)
1. **Industry starting kits** = page set + section order + variant choices + scheme + Persian sample copy. Data, not separate themes, so switching kit or look never deletes content.
2. **Brand color (from logo) -> 4-6 generated schemes** with contrast enforced; owner picks a scheme per section; no free hex per element.
3. **Curated, self-hosted Persian font pairings** (3-6 packs) with a size/density step (compact / normal / airy). No foreign font CDN.
4. **Section catalog with 2-4 layout variants each**, sharing one content schema so switching variant is lossless; thumbnails of the owner's own content.
5. **Data-bound sections**: products, services, price list, booking, staff, hours, map, gallery, testimonials, articles; edit once, shows everywhere.
6. **Safe editing**: content-first mode, live faithful mobile preview, undo, publish/draft, version history, reset section/site.

Priority 2
7. **Commerce/local sections and integrations** as toggles, not an app store: Iranian gateways, installments (SnappPay/TorobPay), card-to-card, Torob/Emalls feeds, SMS, Bale, Neshan/Balad map links, Enamad badge, Jalali dates. A full third-party app store is not justified at this stage.
8. **AI assistance bounded to the catalog**: fill copy, suggest section order/variant/scheme, rewrite text, pre-publish review (contrast, missing alt text, typos, empty sections, unverifiable claims). Always preview + accept; never invent business facts.
9. **One motion preset** (none / calm / lively), honouring reduced-motion.
10. **Minimal responsive controls**: automatic by design; at most "hide on mobile", image focal point, and mobile variant where needed. No per-breakpoint canvas.

Skip or defer: free positioning, classes/variables exposed to owners, custom code for basic users, timeline animation, per-element styling, A/B testing.

- Persian-first differentiators none of the global vendors' pages surfaced: RTL-correct variants by default, Persian digits, Jalali dates, toman formatting, mixed RTL/LTR text handling. (Absence in this research is not proof that they lack RTL support.)

### Gaps
- RTL/Persian support quality of Wix, Framer, Shopify, Squarespace and Webflow was not researched here.
- No Iranian owner interviews or usage data; priorities should be validated with the first trial-site owners.
