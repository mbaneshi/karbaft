# RFC: a page model that can build any website

**Status:** open, for the founder's decision (§9). Nothing here is built. **Decision owner:** the founder. **Date:** 2026-12-20. **Issue:** #651.
**Code state verified:** Karbaft `dev` at `da684210` (v0.18.15 notes). File references are relative to the repository root. Branches read, not changed: `feat/ui-catalog-foundation` (PR #645), `feat/617-studio-foundation` (PR #644).
**Reconciles:** FD-18 (`2026-12-07-rangnameh-composer-design.md`), FD-27 (`2026-12-08-ui-catalog-design.md`), `2026-12-17-theme-engine-design.md`, `2026-12-17-module-sections-design.md`, `2026-12-17-island-blocks-design.md`, `2026-12-17-native-coverage-design.md`, `2026-12-18-site-theme-package-design.md`, `2026-12-20-ui-descriptor-design.md` (PR #645), `2026-12-20-studio-composition-design.md` (PR #644), `KERNEL.md`, ADR 0021, ADR 0026.

**In one paragraph.** The founder's sites look alike. Part of that is a ceiling the design chose on 2026-12-07: a page is a list of curated blocks, each with two or three fixed layouts, and a look changes tokens, not skeletons. Part of it is not a ceiling at all: no pack and no founder site sets a look, every one uses the same typeface, density and motion, and almost every block uses its default layout. This RFC proposes to fix both. Now: use the range that exists (packs pick distinct looks; no code). Then, in four stages: a fenced escape hatch for custom CSS and HTML; the block catalogue moved out of the kernel; layout primitives with style chosen from token scales, so a page becomes a tree of typed nodes and today's blocks become saved compositions; and breakpoints, motion and islands. Recommended: option C (layout as typed data). Raw HTML and CSS stay the escape hatch, not the default.

---

## §1. The founder's concern (2026-12-20)

"All our websites, even after each feature, still look the same. What I would love is building any website. Why did we start with two engines, MiniJinja and the web one, and why did we not start with a full UI catalog and full customisation, from any configured CSS and HTML as data, exposed to human and AI?"

The theme-engine design left one question open (§7): "How different must two sites in one industry look?" This is the founder's answer: very.

## §2. Verified current state

### 2.1 How a public page is made

| Fact | Source |
|---|---|
| A page is `PageDoc { sections: [Section { band?, spacing?, blocks: [Block { id, type, variant?, props }] }] }`. So a page is two levels deep (sections, then blocks), not one flat list; a section carries a colour band (4 values) and a spacing (3 values) | `crates/core/src/site/page.rs:14-98` |
| `Page::check` is a static function of the stored JSON (`Entity::check`). It finds a block's definition in `builtin_blocks()` or the process-wide module table, refuses an unknown variant id and validates props against the block's JSON Schema | `page.rs:151-200`; `blocks.rs:131-133` ("page validation is a static function of the entity, so it cannot reach a registry") |
| 19 built-in block types: 17 page blocks and 2 chrome blocks (`header`, `footer`), 39 variants in all. Each variant names a template file; the variants of a type share one file that branches on `block.variant` | `crates/core/src/site/blocks.rs:663-936` |
| Templates are MiniJinja files embedded in the binary from `themes/default/` (19 block templates, 163 lines in all) and rendered by `crates/server/src/render.rs` with a fuel limit of 50,000 | `render.rs:10-14` |
| A directory `<data_dir>/themes/active` can **replace any embedded template of the same name** and any static file. It is read once at boot. A file with a new name is never compiled | `render.rs:1-2, 237-255`; `crates/server/src/app.rs:700-703` |
| A look is CSS emitted only for the chosen look: one `<style>` line per look in `themes/default/looks.html`, changing radii, borders, shadows, heading weight and, for three looks, an SVG motif. It does not change markup or block variants | `themes/default/looks.html`; `themes/default/base.html:2,244` |
| `ThemeSettings` stores only choices: brand preset (5 presets or `custom` colours), `look` (11 ids: `classic` and 10 others), type pair (3, **all Vazirmatn**), roundness (3), density (2), motion (3). Every token is derived from these in Rust | `crates/core/src/site/theme.rs:25-50, 161-240`; `crates/core/src/theme/derive.rs:563-601` |
| One font file is vendored: `vazirmatn.woff2` | `themes/default/static/` |
| There is no per-site custom CSS, no raw-HTML block, no HTML sanitiser and no CSS parser in the dependency tree. Markdown escapes raw HTML | `grep custom_css\|custom_html` over `crates`, `themes`, `web/dashboard/src`: no hit; `Cargo.lock`: no `ammonia`, `lightningcss`, `cssparser`; test `raw_html_is_escaped` in `crates/server/src/markdown.rs` |
| A module may add page blocks through `ModuleBuilder::block`. The boot check requires the type to start with `<module>_`, the group to be the module id, every template to be under `<module>/`, and refuses a built-in type name. A module block renders only while its module is enabled | `crates/core/src/module.rs:210-221, 453-470`; `blocks.rs:142-184`; `crates/server/src/public.rs:530-545` |
| A module can already change a rendered page without a kernel change: the `seo` module injects into the finished HTML through the server | `crates/server/src/seo.rs:199-218` |

### 2.2 How much of the range the sites actually use

Measured from every pack in the repository (`sites/*/pack.json`, `packs/*/pack.json`; the script is in the pull request description):

| Pack | Look | Type pair | Density | Motion | Roundness | Block types used (of 17) | Non-default variants | Sections with a band |
|---|---|---|---|---|---|---|---|---|
| karbaft.ir | not set (classic) | vazirmatn | comfortable | subtle | soft | 11 | `cards/list`, `cards/strip`, `form/compact`, `services/cards`, `text/lead` | 4 of 29 |
| houshkar.ir | not set | vazirmatn | comfortable | subtle | soft | 6 | `cards/strip`, `form/compact`, `services/cards` | 0 of 11 |
| dental, engineering, handicrafts, law-office, mobile-shop, professional, restaurant, salon | not set | vazirmatn | comfortable | subtle | soft (sharp: 2) | 4 to 7 | none | 0 |

Every pack sets its own two brand colours (`preset: custom`). Nothing else differs.

### 2.3 Who can change what today

| Change | Who | Kernel change? |
|---|---|---|
| Colours, look, roundness, density, motion, type pair (within Vazirmatn) | Owner, in the dashboard | No |
| Block order, block variant, section band and spacing | Owner | No |
| Restyle or re-skeleton an existing template for one site (any markup, any CSS, other fonts) | Developer with server file access, then a restart (`themes/storefront` is the example, built by `themes/storefront/tools/build.py`) | No. But it is not an owner action, not previewable in the dashboard, not part of the site's data, and it can drift from the engine |
| A new variant of a built-in block | Developer | **Yes** (`blocks.rs`, plus a template in `themes/default`) |
| A new built-in block type | Developer | **Yes** (`blocks.rs`, `SPECS` in `translatable.rs`, `fixtures.json`, a template) |
| A new module block | Developer | No (module crate), but it must be named `<module>_…` |
| A new typeface | Developer | Yes for the type-pair enum (`theme.rs`), plus the vendored file |

### 2.4 Kernel size

`CORE_LINE_BUDGET` is 27,100 (`crates/core/tests/architecture.rs:92`); `crates/core/src` has 27,078 lines of Rust today. The budget has been raised eleven times since 2026-12-11 (24,177 then); it was 25,870 after ADR 0027 on 2026-12-17.

## §3. Diagnosis, and the attempt to falsify it

The brief this RFC was written from said: the sameness is the price of FD-18 (curated blocks, no free canvas, no custom CSS or HTML in v1) and of the theme engine's approach B (looks change tokens, not skeletons); every new layout is a developer change in the kernel; two renderers are a consequence of the one-binary rule and not the cause.

| Claim | Verdict | Evidence |
|---|---|---|
| The sameness is the price of a decision | **Half true.** The ceiling is a decision (FD-18 non-goals; theme engine §2 B: "looks are less radically different"). But today's sites sit well below that ceiling | §2.2: no pack sets a look; one typeface, one density, one motion everywhere; the industry packs use default variants only. The looks merged on 2026-12-17 (#414, ten looks); the packs were not revisited after |
| Looks change tokens, not skeletons | **True** | `looks.html` is CSS only. Theme engine §4 planned "default section variants" per look; they were not built |
| Every new layout is a developer change in the kernel | **Partly false.** A new variant or block type is a kernel change. A new skeleton for an existing block is not: the override directory replaces any template without a kernel change. It is a developer and operator change, not an owner one | §2.3; `render.rs`; `themes/storefront` |
| Only a developer theme package makes a site truly different | **True today**, with the nuance above | `themes/storefront/README.md`; `2026-12-18-site-theme-package-design.md` §3 |
| Two renderers are not the cause | **True.** The dashboard (SvelteKit, at `/admin`) and the public pages (MiniJinja) never render the same thing; the public page has one renderer and the dashboard preview is drawn by it. Sameness would be identical with one renderer. What is missing is a document model richer than "a list of blocks, each with a fixed skeleton" | `render.rs`; the page editor's preview is server-rendered |
| The typeface is a cause | **New finding, true.** One family in three pairings. Type is the strongest single signal of a site's character; with one family, two sites in different colours still read as siblings | `TypePairChoice` in `theme.rs`; `static/vazirmatn.woff2`; theme engine §7 left "which further fonts to vendor" open |

Conclusion: the diagnosis holds for the ceiling and misses the floor. Two things are needed, and only one needs design work:

1. **Use what exists (no design, no code).** Each pack and founder site picks a different look, density, motion and variants, and puts bands on sections. Expected effect: clearly different families of sites within days. It does not answer "any website".
2. **Raise the ceiling (this RFC).** A model where layout and type are data that an owner, a pack or the agent can change, without a developer and without the kernel.

## §4. Options

| | How | Reach | Costs |
|---|---|---|---|
| **A. More blocks, variants and looks** (today's path) | Add variants and block types as needs appear; add looks and fonts | Converges slowly; every site stays a recombination of the same skeletons | Each layout is a developer change in `crates/core` behind the `core-change` label; the kernel grows with every layout (§2.4); sites stay related |
| **B. Raw HTML and CSS as the page data** | A page is HTML plus CSS that the owner or the agent writes | Anything, at once | Stored-XSS surface on every page; contrast, RTL, phone widths, accessibility and the page budget can no longer be checked before publishing; content is trapped in markup, so no look switch, no clean translation (ADR 0028 keys text by block and prop) and fragile AI edits (the agent edits strings, not meaning); platform fixes cannot repair old pages; contradicts FD-27 ("the AI composes from the catalog and never writes raw code or HTML", `docs/ui-five-year-features.md:38`) and the native-coverage rule (no page that embeds an original as raw HTML) |
| **C. Layout as typed data** (recommended) | A page is a tree of typed nodes. Layout primitives carry style choices drawn from token scales; a site may set its own scales; today's blocks become saved compositions where they are only layout, and stay leaf blocks where they have server logic; raw CSS and HTML exist as a fenced escape hatch | Most websites, with different skeletons per site, without a developer; the rest through the escape hatch or a theme package (§7) | A larger renderer and validator; trees are hard to edit in a form (answered by conversation-first editing, §5.7); the guarantees have to be proven for compositions, not per variant |

**Why not B as the default.** B is what WordPress page builders do, and it is why their pages cannot be re-themed, translated or repaired by the platform. B's power is kept, fenced, as stage 0. **Why not A.** A is safe and is what got us here; it scales with developer time and kernel lines, not with owners.

## §5. Design for C

### 5.1 Contract and catalogue

The kernel keeps the **contract**; the **catalogue** leaves it.

| Stays in `crates/core` (contract) | Lines | Leaves `crates/core` (catalogue) | Lines |
|---|---|---|---|
| `Variant`, `Slot`, `BlockDef`, `describe`, `ModuleBlock`, the module table, its boot checks and registration (`blocks.rs:1-262`) | ~262 | The 17 page and 2 chrome props structs (`blocks.rs:263-660`) | ~398 |
| `block_errors`, `missing_alt`, `props_valid`, validators (`blocks.rs:950-1022`) | ~73 | `all_blocks()` with every label, hint, description and variant (`blocks.rs:661-949`) | ~289 |
| `Page`, `PageDoc`, `Section`, `Block`, `Page::check` (`page.rs`) | 201 | Tests on catalogue content (`blocks.rs:1024-1099`) | ~76 |
| Theme derivation and the contrast gate (`theme/derive.rs`, `color.rs`, `mod.rs`) | 1,358 | The per-type translatable field table `SPECS` (`translatable.rs:10-40`) | ~30 |
| `ThemeSettings` and its choices other than the look list | ~400 | `LookChoice` (`theme.rs:161-205`); preset list `theme/presets.rs` becomes data | ~45 + ~52 |
| Chrome settings (`chrome.rs`) | 295 | `fixtures.json` (not Rust, not in the budget) | 113 |

**About 890 lines of Rust leave the kernel** (3.3 % of 27,078), and future block types and variants stop growing it. Consumers of the catalogue functions that must follow: `page.rs` (`builtin_blocks` in `doc_schema` and `check`), `chrome.rs:210` (`block_def` for header and footer), `crates/server/src/public.rs:374, 578-592` (`block_def`, `builtin_blocks`, `props_valid`), `crates/core/tests/site.rs`, `crates/core/tests/translatable.rs`, `crates/core/tests/module_blocks.rs`, `crates/server/tests/blocks_catalogue.rs`.

**The existing module seam is not enough.** `ModuleBuilder::block` cannot carry the built-in catalogue as it is, because:

1. a module block's type must start with `<module>_` and its templates must sit under `<module>/`, while stored pages say `hero` and `text`, and templates are `blocks/hero.html`. Moving them through the seam would rename every stored block (a data migration on every site) or needs a seam change;
2. a module block renders only while its module is enabled (`public.rs:540`); the base catalogue must never switch off;
3. the chrome slots (`header`, `footer`) are read by the kernel's `ChromeSettings` (`chrome.rs:210`);
4. which props are translatable is a kernel table keyed by built-in type (`SPECS`), not a field of `BlockDef`.

So stage 1 needs **one kernel change**: a second registration path, `ModuleBuilder::catalogue(...)`, accepted from exactly one crate marked as the base catalogue, with unprefixed type names, the `blocks/` template prefix, always on, and a `translatable` field on `BlockDef` that replaces `SPECS`. The process-wide table that module blocks already use (`MODULE_BLOCKS`) holds both, and `Page::check` stays static and reads it, as it already does for module blocks. That is roughly +60 lines of contract and −890 lines of catalogue: the kernel shrinks.

### 5.2 The node tree

A node is `{ id, type, variant?, props, style?, children? }`.

- Today's `Block` is a node without `style` and `children`. Today's `Section` is a `section` node whose `band` and `spacing` become `style.surface` and `style.space_block`. A stored page is read as a tree with no data migration: the reader accepts both shapes, and a page is written in the new shape only when it is next saved (strangler, not rewrite).
- **Layout primitives** (catalogue entries that take `children` and have no server logic): `section`, `stack`, `grid`, `columns`, `box`, `text`, `media`, `button`, `divider`. `text` holds Markdown, `media` an image or a video by media id, `button` a label and a link.
- **Leaf blocks** keep their server logic and their own templates: `form`, `booking`, `posts`, module blocks (`shop_products` and others), islands.
- **Limits**, checked in `Page::check`: depth at most 8, at most 400 nodes a page, at most 48 children a node; the render fuel (50,000) is raised only with a measured reason. A parent declares which child types it accepts (`accepts`): `columns` takes `box`, a `button` takes nothing.
- Ids stay unique per page (`[a-z0-9-]`, 1 to 40), because form posts and translations key on them.

### 5.3 Style as tokens, not strings

`style` holds steps on scales, never CSS strings:

| Key | Values (steps on the site's scales) |
|---|---|
| `space_block`, `space_inline`, `gap` | `0`, `xs`, `s`, `m`, `l`, `xl`, `2xl` |
| `type_size`, `weight` | `s` to `display-3`; `regular`, `medium`, `bold`, `black` |
| `radius`, `shadow` | steps of the site's radius set and shadow set |
| `width` | `prose`, `content`, `wide`, `full` |
| `aspect` | `1:1`, `4:3`, `3:2`, `16:9`, `3:4`, `auto` |
| `align`, `justify` | `start`, `center`, `end`, `stretch`, `between` |
| `columns` | per breakpoint `{ phone, tablet, desktop }`, 1 to 6 |
| `surface` | a role: `page`, `muted`, `brand`, `inverse`, `raised`, `accent` |

Rendering emits classes and logical properties only (`padding-block`, `margin-inline-start`, `inset-inline-end`), never `left` or `right`, so RTL holds.

| Guarantee | How it holds |
|---|---|
| Contrast | **By construction.** Colour is chosen by surface role; text on a role uses that role's derived text token, which the derivation already proves (`checks` in `theme/derive.rs`) |
| RTL | **By construction**, from logical properties only; a test on the emitted CSS refuses physical properties |
| Phones | **Mostly by construction**: `columns` collapses by breakpoint and `width` caps. Plus **a check at publish time** on the rendered page at 360 px (no horizontal scroll) |
| Accessibility | Alt text by schema, as today. Heading order and link names need **a check on the rendered page** at publish time |
| Page budget (FD-51) | **A check at publish time**: the server sums declared sizes per page, as the island design already requires |
| Faithful, side-effect-free preview (FD-27) | Unchanged: the server renders the draft |

### 5.4 Site-level scales

A site, or its theme package, may set its own **scales**, not only its colours: spacing rhythm (base and ratio), type ramp (base, ratio, line heights), radius set, shadow set, section spacing, content widths, and the body and heading typefaces from the vendored list. Scales are data in the `theme` settings group, with validated ranges, and the derivation emits them as tokens beside the colour tokens. A look becomes a named set of scales, plus a motif, plus default compositions.

**This is what makes two sites feel different.** Two sites with the same tree and different scales read as different designs; two sites with different trees and the same scales read as one family. Typefaces stay self-hosted (no foreign font host). Vendoring two or three more Persian families whose licence allows it is a precondition (§9, D6).

### 5.5 Compositions

A **composition** is a named subtree with content slots: `{ id, version, label, hint, description, slots, tree }`. It is stored as data in one of three places: the catalogue crate (shipped), a pack or theme package (an industry or a designer), or the site's own library (made by the owner or the agent). The picker lists compositions next to leaf blocks. The agent reads `description` and may propose a new composition, which the owner saves through the normal approval.

FD-18's rule "a shipped variant never changes its look" becomes: **a composition is versioned; a page pins the version it used; a new look is a new version.** The owner (or the agent, with approval) moves a page to a newer version and sees the preview first. Shipped compositions are never edited in place. Today's variants become compositions at version 1 where the block is only layout (hero, text, cards, image_text, image, gallery, services, team, testimonials, faq, hours, contact, actions, before_after). `form`, `booking`, `posts` and the chrome blocks stay leaf blocks.

A page holds a composition by reference (it changes only when the owner moves the pin) or **detaches** it into plain nodes (then the subtree is the owner's own).

### 5.6 The escape hatch (stage 0)

- **Site custom CSS.** One text record per site, scoped under the site root (`:where([data-site])`), at most 16 KiB, no `@import`, no `url()` to another host, no `expression()` or `behavior`, sanitised by a CSS parser, emitted after the theme's CSS.
- **A `custom_html` leaf block.** Allow-listed tags and attributes; no `<script>`, no `<iframe>`, no `on*` attributes, no `javascript:` links, no `src` on another host. Sanitised on save and again on render.
- **Fenced.** Marked as outside the guarantees. The dashboard lists every page and record that uses it. The publish checks report on it instead of blocking. A permission (`site.custom_code`) decides who may use it, the owner only by default. The agent never writes it (the FD-27 rule stays); it may only point the owner to it. The foreign-host rule and the page budget still apply and still block.
- **No kernel change.** It follows the `seo` module precedent: a module `custom` with one entity for the CSS and one block `custom_html` (the name already fits the `<module>_` rule); the server injects the CSS after the theme. It needs a sanitiser for HTML and one for CSS: either crates (for example `ammonia` and a CSS parser) or a small in-house allow-list. FD-41 (build in-house, few dependencies) makes this a choice (§9, D2). Whether a module entity can carry its own permission name without a kernel change is to be confirmed in the stage-0 plan.
- **Conflict to settle:** the native-coverage rule forbids "a page that embeds an original page as raw HTML". `custom_html` must not become a way around it: the parity tool counts text inside `custom_html` as not native.

### 5.7 Editing

A tree is poor to edit in a form. The answer is **conversation-first editing** (`docs/superpowers/specs/2026-12-20-conversation-first-editor-design.md`, filed alongside this RFC): the owner says what they want, the agent proposes a change, the real renderer previews it, the owner approves. Beside it, an **outline view**: the tree as an indented list with move, wrap, unwrap and duplicate. Not a canvas: FD-18's "no free canvas" stays. Layout primitives are flow layout; there is no absolute positioning.

### 5.8 One document shape

Three documents are being designed at the same time:

| | Shape | Nesting | Layout |
|---|---|---|---|
| Public page (this RFC) | `{id, type, variant?, props, style?, children?}` | tree | flow |
| Dashboard composition (UI descriptor §5.5, PR #645) | ordered list of `{type, variant, props}`, `type` a catalog id | none, "until a second consumer needs it" | flow |
| Studio composition (PR #644) | `Composition { tracks: [Track { items: [Item { id, at, content, props }] }] }`, edited by 11 ops applied as one change | tracks of items | placed in time or by page, layered by track |

Reconciled:

1. **One node envelope.** `{id, type, variant?, props}` is the same in all three. The dashboard list is a tree of depth one, so the descriptor's shape is a subset. This RFC is the "second consumer" the descriptor waits for; both use `children` when nesting arrives. `style` belongs to public pages; the dashboard uses the kit's own tokens and needs no `style` yet.
2. **One change model.** Studio's rule (a change is a list of ops, validated once at the end; one change is one version and one approval) is adopted for page trees: `insert`, `remove`, `move`, `wrap`, `unwrap`, `set_props`, `set_style`, `set_variant`, `pin_composition`, `detach`. The agent's changesets carry these ops instead of whole-page writes.
3. **Not one layout model.** Pages and dashboards are flow; a poster or a video is positioned. Forcing one model would put absolute positioning into pages (refused by FD-18) or flow into video (meaningless). Studio's `template` content with named slots is the same idea as a composition with slots and should share the slot format.
4. **Ids.** Studio allows 1 to 64 of `[A-Za-z0-9_-]`; pages allow 1 to 40 of `[a-z0-9-]`, because page ids go into URLs unencoded. Keep both; the page rule is the stricter subset.

### 5.9 Reconciliation with other decisions

| Decision | Effect |
|---|---|
| FD-18 (curated blocks, no free canvas, no custom CSS or HTML in v1) | Amended: curated **primitives and compositions** instead of curated blocks only; still no free canvas; custom CSS and HTML arrive as the fenced escape hatch FD-18 already foresaw. Variant immutability becomes composition versioning |
| FD-27 (one description per entry, conformance suite, the AI never writes raw code) | Kept. Primitives and compositions are catalog entries with descriptions and fixtures; the conformance suite runs on compositions (brands × modes × widths × motion); the escape hatch is outside it by design, and listed, not hidden |
| Theme engine (approach B) | Extended: a look becomes scales, a motif and default compositions; §4's "default section variants" per look becomes "default compositions" per look |
| Site theme package | Stays the route for an exact copy of an existing design (§7). Its step T3 ("a site may declare its own block types") is answered by compositions in the site library instead of new block types |
| Native coverage | Rule unchanged; the parity tool learns to treat `custom_html` text as not native |
| KERNEL.md | The site model is a candidate, not admitted. Moving the catalogue out applies the "one line of justification" test: the contract is kernel, the catalogue is not |
| ADR 0021 (one token source) | Kept; site scales are new semantic tokens in the same source |
| ADR 0026 (no script from a module) | Unchanged here; islands (stage 3) carry their own amendment |
| Island blocks | Become leaf blocks in the tree; their size accounting is the page-budget check of §5.3 |

## §6. Stages, each with a test

| Stage | What | Acceptance test | Kernel impact | `core-change`? | Cost if wrong, and how to back out |
|---|---|---|---|---|---|
| **Now** | Packs and founder sites use the range that exists: a distinct look, density, motion, variants and bands each | Screenshots of the ten packs side by side; the founder can tell them apart | None | No | None; a pack edit |
| **0. Escape hatch** | Module `custom`: the site CSS record, the `custom_html` block, a permission, the dashboard list of uses, the server injection | On a test site a CSS rule and a `custom_html` block render; a `<script>`, an `on*` attribute, an `@import` and a foreign `url()` are each refused with a stable code; the page budget and foreign-host checks still fail a bad page | None (a module plus the server), like `seo` | No | Low. Switch the module off: pages render without the custom parts; stored CSS and HTML stay in the module's table |
| **1. Catalogue out** | `ModuleBuilder::catalogue`, `BlockDef.translatable`; the 19 definitions, their props and fixtures in `crates/modules/blocks`; looks and presets as data | Every existing test passes unchanged; stored pages render byte-identical (a snapshot of all ten packs); `crates/core/src` shrinks by about 830 lines | +60, −890 | **Yes**, one PR | Medium. A missed consumer shows as `block.unknown` in `Page::check`; the snapshot test catches it before merge. Back out by reverting the one PR (no data changes) |
| **2. Primitives and compositions** | Node tree (§5.2), `style` (§5.3), site scales (§5.4), compositions (§5.5), tree ops in changesets (§5.8), outline view; hero, cards and image_text rebuilt as compositions first | **Rebuild `themes/storefront`'s home, blog and product-list pages and one founder site (houshkar.ir) as compositions with no theme package**, within a measured visual distance of the package version; the ten packs still render byte-identical until their owners change them | Tree support in `Block` and `Page::check` (`children`, `style`, limits): about +150 | **Yes** (page model) | High if the tree is wrong. So: the reader accepts both shapes for good; the new shape is written only on save; a per-site flag; back out by turning the flag off (pages already saved as trees keep rendering, because the tree renderer stays) |
| **3. Breakpoints, motion, islands** | Per-breakpoint style beyond `columns`; motion presets as composition style; islands per `2026-12-17-island-blocks-design.md` | A composition changes layout at three widths; motion respects reduced motion; an island stays inside its tier | Islands: `BlockDef.island` (per the island design) | **Yes** for islands | Medium; each part is additive and may stay unused |

## §7. Honest limits

C still cannot do:

- **Art-directed one-off pages** (an overlapping collage, a hand-placed illustration with text flowing around it, scroll-driven storytelling). Route: the escape hatch for small parts, a developer theme package for whole pages.
- **Bespoke interaction** (a configurator, a game, a custom map). Route: an island, or an app mount (ADR 0027) for a whole application.
- **An exact copy of an existing site.** Route: the site theme package (2026-12-18 design), then fold reusable parts into compositions at their second consumer.
- **Any typeface on demand.** Only vendored, licensed families. Each new family is a small developer task.

What C does give: different skeletons per site, chosen by the owner or proposed by the agent, without a developer, and still re-themeable, translatable and checkable.

## §8. Why this was not done from the start

The founder asked why Karbaft did not start with a full catalogue and full customisation. The record says: the 2026-12-07 Rangnameh design chose curated blocks so that every page would hold RTL, phones, contrast and AI editing by construction, with one developer and no designer; custom code was deferred, not refused. That trade was right for shipping H0 and is wrong as a resting place. Layout as data was possible from the start; it was not chosen because a tree seemed to need a canvas editor. Conversation-first editing removes that reason.

On "two engines": the dashboard is a SvelteKit app; public pages are rendered by MiniJinja inside the binary because rendering them with SvelteKit would need Node at runtime, which the one-binary rule (cloud and on-premises from one file) refuses. The two never render the same thing, so they are not two engines for one job. The sameness comes from the page model, not from the number of renderers.

## §9. Decisions for the founder

| # | Decision | Options | Default (recommended) |
|---|---|---|---|
| D1 | Adopt C | (a) C in the stages of §6; (b) stay on A; (c) B as the default | **(a)** |
| D2 | Ship stage 0, and who may use it | (a) yes, the owner only, the agent never writes it; (b) yes, owner and operator; (c) not now. Sanitiser: (i) crates (`ammonia`, a CSS parser), (ii) a small in-house allow-list | **(a)**, with **(i)** for HTML and **(ii)** for CSS |
| D3 | How free style is | (a) tokens only; (b) tokens plus site scales; (c) raw CSS per node | **(b)** |
| D4 | Where the catalogue lives | (a) one module crate `crates/modules/blocks`; (b) theme packages; (c) data files loaded at boot | **(a)** for blocks with Rust schemas; compositions as data, in (a), in packs and in the site library |
| D5 | How FD-18 is amended | (a) "curated primitives and versioned compositions, no free canvas, a fenced escape hatch"; (b) keep FD-18 and add C beside it | **(a)** |
| D6 | Typefaces | (a) vendor two or three more Persian families now, licences checked; (b) later | **(a)**: the cheapest large gain |
| D7 | The "now" step | (a) refresh all ten packs with distinct looks, variants and bands now; (b) wait for stage 2 | **(a)** |
| D8 | Document shape | (a) adopt §5.8 (one node envelope, Studio's op model, separate layout models) and ask PR #645 to use `children` when it nests; (b) keep three shapes | **(a)** |

## §10. Constraints not up for debate here

One binary, cloud and on-premises (no Node at runtime). No foreign runtime dependency in what visitors load (fonts are vendored). Persian-first, RTL. Preview is the real renderer and side-effect-free. The agent proposes and a person approves (changesets). Every kernel change carries the founder's `core-change` label.

## §11. Prompt for a second opinion

```
Context: a Rust server renders public pages with MiniJinja from a stored JSON document:
sections of blocks, each block {id, type, variant, props}, 17 block types with 2-3
fixed layouts each, and a theme that derives colour, radius, spacing and motion tokens
from a few owner choices. Sites built on it look alike. Owners are small Iranian
businesses; editing is mostly through an AI assistant whose changes a person approves.
Constraints: one binary, no Node at runtime, RTL first, no foreign CDNs or fonts,
contrast and phone layout must hold without a designer.

We propose: a page becomes a tree of typed nodes; layout primitives (section, stack,
grid, columns, box, text, media, button) take style as steps on per-site token scales;
today's blocks become versioned saved compositions; site CSS and a sanitised HTML block
exist as a fenced escape hatch. Questions:
1. Which guarantees (contrast, RTL, responsive, accessibility) can hold by construction
   in such a model, and which need a check on the rendered page?
2. What limits (depth, node count) keep it editable by an LLM without drift?
3. How do comparable systems (Webflow, Framer, Builder.io, Gutenberg, Plasmic) version
   reusable components so a library update does not break published pages?
4. What is the smallest set of layout primitives that covers most small-business sites?
```

## §12. Consequences if wrong

- **If C is wrong** (owners or the agent cannot handle trees): stages 0 and 1 still pay off alone (an escape hatch; a smaller kernel and a catalogue that grows outside it). Stage 2 sits behind a per-site flag and the reader accepts both shapes, so it can stop with no data loss.
- **If the escape hatch is abused** (XSS, broken pages): it is a module; switching it off removes it from every page at once.
- **If the catalogue move misses a consumer:** the byte-identical snapshot of the ten packs fails before merge.
- **If site scales make ugly sites:** scale values are validated ranges, and contrast does not depend on them.

## §13. Not verified

- How alike the ten packs look in screenshots (measured from their data only, §2.2).
- Whether the theme override directory is used on any production site (the 2026-12-18 design also left this open).
- The exact lines of `theme.rs` that would leave the kernel; the figure is an estimate from the enum spans.
- Licences of candidate Persian typefaces.
- Whether a module entity can carry its own permission name without a kernel change (§5.6).
