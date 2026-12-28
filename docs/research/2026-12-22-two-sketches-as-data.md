# Two landing sketches rebuilt as data: what the engine could say and what it could not

**Date:** 2026-12-22 · **Status:** research record, non-authoritative. No engine code was changed. **For:** the `ui` lane, as a backlog.

**The score is of 2026-12-22.** Added to the engine since (read in the code at `a76d408cc`, 2026-12-28): the row that scrolls sideways (`rail`), and `span`, `span_rows` and `stay` (this release reads and draws these three but does not yet let anyone write them); also text sizes, the site's own tones, and the blocks `icon`, `frame` and `drawing`. The sections were not counted again, so the tables below say what was missing on 22 December, not today.

## What was done

Two hand-written landing sketches ("notebook" and "counter", plain HTML and CSS, about 44 KB each) were rebuilt as packs, using only what `dev` offers at `ff1e516`: sections, blocks, the layout blocks (`stack`, `grid`, `box`, `heading`, `paragraph`, `button`, `divider`), one piece, a look, theme settings with scales, the chrome settings and the form action.

- `docs/research/2026-12-22-two-sketches/notebook/pack.json`: 8 sections, 110 nodes, look `neo`, faces Lalezar and Vazirmatn, one piece `lib_step`.
- `docs/research/2026-12-22-two-sketches/counter/pack.json`: 8 sections, 80 nodes, look `soft`, one piece `lib_step`.

Each pack was applied to a fresh site with `karb pack apply` and served with `karb serve`; both applied without a refusal. Each page was then compared with its sketch in a browser at 1280 and 360 pixels wide, with motion on and with reduced motion. Nothing under `crates/` or `web/` was touched. Where a part could not be said as data it was left out, or a still stand-in made of boxes and text was put in its place and is marked below.

**Not checked:** dark mode, a second browser, the dashboard editor opening these pages, and whether an owner could have built them by hand in the editor.

## The result in one table

"Whole" means a visitor gets the same content, order, layout and behaviour. "In part" means the words and the layout are there and something visible is missing. No section was impossible outright, because every section's words fit some block.

| Section | Notebook | Counter |
|---|---|---|
| Header and footer | in part | in part |
| 1. Hero | in part | in part |
| 2. What you get today | in part | **whole** |
| 3. Three steps | in part | in part |
| 4. Industries | in part | in part |
| 5. Why | in part | **whole** |
| 6. Roadmap | in part | in part |
| 7. Questions | **whole** | **whole** |
| 8. Request form | in part | in part |
| **Whole sections** | **1 of 8** | **3 of 8** |

Content and reading order: 8 of 8 on both pages. The request form works for real on both (it runs `lead.intake`), which the sketches' forms do not.

## Section by section

The missing thing is named in the primitives' words: a Node kind, a Style key, a Scale step, a Binding, an Action, a layout block or an asset kind.

### Notebook

