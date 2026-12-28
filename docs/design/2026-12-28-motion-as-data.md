# Motion as data: five tools, designed as one page, not as code

Draft for F and the founder, 28 December 2026 (session 2). Reading and writing only: nothing here was built or run on the Mac for this page.
**Status after the founder's decision of 28 December, about 08:43: the seven earlier refusals are opened ("permitted, with a measure"); endless movement, a flowing band and a flowing background are among them.** **F has answered the three questions (UI_ENGINE.md, point 10, 28 December; written into this page below): one stop button for the whole site, in the frame, with the keyboard; the script ceiling unchanged, measured raw; the words still / floating / turning / flowing with calm / normal, and a free duration with a safe floor.** Where a section below still speaks of a checkbox on the page or of positions "F may turn round", the section 5 and 6 text and the box "F's answers" under it win. **No name in it is final.** Every key and every word below is a working name until F and the founder have chosen. The cell-design list of gaps from the
restaurant sample (`docs/design/2026-12-28-restaurant-sample-gaps.md` on `claude/public-restaurant`, due 28 December 20:00) is not read yet; section 9 is where it lands.

**Positions of session 5 (supervisor); F's answer of 28 December keeps (1) and (3) and replaces the form of (2) (see "F's answers" below):** (1) the script ceiling stays the stricter one, raw under 2,048 bytes as the test measures it today; a wish for more is its own question. (2) Endless movement gets ONE stop for the whole page, in CSS, with no remembered choice in the first step. (3) The tolerant read of the header group goes with the theme's, so the reading release carries both. Sections 5, 6 and 8 are written to these three.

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
| 3 | **A moving band** (a row that slides by itself) | nothing; my 22 Dec note refused "a row that scrolls by itself"; **opened by the founder 28 Dec** | nowhere | **new** | everything; see 4.2 |
| 4 | **A glowing background** | `hover: glow` exists (dev): a 2 px ring under a pointer. A glowing *surface*, still or breathing, does not; the sketch's "breathe" glow was refused with the loops (my note, 22 Dec); **opened by the founder 28 Dec** | nowhere | **new** | everything; see 4.3 |
| 5 | **A glass header** | `header.stay`: the header stays in view from tablet width up (dev, `crates/server/src/header_ui.rs`). Nothing translucent | dev has the stay; glass is **new** | **new** (the stay stands) | see 4.4 |

What dev has of the five, in one line: `enter` (3 words) and `hover` (`lift`, `glow`; `grow`, `underline` and `bar` are on lane A, not dev), plus the header's stay. Everything else of the five is parked or new.

## 2. What the founder opened, and what did not change

Three decisions of my earlier note (22 Dec 2026, M17 and M18; a private shape note) were refusals: no loop, no row that scrolls by itself, no surface whose colours keep flowing. **The founder opened them on 28 December (about 08:43):** the rule is no longer "forbidden" but **"allowed, with a measure"** (full text and the other six openings: `docs/design/2026-12-28-css-html-coverage.md` section 5). Nothing below is held back by the old refusals, and none is used as a reason.

What did **not** change, and every tool here must pass:

- **No external source on a page**; the decorative script ceiling is the same (2,048 bytes raw, today's test).
- **Reduced motion means no motion**; **any movement longer than five seconds has a way to stop it**; text stays legible.
- No motion rule at all for a site whose own motion setting is «بدون حرکت»; no shipped pack or piece carries motion (0046 M14), so no existing page changes until its owner opts in.
- The assistant writes no number and no address; a stored name stays valid for ever (FD-58).
- **The measure** of each tool: the five of the founder's list (readability, text not covered, breaking at phone width, page weight, glass or heavy motion on a cheap phone). The measures and their numbers come from the session `engine-spec` (the format of a free value and of a layer from F's text on the architecture); I have not seen either yet, so each tool below says *what is measured*, not a number.

## 3. What an owner chooses: a few words, no numbers

An owner picks one word per tool per place. Distances, durations and curves come from the site's own motion setting (`motion.base`, `motion.distance`), so a site that chooses «ملایم» moves less everywhere at once. (Persian labels are the editor's; English are working names.)

