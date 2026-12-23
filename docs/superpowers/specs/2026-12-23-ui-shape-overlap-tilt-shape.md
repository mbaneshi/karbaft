# Overlap, tilt and shape as a piece of their own, and what the front page's scene still needs

Date: 2026-12-23. Part of #670 (the UI primitives program), package 4, item 4-5. Documents only: nothing is built. For whoever builds the piece, and for a reviewer, who holds the pull request against this note. It restates the shape written in `2026-12-22-ui-shape-layout-reach.md` (item 4-5) as a note of its own, adds what that note left open (reduced motion, 360, what a layout may never hide), and measures the shape against the front page's opening scene (the front page's opening scene, written as data by `landing`).

## What it is, in plain words

Three small ways to make a card, a heading or a button stop looking like a rectangle in a column:

- **overlap**: a block sits on the edge of the box that holds it (the number circle on the corner of a step card, the sticker on a panel), or lies over the last strip of a picture (a note laid over a screenshot).
- **tilt**: a block leans a little, one of two ways.
- **shape**: a box gets an outline made of its corners (a leaf, a folded tab, a speech bubble).

All three are style keys with named steps, as every other look key is: no angle written as a number, no offset in pixels, no script. Sixteen of the 61 sections in the seven landing sketches, most of them on the Notebook and Ribbon pages, wait for them (the count of 23 December).

## The keys and their limits

| Key | On which blocks | Values | Limits |
|---|---|---|---|
| `overlap` | any page block | `s`, `m`, `l`: the site's space steps of those names | Two places only: the first block of a `box` (it sits on the box's block-start edge; the box takes the same length as room above itself, so the block lands in empty room), and right after a picture (it lies over the picture's last strip). Anywhere else the key is kept and draws nothing. Block axis only: it cannot widen the page |
| `tilt` | `box`, `heading`, `button`; later `badge`, `icon`, `frame` (one word on each entry) | `start`, `end` | Two leans, mirrored by the writing direction. 3 degrees on a small thing, 1.5 on a box or a frame; the numbers are platform data, not page data |
| `shape` | `box` | `leaf`, `tab`, `bubble` | Logical corner radii from the site's own radius scale. `shape` and `radius` on one box are refused (`style.value`). The inner room of the box never drops under a third of its largest corner on the sides that corner touches |

No raw value is ever a value. The keys reach people and the assistant through the one `style` operation of `page.change`; `karb pages unstyle` clears each. A page that sets none of them renders the bytes it renders today.

## Reduced motion

These keys add no motion of their own: a lean and an overlap are static positions. They compose with the entrance and hover that already exist (`enter` uses `translate` and `scale`, hover uses `transform`; the lean uses the separate property `rotate`, so none overwrites another). A site with motion off, or a visitor who asked for less movement, gets the same picture at rest, with the lean in place. Nothing here is gated, because nothing here moves.

## At 360 pixels

- **Nothing scrolls sideways.** A leaning block reaches past its own width by about its height times the sine of the angle (5 px each side for a 400 px box at 1.5 degrees; 20 px for a 1,500 px box); no rule can bound that, so the section that holds a leaning block lets nothing pass its inline edge (`overflow-x: clip` with a small clip margin). The cut falls in the page's gutter; the block's text is inside its own inner room and is never cut at these angles.
- **Overlap is vertical only**, so it cannot make the page wider than the screen.
- **A shape keeps its text on its own ground** (the inner-room rule above).
- Every key can be hidden under a screen size by `hide_below` as any block can; the front page's scene uses that.

## What a layout may never hide

These are the rules a reviewer checks, whatever the pack writes:

1. **Text is never covered.** An overlap never lies over a block that holds text or a control; it lies over empty reserved room or over a picture. A pack that asks for more draws nothing for that block, and the check says so.
2. **Nothing focusable is ever under something else**, and a focus ring is never cut by the clip: the clip margin is at least the ring's width and offset.
3. **Reading order is the document's order.** Overlap and depth change what is painted above what; they never reorder the blocks for a screen reader or for Tab.
4. **A tap target stays at its own size** under a lean (a lean does not shrink its box) and is never covered at all.
5. **No text leaves its box.** At 200% text size and with long Persian words, the lines of a leaning or shaped box stay inside its own ground.
6. **Both directions of writing.** Every lean and corner uses logical sides; `start` leans toward the inline start. The emitted CSS holds no physical word, as the existing logical-properties tests assert, with their lists grown.
7. **Contrast where a ground changes.** No item paints a ground, so no new contrast pair exists; axe stays clean on three brands, light and dark, with a box of every shape holding text.
8. **Print.** The key's rule is kept, the entrance is not; a printed page shows the resting picture.

## What stays out

Overlap sideways, or over a block that holds text. A free collage of layers placed by offsets. An angle as a number, more than two leans, a lean on a section, a form, a rail or a module block. An outline that is a drawing (torn paper, a starburst, a wave): those are drawings and belong to the `drawing` block. Tilt in depth: it makes the far edge of the text smaller, so the size a reader gets is no longer the step the page named, and it has no meaning to mirror.

## Size and tests

About 60 kernel lines (three step enums, three keys with labels, `overlap` joining the place keys, one rule in `check_layout`, one sentence for the assistant), so it needs the founder's `core-change` label. It is cut from `dev` after the keys of Part A (the leaf's look keys) and after the badge, which is its first consumer. Tests: `crates/core/tests/page_change.rs` (no raw value; shape and radius refused; overlap kept and drawing nothing outside its two places); `crates/server/tests/node_style.rs` (logical properties only; every tilt has its mirror); `layout_render.rs` (the rule text for each place); the browser suite at 360 and 1280, both directions, three brands, light and dark: no sideways scroll, no covered text, no cut focus ring.

