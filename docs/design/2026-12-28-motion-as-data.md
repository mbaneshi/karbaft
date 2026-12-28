# Motion as data: five tools, designed as one page, not as code

Draft for F and the founder, 28 December 2026 (session 2). Reading and writing only: nothing here was built or run on the Mac for this page.
**No name in it is final.** Every key and every word below is a working name until F and the founder have chosen. The cell-design list of gaps from the
restaurant sample (`docs/design/2026-12-28-restaurant-sample-gaps.md` on `claude/public-restaurant`, due 28 December 20:00) is not read yet; section 9 is where it lands.

**Positions of session 5 (supervisor), which F may turn round:** (1) the script ceiling stays the stricter one, raw under 2,048 bytes as the test measures it today; a wish for more is its own question. (2) Endless movement gets ONE stop for the whole page, in CSS, with no remembered choice in the first step. (3) The tolerant read of the header group goes with the theme's, so the reading release carries both. Sections 5, 6 and 8 are written to these three.

The founder's list, in his words as relayed: continuous movement, appearing while scrolling, a moving band, a glowing background, a glass header. All as data
(one page, not code), all with a ceiling on the public page's script size, all with respect for reduced motion.

## 1. The five against what stands

| # | Tool (owner's words) | What stands today | Where | State | What it lacks |
|---|---|---|---|---|---|
| 1 | **Appearing while scrolling** | `enter` fade, rise, zoom; one animation tied to the block's position in the viewport, CSS only (ADR 0046, accepted 21 Dec) | **dev**, v0.18.37 | exists, in use, checked by `motion_breaches` for reduced motion | `slide` (needs a pair of keyframes per writing direction), exit, section entrances, a length per site (0046 M13); Firefox shows the block still (no scroll-driven animation there) |
| 1 | (same tool, more words) | `sequence` quick, calm: a container's entering blocks come in one after another | **lane A** and `local/any-motion` base, not on dev | written; its tests are in the history of `feat/ui-connector` (676206da9 and after, among them a three-second limit on a whole opening); I did not re-run them | not on dev; whether it plays in Firefox and Safari is not mine to say |
| 1 | (same tool, more words) | `scroll: drift`: a block moves a little slower than the page, never further than the gap under it | `local/any-motion` f3e071639, **parked** | written; Rust tests green; seen only in Chrome, on my own page | Firefox and Safari never seen; one consumer in the 21 sections read |
| 1 | (same tool, more words) | `hold` short, long: a section keeps its one block in view for one or two more screens; released only by the keyboard | `local/any-motion` f3e071639, **parked** | written; Rust tests green; Chrome only | Firefox and Safari never seen; four consumers |
| 2 | **Continuous movement** | nothing. A rule for it is on record and it refuses most of what is wanted now: `loop` limited to decorative things, within 5 seconds, or endless only with a control on the page (decisions M17, M18, `.claude-drafts/ui-program/shapes/package-5-motion.md`) | nowhere | **new** | everything; see 4.1 |
| 3 | **A moving band** (a row that slides by itself) | nothing; **open**; my 22 Dec note refused "a row that scrolls by itself" | nowhere | **new** | everything; see 4.2 |
| 4 | **A glowing background** | `hover: glow` exists (dev): a 2 px ring under a pointer. A glowing *surface*, still or breathing, does not; **open**; the sketch's "breathe" glow was refused with the loops (my note, 22 Dec) | nowhere | **new** | everything; see 4.3 |
| 5 | **A glass header** | `header.stay`: the header stays in view from tablet width up (dev, `crates/server/src/header_ui.rs`). Nothing translucent | dev has the stay; glass is **new** | **new** (the stay stands) | see 4.4 |

What dev has of the five, in one line: `enter` (3 words) and `hover` (`lift`, `glow`; `grow`, `underline` and `bar` are on lane A, not dev), plus the header's stay. Everything else of the five is parked or new.

## 2. What this page reopens

Three decisions of the earlier note are *refusals*; none is closed, no refusal is a reason to build or not to build, and the founder's list asks for exactly what they refused. Each is **open, was refused by session 2 on 22 Dec 2026** (my own recommendation, M17 and M18, a private shape note), with its cost and risk beside it in this page (sections 4 and 5) and in `docs/design/2026-12-28-css-html-coverage.md` section 5:

- **M17, "no loop is built"**: reopened for tool 2 (continuous movement).
- **"A row that scrolls by itself (a ticker)" and "a surface whose colours or pattern keep flowing"** (the refused list): reopened for tools 3 and 4.
- **M18, how a loop meets the five-second rule**: the two answers were (a) it stops by itself within five seconds, (b) it goes on, with one control on the page that stops all movement, "a checkbox, no script". Tools 3 and 4 only make sense as (b). Section 5 proposes (b) for all endless movement and (a) as the default for the rest.

What does **not** change: no script for the movement itself; reduced motion is a rule checked over the whole emitted CSS (0046's `motion_breaches`), not a promise; a site whose own motion setting is «بدون حرکت» emits no motion rule at all; no shipped pack or piece carries motion (0046 M14), so no existing page changes until its owner opts in.

## 3. What an owner chooses: a few words, no numbers

An owner picks one word per tool per place. Distances, durations and curves come from the site's own motion setting (`motion.base`, `motion.distance`), so a site that chooses «ملایم» moves less everywhere at once. (Persian labels are the editor's; English are working names.)

| Tool | Where it is chosen | Words (working) | Notes |
|---|---|---|---|
| Appearing while scrolling | a block's «حرکت» fold (as today) | `enter`: fade, rise, zoom (exists). Parked, joining when moved: a container's `sequence`: quick, calm; a block's `scroll: drift`; a section's `hold`: one screen, two screens | no new word is needed for the words that exist |
| Continuous movement | a block's «حرکت» fold | `float` (a gentle rise and fall), `pulse` (a slight breathing in size) | decorative blocks only (a badge, an icon, a picture, a button), as the earlier rule; never text, never a form |
| A moving band | a *row* container (a stack or grid of items) | `flow`: slow, steady. Direction is the page's writing direction, never the owner's choice | the server renders a second, hidden copy of the items so the loop has no seam; one stored word, no script |
| A glowing background | a section or a box | `glow`: soft, strong. And one more word: still, breathing. The colour is **the site's own**: brand or accent from its palette, never a free colour | two words, not a colour picker |
| A glass header | the header group (beside «سربرگ هنگام پیمایش بماند») | one switch: glass on or off | the blur is the theme's, one value; with the header's stay on or off |

## 4. Per tool: what it stores, how it is drawn, what it costs

Common to all, so it is said once: **CSS first**; a tool that needs script says so and its bytes are counted in section 6; every animation sits inside
`@media (prefers-reduced-motion:no-preference)`; every use of a new CSS feature sits inside `@supports`; the output is checked by the same
`motion_breaches` rule, extended to the new properties; the editor puts every word under the block's closed fold «حرکت», the assistant may set them only when the owner asks.

### 4.1 Continuous movement (`float`, `pulse`)

- **Draws with:** `transform` (translate or scale) and nothing else; `animation-composition:add` so it composes with the block's entrance, hover and lean (as the note's rule 5). No opacity, no colour, no sideways travel: contrast never changes.
- **Cost, to measure:** one keyframe pair per step, once per page; a few dozen bytes per block (the earlier note estimated 78 bytes + ~160 per looping block: an estimate, not a measurement).
- **Reduced motion:** not emitted; the block is still.
- **Older browser:** plain CSS animation, supported everywhere that draws the page; nothing to fall back to.
- **Five seconds:** see section 5. Default (a): a few turns, then it stops by itself.

### 4.2 A moving band (`flow`)

- **Draws with:** one `transform: translateX` on the row; the items are rendered twice by the server (the second copy `aria-hidden` and not focusable), so no script measures anything. In RTL it moves in the reading direction.
- **Touching it:** the band pauses while the pointer is over it or a link in it has focus (`:hover`, `:focus-within`); this is the cheap half of a stop control and costs nothing.
- **Reduced motion:** the band does not move: the row wraps into lines (or scrolls by hand), and every item is shown once. The hidden copy is not displayed.
- **Older browser:** the same (it needs only `transform` and `animation`).
- **Five seconds:** always endless by nature, so it needs the page control of section 5. An owner cannot choose "a band that stops": that is not a band.
- **To measure:** the width of the row; a band of many pictures is the expensive case (decode and layer memory), so the first measurement is a band of 12 images.

### 4.3 A glowing background (`glow`, still or breathing)