| Tool | Where it is chosen | Words (working) | Notes |
|---|---|---|---|
| Appearing while scrolling | a block's «حرکت» fold (as today) | `enter`: fade, rise, zoom (exists). Parked, joining when moved: a container's `sequence`: quick, calm; a block's `scroll: drift`; a section's `hold`: one screen, two screens | no new word is needed for the words that exist |
| Continuous movement | a block's «حرکت» fold | `floating` (the place of a block moves a little), `pulsing` (the size or the opacity of a block changes a little), `turning` (the angle of a block that turns where it stands) | decorative blocks only (a badge, an icon, a picture, a button), as the earlier rule; never text, never a form |
| A moving band | a *row* container (a stack or grid of items) | `flow`: slow, steady. Direction is the page's writing direction, never the owner's choice | the server renders a second, hidden copy of the items so the loop has no seam; one stored word, no script |
| A glowing background | a section or a box | `glow`: soft, strong (what it is). And its light: `light`, whose steps include breathing (the light's opacity rises and falls). The colour is **the site's own**: brand or accent from its palette, never a free colour | two words, not a colour picker |
| A glass header | the header group (beside «سربرگ هنگام پیمایش بماند») | one switch: glass on or off | the blur is the theme's, one value; with the header's stay on or off |

### 3.1 The words, and what each moves (F, 28 December: one word, one thing)

| Word (Persian) | Moves exactly | Never also | Draws with |
|---|---|---|---|
| **floating** (شناور) | the place of an element | its size, angle or opacity; a breathing glow is not floating | `translate` |
| **turning** (چرخان) | the angle of an element that turns where it stands | its place; a moving ground is not turning, it is flowing | `rotate` |
| **pulsing** (تپنده) | the size or the opacity of an element (two steps, one thing in each) | its place or angle | `scale`, or `opacity` |
| **flowing** (روان) | the place of a row or of a ground | the angle or size of what flows | `translateX` of a row; a ground's background position |
| **light** (نور) | the opacity of the light; the breathing glow is a step of light itself | the glow's size or place | `opacity` of the glow's layer |

Speed beside them: calm / normal, or a free duration with a floor (section 9). `still` is the absence of the word.

**Values corrected so that none moves two things:** (1) my earlier `pulse` was "a slight breathing in size" with a transform: now `pulsing`'s size step is `scale` only, and an opacity step is a separate value; (2) my earlier breathing glow animated `transform` and `opacity` together: now `light` moves opacity only; (3) `float` (rise and fall) is `floating` and uses `translate` only. **Nothing stored changes meaning:** none of these words exists on dev or on any live site (they are new here), so no saved value reads differently. For sv, written down: on dev only `enter` (fade, rise, zoom: it moves one thing at a time through the entrance, outside this list) and `hover: lift`/`glow` exist, and I did not touch them; parked `scroll: drift` moves the place of a block with the page's scroll (reads as floating-by-scroll, one thing) and `hold` moves nothing.

## 4. Per tool: what it stores, how it is drawn, what it costs

Common to all, so it is said once: **CSS first**; a tool that needs script says so and its bytes are counted in section 6; every animation sits inside
`@media (prefers-reduced-motion:no-preference)`; every use of a new CSS feature sits inside `@supports`; the output is checked by the same
`motion_breaches` rule, extended to the new properties; the editor puts every word under the block's closed fold «حرکت», the assistant may set them only when the owner asks.

### 4.1 Continuous movement (`floating`, `pulsing`, `turning`)

- **Draws with, one thing per word:** `floating` = `translate` only; `turning` = `rotate` only; `pulsing` = `scale` only (the size step) or `opacity` only (the opacity step), never both in one value. All use `animation-composition:add` so they compose with the block's entrance, hover and lean (as the note's rule 5). No colour. **Contrast:** floating, turning and pulsing-by-size never change it; **pulsing-by-opacity does**, so it is allowed only on blocks with no text (a badge's picture, an icon, a decorative image), and the measure checks the lowest opacity against the text-contrast floor where text is near.
- **Cost, to measure:** one keyframe pair per step, once per page; a few dozen bytes per block (the earlier note estimated 78 bytes + ~160 per looping block: an estimate, not a measurement).
- **Reduced motion:** not emitted; the block is still.
- **Older browser:** plain CSS animation, supported everywhere that draws the page; nothing to fall back to.
- **Five seconds:** see section 5. Default (a): a few turns, then it stops by itself.

### 4.2 A moving band (`flow`)

- **Draws with:** one `transform: translateX` on the row; the items are rendered twice by the server (the second copy `aria-hidden` and not focusable), so no script measures anything. In RTL it moves in the reading direction.
- **Touching it:** the band pauses while the pointer is over it or a link in it has focus (`:hover`, `:focus-within`); this is the cheap half of a stop and costs nothing.
- **Reduced motion:** the band does not move: the row wraps into lines (or scrolls by hand), and every item is shown once. The hidden copy is not displayed.
- **Older browser:** the same (it needs only `transform` and `animation`).
- **Five seconds:** always endless by nature, so it needs the site's stop button of section 5. An owner cannot choose "a band that stops": that is not a band.
- **To measure:** the width of the row; a band of many pictures is the expensive case (decode and layer memory), so the first measurement is a band of 12 images.

### 4.3 A glowing background (`glow` and its `light`)

- **Draws with:** a pseudo-element behind the content holding a radial gradient made of the site's own colour; *still* is just that. *Breathing* is a step of `light` and animates **only the `opacity`** of that one pseudo-element (not its transform: that would be a second thing), never the gradient itself and never a `filter: blur()` that changes (both repaint on the main thread, which is what a cheap phone cannot afford).
- **Colour:** brand or accent from the site's palette, so contrast against the text on top is checked once at build by the existing palette rules (a glow never goes behind text it makes unreadable: the glow's strongest value is capped below the text-contrast floor).
- **Reduced motion:** the glow stays (it is not motion); its light stops breathing.
- **Older browser:** a radial gradient is decades old; nothing to fall back to.
- **Five seconds:** *breathing* is endless: it needs the site stop button (or default (a), a few breaths).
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