## The acceptance example: the front page's scene

The scene is five phone frames standing on five slanted stripes, the middle one in front, the others leaning outward and dropped a little, overlapping their neighbours sideways, fanning out once from behind the middle one at first paint, and, at 360, reduced to one phone. Against this piece:

| What the scene needs | Covered by the three keys? |
|---|---|
| A lean of 5 and 10 degrees outward, mirrored | **Not as written.** `tilt` has two gentle steps (1.5 and 3 degrees); `start` and `end` do give the direction (outward is `start` on the start side and `end` on the end side), but not the strength |
| Frames overlapping each other sideways | **No.** Overlap is vertical, over empty room or a picture only. A phone frame counts as a picture, but sideways cover is a different move |
| A drop below the middle one, a depth order | **No.** Neither exists |
| One phone, large, at 360 | **Yes**: `hide_below` on the four side phones |
| A fan-out entrance from one shared point | **No.** `enter` and the sequence bring blocks in; they do not start them from a common point |
| The scene as one picture for a screen reader | The `frame`'s own rule (one image, its label, the content inert) |

So this piece does not draw the scene, and **it should not be stretched to**: widening `overlap` sideways, adding strengths to `tilt` and a depth to every block would break the guarantees above (text is never covered, nothing is ever under something else) for every page, to serve one. What the scene needs is **one primitive of its own, a stage** (built; see the next section): a container for three or five frames that arranges them by position, and takes the lean, the drop, the depth and the fan-out from each child's distance to the middle, as platform data, with the children carrying no keys at all:

