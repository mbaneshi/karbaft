# How far the engine is from "everything in CSS and HTML"

Draft for F and the founder, 28 December 2026 (session 2). Docs only; nothing is built from it before the founder says yes; no name in it is final.
Read at: dev `302c6c80e`; `claude/lane-a-any-look` (lane A); `local/any-motion` f3e071639; the count of the 61 sections is `docs/research/2026-12-27-any-look-count.md` on `claude/any-look-count`
(12 of 61 whole on v0.18.21, 18 on dev `81fddd6db`, 26 on lane A, 31 with the form's field list).

**The principle the table keeps:** the model is a closed word per key (`radius: card`), never a CSS or HTML string. The owner picks words; distances, times and colours come from the site's own scale. A capability that can only be said as a raw string stays *missing*.

**Key counts** (the `STYLE_KEYS` constant in `crates/core/src/site/node.rs`): dev **23** (session 5 counted 24 at the same commit; I find 23 in the constant, so the 24th is outside it or one of us miscounted), lane A **27** (+ `shadow`, `sequence`, `connector`, `text_fill`), `local/any-motion` **29** (+ `scroll`, `hold`). Block kinds on dev: stack, grid, rail, box, frame, stage (containers); heading, paragraph/text, button, divider, icon, drawing, image, gallery, before_after, steps, faq, form, hero, header, footer and the section blocks. CSS is emitted by `crates/server/src/style.rs`, markup by `themes/default/blocks/*.html`.

## 1. The abstractions, how far each is

| Abstraction | On dev (key, file) | Written but parked | Missing | Unlocks, of the 61 | Cost: older browser / cheap phone |
|---|---|---|---|---|---|
| **Arrangement** | `direction`, `columns`, `tracks`, `gap`, `align`, `justify`, `flow`, `span`, `span_rows`, `width`, `height`, `pad`, `space_block`, `space_after`; containers stack, grid, rail (scroll-snap), box, frame, stage | none | three tracks in a grid (stops 3); a width that follows the container (stops 7) | 3 + 7 | none: static CSS. Container queries (the missing width) need a recent browser; before them the blocks stack. Phone: no cost |
| **Surface and colour** | `surface`, `scrim` (`node.rs`); the theme's palette and look (`theme/`) | `text_fill` and the `palettes` block (lane A, #1008); `theme.mode` (#876, with `local/theme-tolerant-read` first) | a gradient that follows the scroll (stops 2); free colour (refused on purpose: colours are the site's own) | 2 (+ the looks) | none for flat colour; a gradient fill on text needs `background-clip:text` (old browsers: plain colour). Phone: none |
| **Type and text** | `size`; the theme's `type_pair`; `heading` levels | `text_fill` (lane A); the `badge` block (a small label, number circle or sticker; lane A, #1013) | a list with a marker per item, e.g. an empty circle for "later" (stops 5); weight, case, line length as words | 5 | none. Phone: none |
| **Shape and overlap** | `radius`, `height` | none | overlap, tilt, clip and shape on a block (stops 16); a border on a box (stops 4) | **16** + 4 | `rotate`, `clip-path`, negative margins: all old-browser-safe, but overlap needs care so it never hides text (contrast and focus). Phone: none (static); a tilt is a layer |
| **Depth and filters** | `scrim` | `shadow` (lane A, #1007: none, soft, deep, hard) | a glass header and any blur or filter; a border | glass is in the founder's list; not counted in the 61 | `backdrop-filter`: older browsers keep an opaque ground; **cheap phone: the costliest per pixel, to measure** |
| **Movement** | `enter` fade, rise, zoom; `hover` lift, glow (`theme/scale.rs`, `style.rs`; ADR 0046) | `sequence`, `connector` (lane A); `scroll: drift`, `hold` (`local/any-motion`); `hover` grow, underline, bar (lane A) | continuous movement, a moving band, a glowing background (all three refused by the 22 Dec rules; see `docs/design/2026-12-28-motion-as-data.md`) | **21**: 10 served by `enter`+`sequence`+`connector`, 4 want `hold`, 1 `drift`, 3 loops (refused), 3 no word | scroll-driven timelines: not in Firefox (the block shows still); everything inside the reduced-motion gate. Cheap phone: compositor-only is cheap; a moving band or a large glow is the case to measure |
| **States and interaction** | see section 2: built-in only | none | any page-local state a designer can declare (stops 6) | 6 | `:has()` is in the code base already (`base.html`); needs a recent browser; before it the choice shows everything. Phone: none |
| **Media and drawings** | `image`, `gallery`, `before_after`, `frame`, `drawing`, `icon`; pictures through the `picture` filter (`render.rs`) | none | a site's own drawings and trade icons: the shared set has no tooth, ruler, scissors, scales, cutlery, no empty circle (stops 16); video, audio | **16** (with the icons) | images: size is the cost (to measure per page); SVG drawings: none. Old browsers: fine |
| **Forms and data in** | `form` block (compact variants; consent; privacy link when the site has one) | the field list as blocks, `form-stack` and `form-bar` (`claude/form-fields-as-blocks`) | conditional fields; steps; a field that changes what the page shows | 5 whole with the field list | native inputs: none |
| **Adapting** | `hide_below`, `hide_from` (breakpoints); reduced motion (a checked rule); light and dark mode | `theme.mode` pin (#876) | a width that follows the container (counted under Arrangement); print; contrast and forced-colours as checked rules | (7, above) | none |

The 61 are not additive: a section often waits for two things at once (the count doc: the held scene makes none whole alone). The order in which the count doc says the missing things unlock the most: drawings and trade icons (16), overlap and shape (16), a list marker (5), then one of page-local state, a border on a box, three tracks, a flowing gradient.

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

## 5. What the table calls "refused on purpose": the choices behind it

These are decisions people took, with a date, and each can be turned round. The founder should see them as choices.

| What is refused | Who, and when | Where it is written | Is it the founder's own decision? | What turning it round would take |
|---|---|---|---|---|
| **A raw value** on a style (a length, a hex), **raw CSS, raw HTML** ("rungs" 3, 4 and 5 of value freedom; owners and the assistant may only name a step of the site's scale) | the UI-primitives plan, decision S2, 20 Dec 2026; repeated in stage 5 (21 Dec) | `docs/superpowers/plans/2026-12-20-ui-primitives-stage3-scale.md` (S2), ADR 0035, `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` | a plan default; the founder approved the program on 20 Dec ("go till the end") and the plan says its defaults "wait for his eye" | rung 3 needs the "fenced hatch" module (RFC stage 0) and a publish-time check that does not exist; rungs 4 and 5 are that module, outside the kernel |
| **Free colour and gradients** (colour only by a role of the site's palette) | the same plans; ADR 0045 rows G3 and G5 (proof site) | stage-5 plan line "no gradients, no free colours"; ADR 0045 | a plan default | rung 3 (above); or more *roles* in the palette, which is a theme decision and needs no new rung |
| **A free canvas: overlap, absolute positioning** (sections, blocks, tokens, not a canvas) | **founder decision FD-18**, 7 Dec 2026 (per the amendment line of ADR 0021); the platform design spec of 6 Dec chose "sections + blocks", reliably editable by an assistant | `docs/superpowers/specs/2026-12-06-platform-design.md`, ADR 0021, `docs/superpowers/plans/2026-12-21-ui-primitives-stage5.md` ("FD-18 stays") | **yes, a founder decision**, so only he can open it | a bounded form of overlap (a few named steps, never free coordinates) may be read as *inside* FD-18; he decides. This is the row that blocks 16 of the 61 |
| **Loops**: continuous movement, a row that scrolls by itself, a surface whose colours keep flowing, anything that blinks, a loop on text | session 2 (me), shape note of 22 Dec 2026, decisions M17 and M18, recommended option (a) | `.claude-drafts/ui-program/shapes/package-5-motion.md` (a private shape note, not in the repository); ADR 0046 "what waits" | **no founder decision on record that I know of**; my recommendation, kept because no sketch loop was a float or a pulse | the founder's list of 28 Dec (continuous movement, a moving band, a glow) already asks for it; see `docs/design/2026-12-28-motion-as-data.md` (one page control, finite by default) |
| **Vendored typefaces only** (six pairs) | stage-5 plan, 21 Dec 2026 | stage-5 plan, "what it still cannot do" | a plan default | add typefaces to the vendored set (a licence and size question, one per pair), or weight steps (section 4) first |
| **Video** | stage-5 plan, 21 Dec 2026: "a new leaf, code" | same | a plan default | a leaf kind and the stop control of the motion page |
| **Loadable modules and the assistant changing code** | stage-5 plan, "out of the program" | same | a plan default | outside the UI engine; not touched here |

Reading it: only **one** of these (FD-18) is the founder's own word; the rest are defaults taken by sessions while he approved the program as a whole, which is why the plans say they "wait for his eye". The two that cost the most are the free canvas (16 sections) and the raw-value rungs (drawings and own icons, 16 sections, would need rung 3 only if drawn as raw paths; as named shapes and icons they need none).