The rule is WCAG 2.2 success criterion 2.2.2: movement that starts by itself, lasts more than five seconds and sits beside other content needs a way to pause, stop or hide it. Tools 2 (floating, pulsing, turning), 3 (flow) and 4 (breathing) can last longer.

Proposal, to decide (it is M18 again):

- **(a) Finite by default** for `floating`, `pulsing`, `turning` and the light's *breathing*: they stop by themselves inside five seconds (turns counted from the site's `motion.base`). No control needed.
- **(b) Endless for `flow`** (and for the others, if an owner picks no end): **F's answer, 28 December: one stop button for the whole site, in the frame, reachable with the keyboard.** It is a real `<button>` with a visible label «توقف حرکت» in the site's language, touch-sized, placed in the frame (header or footer, which every page already carries), not in the page body. Pressing it pauses *all* movement (`animation-play-state: paused` on everything, set from one attribute on the root element). **My call, to be checked: it is emitted only on a site that has any endless movement** (zero bytes on every other site).
- **What this costs, plainly:** "for the whole site" means the choice must survive going to the next page, and CSS alone cannot do that. So this needs a small script that sets the attribute and remembers it (about 150 bytes by my estimate; **to be measured, not claimed**). F kept the ceiling as it was, raw, so the sum must stay under 2,048 bytes as the test measures it: today's dental home is 728 raw, so the estimate fits with about 1,100 bytes to spare. A no-script version (the checkbox of the earlier draft) would stop only the page it is on; F did not choose it.
- The button never starts movement by itself and never stores anything but "stopped"; the stored choice is read before first paint so a stopped site does not flash its band once.
- Under reduced motion nothing endless is emitted, so there is no control to show.
- The band also pauses by itself on hover and on focus (4.2).

## 6. The script ceiling

The rule in the test (`crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget`): the decorative script of a page (everything except the analytics beacon) stays under 2,048 **bytes uncompressed**, which is stricter than the "2 KiB gzipped" it is described as. A real page, the shipped dental pack's home, today: **728 bytes uncompressed, 416 gzipped** (the light/dark switch and the menu). So there is room for about 1.3 KiB uncompressed.

What this page asks of it:

| Piece | Script? | Bytes |
|---|---|---|
| appearing, continuous movement, band, glow, glass | none | 0 |
| the site's stop button (set the attribute, remember it) | yes, only on a site with endless movement | about 150 (estimate, to be measured) |
| a stop that survives the next page | the same script | included above |

`motion_adds_no_script` (`crates/server/tests/motion.rs`) already proves that a page with motion has the same script as one without; it is extended to the new tools, and the 2 KiB test stays as it is. **Ceiling (position 1, kept by F on 28 December): the same limit, measured raw, under 2,048 bytes exactly as the test measures it.** The sentence "2 KiB gzipped" is then read as "at most 2 KiB, and the test measures it raw"; a wish for more is its own question, not this page's. Only the stop button adds script; the rest of the page's tools need none.

## 7. What stands still under reduced motion (the one table)

