# Shape of package 4: layout reach (span, container width, form fields, a rail, overlap, tilt and shape)

Date: 2026-12-22. Part of #670 (the UI primitives program). A builder holds each pull request against this note; a reviewer checks the pull request against it. Checked against `dev` at `5dc096b5`, reading only, nothing compiled. Every path is relative to the repository root; line numbers are of that commit.

It is package 4 of six that came out of rebuilding the landing sketches as data: the research record `docs/research/2026-12-22-two-sketches-as-data.md` (draft pull request #830 (two landing sketches rebuilt as data)) and a second audit of all seven sketches (not in the repository). Packages 1 and 2 are in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` ("the plan" below, with its Part A, steps on a node, and Part B, the badge and the connector). Package 3 is `docs/superpowers/specs/2026-12-22-ui-shape-frame.md`.

**Rules of building.** "Rules for whoever builds this" in the plan apply to every pull request of this note, all twelve of them, unchanged.

## What exists now

Read in the code at `a76d408cc`, 2026-12-28. The text below is of 22 December.

| Item | State |
|---|---|
| 4-1 `span`, `span_rows` | Built, by `2026-12-23-ui-shape-uneven-grid.md`, which replaces 4-1. This release reads and draws the keys but does not yet let anyone write them |
| 4-2 `fold_by` | Not built. Only here |
| 4-3 `field` and `submit` in a form | Not built. Only here |
| 4-4 `rail` | Built, with more than this note asks: an edge that may bleed, dots, and a `slider` variant |
| 4-5 `overlap`, `tilt`, `shape` | Not built. Has its own note, `2026-12-23-ui-shape-overlap-tilt-shape.md` |

## What the package is

Six things a page cannot say today, each as data a person and the assistant both write, each a named step and never a raw value. No page stored today renders differently.

| Item | In plain words | Sketches that use it (of 7) |
|---|---|---|
| `span` | A cell of a grid is wider or taller than its neighbours | 5 |
| Container width | What a box holds folds by the box's own width, not the screen's | 5 |
| `field` | A form's inputs are nodes that `stack` and `grid` arrange | 7 (every request form) |
| `rail` | One row of blocks the visitor scrolls sideways, with previous and next | 1 |
| `overlap`, `tilt`, `shape` | A block sits on an edge, leans a little, or has an uneven outline | 5 |
| Tilt in depth | Stays out (see the end of "Overlap, tilt and shape") | 1 |

## The pull requests

| # | Branch | What it does | Kernel | Size |
|---|---|---|---|---|
| 4-1 | `feat/ui-span` | `span`, `span_rows`, the style kind `place`, the back-out command `karb pages unstyle` | Yes, about +45 lines. Needs the founder's `core-change` label | About 750 changed lines, one working day |
| 4-2 | `feat/ui-fold-by` | `fold_by` on a box, by-screen values read the nearest measuring box | Yes, about +20 lines. Label | About 600 lines, one day |
| 4-3 | `feat/ui-form-fields` | `field` and `submit` as children of `form` | Yes, about +60 lines. Label | About 1,600 lines, three days |
| 4-4 | `feat/ui-rail` | The layout block `rail` | **No kernel line.** No label | About 550 lines, one day |
| 4-5 | `feat/ui-overlap-tilt-shape` | `overlap`, `tilt`, `shape` | Yes, about +60 lines. Label | About 1,200 lines, two days |

Each is its own pull request from `dev`, opened as a draft, saying `Part of #670` (the UI primitives program).

**Order: 4-1, 4-2, 4-3, 4-5; 4-4 at any time.** `span` first: it is the smallest, and its rule (a cell never asks for more columns than its grid has on that screen) is the one container width reuses. Container width second: it is small and the `frame` of package 3 wants it. `field` third: it is the largest and touches a place where a visitor writes to the site. Overlap, tilt and shape last: they are the three that can push something past the edge of a phone or read wrongly in the other writing direction, so they come when the rest is proven. The rail needs no kernel line and no other item, so it can be built beside any of them. 4-5 may be cut in two (overlap alone, then tilt and shape) if a reviewer wants smaller.

## What the code does today

| Fact | Where |
|---|---|
| A node's look is `Style`: optional step enums, `deny_unknown_fields`, 18 keys | `crates/core/src/site/node.rs:62-119`, `STYLE_KEYS` at 137 |
| Three style kinds: a section's keys, the keys every page block takes, the motion keys every page block takes; plus the keys a type's catalogue entry declares | `node.rs:122-134`, `style_allowed` at 273-283, `crates/core/src/site/blocks.rs:86-91` |
| Each kind and each declaring type gets its own generated form (`x-style`), so adding a kind leaves the other forms byte for byte | `node.rs:297-355`; `crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged` |
| A grid's children are equal cells: `columns` `1` to `6`, by screen, or `tracks` (two unequal columns from the tablet screen) | `crates/core/src/theme/scale.rs:92-99`; `crates/server/src/style.rs:185-190` |
| A value by screen is a step, or `{base, tablet, desktop}`; the two wider arms are written inside `@media (min-width:…)` of the site's own `screen.tablet` and `screen.desktop` (40rem and 48rem unless the site set them) | `scale.rs:131-164`; `style.rs:344-364`; `design/tokens/site-scales.json` (`v1.screen`) |
| A container's own keys are written as `data-…` attributes by its template and get one shared rule per step; a block's own spacing, hiding and motion get rules keyed by its id | `style.rs:23-49`, `114-120`, `303-351`; `crates/server/src/public.rs:688-747` |
| The page's own rules are emitted only for what the page uses, into `<style data-page-style>` | `style.rs:249-372`; `public.rs:879-988`; `themes/default/page.html:4-5` |
| A block holds children only when its entry says `Accepts::PageBlocks`; `stack`, `grid` and `box` do; every other block is a leaf | `blocks.rs:77-83`, `583-585`; `crates/modules/blocks/src/layout.rs:39-124` |
| The `form` block is a leaf. Its entry names its target prop, the four fields its template posts (`name`, `phone`, `message`, `consent`) and the variant that asks for consent (`compact`) | `crates/modules/blocks/src/lib.rs:327-350`; `crates/core/src/site/action.rs` (`BlockAct`) |
| The form's template draws a fixed set: the trap field, the language, name and phone (both required), then the message, or in `compact` the consent tick, then the button | `themes/default/blocks/form.html`; its rules `themes/default/base.html:133-141` |
| A visitor's submit reads only the input the block's action declares; `page` and `consent` are set by the server; the trap field, the per-address limit and consent are checked first | `crates/server/src/action.rs:93-178`; `crates/core/src/site/action.rs` (`on_errors`, `action_of`, `default_input`) |
| The kernel knows an intake record by its type, its label and the names of its intake fields | `crates/core/src/site/action.rs` (`register_intake`, `intake`); `crates/core/src/module.rs:568-570` |
| A form at any depth of the tree posts and shows its errors | `crates/server/tests/layout_render.rs: a_form_inside_a_grid_posts_and_shows_its_errors`; `binding_action.rs: a_form_inside_the_tree_is_found_by_its_id` |
| Two scrolling rows exist, both CSS scroll snap with no script and no previous or next: the gallery's `scroll` variant and the shop's `strip` variant | `themes/default/blocks/gallery.html`, `base.html:202-203`; `crates/modules/shop/templates/products_block.html:12-13` |
| A public page loads two decorative scripts, 140 and 599 bytes (the light and dark choice, the menu's current page), and the visit counter; the decorative ones are held under 2,048 bytes uncompressed | `base.html:15`, `285`, `themes/default/bazdid.html`; `crates/server/tests/public.rs: public_chrome_icon_switch_and_script_budget` |
| Emitted rules are refused if they hold a physical side or size (`left`, `right`, `-top`, `top:`, `bottom`, `margin:`, `{width:`, `;width:`, `height`) | `crates/server/tests/node_style.rs: node_css_uses_logical_properties_only`; `layout_render.rs: layout_css_uses_logical_properties_only` |
| The page builder switch gates new containers only; `karb pages flatten` unwraps every container | `crates/core/src/site/change.rs:86-110`; `crates/server/src/pages_cli.rs:38` |

---

## 4-1. `span` on a grid child

### Shape

**Where it lives.** Kernel: two step enums in `crates/core/src/theme/scale.rs`; two keys, their labels and a fourth style kind in `crates/core/src/site/node.rs`; two words in `crates/core/src/site/blocks.rs`; one sentence in `crates/core/src/agent/turn.rs`. Server: `crates/server/src/style.rs`, `public.rs`, `pages_cli.rs`, `main.rs`. Dashboard: one more fold in `web/dashboard/src/lib/widgets/BlockCard.svelte` and its wording. No template changes. No script.

| Key | Written where | Allowed values |
|---|---|---|
| `span` | the `style` of any page block | `2`, `3`, `4`, `full` |
| `span_rows` | the `style` of any page block | `2` |

**The kind.** `PLACE_STYLE = ["span", "span_rows"]`: where a block stands among its neighbours. `style_allowed` admits it on every page block; it is served as `x-style.place`, with a hint on each key, so the section form, the block form, the motion form and every container's form stay byte for byte (the reasoning of decision M5 of stage 6a, `docs/adr/0046-motion.md`). A catalogue entry may not declare a `place` key as its own, and no base block may be named `place`.

**What it means.** A block that carries `span` and stands directly in a `grid` covers that many of the grid's columns (`full`: all of them); with `span_rows` it covers two rows. Anywhere else the key is kept and draws nothing, so `move`, `unwrap` and `karb pages flatten` never fail on it.

**The rule, and the phone.** The server knows the grid's columns on each screen (its `columns`, carried from the smaller screen where an arm is absent; `tracks` is one column on phones and two from the tablet screen). For each spanned cell it writes, keyed by the cell's id, on each screen where the answer changes:

```
.l>.block[id="<id>"]{grid-column:span <the smaller of the span and the grid's columns there>}
.l>.block[id="<id>"]{grid-column:1/-1}        (full)
.l>.block[id="<id>"]{grid-column:auto}        (back to one column on a wider screen)
.l>.block[id="<id>"]{grid-row:span 2}         (only where the grid has two columns or more)
```

So a cell can never ask for a column its grid does not have, and a grid that is one column on a phone stays one column whatever its cells say. A page with no span gets today's bytes.

**What a pack writes.**

```json
{ "id": "today", "type": "grid", "props": {},
  "style": { "columns": { "base": "1", "tablet": "2", "desktop": "4" }, "gap": "m" },
  "children": [
    { "id": "today-site", "type": "box", "variant": "card", "props": {}, "style": { "span": "2", "span_rows": "2" }, "children": [] },
    { "id": "today-form", "type": "box", "variant": "card", "props": {}, "children": [] },
    { "id": "today-list", "type": "box", "variant": "card", "props": {}, "children": [] },
    { "id": "today-chat", "type": "box", "variant": "card", "props": {}, "style": { "span": "full" }, "children": [] } ] }
```

(The cards' own children are left out here.) The assistant writes `{"op": "style", "id": "today-chat", "style": {"span": "full"}}`.

**What stays out.** A cell placed at a chosen row or column; named areas; dense packing (it draws cells out of reading order); a span that the owner sets per screen (the rule follows the grid's own columns); a span on a child of a stack or a rail; a span over four columns; a third row.

---

## 4-2. Container width: `fold_by`

### Shape

**Where it lives.** Kernel: one step enum and one key (`scale.rs`, `node.rs`), one sentence for the assistant. Blocks module: the `box` entry declares the key (`crates/modules/blocks/src/layout.rs`). Server: `style.rs`, `public.rs`. No dashboard component change (the box's form is generated). No template change. No script.

| Key | Written where | Allowed values |
|---|---|---|
| `fold_by` | the `style` of a `box` | `self` |

**It is a key on the container, and the default of a `frame`; it is not a new value by screen.** A value by screen keeps its three names, `base`, `tablet`, `desktop`, and its stored shape. What changes is what the two wider names measure:

- By default, the screen, as today.
- Inside a box with `fold_by: self`, and inside a `frame` (package 3) always, the inline size of that box. Every value by screen of everything it holds reads it: `direction`, `columns`, `align`, `justify`, `pad`, `tracks`, `hide_below`, `hide_from`, the span rule of 4-1, and the turn of a connector (Part B of the plan).
- The sizes are the site's own screen sizes: `screen.tablet` and `screen.desktop` (and `screen.small` for the two hide keys). The nearest measuring box wins. The box itself still folds by what it stands in: an element cannot read its own width.

**In the output.** The box gets `data-fold-by="self"` through `layout_steps`. Once per page that uses it:

```
.l-box[data-fold-by]{container-type:inline-size;inline-size:100%}
```

A node under a measuring box writes its by-screen attributes with another suffix (`data-columns-in-tablet`, `data-columns-in-desktop`), and their rules go into two more groups after the screen groups:

```
@container (min-width:<screen.tablet>){ … }
@container (min-width:<screen.desktop>){ … }
```

**What it costs in the page's rules.** One rule of 65 bytes; two wrappers of 30 bytes each; and each by-screen rule that is used inside a measuring box once more, about 80 bytes, shared by every node that uses it. Nothing per node except the rules that are already keyed by id (`hide_below`, `hide_from`, a span). Nothing at all on a page without a measuring box.

**What a pack writes.**

```json
{ "id": "side", "type": "box", "props": {}, "style": { "fold_by": "self", "pad": "0" },
  "children": [
    { "id": "side-cards", "type": "grid", "props": {},
      "style": { "columns": { "base": "1", "tablet": "2", "desktop": "3" } }, "children": [] } ] }
```

The grid has three columns when the box is at least `screen.desktop` wide, wherever on the screen the box stands.

**What stays out.** A third size, or sizes of its own for containers; a size in units of the container (text that scales with its frame belongs to `frame`); a query on the container's height; `fold_by` on a stack or a grid (they are not panels, and they could not fold by themselves anyway); a measuring box that shrinks to its content (it always takes the full width of its place, by the rule above).

---

## 4-3. `field` nodes as children of `form`

### Shape

**Where it lives.** Kernel (`crates/core/src/site/blocks.rs`, `node.rs`, `page.rs`): one more answer to "what does this type hold", one more answer to "where may this type stand", one tree check. Blocks module (`crates/modules/blocks/src/lib.rs`, `layout.rs`, `layout_props.rs`, `fixtures.json`): the form's entry says what it holds; two new leaves, `field` and `submit`, both in group `layout`, so the test loops that build a page of "every block" (they skip that group) leave them out and the layout goldens cover them. Theme: `themes/default/blocks/field.html`, `submit.html`, and a branch in `form.html`. Server: `crates/server/src/public.rs` only. **`crates/server/src/action.rs` and `forms.rs` are not edited:** what a submit accepts is decided exactly as today. Dashboard: the form's card lists its own children. No script.

| Thing | Written where | Allowed values |
|---|---|---|
| block `field` | under a `form`, at any depth | props `input`: `name`, `phone`, `message`; `label`: optional, 1 to 60 characters, translatable |
| block `submit` | under a `form`, at any depth | no props; its words are the form's `submit_label` |
| what a `form` holds | its `children` | `field`, `submit`, `stack`, `grid`, `box`, `heading`, `paragraph`, `divider` (and `badge` and `icon` when they exist), nothing else, at any depth |

**A child names an input; it never makes one.** `input` is one of the fields the form's own entry posts (`BlockAct.posts`, without `consent`), a closed list in the blocks module; a test in that crate holds the two lists equal. A new input (an e-mail, a choice, a date) is a change of the form's entry and of the target record, never of a page.

**What the form draws when it has children,** in this order, inside one `<form class="lead l">`:

1. The trap field, first, exactly as today. It is never a node: no page, pack or operation can move it, style it or leave it out.
2. The language of the page, as today.
3. Its children, as the layout blocks arrange them. A `field` draws its label (its own `label`, else the platform's word for that input in the page's language), its input with today's attributes, and its error under it. An input is drawn once: a second child naming the same input draws nothing.
4. Each required input no child drew (`name`, then `phone`), in today's markup. So a form a visitor sees can always be sent.
5. The consent tick, when the form's variant asks for consent (`compact`), in today's markup and wording. It is never a node either.
6. The button, unless a `submit` child drew it.

After a refused submit, focus moves to the first input in error, in today's order (name, phone, consent, message), wherever its node stands. The thanks line replaces the whole form, as today.

**The questions, answered.**

| Case | What happens |
|---|---|
| A form with no children | It takes today's path through the renderer and draws today's bytes. `crates/server/tests/fixtures/golden/form_outcomes.txt` passes unrefreshed |
| A required input with no child | The form draws it itself, after its children (step 4) |
| A child that names an unknown input | Refused when the page is saved, by the field's own props schema (`enum`, at `…/props/input`). If such a child is ever stored, it is skipped at render and step 4 covers what is missing |
| A `field` or `submit` outside a form | Refused when the page is saved (`node.parent`) |
| Another `form`, a `booking`, a module block or any type not listed, inside a form | Refused when the page is saved (`node.parent`) |
| An optional input with no child (`message`) | Not drawn and not sent; the record keeps its default |
| A child for an input the form's action does not map (`on.submit.input`) | Drawn; its value is dropped by the server, as any undeclared field is today |
| The consent tick | The form's own (step 5). The variant still says whether it is asked |
| The trap field | The form's own (step 1) |
| The button | A `submit` child places it; without one the form draws it last |
| The page builder switch | `field` and `submit` are always offered; a `stack`, `grid` or `box` inside a form is a new container like any other (`layout.off` when the switch is off) |

**In the kernel.**

- `Accepts::Parts(&'static [&'static str])`: the block holds only the listed types, at any depth under it; with no children it is a leaf as before. `is_container` stays false for it, so `wrap`, `unwrap`, `karb pages flatten`, the page builder switch, the translation walker and the renderer's container path treat a form as they do today.
- `Slot::Part`: a block that never stands directly in a section. `page_accepts` admits it under a block that lists it and under a container.
- One tree check beside `check_nesting`, in `Page::check`: a `Part` block needs an ancestor that lists it; under a block with `Parts`, every node at every depth is a listed type. Both answer `node.parent` with the node's pointer.
- The catalogue entry shows it: `"accepts": {"parts": […]}` on the form; `"region": "part"` on the two leaves, which the pickers read.

**What a pack writes.**

```json
{ "id": "request", "type": "form", "variant": "compact",
  "props": { "target": "lead", "submit_label": "درخواست سایت" },
  "children": [
    { "id": "request-bar", "type": "grid", "props": {},
      "style": { "columns": { "base": "1", "tablet": "3" }, "gap": "s", "align": "end" },
      "children": [
        { "id": "request-name", "type": "field", "props": { "input": "name", "label": "نام شما" } },
        { "id": "request-phone", "type": "field", "props": { "input": "phone" } },
        { "id": "request-send", "type": "submit", "props": {} } ] } ] }
```

One bar of three on a tablet and wider, three rows on a phone, and the consent tick under it, drawn by the form. The assistant adds a field with `{"op": "add", "parent": "request-bar", "node": {"id": "request-msg", "type": "field", "props": {"input": "message"}}}`.

**What stays out.** A new input from a page. The consent wording, or the tick as a node. A placeholder in place of a label (every input keeps a visible label). A `field` outside a form (a value the visitor sets and the page reads is package 6). Checks on a field as data (the target record's own checks stay the authority). Several steps in one form. The request forms of module pages and the booking block's forms. A second version of the `form` type: this is the same type with optional children.

---

## 4-4. The layout block `rail`

### Shape

**Where it lives.** Blocks module only: an entry in `defs()` of `crates/modules/blocks/src/layout.rs` (group `layout`, `Accepts::PageBlocks`, own keys `columns`, `gap`, `align`), `RailProps` in `layout_props.rs`, a fixture in `fixtures.json`, the template `themes/default/blocks/rail.html`. Server: its rules in `crates/server/src/style.rs` (`primitive("rail")`, the `columns` rule of a rail, and `rail` in the list of types the layout arm of `node_css` accepts). **No kernel change:** it uses `Accepts::PageBlocks`, `Layout` and three style keys as they are. A builder who finds a kernel line is needed stops and asks. No dashboard change: the picker, the card and the form are generated.

| Thing | Written where | Allowed values |
|---|---|---|
| block `rail` | anywhere a page block goes | holds any page blocks |
| `rail.props.label` | props, required | 1 to 120 characters, translatable: the name of the scrolling region for a screen reader |
| `columns` | its `style` | `1` to `6`, by screen: that many blocks, and the start of the next, are in view at once. Without it each block is as wide as in the gallery's row today |
| `gap`, `align` | its `style` | as on a stack |

**In the output.** One element: `<div id class="block l l-rail" role="region" tabindex="0" aria-label="…">`, then the children. Its rules, once on a page that holds a rail (264 bytes, and about 390 for the buttons):

```
.l-rail{display:grid;grid-auto-flow:column;grid-auto-columns:min(80%,18rem);gap:var(--space-gap-stack);overflow-x:auto;overscroll-behavior-x:contain;scroll-snap-type:inline mandatory;padding-block-end:var(--space-gap-inline)}
.l-rail>.block{scroll-snap-align:start}
.l-rail::scroll-button(inline-start){content:"‹"}
.l-rail::scroll-button(inline-end){content:"›"}
.l-rail::scroll-button(*){ the look of a quiet round button, from tokens }
.l-rail::scroll-button(*):disabled{opacity:.4}
```

**Previous and next need no script.** They are the browser's own scroll buttons, which CSS asks for: real buttons, reachable by keyboard, named by the browser, switched off at each end of the row, each press moving one screenful to the next snap point, and following the writing direction. In a browser that does not draw them (by the published compatibility tables at the time of writing they are in Chromium-based browsers since version 135 and not in Firefox or Safari) there are no buttons, and the rail is still fully usable: it scrolls by touch, by trackpad, by the scrollbar, and by the arrow keys once it has focus. The other option, a script, is decision F16.

**What exists and is not touched.** The gallery's `scroll` variant and the shop's `strip` variant keep their markup and their rules: shipped variants keep their look.

**What a pack writes.**

```json
{ "id": "trades", "type": "rail", "props": { "label": "صنف‌ها" },
  "style": { "columns": { "base": "1", "tablet": "3" }, "gap": "m" },
  "children": [
    { "id": "trade-1", "type": "box", "variant": "card", "props": {}, "children": [] },
    { "id": "trade-2", "type": "box", "variant": "card", "props": {}, "children": [] } ] }
```

**What stays out.** A rail that moves by itself (see the loop rule of package 5). Dots or a counter. A chosen item that changes another part of the page (package 6). A row that wraps around. A rail inside a rail. Rebuilding the gallery or the shop strip on it.

---

## 4-5. `overlap`, `tilt`, `shape`

### Shape

**Where it lives.** Kernel: three step enums (`scale.rs`), three keys with labels (`node.rs`), `overlap` joins `PLACE_STYLE`, one rule in `crates/core/src/site/layout.rs: check_layout`, one sentence for the assistant. Blocks module: entries declare `tilt` and `shape`. Server: `style.rs`, `public.rs`. No template change. No script.

| Key | Written where | Allowed values |
|---|---|---|
| `overlap` | the `style` of any page block (kind `place`) | `s`, `m`, `l`: the site's space steps of those names |
| `tilt` | the `style` of a `box`, a `heading`, a `button` (and a `badge`, an `icon`, a `frame`, each with one word on its entry when it exists) | `start`, `end` |
| `shape` | the `style` of a `box` | `leaf`, `tab`, `bubble` |

**`overlap`: a block is pulled toward the block start, in two places only.**

- As the first block of a `box`, it sits on the box's block-start edge: the step's length stands above the edge. The box takes the same length as room above itself, so the block lands in room that is empty by construction. This is the number badge on a card's edge and the sticker on a panel.
- Right after a picture (an `image`, or a `frame`), it lies over the picture's last strip by the step's length. This is the note laid over a screenshot.
- Anywhere else the key is kept and draws nothing.

It stays in the flow, so what follows it starts after it and nothing is ever under it but reserved room or a picture. It moves on the block axis only, so it cannot widen the page. It is painted above what it lies on. The rule, per block, on each screen where the box's `pad` differs:

```
<block>{position:relative;z-index:1;margin-block-start:calc(-1 * (<the box's inner room there> + <step>))}
<its box>{margin-block-start:<step>}
```

**`tilt`: a slight lean, two steps, the angle is the platform's.** `start` leans the block's top toward the inline start, `end` toward the inline end, so the lean mirrors with the writing direction as the rest of the layout does. A small thing (a heading, a button, a badge, an icon) leans by 3 degrees; a box or a frame by 1.5. The numbers are data beside the other steps, not page data. The rule uses the property `rotate`, which composes with an entrance (`translate`, `scale`) and a hover (`transform`):

```
<block>{rotate:-1.5deg}
[dir="rtl"] <block>{rotate:1.5deg}
section:has(<block>){overflow-x:clip;overflow-clip-margin:var(--space-inset-card)}
```

The third line is the guarantee: a leaning block reaches past its own width by about its height times the sine of the angle (5 px on each side for a 400 px box at 1.5 degrees, 20 px for a 1,500 px box), which no rule can bound, so the section that holds it lets nothing pass its inline edge. The cut is in the page's gutter; the text of the block is inside its own inner room and is never cut at these angles.

**`shape`: three outlines made of corners.** Each is a set of logical corner radii taken from the site's own radius scale, bounded, so it mirrors by itself and moves nothing: `leaf` (the start-start and end-end corners large, the other two square), `tab` (one large corner at the end, the folded note), `bubble` (three large corners and one square at the start, a speech bubble). `shape` and `radius` on one box are refused (`style.value`), as `tracks` with `columns` is. The rule of a shape also holds the box's inner room at no less than a third of its largest corner on the sides that corner touches, whatever `pad` says, so every line of text stays on the box's own ground.

**What a pack writes.**

```json
{ "id": "step1", "type": "box", "variant": "card", "props": {}, "style": { "pad": "l", "tilt": "start" },
  "children": [
    { "id": "step1-n", "type": "badge", "variant": "number", "props": { "text": "۱" }, "style": { "overlap": "m" } },
    { "id": "step1-h", "type": "heading", "props": { "text": "…", "level": 3 } } ] }
```

and `{"type": "box", "props": {}, "style": {"surface": "muted", "shape": "tab"}, "children": [ … ]}`.

**What stays out.** An overlap sideways, or over a block that holds text. A free collage of layers placed by offsets. An angle as a number, more than two leans, a lean on a section, a form, a rail or a module block. A picture taking `tilt` or `shape` (one word on its entry later; it moves `catalogue.json`). An outline that is a drawing: torn paper, a starburst, a wave. Those are drawings and wait for the vector asset kind of package 2.

**Tilt in depth stays out, plainly.** One sketch of seven uses it. A turn in depth makes the far edge of the text smaller, so the size a reader gets is no longer the step the page named; how far the box reaches depends on the viewing distance as well as the angle, so the edge of a phone cannot be held; it has no meaning in a writing direction to mirror; and the kernel takes a primitive from two consumers, not one. A picture of a tilted screen belongs inside a `frame` as an image.

---

## Guarantees, each with the test that holds it

New Rust tests go in `crates/server/tests/layout_reach.rs` and `crates/server/tests/form_fields.rs` (both new). A test named below in a file that exists is new too, unless the row says unchanged, unrefreshed, or that its list or its batches grow. The browser proof is in `web/dashboard/e2e-site/layout-reach.spec.ts` and `form-fields.spec.ts` (both new), modelled on `e2e-site/full-width.spec.ts`: pages made through the API on the sites `e2e-site/serve.mjs` starts.

| Guarantee | Held by |
|---|---|
| **The phone contract: nothing overflows a 360 px page.** | `layout-reach.spec.ts: nothing scrolls sideways at 360 px`, on the three brand sites and on the two sites that hold every scale at its extreme (`scales`, `scales-compact` of `e2e-site/brands.json`), with: a six-column grid whose cells span 4 and `full`; a measuring box in a row stack; a rail of twelve wide cards; a 2,000 px tall box with each tilt; an overlap of each step; each shape with `pad` `0`. And per item: `layout_reach.rs: a_span_never_exceeds_the_columns_of_its_grid_on_any_screen`, `a_measuring_box_takes_the_width_of_its_place`, `a_rail_scrolls_inside_itself`, `overlap_moves_on_the_block_axis_only`, `a_section_that_holds_a_tilt_clips_its_inline_edges`; `form-fields.spec.ts: a bar of fields is one column at 360 px and no input is wider than its form` |
| **Right to left.** | `node_style.rs: node_css_uses_logical_properties_only`, one new batch per item with the same refused list; `layout_reach.rs: every_tilt_has_its_mirror`; in the browser, the same page in Persian and in English: the lean, the rail's start and the buttons' sides are mirrored, the overlap and the spans are not |
| **Reduced motion.** | Nothing in this package moves. `layout_reach.rs: the_fixture_page_passes_the_reduced_motion_check` runs the checker that exists (`crates/server/tests/common/motion.rs: motion_breaches`) over a page with every item; in the browser `document.getAnimations()` is empty under reduced motion |
| **Contrast where a ground changes.** | No item paints a ground. `layout-reach.spec.ts`: axe clean in light and dark on three brands; for each shape, the box of every line of text lies inside the painted outline; for each overlap, the overlapping block lies over no text (the rectangles are measured) |
| **No raw value.** | `crates/core/tests/page_change.rs: a_raw_span_is_refused`, `a_raw_tilt_is_refused`, `shape_and_radius_do_not_mix`; `crates/core/tests/node.rs: place_keys_are_allowed_on_every_page_block_only`; `crates/core/tests/layout.rs: a_container_may_not_declare_a_place_key_as_its_own` |
| **No script.** | `layout_render.rs: no_layout_template_has_a_script` (its list gains `rail`, `field`, `submit`); `layout_reach.rs: the_package_adds_no_script` (the count and the bytes of `<script` are equal with and without every item); `public.rs: public_chrome_icon_switch_and_script_budget` unchanged |
| **A submit accepts exactly what it accepted.** | `form_fields.rs: a_form_with_children_posts_what_the_fixed_form_posts`, `a_field_cannot_name_an_input_the_form_does_not_post`, `a_posted_field_no_action_declares_is_dropped`, `the_trap_field_is_first_and_is_never_a_node`, `the_consent_tick_is_drawn_wherever_the_form_asks`, `a_required_input_without_a_child_is_drawn_by_the_form`, `an_input_is_drawn_once`; unchanged: `binding_action.rs` (all), `forms.rs` (all), `h0_safety.rs: f1_visitor_runs_only_the_reviewed_list` |
| **A form with no children draws today's bytes.** | `binding_snapshots.rs: form_outcomes_are_unchanged` and `page_snapshots.rs` (all), unrefreshed; `form_fields.rs: a_form_without_children_takes_todays_path` |
| **A form's children are only its parts.** | `crates/core/tests/layout.rs: a_form_holds_only_its_parts_at_any_depth`, `a_field_outside_a_form_is_refused`, `a_form_without_children_is_stored_as_before`, `the_layout_switch_gates_a_container_inside_a_form` |
| **Only what a page uses is emitted, and a page that uses none gets today's bytes.** | `layout_reach.rs: a_page_without_the_new_keys_renders_todays_bytes`, `fold_by_rules_are_shared_not_per_node`, `only_the_spans_in_use_are_emitted` |
| **Every item is a catalogue entry or a step that passes the conformance axes** (three brands, light and dark, 360 and 1280, the same accessibility tree per brand, nothing from another host). | `layout-reach.spec.ts`, `form-fields.spec.ts`; baselines on the brand `karbaft` only: `layout-reach-{light,dark}-{360,1280}.png`, `form-fields-{light,dark}-{360,1280}.png` |

## Same powers for a person and the assistant

- **Keys.** Every key reaches both through one door, the `style` operation of `page.change`; its schema is generated (`crates/core/src/site/change.rs: ops_schema` unions every kind and every declaring type), and so are the editor's forms. `box` gains `fold_by`, `tilt` and `shape` in its own form with no dashboard change. The kind `place` needs one closed fold «جای بلوک» in `BlockCard.svelte`, beside the motion fold, shown on a block that stands in a container. Field errors are today's (`style.value`, `style.not_allowed`, `style.unknown`).
- **`rail`.** A catalogue entry: the picker, the outline, wrapping blocks into it, pieces, packs and the assistant's `add` and `wrap` get it with no special case.
- **`field` and `submit`.** Catalogue entries with `region: part`. The pickers of sections and containers leave them out; the form's card lists its own children with a picker of its parts, and with none it is today's card (`web/dashboard/src/lib/types.ts`, `widgets/outline.ts`, `widgets/BlockCard.svelte`, `widgets/Outline.svelte`). The operations are the twelve of today (`add` with the form or a container inside it as `parent`, `move`, `remove`, `set`); no kind is added.
- **The assistant is told** (appended to `INSTRUCTIONS` in `crates/core/src/agent/turn.rs`, one sentence per pull request): "A block inside a grid may take span (2, 3, 4, full: how many columns its cell covers) and span_rows (2); where the grid has fewer columns the cell takes what there is." "A box may take fold_by self: what it holds then changes by the box's own width, not the screen's, at the same two sizes." "A form may hold its own parts as children: field {input: name, phone or message, and an optional label} and submit, arranged with stack, grid and box; the form always shows its required inputs, its consent tick where it asks for one, and its button, so place only what you want to move." "A rail holds blocks in one row the visitor scrolls sideways; give it a label; columns says how many show at once." "A block may take overlap (s, m, l): as the first block of a box it sits on the box's top edge, after a picture it lies over the picture's end. A box, a heading and a button may take tilt (start, end), a slight lean; a box may take shape (leaf, tab, bubble) in place of radius. Use them sparingly."
- **Wording.** Dashboard words go in `web/dashboard/src/lib/messages/*.ts` with their English twins. Persian defaults, for the founder's eye: `span` «چند ستون» («دو ستون», «سه ستون», «چهار ستون», «تمام ردیف»); `span_rows` «چند ردیف» («دو ردیف»); `fold_by` «تاشدن بر پایهٔ» («پهنای همین کادر»); `field` «خانهٔ فرم» («نام», «موبایل», «پیام»; `label` «برچسب»); `submit` «دکمهٔ ارسال»; `rail` «ردیف لغزان» (`label` «نام ردیف»); `overlap` «روی‌هم‌افتادن» («کم», «متوسط», «زیاد»); `tilt` «کجی» («به سوی آغاز», «به سوی پایان»); `shape` «شکل کادر» («برگ», «گوشهٔ برگشته», «حباب گفتگو»).

## What must not move, and what moves

**Pass unrefreshed at every commit of every pull request:** `crates/core/tests/fixtures/derived_css.txt` (the 648 theme combinations) and `crates/core/src/theme/v1_snapshot.txt`; under `crates/server/tests/fixtures/golden/`: `home.html`, `page.html`, `not_found.html`, `every_block.html`, `packs.txt`, `pack_fields.txt`, `packs_v2.txt`, `proof.txt`, `looks.txt`, `type_pairs.txt`, `choices.txt`, `bound_blocks.txt`, `form_outcomes.txt`, `block_errors.txt`; `web/dashboard/src/lib/messages/field-codes.json`; `web/dashboard/e2e/fixtures/preview.json`, `settings.json`; every screenshot under `web/dashboard/e2e-site/__screenshots__/` and `web/dashboard/e2e/__screenshots__/`; the section form, the block form and the motion form (`crates/core/tests/layout.rs: the_section_and_block_style_forms_are_unchanged`, `crates/core/tests/node.rs: the_motion_form_lists_its_steps`); the theme half of `crates/core/tests/fixtures/schemas.json`.

**Named moves, each its own commit with its diff read and pasted into the pull request:**

| Pull request | File | Why |
|---|---|---|
| all but 4-4 | `crates/core/tests/fixtures/schemas.json` (page half) | New keys in `Style`; `x-style.place` (4-1; it gains `overlap` in 4-5); `x-style.box` gains `fold_by` (4-2), `tilt` and `shape` (4-5); the `style` operation's union |
| all but 4-4 | `crates/core/tests/fixtures/page_ops.json` | New cases, appended; no kind is added |
| 4-2, 4-5 | `crates/server/tests/fixtures/golden/layout_catalogue.json`; `crates/core/tests/layout.rs: the_primitives_declare_their_layout` | `box` lists `fold_by`, then `tilt` and `shape`; `heading` and `button` list `tilt` |
| 4-3 | `schemas.json` (`x-blocks`), `golden/catalogue.json` | Two entries; the form's entry gains `"accepts": {"parts": […]}`. Nothing else of the form's entry moves |
| 4-3, 4-4 | `golden/layout_catalogue.json`, `golden/layout_block_errors.txt`; `crates/server/tests/catalogue_snapshots.rs: the_layout_catalogue_is_stable` (its count); `crates/core/tests/catalogue.rs` (`PAGE_TYPES` and the counts); `layout_render.rs: no_layout_template_has_a_script` (its list) | The new entries: `field`, `submit`; `rail` |
| 4-3 | `crates/core/tests/layout.rs: every_block_is_a_leaf_until_the_primitives` | The form holds parts |
| 4-4 | `schemas.json` (page half) | `x-blocks` and `x-style.rail` |

A diff in any other golden is a bug to fix. Whichever pull request merges second regenerates the generated files; it never merges them by hand.

## Kernel or not, per item

Lines are of `crates/core/src` only (39,448 on `5dc096b5`; measure again). Each kernel pull request adds its own claim file under `crates/core/line-budget/` and needs the founder's `core-change` label. Earlier stages measured 1.2 to 2 times their estimates.

| Item | Kernel | Estimate | Where | Label |
|---|---|---|---|---|
| `span` | Yes | +45 (40 to 70) | `scale.rs` 10, `node.rs` 30, `blocks.rs` 3, `turn.rs` 2 | Yes |
| Container width | Yes | +20 (15 to 35) | `scale.rs` 5, `node.rs` 13, `turn.rs` 2 | Yes |
| `field` | Yes | +60 (50 to 110) | `blocks.rs` 25, `node.rs` 32, `page.rs` 1, `turn.rs` 2 | Yes |
| `rail` | **No** | 0 | blocks module about 70, server about 60, one template | No |
| `overlap`, `tilt`, `shape` | Yes | +60 (45 to 90) | `scale.rs` 15, `node.rs` 35, `layout.rs` 6, `turn.rs` 4 | Yes |

Why the kernel: a style key is a field of `Style`, which `Page::check`, `page.change` and the generated forms all read; what a type holds and where it may stand are `Accepts` and `Slot`, which the same checks read. The rules, the templates, the editor and the back-out live outside it.

## Back-out, per item that stores something new in a page

Run the command with `--dry-run`, then without, on each site, before going back to an older binary; then revert the pull request. No migration; no stored shape changes.

| Item | Command | What an older binary does without it |
|---|---|---|
| `span`, `span_rows`, `fold_by`, `overlap`, `tilt`, `shape` | `karb pages unstyle --key <key> [--key …] [--dry-run]` (new in 4-1, beside `unmotion` and `unfull` in `crates/server/src/pages_cli.rs`): one `page.change` per page that clears the named keys on every node, one version each, every other key kept. It prints `page <slug>: cleared <n>` | It does not know the key. From Part A of the plan on it keeps the block's other keys and shows the block without that one; before Part A it reads that block's whole style as none. It refuses to edit the page |
| `field`, `submit` | `karb pages unfield [--dry-run]`: one `page.change` per page that removes every child of every form | It draws the fixed form, as it always did, and refuses to edit a page whose form holds children |
| `rail` | `karb pages flatten --type rail [--dry-run]` (the command that exists, with one new option): each rail's blocks take its place | It skips a type it does not know on the public page, so the rail's content is not shown, and refuses to edit the page |

Tests: `crates/server/tests/cli.rs: unstyle_clears_only_the_named_keys`, `unstyle_dry_run_writes_nothing`, `unfield_puts_every_form_back`, `flatten_by_type_unwraps_only_that_type`; `layout_reach.rs: a_key_this_binary_does_not_know_refuses_no_public_page` stands in for the older binary.

## Seams with packages 1 to 3

- **Part A of the plan (steps on a node).** It adds the rule that a leaf may declare a look key (`LEAF_STYLE`). `heading` and `button` declare `tilt` through that rule, so 4-5 is cut from `dev` after Part A has merged; if it has not, 4-5 ships `tilt` on `box` only and says so. Part A's reader (a style key this binary does not know is dropped alone) is what makes the back-out above gentle. Part A's scheme rules per page (`schemes_css`) and the rules here are separate groups of the same style element; neither reads the other.
- **Part B of the plan (badge and connector).** Its decision E27 ("a badge on a card's edge cannot yet") is closed by `overlap`: the number badge is the card's first child with `overlap`. The badge declares `tilt` with one word. A connector's turn from the start side to the block start is a by-screen rule, so inside a measuring box it goes into the container groups; whichever of Part B and 4-2 merges second adds that.
- **Package 3 (`frame`).** A `frame` is always a measuring box: its template writes the attribute and no key is needed. A `frame` counts as a picture for `overlap`, and declares `tilt`. If the `frame` merges before 4-2, a frame's children that carry by-screen values fold by the screen until 4-2 merges and by the frame after: that is a change to a stored page, the only one in this package, and the 4-2 pull request names it. Decision F9 says how to avoid it.
- **The icon work.** The `icon` block may declare `tilt`, and may stand inside a form, each with one word.
- **Shared files.** `crates/modules/blocks/src/layout.rs` (`defs()`), `fixtures.json`, `crates/core/tests/catalogue.rs`, `catalogue_snapshots.rs`, `layout_render.rs`, the generated `schemas.json` and `layout_catalogue.json`, `page_ops.json`, `INSTRUCTIONS` (appended lines). The count of style keys is "what `dev` has, plus this pull request's".
- **Package 5 (motion).** A section that holds a tilt clips its inline edges without becoming a scroll container, so a block that stays in view inside it still does.

## Decisions (defaults)

The first option is the default.

| # | Question | Default | Other option | Why the default |
|---|---|---|---|---|
| F1 | How the kernel changes arrive | **(a)** One pull request per item, each with its rules and its browser proof | (b) One kernel pull request first with every key and no drawing, then four that need no label | Each kernel line arrives with its consumer and its proof. (b) is one label in place of four and lets four builders work at once; it also stores keys that draw nothing for a while |
| F2 | The order | **(a)** `span`, container width, `field`, then overlap, tilt and shape; the rail at any time | (b) `span`, `field`, container width, the rail, then the three | The rail has no kernel line, so nothing orders it. Container width is small and the `frame` waits for it; `field` is the largest |
| F3 | How a span is written | **(a)** Two keys: `span` in columns (`2`, `3`, `4`, `full`) and `span_rows` (`2`) | (b) One key of named shapes (`wide`, `tall`, `big`) | A six-column grid with spans of 2, 3 and 4 gives thirds, halves and two thirds; three names do not |
| F4 | A span outside a grid | **(a)** Kept, draws nothing | (b) Refused when saved | (b) makes `move`, `unwrap` and `karb pages flatten` fail on a page that holds one |
| F5 | A span on a small screen | **(a)** The server writes the smaller of the span and the grid's columns there | (b) The owner sets a span per screen | One value, and no page can hold a span its grid cannot fit. (b) is additive |
| F6 | Where the keys every block takes live | **(a)** A fourth style kind, `place` | (b) Appended to `BLOCK_STYLE` | (b) changes today's block form and every container's form, which a test pins |
| F7 | Container width | **(a)** A key on the box, `fold_by: self`; a `frame` always | (b) A new value by screen (`{by: "self", …}`) | One switch for everything a box holds, and no stored value changes shape. With (b) two keys of one grid could measure two things |
| F8 | Its sizes | **(a)** The site's own `screen.tablet` and `screen.desktop` | (b) Steps of its own | No new scale, no new word; a third size is additive |
| F9 | A `frame` that merges before 4-2 | **(a)** Merge 4-2 first, or with it | (b) Accept the one named change to stored frames | Nothing stored then changes |
| F10 | Which containers take `fold_by` | **(a)** `box` (and `frame`) | (b) `stack` and `grid` too | A container cannot fold by itself, so the key on a grid would not do what its owner expects |
| F11 | How a form's inputs are laid out | **(a)** Nodes under the form, held by a kernel rule (`Accepts::Parts`) | (b) A third variant `bar` of today's form: no kernel line, about a day, the seven sketches' request forms and no other arrangement | The program's goal is any arrangement as data. (b) is the quick stand-in if the founder wants the seven forms first |
| F12 | What a form may hold | **(a)** A list on its entry, checked at every depth | (b) Any page block | A form inside a form does not post; a booking has forms of its own |
| F13 | Where an input's meaning comes from | **(a)** The closed list the form's entry posts | (b) The target record's schema | (b) lets a page add an input; the kernel knows an intake record by its field names only |
| F14 | A required input with no child | **(a)** The form draws it | (b) Refuse the page | (a) holds at render, whatever is stored and whatever fails to draw; it needs no knowledge of the record in the kernel |
| F15 | The consent tick | **(a)** The form's own, after its children | (b) A node the owner places | Where a form asks for consent the tick is always there, in the platform's wording |
| F16 | Previous and next on a rail | **(a)** The browser's scroll buttons through CSS; no buttons where a browser lacks them | (b) A script of about 0.35 KiB that shows two hidden buttons; the decorative script on a page would go from 739 to about 1,100 of 2,048 bytes; without script the buttons stay hidden | No script, and the rail is usable without buttons. (b) gives buttons in Firefox and Safari now |
| F17 | A rail's cell width | **(a)** The key `columns` that exists | (b) Width steps of its own | No new vocabulary; it folds by screen and by container as a grid does |
| F18 | Where `overlap` draws | **(a)** Two places: on the edge of its box, over a picture | (b) Over any block before it | (b) can put a block over text |
| F19 | The leans | **(a)** Two steps; the angle follows the kind (3 degrees small, 1.5 large) | (b) Four steps | Fewer words, and a large block cannot take the larger angle |
| F20 | Tilt and the writing direction | **(a)** Mirrored | (b) The same turn in both | The page's layout mirrors; a composition should mirror with it |
| F21 | How a tilt is kept on the page | **(a)** The section clips its inline edges | (b) No tilt under the tablet screen | (a) holds at every width; (b) does not hold between the tablet screen and the page's measure |
| F22 | What a shape is | **(a)** Corner sets from the radius scale, on a box | (b) Outlines cut with a clip path | Corners mirror by themselves, cut no text and follow the site's own roundness |
| F23 | Tilt in depth | **(a)** Out | (b) One step | See "Tilt in depth stays out" |
| F24 | The back-out | **(a)** One command for every style key, `karb pages unstyle --key` | (b) One command per pull request, as before | Six keys here and more in package 5; one tool, one test |
| F25 | Packs, pieces, twins, the proof site | **(a)** Unchanged | (b) Adopt the new keys now | A pack change moves `packs.txt`, `proof.txt` and baselines and changes what a new site looks like |

## The founder's decisions

None migrates stored pages; none changes what an existing site shows.

1. The `core-change` label on four pull requests (4-1, 4-2, 4-3, 4-5), or on fewer by F1 (b).
2. A form's inputs become things an owner and the assistant arrange (F11), with the promise that goes with it: the trap field, the consent tick and its wording, the required inputs and what a submit accepts stay the platform's.
3. Whether the `bar` variant of F11 (b) ships first.
4. Previous and next on a rail appear only where the browser draws them (F16), or a script is added.
5. Tilt in depth stays out (F23).
6. The Persian wording of the new labels.
7. Whether any shipped pack, piece or the proof site adopts the new keys (F25); the default is no.

## What could not be determined without a browser

Each line is a contract a rule must keep; if the browser shows a rule above does not keep it, change the rule, keep the contract, and say so in the pull request.

- `span`: that a later screen's rule replaces an earlier one for the same cell as written; `grid-column:1/-1` on a grid with `tracks`.
- Container width: that a measuring box in a row stack and in a grid cell keeps the width of its place; that the two sizes read the same in a container rule as in a screen rule; how a measuring box behaves around a block that stays in view.
- `field`: that the form's present rules (`form.lead` in `themes/default/base.html` and the looks' motifs on it) need no change when its children are layout blocks; that focus lands on a nested input after a refused submit; that a grid's `align: end` lines up inputs whose labels wrap.
- `rail`: where the browser places its scroll buttons with no rule of ours, the name it gives them on a Persian page, their sides in right to left, and what axe says of the region; the exact width rule for `columns` that leaves the start of the next block in view.
- `overlap`: that the overlapping block paints above its box's edge and above a picture under every look.
- `tilt`: that a band's colour still reaches both edges of the screen when its section clips its inline edges; `overflow-clip-margin` in each engine; that the mirrored rule wins in a right-to-left page; a tilt together with an entrance and a hover.
- `shape`: the inner room a shape needs under each look, and for a box placed directly in a full-width section, which sets its own inline room.
- Firefox and Safari altogether: the site suite runs Chromium only.
- Not measured: the kernel line counts; whether any dashboard screenshot moves (the new fold is closed by default, as the motion fold was).

## Checked while writing

- Read on `dev` at `5dc096b5`: every file, type, function and test this note names as existing. The tests and files marked new do not exist yet. `Accepts::Parts`, `Slot::Part`, `PLACE_STYLE` and the new step enums are names this note proposes.
- The two decorative scripts were measured in `themes/default/base.html` with the measure of `public_chrome_icon_switch_and_script_budget`: 140 and 599 bytes.
- Rule sizes are counts of the rules written above, in bytes. The reach of a tilted box is arithmetic (half of: width times the cosine plus height times the sine, less the width).
- The readers of `is_container` were listed (`crates/core/src/site/change.rs`, `translatable.rs`, `crates/server/src/pages_cli.rs`, `public.rs`): that list is why a form with children is `Accepts::Parts` and not `Accepts::PageBlocks`.
- The seven sketches' own rules were read for what each item means in use: column and row spans of 2, one named-area bento, one container size, leans of 1.5 to 5 degrees, corner shapes and three cut outlines.