| Section | Said as data | Not expressible, and the smallest missing thing |
|---|---|---|
| Header, footer | Logo, name, menu, the call-to-action button, the footer note (chrome settings). | The header does not stay in view on scroll: **Style key `sticky`** on the header slot. The page ground is ivory in the sketch and cannot be set: **Scale: a colour role for the page ground**. |
| 1. Hero | Two columns (`grid` with `tracks`), the statement as `heading` level 1, lead, button, reassurance, the rule and the four trust lines in a responsive grid. | The "desk": a sample site with two moving cursors, a line that drops into place and an approval note, on a loop. A still made of boxes stands in. Missing: **Motion: a timed sequence over several nodes** (the scales have enter and hover only), **Style keys `overlap` and `tilt`** (notes lie over the browser at an angle), **asset kind: vector drawing** (cursors, clock). The four ticks: **Node kind `icon`**. |
| 2. Today | Four panels in a two-column grid, each a `box` with a surface, heading and text; enter and hover. | Four sticker colours (saffron, coral, turquoise, lapis): only four surfaces exist and two are neutral, so two panels share one. **Scale: named colour steps beyond the four bands, and `surface` taking one.** One drawing per panel: **asset kind: vector drawing**. Tilted, uneven outlines: **Style keys `tilt` and `shape`** (the sketch uses three clip-path shapes). |
| 3. Steps | Three cards from the piece `lib_step` (number, title, text). | The number as a round badge sitting on the card's edge: **Node kind `badge`** plus **Style key `overlap`**. The drawn line joining the steps: **a `connector` between siblings of a grid** (a Style key on the container). |
| 4. Industries | Nine pills in a wrapping row, the last one a link, and the closing line. | Each pill in its industry's own two colours: **a per-node colour pair** (the same missing colour steps as section 2, or a `tone` Style key bound to data). Tilt. |
| 5. Why | A narrow section on a muted band, a card with heading and lead text, the key phrase in bold. | The hand-drawn underline under the key phrase: **inline mark in rich text** (markdown has bold and nothing else to hang a drawing on). The torn-paper outline: **Style key `shape`**. |
| 6. Roadmap | Three columns, each a card with a heading and a markdown list. | Ticks for "now", hollow dots for later: **Node kind `list` with a marker icon per item**. A status colour per column: colour steps again. |
| 7. Questions | `faq`, variant `accordion`. Same behaviour as the sketch. | Nothing. |
| 8. Request | A brand panel in two columns: heading and two lines, and the `form` block, variant `compact`: name, phone, consent tick, privacy link, submit. | The "free" starburst sticker on the panel's corner: **asset kind: vector drawing** with **Style key `overlap`**. The panel's turquoise: colour steps. |

### Counter