| Tool | With the visitor's «reduce motion» on, or the site's motion off |
|---|---|
| enter, sequence | blocks are shown whole, no start state (as today) |
| drift, hold | the page scrolls normally; a held block is not held |
| floating, pulsing, turning, light | nothing moves (the glow stays, still) |
| flow | the row stands still: items wrap, each shown once; no hidden copy |
| glow | the glow stays, still |
| glass | stays (it is not motion), but an opaque header for «reduce transparency» and forced colours |

The checker is `motion_breaches` over every emitted `<style>`: it already refuses any animation or transition outside the no-preference gate; for the new tools it also refuses an endless animation (`infinite`) that is not both inside the gate and accompanied by the page control.

## 8. Stored, and which release reads before which writes

Working keys (names not final; the words are F's, section "F's answers"): `motion` on a block or section with the words still / floating / pulsing / turning / flowing (`still` = none; each moves one thing, section 3.1); `pace`: calm / normal, or a free duration (see below); `glow` (soft, strong) and `light` (still, breathing) on a section or box; `header.glass` (a boolean). The parked ones, when they move: `sequence`, `scroll`, `hold`.

`docs/architecture/STORED_SHAPES.md` governs: the measure is the oldest release a site may go back to (today v0.18.35), and **a release writes only what that release reads**. So, for all of these together, in **two releases**, the way `span`, `span_rows` and `stay` were done (one switch, `WRITES_PLACE_KEYS` in `crates/core/src/stored_shapes.rs`):

1. **Reading release R** (the first release after v0.18.37 that carries the reader commit; if the readers join the next train that is v0.18.38): the kernel reads and draws every key above; the editor and the assistant write none (a switch, off); a saved page keeps a key it already holds. **R reads:** `motion`, `pace`, `glow`, `light`, `header.glass`, and the parked `sequence`, `scroll`, `hold` if they join. **R writes: none of them.** R also carries `TOLERANT_READ` on the theme (done in `local/theme-tolerant-read`, now being run by a second pair of eyes) and on the header group (position 3: both together), so a site that goes back to an older release still opens. All readers in **one** commit, so the kernel is touched once.
2. **Writing release W** (the release after R; v0.18.39 in that case; the numbers show the order, they promise nothing): **W writes** all of those keys: the switch is turned on; the editor's fold, the tool schema and the assistant's instructions follow it.

The step back is to R, not to v0.18.35 (the document's own rule). The back-out for a page is `karb pages unmotion`, extended to the new keys.
No pack, twin or shipped piece carries any of them (M14).

## 9. Open for F and the founder

**F's answers (UI_ENGINE.md point 10, 28 December), and what they change here:**

| Question | F's answer | What I changed |
|---|---|---|
| the stop | one button for the whole site, in the frame, with the keyboard | section 5 (b): a button in the frame, not a checkbox on the page; needs a small remembering script |
| the ceiling | the same, measured raw | section 6: unchanged, 2,048 raw; the stop button's script (about 150, to be measured) must fit inside it |
| the words | still / floating / turning / flowing (بی‌حرکت، شناور، چرخان، روان); calm / normal (آرام، معمولی); a free duration with a safe floor | working keys above; `pulsing` stays (F's second answer), `turning` and `light` are new |

**Free duration and its floor:** a free value (a length of time) follows F's free-value format. **The floor's number is not mine**: it comes from the measure (the session `engine-spec`). The reason for a floor is that a very short cycle becomes flashing (WCAG 2.3.1: not more than three flashes in any second), and a very long one is not seen to move. A duration below the floor is refused with the nearest accepted value offered (FD-84). The calm and normal words are the steps beside it; "a stored name stays valid for ever" applies to them.

**F's second answer (28 December, relayed by sv): each word moves exactly one thing; section 3.1 is the definition.** Nothing is open for F on the words now.




2. M18: **answered by F (28 December): one stop button for the whole site, in the frame.** Whether finite-by-default for `floating` stays (my draft) is not touched by F's answer; I keep it as the default and an owner can pick no end.
3. Which of the parked three (`sequence`, `drift`, `hold`) joins R. They are written, not browser-checked outside Chrome; my reading of 21 sketched sections found 10 already served by words that exist (`enter`, `sequence`, `connector`), 4 wanting `hold`, 1 wanting `drift`, 3 wanting a loop that was refused, 3 that no word covers.
4. The ceiling: **answered by F: unchanged, raw.**
5. The restaurant sample's gap list (cell-design, 20:00) may add a sixth word or remove one here; this page is updated after it is read.
6. Cost on a cheap phone is **to be measured, not claimed**: the plan is one sample page per tool, 6x CPU throttle in Chrome for frame time, the trace's layer count and paint time, and the same page on a real low-end Android phone if one can be had. No tool goes in without its number.

## 10. How a builder starts (cell-design: the drifting light and the moving band; cell-spec: the glass header and the light in a card; Mbaneshi karbaft: layers)

Every new style word takes the same path through the code. I took it for `scroll: drift` and `hold`; these are the places and the mistakes I made:

1. **The word:** a `steps!(...)` block in `crates/core/src/theme/scale.rs`, with one Persian label per step (`x-labels`).
2. **The key:** a field on `Style` and an entry in `STYLE_KEYS` in `crates/core/src/site/node.rs`; **keep the place keys (`span`, `span_rows`, `stay`) last**, because tests index into the list (I broke the `place.rs` and `node.rs` asserts once). Say which nodes may take it, and in `check_layout` which combinations are refused (drift refuses `enter`; hold needs exactly one block with two or more entering blocks).
3. **The CSS:** emitted by `crates/server/src/style.rs` inside the gates (`@media (prefers-reduced-motion:no-preference)`, `@supports` for what needs it), keyed by block id, and **nothing at all for a page that does not use it** (byte for byte; a test says so).
4. **The back-out:** extend `karb pages unmotion` (`crates/server/src/pages_cli.rs`, tested in `crates/server/tests/cli.rs`) to clear the key.
5. **Fixtures:** `crates/core/tests/fixtures/schemas.json` and `crates/server/tests/fixtures/golden/layout_catalogue.json` (`UPDATE_GOLDEN=1`).
6. **The kernel's numbers:** a claim file in `crates/core/line-budget/` and, if the circle test says so, `LINES_IN_A_CIRCLE` with a `Raises:` line in the commit.
7. **Tests:** `node_style.rs`, `motion.rs` (`motion_breaches`, `motion_adds_no_script`), `page_snapshots.rs`, and one of its own.
8. **The editor and the assistant:** the «حرکت» fold's labels (dashboard messages, fa, en, pt), `crates/engine/src/assistant/prompt.rs`, the `style` step of `page.change`.
9. **Stored shapes (`docs/architecture/STORED_SHAPES.md`):** the first release **reads and draws and refuses to write** (the switch `WRITES_PLACE_KEYS` in `crates/core/src/stored_shapes.rs`, the lists `crates/server/tests/shapes.txt` and `shapes_allowed.txt`, the refusals in `only_read.rs`); the next release writes. Session 5's plan: all readers on `train/v0.18.39`.
10. **The measure, with a picture:** before and after on invented data, phone and desktop, reduced motion on and off, and the number of the measure that applies. **Not to dev without it.**

Per tool, what to build first, how it draws, and what to measure:

| Tool | Build first | Draws with | Measure before dev |
|---|---|---|---|
| **Drifting light** (a glowing background, breathing) | `glow` plus `light` (still, breathing) on a section or box; colour = the site's own brand or accent | a pseudo-element with a radial gradient; breathing animates only its `opacity` (the step of `light`), never the gradient, a transform or a blur | contrast of the text above it against the lightest and darkest point of the glow; frame time at 6x CPU on a full-width section; the site stop button |
| **Moving band** | a `flow` word (slow, steady) on a row container; the server renders a second hidden copy of the items | one `transform: translateX` on the row; pause on `:hover` and `:focus-within`; the site stop button | width of the row with 12 pictures (decode and layer memory); reduced motion shows one wrapped row; the site stop button |
| **Glass header** | one value of a material word on the header group, with an opaque stand-in; `TOLERANT_READ` on the header group first | `backdrop-filter` behind `@supports`, one generated class; the stand-in on narrow screens, for less transparency, more contrast, forced colours | **a composited contrast check** (text over the fill over the worst ground; none exists today); scroll frame time on the cheapest target phone; at most two glass surfaces per page |
| **The light in a card** (a glow that appears in a card under the pointer) | a `hover` word beside `lift` and `glow`: a fixed centred glow needs only CSS; a light that *follows* the pointer needs a few bytes of script (counted in the 2,048) | `@media (hover:hover)` only; a pseudo-element, `opacity` | contrast of the card's text with the light on; nothing on a touch screen; script bytes if any |
| **Layers** (overlap, a label behind or over a block) | a bounded step first (a named offset and a named layer order), free values later through the free-value format F reads once | `position` and `z-index` from named steps; never over text | **text not covered**: at the centre of every text box the top element is the text's own, at 360 and 1280; no sideways scroll; reading and focus order unchanged |