- **Draws with:** a pseudo-element behind the content holding a radial gradient made of the site's own colour; *still* is just that. *Breathing* animates only `transform` and `opacity` of that one pseudo-element, never the gradient itself and never a `filter: blur()` that changes (both repaint on the main thread, which is what a cheap phone cannot afford).
- **Colour:** brand or accent from the site's palette, so contrast against the text on top is checked once at build by the existing palette rules (a glow never goes behind text it makes unreadable: the glow's strongest value is capped below the text-contrast floor).
- **Reduced motion:** the glow stays (it is not motion); it stops breathing.
- **Older browser:** a radial gradient is decades old; nothing to fall back to.
- **Five seconds:** *breathing* is endless: it needs the page control (or default (a), a few breaths).
- **To measure:** a full-width section glow on a 6x-throttled CPU and on a real phone: frame times while scrolling, because a large animated layer is what costs.

### 4.4 A glass header (`header.glass`), and what F says glass is

F's reading (relayed; F's, not the founder's yes): glass is **a material, not a height**. Depth is three separate signs: **step** (lightness), **shadow**, **material**. Material is a closed list (`plain`, `raised`, `overlay`, `glass`), each with an **opaque stand-in**, and exactly one generated class carries `backdrop-filter`. So the header's glass is one value of a material word, not its own switch, and the header's `glass` key is then a value of that word (working name `material`) on the header group.

