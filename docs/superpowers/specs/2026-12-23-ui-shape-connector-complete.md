# Shape: the connector, a line that joins a group of blocks, and the same line drawn as the group arrives

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): the connector is not built; its pull request #950 (a connector joins a group's blocks) is open. The type step `3xl` is built.

Date: 2026-12-23. Part of #670 (the UI primitives program). One note for Part B's `connector` and the drawn form that the motion note's item 5-1 left waiting for it; they are built together. A builder holds the pull request against this note; a reviewer checks it against the same note. Every path is relative to the repository root. "Rules for whoever builds this" in `docs/superpowers/plans/2026-12-22-ui-expressiveness-steps-badge-connector.md` apply, all twelve, unchanged. This note replaces the connector paragraphs of that plan (Part B, "The connector") and of `docs/superpowers/specs/2026-12-22-ui-shape-motion.md` (5-1, "The connector, drawn"); where they differ, this note wins.

## What it is

A line that runs along a group of blocks and joins them: the rule down the rows of a numbered list, the thread through three answers, the path through the steps of a visit. It is one Style key on a `stack` or a `grid`. It has two forms:

1. **Still**: the line is simply there, whole.
2. **Drawn**: the same line is drawn from its start to its end as the group scrolls into view, and is whole when the group is fully in view. It is the one movement that three of the five trade first screens need (a thread joining the three answers; a rule down a numbered case file; a route joining the corner pins of a plot).

## Where it lives

- Kernel, about +25 lines (plus about +6 for the `3xl` step below): one step enum `Connector` (`line`, `dashed`) in `crates/core/src/theme/scale.rs`; one key `connector` and its label in `crates/core/src/site/node.rs` (`STYLE_KEYS`, `STYLE_LABELS`, and the count tests that pin them); one sentence for the assistant in `crates/core/src/agent/turn.rs`. Needs the founder's `core-change` label.
- Blocks module: `stack` and `grid` declare `connector` in the keys their entries list (`crates/modules/blocks/src/layout.rs`).
- Server: the rules in `crates/server/src/style.rs`, emitted once per page that holds a connected container; the attribute written by the layout step in `crates/server/src/public.rs`.
- No template change, no script, no new block, no node between the blocks.
- The drawn form uses the key `sequence` of the motion note (item 5-1) that is already on `dev` once #897 (the opening sequence) has merged; if it has not, the drawn form is the second commit of the pull request and the still form ships alone.

## Keys and values

| Key | Written where | Allowed values |
|---|---|---|
| `connector` | the `style` of a `stack` or a `grid` | `line` (solid), `dashed` |
| `sequence` (existing) | the same container | `quick`, `calm`; with `connector: line` it also draws the line (below) |

Nothing else: no colour, weight, arrow, end mark or direction as a site value. The colour is the theme's strong border colour (`--color-border-strong`, which every scheme already derives at 3 to 1 on the page and card surfaces) and the weight is 2 px.

## What the still line is

A rail the children hang from, drawn on the container with logical properties only:

- While the children stand under each other (a `stack`, or a `grid` of one column): the rail runs along the **inline start** side, with the container's own padding on that side so the children clear it.
- From the screen where the children stand side by side (a `stack` with direction row, a `grid` of two or more columns): the rail runs along the **block start** edge, above the children.
- Right to left and left to right mirror by themselves; no rule names a physical side.
- The rail is a border on the container (and so is whole in every browser and in print), plus padding on the same side.
- Limit, said plainly: the rail joins what hangs from it. A grid whose children wrap into several rows has its rail above the first row only.

## What the drawn line is

When the container carries both `connector: line` and `sequence`, and the browser supports scroll-driven animation (`@supports (animation-timeline: view())`) and the visitor has not asked for reduced movement and the site's motion is on:

- The border rail is replaced by a line of the same colour and weight, drawn on a pseudo-element of the container that grows from the rail's start to its end as the container crosses the screen: its scale on the line's own axis goes from nothing to whole with the container's `view()` timeline, over `entry 0%` to `entry 100%`, so the line is whole at the moment the container is fully in view (a short container, or the last one on a page, never stands in full view with its line unfinished). Only the transform is animated.
- Everywhere else (no support, reduced movement, motion off, print) the border rail stays and is whole. The drawn line is an improvement over a complete line, never a requirement for it.
- In the page's first section, which is already on screen when the page opens, the line draws once on the clock together with the opening sequence (the `data-sequence-open` form of the motion note), over the same stretch as the opening, and is then at rest. Total time follows the cap of the opening sequence (at most three seconds at the largest motion values a site may set).
- `dashed` is not drawn: it shows whole, because a dashed line cannot be grown without distorting its dashes. This is said in the pull request, not hidden.
- One rule of about 0.5 KiB, once per page; the pseudo-element carries no content and no text, and is hidden from assistive technology by construction.

## What a pack writes

The numbered case file of a law office, a rule down five rows that draws as they arrive:

```json
{ "id": "case-file", "type": "stack", "props": {},
  "style": { "direction": "column", "gap": "m", "connector": "line", "sequence": "calm" },
  "children": [
    { "id": "row-1", "type": "box", "props": {}, "style": { "enter": "rise" }, "children": [
        { "id": "row-1-n", "type": "paragraph", "props": { "text": "۱" } },
        { "id": "row-1-t", "type": "paragraph", "props": { "text": "شنیدن و ثبت ماجرا" } } ] },
    { "id": "row-2", "type": "box", "props": {}, "style": { "enter": "rise" }, "children": [] } ] }
```

The three answers of a dental page (where, when, how), joined by a thread:

```json
{ "id": "answers", "type": "grid", "props": {},
  "style": { "columns": { "base": "1", "tablet": "3" }, "gap": "l", "connector": "line", "sequence": "quick" },
  "children": [
    { "id": "where", "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] },
    { "id": "when",  "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] },
    { "id": "how",   "type": "box", "variant": "card", "props": {}, "style": { "enter": "rise" }, "children": [] } ] }
```

The assistant writes the same through `page.change`: `{"op": "style", "id": "answers", "style": {"connector": "line"}}`.

## Guarantees, each with the test that holds it

1. **Closed.** `connector` takes only `line` or `dashed`, only on a `stack` or a `grid`; any other value, or the key on another kind, is refused with the same field errors as every style key (from every write path: `page.change`, `page.add_block`, a pack, the generic save). Tests: `crates/server/tests/node_style.rs` (a new batch), `crates/core/tests/page_change.rs`.
2. **Logical, no physical side.** Every emitted rule uses logical properties only; the existing batch test that refuses the physical substrings runs over the new rules. Test: `node_style.rs: node_css_uses_logical_properties_only`, one new batch.
3. **Whole wherever it does not move.** With no scroll-driven support, with reduced movement, with the site's motion off, and in print the page shows the complete border rail; a test renders the page with each of those and finds the border rule and no drawing rule. Test: `node_style.rs` plus the motion checker in `crates/server/tests/common/motion.rs` over a fixture page with a connected container.
4. **Whole when fully in view, and within the cap.** The drawing rule's range ends at `entry 100%`, the moment the container is fully in view, so a container fully in view is whole; in the first section the opening is bounded as the opening sequence is (computed at the smallest and largest `motion.base` a site may set, at most three seconds). Tests: the same checker; a rule-text test of the range, and a browser check with a short container and with the last container of a page.
5. **Phone and right to left.** At 360 px the rail adds no horizontal scroll; the children keep at least 250 px of width beside a start-side rail; in right to left the rail is on the right. Test: `web/dashboard/e2e-site/layout.spec.ts` gains a connected stack and a connected grid at 360 and 1280, three brands, light and dark: no sideways scroll, axe clean, the rail's rectangle on the inline start (or block start) edge.
6. **No new bytes on a page without it.** A site that sets nothing renders its exact bytes; the goldens pass unrefreshed except `schemas.json`, `page_ops.json` and `layout_catalogue.json`, which gain one key each (named in the pull request); the 648 frozen theme results do not move (no theme value is added).
7. **Same powers for a person and the assistant.** The editor's style form and the assistant's page operations offer `connector` on a `stack` and a `grid` only, with its label and hint, with no special case; the assistant's sentence says what it draws and that `dashed` is not drawn.
8. **Light.** About 0.4 KiB of rules once per page that holds a connected container; none on any other page.