| Section | Said as data | Not expressible, and the smallest missing thing |
|---|---|---|
| Header, footer | As above. | The quiet (grey) header button: the chrome call-to-action has no `kind`. |
| 1. Hero | Statement, lead, the stage panel with a still sample site, the button and reassurance in a row. | The builder bar: a text input and a select whose values change the preview as the visitor types, and a button that scrolls to it. Missing: **Node kinds `input` and `select` outside a form**, **a Binding to page-local state** (a node's text reads a value the visitor set), and **an Action `set`** that writes it. The preview's colours and corner radius change with the industry: **Style values bound to data**. |
| 2. Industries | Eight cards (`cards`, variant `grid`) with name and one line, and the closing line. | The category rail: eight chips in one scrolling row with snap, and previous and next buttons: **layout block `rail`** (scroll-snap exists only inside `gallery` and `shop_products`). Choosing a chip highlights its card and repaints the hero preview: the same **state Binding and `set` Action**. A small drawn thumbnail and an icon per industry: **asset kind: vector drawing**, **Node kind `icon`**. Each card in its own colours: per-node colour. The card grid resizes by its container, not the screen: **`Responsive` by container width**. |
| 3. Today | A full-width brand band (section `band`), heading, four columns that fold to two and one. | Nothing visible. The band's heading is much larger in the sketch; see type steps below. |
| 4. Steps | Three tiles from `lib_step`. | The progress line that fills as the page scrolls: **`connector`** with **a scroll-linked Motion step** (enter is the only scroll-driven motion). Number badge as in notebook. |
| 5. Why | Split: heading at the start, large text at the end (`grid`, `tracks: end_wide`). | Nothing. |
| 6. Roadmap | Three columns, a pill label over each list. | The pills are full, half-filled and outlined to show progress: a `badge` with a `fill` step; today only a surface. List markers as in notebook. |
| 7. Questions | Split: heading and `faq`. | Nothing. |
| 8. Request | A brand panel with heading, line, the form and the four trust lines. | The form as one horizontal bar matching the hero's builder bar: the `form` block's fields are fixed by its template; **`field` nodes as children of `form`**, laid out by `stack` and `grid`. Trust icons. |

### Things that touched every section

- **Type size per node.** `heading` has a level (1 to 4) and no size. The sketches use four heading sizes that do not follow the level: a hero statement, a band heading, section headings, card headings. Section headings came out about half the sketch's size. Missing: **Style key `size` on `heading` and `paragraph`, taking a type Scale step**.
- **The `marker` and `strong` variants of `paragraph`** are the only way to make a label; neither draws a pill or a circle.
- **Motion.** Notebook has 12 keyframe animations, counter 7. `enter` (fade, rise, zoom) and `hover` (lift, glow) covered the entrances and the lifts, about a third of them. The rest are loops, sequences and scroll-linked progress.
- **Drawings.** 28 in notebook, 16 in counter, all inline vectors. None could be carried: storage takes JPEG, PNG, WebP and GIF, and no block takes a drawing or an icon name. This is the largest single gap by count.

## What worked without friction

Worth keeping as it is: sections with bands gave the full-width colour band at once; `grid` with responsive `columns` and `tracks` gave every split and every folding grid, at both widths, with no breakpoint written by hand; the piece (`lib_step`) removed the repetition and was checked on install; `faq` and `form` matched the sketches' behaviour; the look (`neo` for notebook's hard outlines and offset shadows, `soft` for counter's pills) carried more of each sketch's character than any single block; the type faces (Lalezar) were already vendored; a pack of 110 nodes applied on the first attempt.

## Found in passing

Facts, not requests:

- A block `style` with one unknown key or one bad value is dropped whole and silently on read; the page still saves and renders without it. The same holds for a child that lacks `props`.
- `media/<file>` inside a pack's `compositions` is not uploaded.
- A pack only adds, so every trial needed a fresh site.

## The missing things, in order

Ordered by how many of the two pages each unblocks, then by how many sections. "Both" is 2 pages.

| # | Missing thing | Kind | Pages | Sections it unblocks |
|---|---|---|---|---|
| 1 | Vector drawings: an asset kind for a safe vector image, and a Node kind `icon` that names one | asset kind, Node kind | both | notebook 1, 2, 3, 6, 8; counter 2, 8 |
| 2 | Colour steps beyond the four bands (a named palette per site, a page-ground role), with `surface` and a per-node `tone` taking a step | Scale step, Style key | both | notebook header, 2, 4, 6, 8; counter 2 |
| 3 | Type size on a node: Style key `size` taking a type step | Style key, Scale step | both | every heading on both pages |
| 4 | Node kind `badge` (number circle, pill label, sticker; with a `fill` step) | Node kind | both | notebook 3, 8; counter 4, 6 |
| 5 | A `connector` between siblings of a `grid` or `stack` | Style key | both | notebook 3; counter 4 |
| 6 | Node kind `list` with a marker per item | Node kind | both | notebook 6; counter 6 |
| 7 | Page-local state: a Binding that reads a value the visitor set, an Action `set` that writes it, and Node kinds `input` and `select` outside a form | Binding, Action, Node kind | counter | counter 1, 2 |
| 8 | `field` nodes as children of `form`, laid out by the layout blocks | Node kind | counter | counter 8 (and any form that is not a column) |
| 9 | Layout block `rail`: one scrolling row with snap and previous and next | layout block | counter | counter 2 |
| 10 | Style keys `overlap`, `tilt` and `shape` | Style key | notebook | notebook 1, 2, 3, 4, 5, 8 |
| 11 | Motion beyond enter and hover: a timed sequence over several nodes, a loop, and progress linked to scroll | Scale step (motion) | both | notebook 1; counter 4 |
| 12 | Style key `sticky` (header slot first) | Style key | notebook | notebook header |
| 13 | `Responsive` by container width | Scale (screen) | counter | counter 2 |
| 14 | An inline mark in rich text that a look can draw (underline, highlight) | Node kind (inline) | notebook | notebook 5 |
| 15 | `kind` on the chrome call-to-action | props | counter | counter header |

Items 1 to 3 alone would move notebook from 1 to about 3 whole sections and counter from 3 to about 5; items 1 to 6 would leave only the hero open on notebook and the hero, the rail and the form bar open on counter. Those counts are an estimate from the tables above, not a measurement.

## How to see it

```
karb migrate    --config site.toml
karb pack apply --config site.toml --pack docs/research/2026-12-22-two-sketches/notebook    # or …/counter
karb serve      --config site.toml
```

Use a fresh `data_dir` for each pack. The two packs are research fixtures: they list the `leads` module, carry no pictures, and are not offered as industry packs. They live outside `packs/` because every folder there is a demo the sales form must offer (a dashboard test holds that), so the every-pack test does not apply them; while they sat in `packs/` that test passed with them.
