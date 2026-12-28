# Shape of package 5: motion (a sequence, progress linked to scroll, a header that stays, a held scene, and the rule for loops)

Date: 2026-12-22. Part of #670 (the UI primitives program). A builder holds each pull request against this note; a reviewer checks the pull request against it. Checked against `dev` at `5dc096b5`, reading only, nothing compiled. Every path is relative to the repository root; line numbers are of that commit.

It is package 5 of six that came out of rebuilding the landing sketches as data: the research record `docs/research/2026-12-22-two-sketches-as-data.md` (draft pull request #830 (two landing sketches rebuilt as data)) and a second audit of all seven sketches (not in the repository). Packages 1 and 2 are in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` ("the plan" below, with its Part B, the badge and the connector). Package 3 is `docs/superpowers/specs/2026-12-22-ui-shape-frame.md`. It extends stage 6a, motion as data: `docs/adr/0046-motion.md` and `docs/superpowers/plans/2026-12-21-ui-primitives-stage6a-motion.md`.

**Rules of building.** "Rules for whoever builds this" in the plan apply to every pull request of this note, all twelve of them, unchanged.

## What exists now

Read in the code at `a76d408cc`, 2026-12-28. The text below is of 22 December.

| Item | State |
|---|---|
| 5-1 `sequence`, the connector drawn, `scroll: drift` | Not built. The block `steps` (numbered steps that light as the visitor scrolls) is a separate, built thing |
| 5-2 The header stays in view | Built, as the settings group `header` with the field `stay` (`crates/server/src/header_ui.rs`), not as `header_stay` in `chrome` |
| 5-3 `hold`, a held scene | Not built. Only here. The key `stay` on a block (in view while its parent scrolls) is a different, smaller thing |
| A loop | Not built, as this note decides |

## What the package is

Stage 6a gave a block two motion keys: `enter` (how it comes into view) and `hover`. The seven sketches move in four more ways. This package says each as a named step the site's motion scale sizes, in CSS only. **No pull request of this package adds a script to any page.** Every new movement is still in a browser that cannot draw it, for a visitor who asked for less motion, and on a site whose motion choice is «بدون حرکت». No page stored today renders differently.

| Item | In plain words | Sketches that use it (of 7) |
|---|---|---|
| Progress linked to scroll, beyond `enter` | Things answer to the page's scrolling, not only arrive | 7 |
| A sequence over several nodes | The blocks of a group come in one after another | 4 |
| A loop | Something keeps moving by itself | 4 |
| `sticky` | The header stays in view; a scene is held while the visitor scrolls on | 3 |

**What "progress linked to scroll" is in the sketches.** Their forty-odd scroll timelines were read one by one. They are five things:

| What the sketch does | How many of 7 | Its step here |
|---|---|---|
| An entrance spread over a longer stretch of scrolling | 7 | `enter`, which exists. Nothing new |
| A line drawn along a group of steps as the group crosses the screen | 6 | The connector of Part B, drawn by its container's `sequence` |
| The members of a group lighting up or arriving in turn | 5 | `sequence` on the container |
| A picture or panel moving a little slower than the page | 3 | `scroll: drift` on the block |
| A scene that is held while its parts play | 2 | `hold` on a section |

So the main new step is not a progress value on a block. It is one key on a container, `sequence`.

## The pull requests

| # | Branch | What it does | Kernel | Size |
|---|---|---|---|---|
| 5-1 | `feat/ui-motion-sequence` | `sequence` on a container (both of its forms), the connector drawn with it, `scroll: drift` on a block, `karb pages unmotion` clears them | Yes, about +35 lines. Needs the founder's `core-change` label | About 900 changed lines, two working days |
| 5-2 | `feat/ui-header-stay` | The header stays in view: one setting, one attribute, one rule | Yes, about +20 lines. Label | About 400 lines, one day |
| 5-3 | `feat/ui-hold` | `hold` on a section: a held scene | Yes, about +45 lines. Label | About 850 lines, two days |
| none | | A loop: its rule is written below; nothing is built (decision M17) | | |

Each is its own pull request from `dev`, opened as a draft, saying `Part of #670` (the UI primitives program).

**Order: 5-1, then 5-3; 5-2 at any time.** A held scene plays the entrances inside it in turn, with the code 5-1 writes for composing a block's motion rules. The header shares nothing with either. Inside 5-1, `scroll: drift` has the fewest consumers and is the part to drop first if the pull request must shrink.

## What the code does today

| Fact | Where |
|---|---|
| A site has three motion values, `fast`, `base`, `distance`, from its choice («بدون حرکت» 0, «ملایم» 120 ms, 200 ms, 2 px, «پرجنب‌وجوش» 180 ms, 320 ms, 6 px) or its own numbers (up to 400 ms, 600 ms, 8 px) | `design/tokens/site-scales.json` (`v1.motion`, `v1.ranges`); `crates/core/src/theme/scale.rs:207-212` |
| The derived CSS sets the three variables to zero under `prefers-reduced-motion: reduce` | `crates/core/src/theme/derive.rs:740`; `crates/core/tests/theme_scale.rs: reduced_motion_zeroes_own_motion` |
| Two motion keys, five steps: `enter` (`fade`, `rise`, `zoom`), `hover` (`lift`, `glow`); a style kind of their own, on every page block at any depth, not on a section | `scale.rs:120-127`; `crates/core/src/site/node.rs:113-118`, `134`, `273-283`; `docs/adr/0046-motion.md` |
| An entrance is a scroll-driven animation over the block's own arrival (`animation-timeline:view()`, `entry 0%` to `entry 100%`), inside `@media (prefers-reduced-motion:no-preference)` and `@supports (animation-timeline:view())`; its start state lives only in its keyframes. Movement uses `translate` and `scale`; a lift uses `transform` | `crates/server/src/style.rs:84-109` |
| Nothing is emitted when the site's `motion.base` is zero; motion rules come last, so a page without motion gets the bytes it got before | `style.rs:66-70`, `366-370` |
| Reduced motion is a checked rule over a page's whole CSS: every `animation` and `transition` outside the gate must run on the motion variables or on zero, and an animation with no duration outside the gate is refused | `crates/server/tests/common/motion.rs: motion_breaches`; `crates/server/tests/motion.rs`; `page_snapshots.rs: every_pack_page_s_motion_stops_under_reduced_motion`; `web/dashboard/e2e-site/motion.spec.ts` |
| The theme's own movement runs on the motion variables: the header's brand edge and four transitions; one block stills them under reduced motion | `themes/default/base.html:69-70`, `72`, `101-107`, `228`, `270-275` |
| The header is the `chrome` settings group (flat fields, unknown fields refused) read as a `header` node; its template is `blocks/header.html`; it is rendered once into `site.header` for every kind of page. A `chrome` value this binary cannot read is replaced by the defaults for the render | `crates/core/src/site/chrome.rs:52-104`, `129-143`; `crates/core/src/site/blocks.rs:621-630`; `crates/server/src/public.rs:381-390`, `428-448` |
| A settings group is stored as it was sent, after the group's own `upgrade` | `crates/core/src/settings/mod.rs` (`SettingsGroup::upgrade`, `validated`) |
| The header bar is `position: relative` and wraps on a narrow screen; headings with an id keep `scroll-margin-top: 5rem` | `base.html:67`, `123` |
| A section's style keys are stored flat on the section and written as attributes of `<section>`; a section's blocks are its direct children, with no element between; a section has no id in the markup, only its anchor | `crates/core/src/site/page.rs:86-112`; `node.rs:122-129`, `571-650`; `themes/default/page.html:7` |
| `pin` is a page operation (a piece's use moves to another version), so no key is named `pin` | `crates/core/src/site/change.rs:79-82` |
| A public page loads two decorative scripts, 140 and 599 bytes, and the visit counter; the decorative ones are held under 2,048 bytes uncompressed. Motion added none | `base.html:15`, `285`; `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget`; `motion.rs: motion_adds_no_script` |
| `karb pages unmotion` clears `enter` and `hover` on every block of every page | `crates/server/src/pages_cli.rs:281` |

---

## 5-1. `sequence`, the connector drawn, and `scroll: drift`

### Shape

**Where it lives.** Kernel: two step enums in `crates/core/src/theme/scale.rs`; two keys and their labels in `crates/core/src/site/node.rs` (`scroll` joins `MOTION_STYLE`; `sequence` gets the motion hint); one rule in `crates/core/src/site/layout.rs: check_layout`; one sentence in `crates/core/src/agent/turn.rs`. Blocks module: `stack`, `grid` and `box` declare `sequence` (`crates/modules/blocks/src/layout.rs`). Server: `crates/server/src/style.rs`, `public.rs`, `pages_cli.rs`. No template change, no dashboard component change (the forms and the motion fold are generated). No script.

| Key | Written where | Allowed values |
|---|---|---|
| `sequence` | the `style` of a `stack`, a `grid` or a `box` (a `rail` and a `frame` with one word on their entries when they exist) | `quick`, `calm` |
| `scroll` | the `style` of any page block (motion kind) | `drift` |

**`sequence`: the container's blocks that carry `enter` come in one after another, in page order.** A block without `enter` is not touched. It has two forms, and the server picks by where the container stands.

*Everywhere but the page's first section: by scrolling.* Each block still follows its own arrival on screen. The sequence moves only the start of its entrance later, by a share of that arrival: `quick` 15 percent per block, `calm` 20 percent, up to four shares (the fifth block and every later one start with the fourth). The end does not move: every block is whole at `entry 100%`, the moment it is fully in view. So nothing below the first screenful ever waits on a clock, and nothing that is fully in view is ever unfinished.

```
@media (prefers-reduced-motion:no-preference){@supports (animation-timeline:view()){
.l[data-sequence="quick"]>.block:nth-child(2){animation-range-start:entry 15%}
.l[data-sequence="quick"]>.block:nth-child(3){animation-range-start:entry 30%}
.l[data-sequence="quick"]>.block:nth-child(4){animation-range-start:entry 45%}
.l[data-sequence="quick"]>.block:nth-child(n+5){animation-range-start:entry 60%}}}
```

*In the page's first section: on the clock, once, when the page opens.* A scroll-driven entrance is already over for what is on screen when the page opens, so an opening would show nothing. Here the container's attribute is `data-sequence-open`, and the same entrances run on time: each lasts `motion.base`, and each block waits one more step than the one before it (`quick`: `motion.fast`; `calm`: `motion.base`), up to four waits.

```
@media (prefers-reduced-motion:no-preference){
.l[data-sequence-open="quick"]>.block{animation-timeline:auto;animation-duration:var(--motion-base);animation-timing-function:ease-out}
.l[data-sequence-open="quick"]>.block:nth-child(2){animation-delay:var(--motion-fast)}
… (3): calc(2 * var(--motion-fast)), (4): calc(3 * …), (n+5): calc(4 * …) }
```

**The cap on the total.** Four waits and one entrance. With the platform's choices the whole opening is over in 0.7 to 1.6 seconds; with the largest values a site may set, in 3 seconds. During its wait a block shows the first frame of its entrance; that is the only moment in this package where something on screen is not yet drawn, it is bounded by the cap, and it exists only in the first section.

Both forms only change properties of an animation the block already has from its own `enter`, which itself exists only where scroll-driven animation is supported and motion is wanted. Where it is not, a sequence changes nothing and the blocks are still and whole.

**The connector, drawn.** A `stack` or `grid` that has both a `connector` (Part B of the plan) and a `sequence` draws its line along as its blocks come in: from nothing at the start side to whole, over the same stretch. The contract: the line is whole wherever it does not move (no support, reduced motion, motion off), and whole when the container is fully in view. One rule of about 0.5 KiB, once per page; the line is drawn by a pseudo-element of the container, which neither a look nor the scrim uses on a stack or a grid. This part is built only when Part B is on `dev`; otherwise it follows in a small pull request that needs no kernel line.

**`scroll: drift`: a block moves a little slower than the page while it crosses the screen.** From four distances below its place to four above, over the whole crossing (`cover 0%` to `cover 100%`), on the block axis only: 8 px each way at «ملایم», 24 px at «پرجنب‌وجوش», never more than 32 px. It is meant for a picture or a panel with room around it.

```
@keyframes karb-scroll-drift{from{translate:0 calc(4 * var(--motion-distance))}to{translate:0 calc(-4 * var(--motion-distance))}}
@media (prefers-reduced-motion:no-preference){@supports (animation-timeline:view()){SEL{animation:karb-scroll-drift linear both;animation-timeline:view();animation-range:cover 0% cover 100%}}}
```

`SEL` is the selector entrances use (`section>.block[id="<id>"]`, or `.l>.block[id="<id>"]` when nested). A block takes `enter` or `scroll`, not both (`style.value` on `scroll`): both write the block's one animation and both move it on the same axis. Put the entrance on the block's container.

**What a pack writes.**

```json
{ "id": "steps", "type": "grid", "props": {},
  "style": { "columns": { "base": "1", "tablet": "3" }, "connector": "line", "sequence": "calm" },
  "children": [
    { "id": "step1", "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] },
    { "id": "step2", "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] },
    { "id": "step3", "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] } ] }
```

and `{"id": "hero-pic", "type": "image", "props": { … }, "style": {"scroll": "drift"}}`. The assistant writes `{"op": "style", "id": "steps", "style": {"sequence": "calm"}}`.

**What stays out.** A raw delay, range, duration or easing. A sequence that gives blocks an entrance they do not carry. An order other than page order. A sequence on a section. Movement sideways (it can widen a phone's page and has a writing direction to mirror). A block that grows past its own box as it scrolls. A wipe that reveals a block from one side, and an exit (both wait, as in `docs/adr/0046-motion.md`). Text that lights up word by word (it needs inline nodes). A value the page reads from the scroll position.

---

## 5-2. The header stays in view

### Shape

**Where the key lives.** The header is not a node of any page: it is the settings group `chrome` and a template. So the key is one more flat field of that group, `header_stay` (true or false, false by default), beside `header_variant` in `crates/core/src/site/chrome.rs`, and one more prop of the kernel's `header` block, `stay` (`crates/core/src/site/blocks.rs: HeaderProps`). Both are written only when true: the group's `upgrade` stores a false or empty value as absent, and the prop is left out, so every site that leaves it off keeps the stored value and the header markup it has. Theme: `themes/default/blocks/header.html` writes `data-stay` on the bar; `themes/default/base.html` writes one rule, only on a site whose header stays. Server: `crates/server/src/public.rs` hands the template that fact. The settings form is generated. No script.

| Key | Written where | Allowed values |
|---|---|---|
| `header_stay` | the settings group `chrome` | `true`; absent means no |

**The rule,** 154 bytes on each page of a site that turns it on, none on any other:

```
@media (min-width:<screen.tablet>) and (min-height:<screen.tablet>){
.site-nav[data-stay]{position:sticky;inset-block-start:0;z-index:10}
html{scroll-padding-block-start:5rem}}
```

**Where it holds.** From the tablet screen up, on a screen at least as tall as the tablet screen is wide (40rem unless the site set it). On a phone the bar wraps to two or three rows; kept in view it would take a fifth of the screen, and most of what is left once an on-screen keyboard is up. There it scrolls away as today.

**What it keeps.** A link to an anchor lands below the bar, and an element that takes focus is scrolled to below the bar, by the second line. The bar keeps the surface it has, so text never shows through it.

**What stays out.** A header that stays on phones (it needs a one-row phone header, which belongs with the chrome as nodes). A header that hides when the visitor scrolls down and returns when they scroll up (it needs script). A header that changes its look once the page has scrolled. A footer or a button that stays. The assistant setting it: it is not offered `chrome` settings today, and widening that is its own decision.

---

## 5-3. A held scene: `hold` on a section

### Shape

**Where it lives.** Kernel: one step enum (`scale.rs`); one key, stored flat on the section as `width` is (`node.rs`: `Style`, `SECTION_STYLE`, `to_node`, `from_node`; `crates/core/src/site/page.rs: Section`); one rule in `check_layout`; one sentence for the assistant. Theme: `themes/default/page.html` writes `data-hold` when the section has it. Server: `style.rs`, `public.rs`, `pages_cli.rs`. The section's fold in the editor is drawn from the schema. No script.

| Key | Written where | Allowed values |
|---|---|---|
| `hold` | a section (flat, beside `width`) | `short`, `long` |

**What it means.** The section holds exactly one block (a `box`, a `grid`, a `frame`: the scene). From the tablet screen up, that block stays in view while the visitor scrolls on for one more screen (`short`) or two (`long`); then the page moves on. While it is held, the blocks inside it that carry `enter` play in turn, in page order, each over an equal share of the held stretch, in place of following their own arrival.

**Its height is bound.** The section is two screens tall (`short`) or three (`long`), in the small-viewport unit, and never more. A section with `hold` and any number of blocks but one is refused when saved (`style.value` on `hold`): the section's blocks are its direct children, and two blocks that both stay would lie on each other.

**It exists only where its motion plays.** Every rule of a held section sits inside one gate: motion wanted, scroll-driven animation supported, the site's motion on, the screen at least `screen.tablet` wide and at least that tall. Outside the gate the section is an ordinary section in ordinary flow, and its blocks' entrances follow their own arrival as anywhere else. A held scene with nothing moving in it would be an empty stretch of scrolling, so there is none.

```
@media (prefers-reduced-motion:no-preference) and (min-width:<screen.tablet>) and (min-height:<screen.tablet>){@supports (animation-timeline:view()){
section[data-hold]{view-timeline:--karb-hold block}
section[data-hold="short"]{min-block-size:200svh}
section[data-hold="long"]{min-block-size:300svh}
section[data-hold]>.block{position:sticky;inset-block-start:var(--header-room,0px)}
section[data-hold]:focus-within{min-block-size:0}
section[data-hold]:focus-within>.block{position:static}
section[data-hold] .block[id="<id>"]{animation-timeline:--karb-hold;animation-range:contain <from>% contain <to>%}}}
```

About 0.4 KiB once, 48 bytes for the second step, and 110 bytes for each entering block inside. `<from>` and `<to>` are whole numbers the server works out from how many entering blocks the section holds; no number comes from the page.

**At 360 px.** Not held: the gate needs the tablet screen. The section is as tall as its content.

**With a tall on-screen keyboard.** Three things hold. A phone never has a held scene. The gate reads the screen's height, so where a keyboard makes the screen shorter than the tablet size the scene lets go and the section returns to flow. And the moment anything inside a held section takes focus (a link, a button, an input) the scene lets go, by the two `focus-within` lines, so nothing a visitor types into or tabs to is ever held under a bar or behind the keyboard.

**With a header that stays.** The held block sits below the bar: on such a site `base.html` sets `--header-room` to the same 5rem.

**What a pack writes.**

```json
{ "hold": "short", "band": "muted", "blocks": [
  { "id": "scene", "type": "grid", "props": {}, "style": { "tracks": "end_wide", "align": "center" },
    "children": [
      { "id": "scene-text", "type": "stack", "props": {}, "children": [
        { "id": "scene-h", "type": "heading", "props": { "text": "…", "level": 2 }, "style": { "enter": "fade" } },
        { "id": "scene-p", "type": "paragraph", "props": { "text": "…" }, "style": { "enter": "rise" } } ] },
      { "id": "scene-pic", "type": "image", "props": { … }, "style": { "enter": "zoom" } } ] } ] }
```

The assistant writes `{"op": "style", "id": "<the section's id>", "style": {"hold": "short"}}`.

**What stays out.** A scene held on a phone. A hold of more than two screens. Several held blocks in one section, or a block that stays beside a taller neighbour (additive: a key on a grid's child). A chosen moment for each part (the shares are equal and in page order). A part that leaves again before the scene ends. A scene that scrolls sideways while the page scrolls down.

---

## The rule for loops (nothing is built)

A loop is movement that starts by itself and goes on. This is what a loop step would have to be, and what is refused whatever is built.

**Acceptable, all five together.**

1. **Decorative only.** On a thing a visitor does not read: a `badge`, an `icon`, a `button`, a picture, a `frame`. Each kind says so on its catalogue entry, as kinds say they take `size` in Part A of the plan. Never on a block of text, a form, or a container that holds either.
2. **A bound on movement.** One motion distance on the block axis (`float`), or a size between 97 and 100 percent (`pulse`). Never sideways, never past the block's own box, never its opacity or its colour, so its contrast does not change.
3. **A bound on time.** It stops by itself within five seconds of starting: its turns are counted from the site's `motion.base` (one turn is eight times `base`, so 3 turns at «ملایم», 1 at «پرجنب‌وجوش», 1 at the largest value a site may set). This is the pause rule of the accessibility guidelines (WCAG 2.2, success criterion 2.2.2: movement that starts by itself, lasts more than five seconds and shows beside other content needs a way to pause, stop or hide it) met by never lasting more than five seconds.
4. **Stopped under reduced motion,** by sitting inside the gate, and proved by the checker that exists; and not emitted at all when the site's motion is off.
5. **It composes** with the block's lean, entrance and hover and cancels none (`animation-composition:add`).

Its cost would be 78 bytes for a step's keyframes, once, and about 160 bytes for each looping block. No script.

**Refused, as data and as a request.** An endless loop without a control on the page that stops it. A row that scrolls by itself (a moving carousel, a ticker). A surface whose colours or pattern keep flowing. A small film of the product made of moving cursors, typed lines and dropping notes: that is a recording, and belongs in a `frame` as a picture. Anything that blinks. A loop on text.

> *lifted, 28 December 2026, FD-80: this default is no longer a refusal; the rule is now "allowed, with measuring" (FD-80, `docs/architecture/reviews/2026-12-07-fable/FOUNDER_DECISIONS.md`). The text above stays as written.*

**Why nothing is built.** The four loops in the sketches are a breathing glow behind a hero, a flowing ribbon, a looping film of the product and a slowly drifting row of thumbnails. Each is on the refused list or needs a surface that moves. None is a `float` or a `pulse`, so the steps above would enter the kernel with no consumer, and the kernel takes a primitive from two.

---

## Guarantees, each with the test that holds it

The fixture page of `crates/server/tests/motion.rs` gains every new step; new Rust tests go beside the ones they extend. A test named below is new unless the row says unchanged or extended. The browser proof extends `web/dashboard/e2e-site/motion.spec.ts`. No new screenshot baseline (a still of a moving page proves nothing, decision M10 of stage 6a).

| Guarantee | Held by |
|---|---|
| **Reduced motion.** Every new rule that moves or holds anything is inside the gate. | `motion.rs: every_motion_step_passes_the_reduced_motion_check` (extended to the new steps, under the three motion choices and every look); `page_snapshots.rs: every_pack_page_s_motion_stops_under_reduced_motion` (unchanged); `motion.spec.ts: under reduced motion no animation runs` (extended: `document.getAnimations()` is empty, and a section with `hold` is as tall as its content and its block is not sticky) |
| **Still without support.** Every start state lives only in keyframes, and those run only where scroll-driven animation is supported. | `node_style.rs: an_entrance_hides_nothing_outside_its_supports_block` (extended: a sequence, a drift and a held section add no declaration of `opacity`, `translate`, `scale`, `position` or a block size outside the gate) |
| **The site's choice wins.** | `node_style.rs: a_site_without_motion_emits_no_motion_rules` (extended to every new key) |
| **No script.** | `motion.rs: motion_adds_no_script` (extended: the page with every new step has the same count and bytes of `<script` as the page without); `public.rs: public_chrome_icon_switch_and_script_budget` (unchanged) |
| **A page that uses only today's steps gets today's bytes.** | `node_style.rs: a_motion_step_emits_its_rules_once`, `motion_rules_select_the_block_at_any_depth` (both unchanged); `a_page_without_the_new_steps_renders_todays_bytes` (new) |
| **A sequence never leaves a block unfinished.** | `node_style.rs: a_sequence_moves_the_start_and_never_the_end`, `a_sequence_waits_at_most_four_steps`, `only_the_first_section_runs_on_the_clock`; `motion.spec.ts: a sequence ends whole when its blocks are in view` (each block scrolled fully into view has opacity 1), `the opening sequence is over within its cap` |
| **The phone contract: nothing overflows a 360 px page.** Every new movement is on the block axis. | `motion.spec.ts: the new steps in RTL at 360 and 1280`, light and dark, three brands and the two extreme-scale sites (`scales`, `scales-compact` of `e2e-site/brands.json`): no sideways scroll at any point of a slow scroll to the end; a held section is not held at 360; the header is not sticky at 360 |
| **Right to left.** No rule names a physical side. | `node_style.rs: node_css_uses_logical_properties_only`, one new batch with the same refused list, where the one `min-height` allowed is the screen condition of a held section; the connector drawn along the block start grows from the inline start in both directions (`motion.spec.ts`) |
| **Contrast.** No step paints a ground or changes a colour; opacity changes only inside an entrance that ends at 1. | axe clean in `motion.spec.ts` after every block has been scrolled into view |
| **No raw value.** | `crates/core/tests/page_change.rs: a_raw_motion_value_is_refused` (extended), `a_sequence_is_set_and_cleared_by_a_style_op`, `a_hold_is_set_and_cleared_by_a_style_op`; `crates/core/tests/layout.rs: enter_and_scroll_do_not_mix`, `a_held_section_holds_exactly_one_block`; `crates/core/tests/node.rs: a_section_takes_hold_and_a_block_does_not` |
| **A held scene is bound and never traps.** | `node_style.rs: a_held_section_exists_only_inside_its_gate`, `entrances_in_a_held_section_share_the_hold_in_order`; `motion.spec.ts: a held section stays for its stretch and lets go on focus` (at 1280: the block's top does not move for one screen of scrolling; after Tab into it the section is as tall as its content) |
| **The header that stays covers nothing.** | `public.rs: a_header_that_stays_writes_its_rule_and_a_site_without_it_gets_todays_bytes`; `crates/core/tests/settings.rs: a_header_set_back_is_stored_without_the_key`; `motion.spec.ts: the header stays from the tablet screen and an anchor lands below it` (and each element reached by Tab is below the bar) |
| **Conformance axes** (three brands, light and dark, 360 and 1280, motion on and reduced, nothing from another host). | `motion.spec.ts`, as today |

## Same powers for a person and the assistant

- **`sequence`.** A key the three container entries declare, so their generated forms gain «یکی پس از دیگری» with the motion hint, and the `style` operation's schema lists it (`crates/core/src/site/change.rs: ops_schema`). No dashboard change.
- **`scroll`.** A key of the motion kind, so it appears in each block's «حرکت» fold, which `web/dashboard/src/lib/widgets/BlockCard.svelte` draws from `x-style.motion`. No dashboard change.
- **`hold`.** A key of the section kind, so it appears in the section's fold, which `Blocks.svelte` draws from `x-style.section`, as `width: full` did. No dashboard change. The assistant names the section by its id, as for any section key.
- **`header_stay`.** A field of the generated `chrome` settings form. The assistant is not offered `chrome` settings today, like every other setting of the header.
- **The assistant is told** (appended to `INSTRUCTIONS` in `crates/core/src/agent/turn.rs`): "A stack, a grid or a box may take sequence (quick, calm): its blocks that carry enter come in one after another. Any block may take scroll drift in place of enter: it moves a little slower than the page. A section that holds exactly one block may take hold (short, long): from the tablet screen up that block stays in view while the visitor scrolls on, and the entrances inside it play in turn. Add these only when the owner asks, and say that visitors who turned motion off will not see them."
- **Wording.** Persian defaults, for the founder's eye: `sequence` «یکی پس از دیگری» («تند», «آرام»); `scroll` «هنگام پیمایش» («آهسته‌تر از صفحه»); `hold` «نگه‌داشتن صحنه» («کوتاه», «بلند»); `header_stay` «سربرگ هنگام پیمایش بماند» with the hint «از اندازهٔ تبلت به بالا».

## What must not move, and what moves

**Pass unrefreshed at every commit of every pull request:** `crates/core/tests/fixtures/derived_css.txt` (the 648 theme combinations) and `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `block_errors.txt`, `layout_block_errors.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/__screenshots__/` (no baseline there shows the `chrome` form); the block form (`BLOCK_FORM` in `crates/core/tests/layout.rs`); the theme half of `crates/core/tests/fixtures/schemas.json`.

**Named moves, each its own commit with its diff read and pasted into the pull request:**

| Pull request | File | Why |
|---|---|---|
| 5-1, 5-3 | `crates/core/tests/fixtures/schemas.json` (page half) | `Style.sequence`, `Style.scroll`; `x-style.motion` gains `scroll`; the three container forms gain `sequence`; then `Style.hold`, the section's `hold` and `x-style.section`; the `style` operation's union |
| 5-1, 5-3 | `crates/core/tests/fixtures/page_ops.json` | New cases, appended; no kind is added |
| 5-1 | `crates/core/tests/node.rs: the_motion_form_lists_its_steps` | Its order is `enter`, `hover`, `scroll` |
| 5-1 | `crates/server/tests/fixtures/golden/layout_catalogue.json`; `crates/core/tests/layout.rs: the_primitives_declare_their_layout` | `stack`, `grid` and `box` list `sequence` |
| 5-2 | `crates/server/tests/fixtures/golden/catalogue.json` | The `header` entry's props gain `stay` |
| 5-2 | `web/dashboard/e2e/fixtures/settings.json` | The `chrome` schema gains `header_stay` (`crates/core/tests/settings_form.rs: dashboard_fixture_is_current`) |
| 5-3 | `crates/core/tests/layout.rs` (`SECTION_FORM` in `the_section_and_block_style_forms_are_unchanged`); `crates/core/tests/node.rs: style_keys_by_node_kind` | The section form gains `hold` |

`themes/default/base.html`, `page.html` and `blocks/header.html` change as templates and render the same bytes for every site and page that uses none of this: the goldens above prove it. A diff in any other golden is a bug to fix.

## Kernel or not, per item

Lines are of `crates/core/src` only (39,448 on `5dc096b5`; measure again). Each pull request adds its own claim file under `crates/core/line-budget/` and needs the founder's `core-change` label. Earlier stages measured 1.2 to 2 times their estimates.

| Item | Kernel | Estimate | Where | Label |
|---|---|---|---|---|
| `sequence` and the connector drawn | Yes | +20 (15 to 35) | `scale.rs` 5, `node.rs` 13, `turn.rs` 2 | Yes, one for 5-1 |
| `scroll: drift` | Yes | +15 (10 to 25) | `scale.rs` 4, `node.rs` 6, `layout.rs` 5 | With 5-1 |
| The header that stays | Yes | +20 (15 to 35) | `chrome.rs` 15, `blocks.rs` 5 | Yes |
| `hold` | Yes | +45 (40 to 75) | `scale.rs` 5, `node.rs` 22, `page.rs` 8, `layout.rs` 8, `turn.rs` 2 | Yes |
| A loop | Not built | | | |

Why the kernel: a style key is a field of `Style`; a section's key is also a field of `Section`; the header's key is a field of the `chrome` group and a prop of the kernel's `header` block. The rules, the templates, the proof and the back-out live outside it.

## Back-out, per item that stores something new

Run with `--dry-run`, then without, on each site, before going back to an older binary; then revert the pull request. No migration; no stored shape changes.

| Item | How | What an older binary does without it |
|---|---|---|
| `sequence`, `scroll` | `karb pages unmotion [--dry-run]`, the command that exists, widened: it clears every motion key (`enter`, `hover`, `scroll`, `sequence`, and `hold` from 5-3 on) through one `page.change` per page; every other key stays | It does not know the key. From Part A of the plan on it keeps the block's other keys; before Part A it reads that block's whole style as none. It refuses to edit the page |
| `hold` | The same command | It shows the section in ordinary flow and drops the key the next time it saves the page |
| `header_stay` | Set it back in the settings form (or through `settings.update`): the group is then stored without the key | It cannot read a `chrome` value that holds the key, and draws the header and footer with their defaults until the key is gone |

Tests: `crates/server/tests/cli.rs: unmotion_clears_every_motion_key` (extended), `unmotion_dry_run_writes_nothing` (unchanged); `node_style.rs: a_motion_step_this_binary_does_not_know_refuses_no_public_page` stands in for the older binary; `crates/core/tests/settings.rs: a_header_set_back_is_stored_without_the_key`.

## Seams with packages 1 to 4

- **Part A of the plan (steps on a node).** Its reader (a style key this binary does not know is dropped alone) is what makes the back-out above gentle. Nothing else is shared.
- **Part B of the plan (badge and connector).** The connector drawn is the one place this package reads another's key. It is built in 5-1 only if Part B is on `dev`; the pull request says which. Part B's own promise (a connector moves nothing) holds for every connector whose container has no `sequence`.
- **Package 3 (`frame`).** A `frame` may declare `sequence` with one word, and is the natural scene of a held section. Its content is inert, which a hold does not change.
- **Package 4 (layout reach).** A block that leans (`tilt`) uses the property `rotate`, so it composes with `enter`, `hover` and `drift`. A section that holds a tilt clips its inline edges without becoming a scroll container, so a held block inside it still stays. A cell that spans takes its place in a sequence by its place in the page. A `rail` never moves by itself (the loop rule).
- **Shared files.** `crates/modules/blocks/src/layout.rs` (three entries' key lists), the generated `schemas.json` and `layout_catalogue.json`, `page_ops.json`, `INSTRUCTIONS` (appended lines), `crates/server/src/pages_cli.rs`. The count of style keys is "what `dev` has, plus this pull request's". Whichever pull request merges second regenerates the generated files; it never merges them by hand.
- **Pull request #805 (the assistant's answers as views)** may touch `crates/core/src/agent/turn.rs`; the sentences here are appended lines.

## Decisions (defaults)

The first option is the default.

| # | Question | Default | Other option | Why the default |
|---|---|---|---|---|
| M1 | How anything here moves | **(a)** CSS only: scroll-driven animation, and time only for the opening sequence | (b) A small observer script | Nothing can fail and leave content hidden; the script budget is untouched |
| M2 | What progress linked to scroll is, as steps | **(a)** `sequence` on a container, the connector drawn with it, `scroll: drift` on a block, `hold` on a section | (b) One key on a block with a step per effect | The table at the top: five of the sketches' six uses are about a group, not one block |
| M3 | How a scroll-driven sequence staggers | **(a)** A later start inside each block's own arrival; the same end | (b) The whole stretch moved later | With (b) a block that is fully in view can still be half drawn until the visitor scrolls again |
| M4 | A sequence in the first screenful | **(a)** In the page's first section it runs on the clock, once, capped | (b) Scroll only: an opening shows no sequence. (c) A second key for openings | Four sketches stagger their hero when the page opens; a scroll-driven entrance cannot show that. The server knows the first section; it cannot know the fold |
| M5 | The steps and the cap | **(a)** `quick` and `calm`; four waits at most | (b) Three steps; six waits | Two words a person can tell apart; the opening is over in 1.6 seconds with the platform's choices |
| M6 | Which blocks a sequence moves | **(a)** Those that carry `enter` | (b) Every child, with a default entrance | One meaning per key; a block's movement is written on the block |
| M7 | The connector drawn | **(a)** By the `sequence` of its container | (b) A step of `connector`. (c) A key of its own | Six sketches draw the line while its steps arrive: it is one gesture |
| M8 | `drift` | **(a)** One step, four distances each way, not with `enter` | (b) Two strengths | The site's `motion.distance` is already the strength |
| M9 | Where `scroll` lives | **(a)** The motion kind, on every page block | (b) Only kinds that declare it | It moves a block on the block axis by a bounded length, as `rise` does on every block today |
| M10 | Where the header's key lives | **(a)** A flat field of the `chrome` group, stored only when true | (b) A settings group of its own, which needs no kernel line and no back-out | It sits in the form beside the header's other choices. (b) is the option if the label should be saved |
| M11 | Where the header stays | **(a)** From the tablet screen up, on a screen at least that tall | (b) On phones too | The bar wraps on a phone |
| M12 | A held scene | **(a)** `hold` on a section that holds one block | (b) A key on a box | A scene is a section, its height is the section's, and no key or operation is called `pin` twice |
| M13 | How long a scene is held | **(a)** One more screen (`short`) or two (`long`) | (b) Up to four | Two sketches hold; none holds longer than two screens a scene |
| M14 | Where a scene is held | **(a)** Only inside the gate: motion wanted and supported, a wide and tall screen | (b) Whenever the screen is wide | A held scene with nothing moving is an empty stretch of scrolling |
| M15 | The parts of a held scene | **(a)** Its entering blocks, in page order, equal shares | (b) A share per block as data | No raw value; an order a person can read off the page |
| M16 | Focus inside a held scene | **(a)** The scene lets go | (b) No block that takes input may stand in one | One rule in CSS that also serves a visitor who tabs to a link |
| M17 | A loop | **(a)** Not built; its rule is on record | (b) Build `float` and `pulse` | None of the sketches' four loops is either |
| M18 | If a loop is built, how it meets the pause rule | **(a)** It stops by itself within five seconds | (b) Endless, with one control on the page that stops all movement (a checkbox, no script) | (b) puts a control on the visitor's page |
| M19 | The back-out | **(a)** `karb pages unmotion`, widened | (b) A command per pull request | It is already "the back-out of motion steps" |
| M20 | Packs, pieces, twins, the proof site | **(a)** Unchanged | (b) Adopt the new steps now | Decision M14 of stage 6a: no existing page moves until its owner opts in |

## The founder's decisions

None migrates stored pages; none changes what an existing site shows.

1. The `core-change` label on three pull requests (5-1, 5-2, 5-3).
2. A page may open with a short sequence on the clock (M4), capped at 3 seconds at the largest values a site may set.
3. A section may be held for up to two more screens of scrolling (M12, M13).
4. The header may stay in view, from the tablet screen up only (M10, M11).
5. No loop is built now (M17).
6. The Persian wording of the new labels.
7. Whether any shipped pack, piece or the proof site adopts the new steps (M20); the default is no.

## What could not be determined without a browser

Each line is a contract a rule must keep; if the browser shows a rule above does not keep it, change the rule, keep the contract, and say so in the pull request.

- `sequence`, by scrolling: that the later start wins over the start the block's own entrance rule sets, and that the end stays at `entry 100%`.
- `sequence`, opening: that an entrance moved from the scroll timeline to the clock by another rule plays once with its wait and ends whole, and that a block waits at its first frame and not at its last.
- The connector drawn: the rule itself. Only the contract is written here.
- `drift`: how it reads beside a neighbour at the largest distance a site may set; that it composes with a hover's lift.
- `hold`: that the range named `contain` is exactly the held stretch for a section taller than the screen; that a block keeps its place when the section lets go on focus; what a block taller than the screen does while held; the scene inside a section that has a band or is full width.
- The header: its real height on a tablet when the menu is long (the 5rem is a guess from the heading rule that exists); that it stays above a held block and under the preview banner.
- Every engine but Chromium: the site suite runs Chromium only. By the published compatibility notes at the time of writing, scroll-driven animation is in every current engine; an older browser shows the page still. Whether each engine plays a scroll-driven animation written, as today's entrance is, without a duration, was not run.
- Not measured: the kernel line counts; the exact bytes after the builder's own choices (the counts here are of the rules as written above).

## Checked while writing

- Read on `dev` at `5dc096b5`: every file, type, function and test this note names as existing. The tests marked new, and the names `Sequence`, `Scroll`, `Hold`, `header_stay`, `--karb-hold` and `--header-room`, do not exist yet.
- The scripts of `themes/default/base.html` were measured with the measure of `public_chrome_icon_switch_and_script_budget`: 140 and 599 bytes, 739 of 2,048.
- The cap of the opening sequence is arithmetic on `design/tokens/site-scales.json`: four waits and one entrance at each choice and at the top of each range.
- Rule sizes are counts of the rules written above, in bytes.
- The seven sketches' own rules were read for what each item means in use: the scroll timelines by kind, the delays of the openings (0.12 to 0.5 seconds), the four loops, and the two held scenes (both gated on a tall screen).
- The wording of success criterion 2.2.2 and the five-second limit were read in the W3C's "Understanding" page for it.
