# Five more landing sketches rebuilt as data: the score for all seven

**Date:** 2026-12-22. **What this is:** a research record, not a plan. It continues `2026-12-22-two-sketches-as-data.md` (pull request #830), uses its method and its numbered list, and adds the five sketches it did not cover. Nothing under `crates/` or `web/` is changed.

**The score, 12 of 61, is of 2026-12-22.** Added to the engine since (read in the code at `a76d408cc`, 2026-12-28): the row that scrolls sideways (`rail`), and `span`, `span_rows` and `stay` (this release reads and draws these three but does not yet let anyone write them); also text sizes, the site's own tones, and the blocks `icon`, `frame` and `drawing`. The sections were not counted again, so the tables below say what was missing on 22 December, not today.

## What was done

Seven hand-written landing sketches exist for the Karbaft home page (plain HTML and CSS, about 40 to 50 KB each). #830 rebuilt two of them, "notebook" and "counter", as packs. This record does the same for the other five: "karbaft" (the one proposed for karbaft.ir), "stage", "ribbon", "film" and "showcase". Each was rebuilt using only what the engine offers: sections, the layout blocks, the built-in content blocks, pieces, a look, theme settings with scales, the chrome settings and the form action.

| Sketch | Pack | Nodes written | Nodes drawn | Engine sections | Pieces | Look | Type pair | Compared in |
|---|---|---|---|---|---|---|---|---|
| My pick | `2026-12-22-five-sketches/karbaft/pack.json` | 192 | 334 | 5 | 3 | `classic` | `lalezar-vazirmatn` | dark mode |
| Stage | `2026-12-22-five-sketches/stage/pack.json` | 166 | 235 | 1 | 7 | `classic` | `estedad` | dark mode |
| Ribbon | `2026-12-22-five-sketches/ribbon/pack.json` | 122 | 209 | 9 | 5 | `soft` | `vazirmatn` | light mode |
| Film | `2026-12-22-five-sketches/film/pack.json` | 105 | 208 | 12 | 6 | `editorial` | `lalezar-vazirmatn` | light mode |
| Showcase | `2026-12-22-five-sketches/showcase/pack.json` | 158 | 262 | 8 | 2 | `minimal` | `vazirmatn` | light mode |

Each pack was applied to a fresh site with `karb pack apply` and served with `karb serve`, using a binary already built on the machine (`karb 0.18.21-32-gecfe4cef`); nothing was compiled. Each page was compared with its sketch at 1280 and 360 pixels wide, with reduced motion and with motion on. Where a part could not be said as data it was left out, or a still stand-in made of boxes and text was put in its place.

The verdict words are #830's. **Whole** means a visitor gets the same content, order, layout and behaviour. **In part** means the words and the layout are there and something visible is missing.

## The result

| Sketch | Whole sections | Source |
|---|---|---|
| My pick | 1 of 8 | this record |
| Stage | 2 of 8 | this record |
| Ribbon | 1 of 9 | this record |
| Film | 2 of 12 | this record |
| Showcase | 2 of 8 | this record |
| Notebook | 1 of 8 | #830 |
| Counter | 3 of 8 | #830 |
| **All seven** | **12 of 61** | |

Content and reading order came through on every page, and the request form works for real on every page (it files a lead), which the sketches' forms do not. The questions section is whole on all seven.

**One convention.** "My pick" draws one thread down the whole page, with a knot at each section heading. Counted in every section it makes that page 0 of 8. Here it is booked once for the page (item M below), as #830 booked the things that touched every section; that leaves the questions section whole, 1 of 8. Type size (item 3) is treated the same way on every page: it touches every heading and is counted in a section only where it is the visible fault.

## Section by section

### My pick

| # | Section | Verdict | Missing |
|---|---|---|---|
| 1 | Hero (type your business name) | in part | 7 page-local state, A device frame, 10 overlap, tilt, shape, 11 motion, 1 drawings and icons, 2 colour steps, C gradient |
| 2 | A day with Karbaft (pinned scenes) | in part | 12 pinned scene, 11 motion, A device frame, 7 page-local state, 3 type size, 2 colour steps, 4 badge, C gradient |
| 3 | Industries | in part | 1 drawings and icons, 2 colour steps, 11 motion |
| 4 | Why | in part | 3 type size |
| 5 | Three steps | in part | 3 type size |
| 6 | Roadmap | in part | 4 badge |
| 7 | Questions | **whole** |  |
| 8 | Request form | in part | 8 form fields |
| | Header and footer | in part | 1 drawings and icons, 2 colour steps, J colour mode, M page thread |

### Stage

| # | Section | Verdict | Missing |
|---|---|---|---|
| 1 | Hero (the product on a stage) | in part | A device frame, D tilt in depth, 11 motion, C gradient, 7 page-local state, 4 badge, 1 drawings and icons, 2 colour steps, K tracks |
| 2 | What you get today (mosaic) | in part | B grid span, F order by screen, A device frame, 10 overlap, tilt, shape, 11 motion, 5 connector, 4 badge, 1 drawings and icons, 2 colour steps |
| 3 | Three steps | in part | 5 connector, 11 motion, 4 badge, K tracks |
| 4 | Industries | in part | 2 colour steps, 4 badge |
| 5 | Why | **whole** |  |
| 6 | Roadmap | in part | 6 list marker, 5 connector, K tracks |
| 7 | Questions | **whole** |  |
| 8 | Request form | in part | 8 form fields |
| | Header and footer | in part | 2 colour steps, 15 header button kind, 1 drawings and icons |

### Ribbon

| # | Section | Verdict | Missing |
|---|---|---|---|
| 1 | Hero (the ribbon) | in part | C gradient, 10 overlap, tilt, shape, 11 motion, A device frame, 2 colour steps, 4 badge |
| 2 | Trust facts | in part | 1 drawings and icons, G line on a box |
| 3 | What you get today | in part | A device frame, 2 colour steps, 11 motion, 10 overlap, tilt, shape, 1 drawings and icons, 4 badge, G line on a box |
| 4 | Three steps | in part | 4 badge, 5 connector, 11 motion |
| 5 | Industries | in part | 1 drawings and icons, 2 colour steps |
| 6 | Why | in part | C gradient, 10 overlap, tilt, shape, 11 motion |
| 7 | Roadmap | in part | 4 badge, 5 connector |
| 8 | Questions | **whole** |  |
| 9 | Request form | in part | C gradient, 10 overlap, tilt, shape, 11 motion, 8 form fields |
| | Header and footer | in part | 2 colour steps |

### Film

| # | Section | Verdict | Missing |
|---|---|---|---|
| 1 | Hero | in part | A device frame, 11 motion, 13 container width, 2 colour steps, 1 drawings and icons, 6 list marker |
| 2 | Chapter: your site, ready | in part | A device frame, 12 pinned scene, 11 motion, 10 overlap, tilt, shape, 13 container width, 2 colour steps, 1 drawings and icons, 6 list marker |
| 3 | Chapter: the alert | in part | A device frame, 12 pinned scene, 11 motion, 10 overlap, tilt, shape, 13 container width, 2 colour steps, 1 drawings and icons, F order by screen |
| 4 | Customers | **whole** |  |
| 5 | Chapter: the edit | in part | A device frame, 12 pinned scene, 11 motion, 10 overlap, tilt, shape, 13 container width, 2 colour steps, 1 drawings and icons, 4 badge |
| 6 | Specifications | in part | B grid span |
| 7 | Three steps | in part | 3 type size, B grid span |
| 8 | Industries | in part | 3 type size, 2 colour steps, 4 badge |
| 9 | Why | in part | 11 motion |
| 10 | Roadmap | in part | 4 badge |
| 11 | Questions | **whole** |  |
| 12 | Request form | in part | 8 form fields |
| | Header and footer | in part | 12 pinned scene, I header and footer surface, J colour mode |

### Showcase

| # | Section | Verdict | Missing |
|---|---|---|---|
| 1 | Hero (the wall of sites) | in part | 9 rail, 11 motion, A device frame, 13 container width, 2 colour steps, 1 drawings and icons, 10 overlap, tilt, shape, B grid span, C gradient, G line on a box, 5 connector |
| 2 | Choose your look | in part | 7 page-local state, A device frame, 2 colour steps, 1 drawings and icons, C gradient, 11 motion, 13 container width, G line on a box |
| 3 | What you get today | in part | 5 connector, 11 motion |
| 4 | Three steps | in part | B grid span, 3 type size |
| 5 | Why | **whole** |  |
| 6 | Roadmap | in part | 4 badge, 11 motion |
| 7 | Questions | **whole** |  |
| 8 | Request form | in part | 8 form fields |
| | Header and footer | in part | 2 colour steps, 15 header button kind, J colour mode |

## The missing things across all seven, in order

Items 1 to 15 are #830's, with its numbers. A to D come from a static audit of all seven sketches made before these rebuilds. F to M were met during these rebuilds; each rebuild lettered its own, and they are merged into one list here. (E, text laid over a picture, was on the audit's list and no rebuild needed it.) "Sections" counts sections of the 61 that the item keeps from being whole; for Notebook and Counter the counts are #830's.

| Item | Missing thing | Kind | Pages (of 7) | Sections (of 61) |
|---|---|---|---|---|
| 11 | Motion beyond `enter` and `hover`: progress linked to scroll, a timed sequence over several nodes, a loop | Scale step (motion) | 7 | 22 |
| 2 | Colour steps beyond the four bands, with `surface` and a per-node `tone` taking a step | Scale step, Style key | 7 | 21 |
| 1 | Vector drawings: a safe vector asset kind, and a Node kind `icon` that names one | asset kind, Node kind | 7 | 20 |
| 4 | Node kind `badge` (number circle, pill, sticker; with a `fill` step) | Node kind | 7 | 18 |
| 10 | Style keys `overlap`, `tilt` and `shape` | Style key | 6 | 16 |
| 8 | `field` nodes as children of `form`, laid out by the layout blocks | Node kind | 6 | 6 |
| A | Node kind `frame`: a browser or phone frame around children or a picture, with one description for the whole | Node kind | 5 | 12 |
| 5 | A `connector` between siblings of a `grid` or `stack` | Style key | 5 | 9 |
| C | A gradient as a `surface` step | Scale step | 4 | 8 |
| 7 | Page-local state: a value the visitor sets, read by a Binding; `input` and `select` outside a form | Binding, Action, Node kind | 4 | 6 |
| 6 | Node kind `list` with a marker per item | Node kind | 4 | 5 |
| 13 | `Responsive` by container width | Scale (screen) | 3 | 7 |
| 3 | Type size on a node: Style key `size` taking a type step | Style key, Scale step | 3 | 6 |
| B | Style key `span` on a grid child | Style key | 3 | 5 |
| 12 | Style key `sticky`, widened from the header to a pinned scene with a scroll length | Style key | 2 | 4 |
| G | Style keys `border` on a box (a line step, all sides or one) and `divide` on a container | Style key | 2 | 4 |
| F | Style key `order` on a child of a grid or stack, by screen | Style key | 2 | 2 |
| 9 | Layout block `rail`: one scrolling row with snap | layout block | 2 | 2 |
| K | `tracks` with a content-sized or fixed track, and three tracks | Style key | 1 | 3 |
| D | `tilt` in depth | Style key | 1 | 1 |
| 14 | An inline mark in rich text that a look can draw | Node kind (inline) | 1 | 1 |

Met at the level of the page, not counted in sections:

| Item | Missing thing | Pages |
|---|---|---|
| J | Theme key `mode` (light, dark, the visitor's) | My pick, Film, Showcase; every rebuild met it |
| I | `surface` on the header and footer slots | Film; the same fact is behind item 2 on five headers |
| L | Type and space steps that change by screen | Stage, Ribbon, Showcase |
| H | Style key `width` on a block (a measure step) | Ribbon (worked around with a two-track grid) |
| M | A `connector` down the page, through its sections, with a marker at each heading | My pick |
| 15 | `kind` on the chrome call to action | Stage, Showcase, Counter |

**What the wider measurement changes in #830's order.** Motion (item 11) was eleventh on two pages and is first on seven: every sketch has scroll-linked motion that `enter` cannot stand in for. Overlap, tilt and shape (item 10) moves up to fifth. A device frame (A) blocks twelve sections and was on no list. Items 1, 2 and 4 keep their place at the top.

## What worked without friction

- `grid` with responsive `columns` and `tracks` gave every split and every folding grid on all five pages, with no breakpoint written by hand; the sketches' own breakpoints were set once in `scales.screen`.
- Pieces carried all repetition and were checked on install: up to seven pieces in one pack, variants of one piece, a list repeat (`bind.each`), an optional prop that drops its node, and a slot filled differently in two places.
- Bands gave the dark and light alternation; with the primary colour set to a sketch's ink, `brand` is that ink exactly.
- A full-screen scene is one `box` with `height: screen` and `justify: center`. A text measure inside a wide section is a `grid` with `tracks` and one child.
- Scales took each sketch's own numbers (page width, display size, corners, section space).
- `faq` and `form` behaved as the sketches' do; every form filed a lead and showed its thanks state.
- Node ids are element ids, so in-page anchors work without a section each.
- Packs of 105 to 192 nodes applied; three of the five applied on the first attempt.

## Found in passing

Facts, not requests.

- Two sections with a band cannot touch. Each keeps a bottom margin of the section space step, the page ground shows there as a stripe, and the scales refuse a step of 0 ("each step must be larger than the one before it"). So a dark page has to be one section, and Stage is one engine section for eight sketch sections.
- Only `brand` keeps its colour in both colour modes. `light`, `muted` and `inverse` swap with the visitor's mode, and so do the header, the footer and the page ground. A page that is dark by design, or light only, is inverted for a visitor in the other mode.
- `width: "full"` on a section is in `crates/core/tests/fixtures/schemas.json` and is refused by this binary ("unknown variant `full`, expected `narrow`").
- Depth: six block levels under a section; a seventh is refused (`node.depth`). A slot fill counts one level. A device mock reaches the limit quickly.
- A style on a piece instance: `space_after` is drawn, `enter` writes nothing and says nothing. The same holds in #830's packs: their `enter: rise` on `lib_step` never ran.
- `tracks` together with `columns` is refused at install; `tracks` always starts at the tablet screen and offers 1:1, 2:1 and 1:2.
- A box with no child is not drawn, so a bar or a swatch cannot be made from a box. A box has no `direction`.
- `align` on a container also sets the text alignment of everything inside it.
- `enter` runs over a block's whole entry into the screen, so a tall block stays faint until it is fully in view.
- The compact form folds to two columns by the screen's width, not by the width of the column it sits in.
- The header button takes the menu's text colour. With a dark accent, or in dark mode, its label is hard or impossible to read.
- Every `#anchor` menu link is marked as the current page, because its path equals the page's.
- The form's and the footer's `/privacy` link answers 404 on a fresh site.
- Block style keys on a leaf (`space_after`, `hide_below`, `hide_from`, `enter`, `hover`) are written as a rule for `.block[id="…"]`, not as `data-*` attributes.

## How it was checked, and what was not

- Each of the five packs was applied twice to a fresh site: once by the session that wrote it, once again for this record. No apply was refused.
- A small check read each served page and compared it with its pack: every styled block was drawn with its style, and no id was used twice.
- Pictures of each sketch and its pack page were compared at 1280 and 360 pixels wide, with reduced motion, and at two or more scrolled positions with motion on. Dark-by-design sketches were compared in dark mode, the others in light mode.
- The text of each pack was taken from its sketch; one rebuild checked this by script (117 of 117 strings); another reports that all 146 of its strings come from the sketch.
- Not checked: a second browser, a real phone, widths between 360 and 1280, keyboard and screen-reader use, the dashboard editor opening these pages, whether an owner could build them by hand, the rest of the test suite (no code changed).
- The verdicts are judgements made by looking, by one reader per page with one brief; the two pages of #830 were judged by another session.

## How to see it

```
karb migrate    --config site.toml
karb pack apply --config site.toml --pack docs/research/2026-12-22-five-sketches/ribbon    # or karbaft, stage, film, showcase
karb serve      --config site.toml
```

Use a fresh `data_dir` for each pack. The five packs are research fixtures: they list the `leads` module, carry no pictures, and are not offered as industry packs. They live outside `packs/` for the reason #830 gives.

## The score as a test

The number to move is 12 of 61. After a change to the page vocabulary lands, the seven packs are rewritten to use it, applied again, and the sections counted again.