## What stays out

A colour, weight, arrow, end mark, label or branch of the line as a site value; a connector as a node between chosen children; a line between two containers or between sections (a thread that joins sections is the `drawing` block of the drawing note, not this key); a drawn `dashed`; a line that draws backwards on the way out; a line that is the only way to see an order (a numbered list stays numbered in words); anything that needs script.

## Back-out

The key is stored only on containers that name it. `karb pages unmotion` already clears `sequence`; widen it with `connector`, or add `karb pages unconnect [--dry-run]` that clears the key from every container. A program without this key reads the container's whole style as none (it loses the container's other style keys until updated; the note on key-by-key reading covers the later versions). The still rail alone can be kept by clearing only `sequence`.

## Size and cut

One pull request, two commits: the still connector (the key, the rail rules, the tests; about +10 kernel lines and 350 changed lines), then the drawn form (about +15 kernel lines and 400 changed lines, reusing the opening sequence's attribute). About 800 lines in all with baselines, one to two days. It can be cut from `dev` after #897 has merged; the drawing and the uneven grid do not depend on it.

## Also in this pull request: the `3xl` type step

A phone gets a 32 px headline whatever the site sets, because the `display` step is `clamp(2rem, 6vw, 3.5rem)`: at 360 px the middle term is below the floor, and a site can set only the top. One more step, `3xl`, as data in `design/tokens/site-scales.json`: `clamp(2.5rem, 11vw, 5rem)` (40 px at 360, 44 px at 400, 5 rem on a desktop), taken by the same blocks as `size` (heading, paragraph, button), with a range for the site to set its top (3 to 6 rem, like `display`). Nothing reads it until a block names it, so the 648 frozen theme results do not move (the same argument as the `2xl` step, decision E3 of the plan). About +6 kernel lines (the enum value, its label, the data); a pack writes `"style": {"size": "3xl"}`.

The rule that comes with it: a block that carries a `size` also carries `overflow-wrap: anywhere` and `min-inline-size: 0`, so a word longer than the line (about sixteen Persian characters at 40 px in a 328 px line) breaks instead of pushing the page sideways at 320 px. Breaking inside a Persian word is not pretty but it is safe, and the rule protects every size.

Tests: a heading at `size: 3xl` holding the longest word of the fixtures at 320 px and at 360 px: no horizontal scroll, the heading's own rectangle inside the page, in both writing directions (`web/dashboard/e2e-site/layout.spec.ts`); the 648 theme hashes unchanged; the step is refused where `size` is not taken. The decision for the founder stays the label (about +31 kernel lines in all).

## Decisions (defaults)

| # | Question | Default | Other option |
|---|---|---|---|
| C1 | A key of its own, or a step of `sequence` | A key of its own: a line that is still is useful without a sequence | One key, drawn only |
| C2 | The line's colour and weight | The strong border colour, 2 px | A site value (no second consumer yet) |
| C3 | The drawn line | A transform of a pseudo-element on the container's own view timeline | A background gradient size (cannot mirror cleanly) |
| C4 | `dashed` drawn | No: shown whole | A mask reveal (distorts the dashes) |
| C5 | Where the rail sits when children wrap | Above the first row only | A rail per row (collides with card pseudo-elements) |
| C6 | Name of the back-out | Widen `unmotion` to clear `connector`, plus `unconnect` | None |

The founder's decision: the `core-change` label on the pull request (about +25 kernel lines).
