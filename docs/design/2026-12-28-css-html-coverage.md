# How far the engine is from "everything in CSS and HTML"

Draft for F and the founder, 28 December 2026 (session 2). Docs only; nothing is built from it before the founder says yes; no name in it is final.
Read at: dev `302c6c80e`; `claude/lane-a-any-look` (lane A); `local/any-motion` f3e071639; the count of the 61 sections is `docs/research/2026-12-27-any-look-count.md` on `claude/any-look-count`
(12 of 61 whole on v0.18.21, 18 on dev `81fddd6db`, 26 on lane A, 31 with the form's field list).

**What the table models today:** a closed word per key (`radius: card`), not a CSS or HTML string; distances, times and colours come from the site's own scale. Whether raw values should *also* be allowed is an **open choice**, shown with both options in section 5; in this table a capability that can only be said as a raw string is listed as *missing under today's model*. No earlier refusal is a reason to build or not to build.

**Key counts** (the `STYLE_KEYS` constant in `crates/core/src/site/node.rs`): dev **23** (session 5 counted 24 at the same commit; I find 23 in the constant, so the 24th is outside it or one of us miscounted), lane A **27** (+ `shadow`, `sequence`, `connector`, `text_fill`), `local/any-motion` **29** (+ `scroll`, `hold`). Block kinds on dev: stack, grid, rail, box, frame, stage (containers); heading, paragraph/text, button, divider, icon, drawing, image, gallery, before_after, steps, faq, form, hero, header, footer and the section blocks. CSS is emitted by `crates/server/src/style.rs`, markup by `themes/default/blocks/*.html`.

## 1. The abstractions, how far each is

| Abstraction | On dev (key, file) | Written but parked | Missing | Unlocks, of the 61 | Cost: older browser / cheap phone |
|---|---|---|---|---|---|
| **Arrangement** | `direction`, `columns`, `tracks`, `gap`, `align`, `justify`, `flow`, `span`, `span_rows`, `width`, `height`, `pad`, `space_block`, `space_after`; containers stack, grid, rail (scroll-snap), box, frame, stage | none | three tracks in a grid (stops 3); a width that follows the container (stops 7) | 3 + 7 | none: static CSS. Container queries (the missing width) need a recent browser; before them the blocks stack. Phone: no cost |
| **Surface and colour** | `surface`, `scrim` (`node.rs`); the theme's palette and look (`theme/`) | `text_fill` and the `palettes` block (lane A, #1008); `theme.mode` (#876, with `local/theme-tolerant-read` first) | a gradient that follows the scroll (stops 2); free colour (**open**: today colours are roles of the site's palette; was refused 21 Dec, section 5) | 2 (+ the looks) | none for flat colour; a gradient fill on text needs `background-clip:text` (old browsers: plain colour). Phone: none |
| **Type and text** | `size`; the theme's `type_pair`; `heading` levels | `text_fill` (lane A); the `badge` block (a small label, number circle or sticker; lane A, #1013) | a list with a marker per item, e.g. an empty circle for "later" (stops 5); weight, case, line length as words | 5 | none. Phone: none |
| **Shape and overlap** | `radius`, `height` | none | overlap, tilt, clip and shape on a block (stops 16); a border on a box (stops 4) | **16** + 4 | `rotate`, `clip-path`, negative margins: all old-browser-safe, but overlap needs care so it never hides text (contrast and focus). Phone: none (static); a tilt is a layer |
| **Depth and filters** | `scrim` | `shadow` (lane A, #1007: none, soft, deep, hard) | glass (a **material**, see 1.1) and any blur or filter; a border | glass is in the founder's list; not counted in the 61 | `backdrop-filter`: older browsers keep an opaque ground; **cheap phone: the costliest per pixel, to measure** |
| **Movement** | `enter` fade, rise, zoom; `hover` lift, glow (`theme/scale.rs`, `style.rs`; ADR 0046) | `sequence`, `connector` (lane A); `scroll: drift`, `hold` (`local/any-motion`); `hover` grow, underline, bar (lane A) | continuous movement, a moving band, a glowing background (**open**: all three were refused by my 22 Dec note, section 5; the 28 Dec list asks for them) | **21**: 10 served by `enter`+`sequence`+`connector`, 4 want `hold`, 1 `drift`, 3 loops (open, section 5), 3 no word | scroll-driven timelines: not in Firefox (the block shows still); everything inside the reduced-motion gate. Cheap phone: compositor-only is cheap; a moving band or a large glow is the case to measure |
| **States and interaction** | see section 2: built-in only | none | any page-local state a designer can declare (stops 6) | 6 | `:has()` is in the code base already (`base.html`); needs a recent browser; before it the choice shows everything. Phone: none |
| **Media and drawings** | `image`, `gallery`, `before_after`, `frame`, `drawing`, `icon`; pictures through the `picture` filter (`render.rs`) | none | a site's own drawings and trade icons: the shared set has no tooth, ruler, scissors, scales, cutlery, no empty circle (stops 16); video, audio | **16** (with the icons) | images: size is the cost (to measure per page); SVG drawings: none. Old browsers: fine |
| **Forms and data in** | `form` block (compact variants; consent; privacy link when the site has one) | the field list as blocks, `form-stack` and `form-bar` (`claude/form-fields-as-blocks`) | conditional fields; steps; a field that changes what the page shows | 5 whole with the field list | native inputs: none |
| **Adapting** | `hide_below`, `hide_from` (breakpoints); reduced motion (a checked rule); light and dark mode | `theme.mode` pin (#876) | a width that follows the container (counted under Arrangement); print; contrast and forced-colours as checked rules | (7, above) | none |

The 61 are not additive: a section often waits for two things at once (the count doc: the held scene makes none whole alone). The order in which the count doc says the missing things unlock the most: drawings and trade icons (16), overlap and shape (16), a list marker (5), then one of page-local state, a border on a box, three tracks, a flowing gradient.

### 1.1 Depth is three separate signs, and what contrast is checked today

**F's reading (relayed by sv; F's, not the founder's yes):** depth is three signs that must not be mixed: **step** (a surface's lightness), **shadow**, and **material**; glass is a material, not a height. Material is a closed list (`plain`, `raised`, `overlay`, `glass`), each with an **opaque stand-in**; exactly one generated class carries `backdrop-filter`. Glass is filled enough for text to read (F: at least about 51 to 67% for main text, 82% for muted text; to be proved by a test, not taken as a number); the blur sits behind `@supports`; the stand-in is used on narrow screens and for «less transparency», «more contrast» and forced colours; at most **two** glass surfaces on a page, never nested, not on rows and cards; measured on the cheapest target phone before any merge (outside numbers are reports).

**Is every pair of text and ground checked at 4.5 to 1 today?** Read at dev `302c6c80e` (`crates/core/src/theme/derive.rs`): **yes for 31 listed pairs of solid colours, no for the rest.**
- `PAIRS` has **31** entries: 4.5 for text (default on page, raised, sunken, hover, selected; muted on page, raised, sunken; brand on page, raised, sunken; on-inverse; on-accent; on-state x4; the four states on page and raised), 3 for edges and focus. The test `every_preset_passes_every_pair` runs every preset, roundness, both modes and every band, and a theme that cannot meet a pair is refused with `contrast`.
- **See-through values are not checked at all:** they live in `ModeTokens.extra`, documented "non-opaque values that are not contrast-checked". Glass and anything with alpha sit there.
- **A pair can be skipped silently.** `checks()` builds each check with `filter_map` and `t.colors.get(text)?`, so a pair whose token a scheme does not define simply disappears (by design for the bands, "which carry a subset"). The only guard is `d.checks.len() > 100` over *all* scopes, so one pair missing from one mode would not fail it (the comment says 31 pairs x 2 modes plus bands). **So "skipped" can hide a real pair; nothing catches it.** I found no real hidden pair today (I did not run it), but a regression would be silent. A small test fixes it: *every mode defines all 31 tokens, and every band's subset is named*.
- **Pairs that exist on a page but are not in `PAIRS`:** muted text on hover and selected surfaces, brand text on hover and selected surfaces, text on a blend surface (the badge's own note says the blend shows across the whole badge), text over a backdrop picture with a `scrim`, the `text_fill` blend on a heading (its contrast is a rule inside `text_fill`, written separately), and anything glass.
- **15's 1.83** (a pinned-dark booking button, pale text on amber) is **not explained by `PAIRS`**: `on-accent` on `accent.default` is listed at 4.5. 15 took it on an older base and says v0.18.37 gives dark text on that button, so it must be looked at again; if it still shows, the button uses a pair that is not listed.

So: **glass and text over pictures have no contrast check today**, and the first glass piece should bring one: the text colour against the glass fill *composited over the worst-case ground behind it* (white, black, a photograph), not only against the opaque stand-in.

## 2. What a visitor changes without a new load (page-local state)

Session 5's reading is **nearly right, with four exceptions**: dev has no page-local state a designer can *declare*, but four fixed bits of behaviour exist.

| What a visitor does | On dev? | How it is done | General? |
|---|---|---|---|
| open or close an answer | yes | the `faq` block, native `<details>`, one per item (`themes/default/blocks/faq.html`); each opens on its own, no "only one open" | no: one block only |
| see which slide of a rail they are on | yes | `.l-rail[data-dots]` with `::scroll-marker` (`style.rs`), only where the browser has it | no: one block only |
| switch light and dark | yes | the only decorative script on the public page (`data-site-chrome` in `base.html`, `aria-pressed`, `localStorage "site.mode"`), plus `aria-current` on the menu | no: the one script |
| open the menu on a narrow screen | the header's fold (`site.fold`, CSS in `base.html`) | not read in detail by me | no |
| switch **tabs** | **no** | | |
| **filter or sort** a list | **no** | | |
| **a choice that changes a price** (an option, a size, a plan) | **no** | | |
| open a **dialog** or a popover | **no** | | |
| a **step** of a form, or a field shown only for one answer | **no** | | |

**Proposal, nothing built: "a named choice".** A page declares a choice with its options (data); a block says "show me only when the choice is option X". It is drawn with native controls and no script. F's opinion (passed on by the founder; F's, not his yes) turns it into five conditions, and the proposal stands only with all five:

1. **A choice that matters is a real field of the form**, so the option goes along when the button calls the command. The **server works the price out again** from its own data; what the page showed is display only. (Already so for orders: `order.rs`, "every name and price is the catalogue's, whatever the form said"; a changed total comes back to the buyer.)
2. **A price, or any number that depends on an option, comes from a read**, never from text typed into the page. So my first draft ("prices stored per option with the choice") was wrong: prices live **with the product** and are read. A product has no options with their own price today: `varies` in `category.rs:65` is stored and "not used yet". So **a price that follows a size waits for options on a product**, which is a stored shape and the founder's question.
3. **What is hidden is truly hidden, not just invisible** (`hidden`, `inert`, `display:none`: out of the tab order and the accessibility tree); dialogs use the browser's own parts; **each pattern (tabs, filter, dialog) is tried once with a keyboard and a screen reader** before it ships.
4. **A limit** on choices per page and options per choice, because two choices at once multiply the hidden content (3 x 4 = 12 states to keep right).
5. **What it does NOT give:** the state is not in the address (no back button through it, no link to a state), and it is no text search. Those are behaviour and belong in a coded piece.

**Which choices are fields, and which only change the view.** A tab or filter *outside* a form is not posted. So two kinds, said in the data: a choice **inside a form** is a field (it goes with the command and the server re-derives everything from it); a choice **outside a form** is *view only* (it can show and hide; it may never carry a price or anything the server must trust). Tabs, filter and dialog are view only and can come first; the price that follows an option needs the product's options (point 2).

**What the pieces need from the browser** (checked 28 Dec from MDN and Chrome's documentation; items marked * are from memory, not searched):

| Piece | Mechanism | Browsers that have it | Before it |
|---|---|---|---|
| tabs, filter, a choice | radio or checkbox plus `:has()` *(`:has()` is already used in `base.html`)* | `:has()` since Chrome 105, Safari 15.4, Firefox 121* | every option shows at once |
| exclusive accordion | `<details name>` | Chrome and Edge 120, Safari 17.2, Firefox 130 (Sept 2024); MDN: Baseline 2024 | each item opens on its own, as the FAQ does today |
| popover (a menu, a tip) | `popover` and `popovertarget` | Chrome 114, Safari 17, Firefox 125* | no overlay; the content is shown inline |
| **a true modal dialog** | `<dialog>` opened by a button with `command="show-modal"` and `commandfor` (the *invoker commands*), no script | Chrome and Edge 135, Firefox 144, Safari 26.2 (a report; I could not confirm the Safari version on the vendor page); MDN: Baseline 2025, "newly available" | `popover` does **not** hold focus, so it is not a modal; without invoker commands a modal needs `showModal()`, which is script. **Do not promise a no-script modal to a site whose visitors have older browsers**: either inline content, or a few bytes of script counted against the ceiling |

Sources: MDN "Invoker Commands API", InfoQ (Jan 2026) on invoker commands, MDN and Chrome's "Exclusive accordion". The script ceiling (2,048 bytes raw; 728 used today on a real page) is untouched by tabs, filter and the accordion; a modal on older browsers is the one place it would not be.

To decide: how a choice is named and scoped (one page, one block), and how it composes with the form (a form field *is* a choice). **The restaurant sample's list (cell-design, tonight) is its first test.**

## 3. In one line

Of ten abstractions, dev says **arrangement, surface and adapting** well; **forms, movement, depth and type** only in part, with much of the rest written and parked on lane A, `local/any-motion` and `claude/form-fields-as-blocks`; and **states and interaction, shape and overlap, media of a site's own, and a list marker** are the missing ones, and they are exactly where the count says the most sections wait (6, 16, 16, 5). No percentage is given: the unit that counts is the section, and 31 of 61 can be said today on lane A with the form's field list.

## 4. What no sketch asked for, so the table misses it (one word each: worth it / later / no)

| Capability | Word | Why, in one line |
|---|---|---|
| Blend modes (`mix-blend-mode`) | later | pure CSS and cheap, but the contrast of text over a blended layer cannot be checked at build; only on decorative layers, after overlap exists |
| Masks and clipped shapes (`mask`, `clip-path`) | **worth it** | it is the "shape" half of the 16 sections that wait for overlap and shape; as named shapes (circle, diagonal edge, blob), never a raw path; an old browser shows the plain box |
| Depth in 3D (`perspective`, `rotateX/Y`) | no (tilt first) | a 2D tilt gives most of the look; real 3D costs a layer per element on a cheap phone and breaks hit-testing and reading order |
| Transitions between pages (`@view-transition`) | **worth it** | one site-wide word (none, fade, slide), CSS only, ignored where unsupported, inside the reduced-motion gate; needs the shared header to stay put |
| Text around a picture (`shape-outside`) | later | one word on an image ("text wraps") once rich text flows around blocks; text *along* a path is SVG and belongs to the `drawing` block, not the engine |
| Columns of text (`column-count`) | **worth it** | one word on a text block ("two columns" for long articles), RTL-safe, one column in an old browser, no cost |
| Video behind a section | later | a new leaf kind (the 21 Dec plan: "no video, a new leaf, code"), autoplay needs the same stop control as endless movement, and the data cost on a cheap phone must be measured; the limits I would accept are in `.claude-drafts/ui-program/shapes/hero-motion-limits.md` |
| Type that varies by weight (variable font axes) | **worth it** | the site's vendored Vazirmatn is already one variable file (111 KB), yet text has only `size`; weight as three words (regular, medium, bold) costs nothing |
| Drawing on a canvas (`<canvas>` plus script) | no | it is script, not data, and the page's script ceiling is 2,048 bytes; the data answer is an SVG `drawing`; a canvas belongs in a `frame` (an embedded page), outside the engine |

## 5. Opened on 28 December: the seven refusals, each with its measure

**The founder's decision, 28 December 2026, about 08:43** (verbatim in `.claude-drafts/supervisor-board/2026-12-28-0843-founder-lifts-seven-refusals.md`): the seven earlier "refusals" in the interface are opened. From now on the rule is not "forbidden" but **"allowed, with a measure"**. This section was a table of choices (what each side gives up); it is now the list of what was opened, what each one is measured by, and who builds it. History stays in the "was refused by" column.

**What does not change** (the founder's own list): Iran's rules (no external source on a page; the decorative script ceiling is the same, 2,048 bytes raw); accessibility ("less motion" means no motion; any movement longer than five seconds has a way to stop it; text stays legible); the assistant writes no number and no address (data comes from a *read*, logic from a *command*); **a stored name stays valid for ever (FD-58)**, so the format of a free value is read once by F before anything is stored at a customer's site.

**The five measures** (the founder's: readability, text not covered, breaking at phone width, page weight, glass on a cheap phone). **The measures and their numbers come from the session `engine-spec`** (a cloud session, not a document: it leads the measures, writes one page on what can be proved from the data alone and what needs a drawn page, and builds the first, see-through surfaces over the worst ground); **the format of a free value and of a layer comes from F's text on the architecture.** I have seen neither yet. What follows are the tests I would write and the numbers already in the code; nothing is invented as a threshold.

| Measure | A test that can be run | A number already in the code |
|---|---|---|
| **Readability** | text colour against the *actual* ground: for solid grounds, the 31 `PAIRS` (4.5 and 3); for see-through, glass and a free colour, the same ratio against the fill *composited over the worst-case ground* (white, black, a photograph) | `PAIRS` in `crates/core/src/theme/derive.rs`; see-through values are in `extra`, unchecked today (1.1) |
| **Text not covered** | in a browser, at the centre of every text box, `elementsFromPoint` must return the text's own element first (a layer may never sit over text), at 360 and 1280, light and dark | none yet |
| **Breaking at phone width** | no sideways scroll, `axe` clean, a picture, at 360 px, with every extreme of every free value | the 360 px check already exists for steps (ADR 0035 found a 6rem space range pushed insets past what a phone holds, by measuring) |
| **Page weight** | bytes of HTML + CSS + script a feature adds, per use and per page, counted in a test (as `motion_adds_no_script` counts script) | the script ceiling, 2,048 bytes raw; about 728 used today on a real page |
| **Glass on a cheap phone** | frame time and paint time scrolling a page under it, at 6x CPU throttle in Chrome and on the cheapest target phone | none; "outside numbers are only reports" |

| # | Opened | Was refused by, when | Measures that apply | Builder (as given by session 5) |
|---|---|---|---|---|
| 1 | **A free canvas: overlap, layers** (FD-18 is lifted by the founder himself) | the founder, FD-18, 7 Dec 2026 | readability, text not covered, phone width | Mbaneshi karbaft (layers) |
| 2 | **A free value on a style** (a length, an angle, a colour), beside the named steps | UI-primitives plan decision S2, 20 Dec | all but glass; plus FD-58 (format read once by F) | not yet named |
| 3 | **Free colour and gradients** | stage-5 plan, 21 Dec; ADR 0045 G3, G5 | readability, weight | not yet named |
| 4 | **Endless movement, a flowing band, a flowing background** | session 2 (me), shape note 22 Dec (M17, M18) | the five-second stop, reduced motion, weight, cheap phone | cell-design (drifting light, moving band) |
| 5 | **More typefaces** (a font file on the site itself; "no external server" stays) | stage-5 plan, 21 Dec | weight, phone width, Persian glyphs | not yet named |
| 6 | **Video** | stage-5 plan, 21 Dec | weight, a stop control, cheap phone | not yet named |
| 7 | **The assistant writing code for a new piece** (after the first six; needs a safe environment) | UI-primitives plan, "later program" | outside the engine's measures | not yet named |

**The order the founder gave for the packages** (by count of sketched sections each stops): glass header (7), layers and overlap (6), flowing light (5), pointer effect (5), flowing band (3), a day-and-time choice without reload (3). **None of them goes to dev without its own measure.** Also asked "right now, without a new design": the whole card as one link, and a pack that can switch the stay-in-view header on.

**What opening each one still costs** (unchanged from before; the guarantee given up is now chosen, not forbidden): raw and free values give up the contrast and layout guarantees *in the places that use them*, and are stored for ever (hence FD-58); layers risk covering text and breaking at 360 px; endless movement needs the stop control and the five-second rule; glass needs a composited contrast check and a cheap-phone measurement; video and fonts cost weight; the assistant writing code needs an environment that cannot hurt the site.

### 5.1 The old places that carry a refusal (for session 3 to mark "lifted, 28 December")

On `origin/dev` (line numbers as read today; the decision ledger needs the FD-18 amendment; the other lines get one line each):

- **FD-18 itself:** `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md:63` (the row); `docs/architecture/ARCHITECTURE_BASELINE.md:311-313` (its amendment, section 20); `docs/adr/0021-design-system.md:4`; `docs/adr/README.md:39`.
- **"No free canvas":** `docs/superpowers/specs/2026-12-06-platform-design.md:289` and `:304`; `docs/superpowers/specs/2026-12-07-rangnameh-composer-design.md:30`, `:119`, `:130`; `docs/superpowers/plans/2026-12-20-ui-primitives.md:21`; `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md:19`, `:381`.
- **Raw values, rungs 3 to 5, S2:** `docs/superpowers/plans/2026-12-20-ui-primitives-stage3-scale.md:42`, `:62`, `:75`, `:921`; `docs/adr/0035-scale.md:34`; `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md:50`; `docs/superpowers/plans/2026-12-21-ui-primitives-stage5b-layout.md:32`.
- **Free colour, gradients, typefaces, video:** `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md:19`, `:344`, `:345`, `:353`; `docs/superpowers/plans/2026-12-21-ui-primitives-stage5e-proof.md:123` (G3); `docs/adr/0045-the-proof-site.md:28`, `:36`, `:38` (G3, G5).
- **The assistant changing code, loadable modules:** `docs/superpowers/plans/2026-12-20-ui-primitives.md:262`; `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md:381`.
- **Loops (my own):** `docs/superpowers/specs/2026-12-22-ui-shape-motion.md` and `docs/superpowers/specs/2026-12-23-ui-shape-hero-motion-limits.md` (both on branches, not on dev when I looked), and the private draft `.claude-drafts/ui-program/shapes/package-5-motion.md:211-228`, `:335-336`, `:348`. ADR 0046's "what waits" is not a refusal.
- **My own pages** (updated by me): `docs/design/2026-12-28-css-html-coverage.md`, `docs/design/2026-12-28-motion-as-data.md`.

This list was made with a grep for FD-18, "free canvas", "rung", "fenced hatch", "no gradients", "no video", "vendored typefaces" and "M17"; a plan that says it another way is not in it.

## 6. The restaurant sample against the code (cell-design's list, 28 Dec: `docs/design/2026-12-28-restaurant-sample-gaps.md` on `claude/public-restaurant`)

18 items: 10 tools, 2 pieces, 6 behaviours. Checked in the code at `claude/lane-a-any-look` and dev `302c6c80e`, not taken from the list. "Parked" = written on a branch, not on dev.

| # | In the sample | Verdict | Evidence |
|---|---|---|---|
| 1 | rings, steam, bobbing labels | **missing** (continuous movement) | no key; and a *drawn* plate with moving parts is also row 11 |
| 2 | pulsing dot | **missing** (`pulse`) | no key; could be the dot of row 12 once that exists |
| 3 | the band of dish names | **missing** (moving band) | no key |
| 4 | soft light behind the headline | **missing** (glowing background) | `hover: glow` is a 2 px ring under a pointer, not this |
| 5 | translucent header that stays | **missing** (glass). Also, as cell-design reports (I did not check the pack loader): a pack cannot switch on `header.stay` | no `backdrop-filter` anywhere in `crates/server/src` or the theme |
| 6 | dark whatever the visitor's setting | **parked, confirmed: `theme.mode` = dark** (#876, ADR 0670-theme-mode, `theme.rs:151` on lane A) | pins the root's `data-color-mode`, and the switch is not drawn. It is part of the theme group, so a pack that carries a theme carries it. Needs the reading release first (older programs cannot read the key) and 15's finding that the pinned-dark booking button has contrast 1.83 |
| 7 | second half of the headline in saffron | **missing. NOT `text_fill`**: `heading.html` wraps the **whole** text in one `<span class="tf">`; it paints the entire heading with a blend, from size `xl` | colour on *part* of a text means a heading's text becomes a list of runs with a role each: a stored shape (today `props.text` is one string) |
| 8 | labels and a big numeral laid over other blocks | **missing** (layering) | no overlap key among the 29; only a shape note of mine; FD-18, section 5.2 |
| 9 | light inside a card that follows the pointer | **missing** | `hover` has lift, glow, grow, underline, bar. A light that *follows* the pointer needs the pointer's position (a few bytes of script); a fixed centre glow needs only CSS |
| 10 | a picture free of the 4:3 frame | **missing**, as cell-design reports (no aspect or crop key among the 29; I did not read the image block's own props) | |
| 11 | a plate drawn in code, moving | **missing**: `drawing` has three shipped drawings (route, thread, tooth); a site's own drawings are the largest blocker of the 61 (16) | |
| 12 | a rounded chip with a dot | **parked, partly: `badge`** (#1013, ADR 0670-badge): a pill, a circle or a sticker; props `text`, `href`, `fill` full, half or outline. **No dot** | the chip is there; the dot is a new word on the badge |
| 13 | "four tables free tonight" | **missing** | `bind` (ADR 0036) reads *records* through a named public source with declared fields, filters and a maximum; a free-table count is *computed* by the booking module. Session 6's P4 ("a block with live data computed by the module") is a sketch only |
| 14-16 | choose a day; choose a time; "a table for tonight at 19:30" | **proposal only** (the named choice, section 2) | see 6.1 |
| 17 | "continue and book" inside the page | **exists on dev**: the `booking` block can be placed on the home page (cell-design did not, as asked) | |
| 18 | a whole card is one link | **missing**: a box has no link; `heading`, `button` and `badge` take an `href` | one new prop on box; a stored shape |

**Count: 1 exists, 2 parked (one only partly), 3 proposal only, 12 missing.** Sv's three guesses: the chip is the badge, **yes for the pill, no for the dot**; always dark is `theme.mode`, **yes, confirmed**; a coloured part of a headline is `text_fill`, **no**: it paints the whole heading.

### 6.1 Does the named choice carry the sample's day, time and the sentence after them?

**Not by itself.** The mechanism fits; one part is missing: *options that come from a read*.

- **Day and time are real fields of the booking form**, so the option goes along with the command, and the server checks the slot again (F's condition 1). The existing booking flow already refuses a taken slot.
- **Free times come from a read** (`appointment.find_slots`), not from the page's stored data. A page with no script cannot ask the server after the visitor picks a day. So the server must **render the times of every offered day up front** (one read for a range, or one per day), and the day choice shows the matching group with `:has()`. That is the missing part: *a choice whose options are bound to a read*, the way `bind` reads records, but for something *computed*. It is P4 of session 6's note. Without it the named choice can carry static options only.
- **The sentence after the choices** ("a table for tonight at 19:30") can be done with **no script and no N x M sentences**: the server renders, with each option, its own label, and one rule per option sets a CSS custom property holding that label as a *string* (`.form:has(#day-3:checked){--day:"Thursday"}`), and a single `::after { content: ... var(--day) ... var(--time) }` writes the sentence. N + M rules, display only, and the words come from the server's own labels (F's condition 2), not from text typed into the page.
- **What a screen reader gets from the sentence (F's condition 3):** generated content (`::after`) is exposed to the accessibility tree by the main browsers, but it is not in the page's text (it cannot be selected, searched or translated by a page translator), and **a change in it is not announced**: a live region reacts to changes in the page's elements, not to a pseudo-element's `content`. So a screen-reader user who picks a day and a time hears the *radio buttons* ("Thursday, selected") because they are real controls, **not** the sentence, which stays a visual confirmation only. It must never be the only place a fact appears. If the sentence is to be heard, it needs a real element and a live region updated by script (a few bytes, counted against the 2,048), or a visible sentence per pair (N x M, too many). **Not tried with VoiceOver or NVDA by me:** F's rule (each pattern tried once with keyboard and screen reader) is not met by this page; it is a requirement before the piece ships.
- **Limits (F's condition 4):** 7 days x about 16 times is 112 radio fields and 23 rules to render: acceptable, to be measured; 30 days x 30 times is not. A number must be fixed.
- **What it costs:** the page must not be cached (a free-slot read changes by the minute), so it is rendered per request with `no-store`; and the choice is **not in the address** (no back button through it, no link to "Thursday 19:30"), where today's booking block, which reloads with `?s=&p=&d=`, has both. That is the real trade: no reload, no link.
- **The live number** ("four tables free tonight", row 13) is the same read, shown as a number: also needs the computed source.

So the restaurant's first test says: the named choice is right for the *view* (tabs, filter, a dialog) today; for booking it also needs **options bound to a computed read**, and the founder should know that the cost is the address.