- **Reading text on it:** glass is filled enough that text reads: about **51 to 67% fill for main text, 82% for muted text** (F's numbers; to be proved by a test, not taken). The blur is only behind `@supports (backdrop-filter:blur(1px))`.
- **Where the stand-in is used:** on narrow screens, and under «less transparency» (`prefers-reduced-transparency`), «more contrast» (`prefers-contrast:more`) and forced colours; an older browser without `backdrop-filter` gets it too.
- **Limits:** at most **two** glass surfaces on a page, never nested, never on rows and cards.
- **Contrast, as it is today:** the theme checks 31 text/ground pairs of *solid* colours at 4.5:1 and refuses a look that cannot meet them; **see-through values are explicitly not checked** (they sit in `extra`), so glass has no check yet. The first glass piece must bring one: text against the glass fill *composited over the worst-case ground* (white, black, a photograph), not only against the opaque stand-in. (My earlier line "contrast is checked on the opaque ground" was too generous: that check does not exist for see-through values; see `docs/design/2026-12-28-css-html-coverage.md` 1.1.)
- **It is not motion:** reduced motion leaves it; the three reduced-transparency cases above give the opaque header.
- **Stored in:** the header group, which says `deny_unknown_fields` (`header_ui.rs`): a release that does not know the new key fails to read the group and, in `public.rs`, falls back to "the header scrolls away", losing `stay` too. So the reading release needs `TOLERANT_READ` on the header group (the idea of `local/theme-tolerant-read`) before anything writes it; position 3 of session 5: both together (section 8).
- **To measure, on the cheapest target phone, before any merge:** `backdrop-filter` is the costliest of the five per pixel. Blur radius and the header's height are the two numbers; scroll a long page under it at 6x CPU and on a real phone. Outside numbers are only reports.

## 5. A movement that goes on longer than five seconds: how a visitor stops it

The rule is WCAG 2.2 success criterion 2.2.2: movement that starts by itself, lasts more than five seconds and sits beside other content needs a way to pause, stop or hide it. Tools 2 (float, pulse), 3 (flow) and 4 (breathing) can last longer.

Proposal, to decide (it is M18 again):

- **(a) Finite by default** for `float`, `pulse` and *breathing*: they stop by themselves inside five seconds (turns counted from the site's `motion.base`). No control needed.
- **(b) Endless for `flow`** (and optionally for the others, if the founder wants them endless): **one control on the page**, emitted only on a page that has endless movement (zero bytes otherwise), a real `<input type="checkbox">` with a visible label «توقف حرکت» in the page's language, large enough to touch, reachable by keyboard, and a rule `:has(#stop-motion:checked) *{animation-play-state:paused}`. No script. It stops *all* movement on the page.
- **What CSS alone cannot do:** remember the choice on the next page. A visitor who stops the band on the home page sees it move again on the next. **In the first step this is accepted (position 2): no remembered choice, no script.** If it is wanted later, a remembered choice is a script of about 150 bytes (localStorage), emitted only on pages that have the control, and it is then its own question about the ceiling (section 6).
- Under reduced motion nothing endless is emitted, so there is no control to show.
- The band also pauses by itself on hover and on focus (4.2).

## 6. The script ceiling

The rule in the test (`crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget`): the decorative script of a page (everything except the analytics beacon) stays under 2,048 **bytes uncompressed**, which is stricter than the "2 KiB gzipped" it is described as. A real page, the shipped dental pack's home, today: **728 bytes uncompressed, 416 gzipped** (the light/dark switch and the menu). So there is room for about 1.3 KiB uncompressed.

What this page asks of it:

| Piece | Script? | Bytes |
|---|---|---|
| appearing, continuous movement, band, glow, glass | none | 0 |
| the stop control | none (a checkbox and a rule) | 0 |
| a remembered stop (not in the first step) | about 150 bytes, only on pages with the control | not asked for now |

`motion_adds_no_script` (`crates/server/tests/motion.rs`) already proves that a page with motion has the same script as one without; it is extended to the new tools, and the 2 KiB test stays as it is. **Position 1: the ceiling stays the stricter one, raw under 2,048 bytes, exactly as the test measures it.** The sentence "2 KiB gzipped" is then read as "at most 2 KiB, and the test measures it raw"; a wish for more is its own question, not this page's. Nothing on this page needs more than today's budget.

## 7. What stands still under reduced motion (the one table)

| Tool | With the visitor's «reduce motion» on, or the site's motion off |
|---|---|
| enter, sequence | blocks are shown whole, no start state (as today) |
| drift, hold | the page scrolls normally; a held block is not held |
| float, pulse | nothing moves |
| flow | the row stands still: items wrap, each shown once; no hidden copy |
| glow | the glow stays, still |
| glass | stays (it is not motion), but an opaque header for «reduce transparency» and forced colours |

The checker is `motion_breaches` over every emitted `<style>`: it already refuses any animation or transition outside the no-preference gate; for the new tools it also refuses an endless animation (`infinite`) that is not both inside the gate and accompanied by the page control.

## 8. Stored, and which release reads before which writes

Working keys (names not final): `loop` (float, pulse) on a block; `flow` (slow, steady) on a row; `glow` (soft, strong) and `glow_move` (still, breathing) on a section or box; `header.glass` (a boolean). The parked ones, when they move: `sequence`, `scroll`, `hold`.

`docs/architecture/STORED_SHAPES.md` governs: the measure is the oldest release a site may go back to (today v0.18.35), and **a release writes only what that release reads**. So, for all of these together, in **two releases**, the way `span`, `span_rows` and `stay` were done (one switch, `WRITES_PLACE_KEYS` in `crates/core/src/stored_shapes.rs`):

1. **Reading release R** (the first release after v0.18.37 that carries the reader commit; if the readers join the next train that is v0.18.38): the kernel reads and draws every key above; the editor and the assistant write none (a switch, off); a saved page keeps a key it already holds. **R reads:** `loop`, `flow`, `glow`, `glow_move`, `header.glass`, and the parked `sequence`, `scroll`, `hold` if they join. **R writes: none of them.** R also carries `TOLERANT_READ` on the theme (done in `local/theme-tolerant-read`, now being run by a second pair of eyes) and on the header group (position 3: both together), so a site that goes back to an older release still opens. All readers in **one** commit, so the kernel is touched once.
2. **Writing release W** (the release after R; v0.18.39 in that case; the numbers show the order, they promise nothing): **W writes** all of those keys: the switch is turned on; the editor's fold, the tool schema and the assistant's instructions follow it.

The step back is to R, not to v0.18.35 (the document's own rule). The back-out for a page is `karb pages unmotion`, extended to the new keys.
No pack, twin or shipped piece carries any of them (M14).

## 9. Open for F and the founder

1. Words: `float`/`pulse`, `flow`, `glow`, `glass` are mine. F and the founder name them.
2. M18: finite by default and one page control for what is endless (proposed and position 2), or all endless with the control? A remembered stop is left out of the first step.
3. Which of the parked three (`sequence`, `drift`, `hold`) joins R. They are written, not browser-checked outside Chrome; my reading of 21 sketched sections found 10 already served by words that exist (`enter`, `sequence`, `connector`), 4 wanting `hold`, 1 wanting `drift`, 3 wanting a loop that was refused, 3 that no word covers.
4. The ceiling: position 1 keeps today's, raw under 2,048 bytes; F may turn it round.
5. The restaurant sample's gap list (cell-design, 20:00) may add a sixth word or remove one here; this page is updated after it is read.
6. Cost on a cheap phone is **to be measured, not claimed**: the plan is one sample page per tool, 6x CPU throttle in Chrome for frame time, the trace's layer count and paint time, and the same page on a real low-end Android phone if one can be had. No tool goes in without its number.