- one key on the container, `arrange: fan` (the only value in the first version); the middle child is the one in the middle of the list, so the list has an odd length of 3 or 5;
- each child takes its lean (outward, 5 degrees for the next to the middle and 10 for the outer), its drop (5% and 10% of the stage's height) and its depth (the further from the middle, the further back) from its distance, as numbers in the platform's data beside the other steps;
- the children may overlap sideways, because they are frames holding pictures (never text or controls: the stage accepts only `frame` children whose content is an image, and the check says so);
- the fan-out is one entrance for the stage: the side frames start behind the middle one and settle once, in 700 ms by the site's motion steps, then rest; with motion off or reduced movement, the resting picture from the first frame;
- at 360: the stage shows the middle frame only (`hide_below` on the others), full width, until page-local state (package 6) lets five buttons choose which.

That is a separate shape, to be written once this piece and the badge are built and `engine-spec` has measured the scene against a real build; it is named here so nobody stretches `overlap` and `tilt` in the meantime. The hero's other needs (a frame size as a share of the stage; a striped ground, which can stay a picture behind the frames) belong to the stage, not to this note. To confirm with `frame` (#905): that a picture inside a phone frame keeps its 1:2 shape.

## The stage (built first, as a block of its own; no kernel line)

`stage` is a container block in the blocks module that holds `frame` blocks and stands them as a fan on one picture. It depends on `frame` only; the three keys above wait for the badge, the stage does not.

- **What a page writes:** `{"type": "stage", "props": {"label": "…", "arrange": "fan"}, "children": [frame, frame, frame, …]}`. `label` is its one accessible name; `arrange` has one value, `fan`.
- **Which children, how many:** only `frame` children are drawn, at most five, in reading order (start side first: right in Persian). The middle one is the child at position count ÷ 2 (three or five are the intended counts); it stands in front, upright. The others are placed by their distance to the middle: 17.5% of the stage's width apart, leaning outward by 5 degrees a step (so 5 and 10 on a fan of five), dropped 5% of the stage's height a step, one layer further back a step. All of these are the platform's numbers, written once in the platform's rules; the page carries none of them, and every position is logical (`inset-inline-start`, a `:dir(rtl)` sign for the lean), so it mirrors by itself.
- **When someone puts two or four in it:** it still stands: with an even count the middle is the later of the two central frames, so the fan is lopsided by one frame but whole; a heading or any other non-frame child is not drawn, and a sixth frame is not drawn. The assistant's entry says "use three or five"; the panel shows the same sentence under the block's description. Refusing the count at save needs one rule in the kernel's layout check (stage holds only frames, three or five); that is the one kernel line this piece could take, and it is not taken: it is a choice for the founder's label, not a need.
- **One picture:** the stage is `role="img"` with its label; the floor that holds the frames is `aria-hidden`, and each frame's own content is already inert, so nothing in it takes focus or is read twice.
- **At 360 and in print:** below the tablet screen only the middle frame is shown, upright and whole (the others are `display:none`); the five buttons that change which one is shown wait for page-local state (package 6).
- **Motion:** one entrance, only where movement is allowed (the site's motion setting on and no reduced-movement request): the side frames start behind the middle one, upright and level, and settle once in 700 ms; the resting picture is the base state, so reduced motion, motion off and print show it from the first frame. No loop, nothing tied to scrolling.
- **Page weight:** no script at all; the rules are written once per page that holds a stage, measured on the front page's scene: about 1.5 KB of stage rules, the whole page's own style 3.3 KB (about 1 KB compressed); the page's 2 KiB of decorative script is untouched.
- **A screenshot keeps its own shape** on a stage, not the site's 4:3 crop; that is one rule scoped to the stage.

## Decisions (defaults)

| # | Question | Default | Alternative |
|---|---|---|---|
| O1 | Does the front page's scene go through the three keys? | No: a `stage` of its own, shaped later | Stretch the three keys (breaks the guarantees above) |
| O2 | Which blocks take `tilt` first? | `box`, `heading`, `button`; the others one word each when they exist | All at once |
| O3 | `shape` outlines in the first version | `leaf`, `tab`, `bubble` | Add a fourth after a real page asks |
| O4 | Does a picture take `tilt` or `shape`? | No (a picture lies in a `frame`) | Later, one word on its entry |
