# The engine's next words: first answer

No code. Counted on `dev` at `9755563d6`.

## The count, checked

Recounted by script from the five tables of `docs/research/2026-12-22-five-sketches-as-data.md` (45 sections).
Every number holds: 11 whole with what exists now; then badge 15, form fields 19, motion 22, connector 25, span 28,
border and divider 29, overlap/tilt/shape 30, gradient 33.

Two limits. The verdicts are those of 22 December and were not looked at again: the count says what the tables say,
not what a page looks like today. And in this order `span` adds 3, `badge` 4, form fields 4, motion 3.

## (1) Opening `span`, `span_rows`, `stay`

Reading, drawing, the editor's fold, the refusal and the words in fa, en, pt are on `dev`. The first release that
reads them is **v0.18.36** (checked against the tags).

**The one condition** (`STORED_SHAPES.md`, rules 3 and 8): every switched-on site runs v0.18.36 or later, *and* so
does the version it would go back to after the opening release. **I cannot check this:** I found no record of what
each site runs now, and I cannot reach karbaft.ir from here. Needed from whoever upgrades: for karbaft.ir and each
demo site still switched on, the version it runs.

Then, as that document lists: the switch (one line in the kernel), the shapes list made at the reading release, the
refusal tests retired with the refusal (`only_read.rs`), two fixtures remade, the oldest-version rule moved. Added: a
test that a new page style key is red until it is first read and not written. Measure: at 360 pixels a cell takes at
most the columns the grid has, reading order stays the written order, `stay` moves nothing by itself.

## (2) Badge: the shape, for F

A block in the **blocks module**, a leaf like `icon`. No kernel style key.

    {"type": "badge", "props": {
       "text":  "۱",                                  // 1..24, translatable; digits are typed, not counted
       "shape": "circle" | "pill" | "sticker",
       "fill":  "solid" | "half" | "outline",         // absent = solid
       "tone":  "tone-1" .. "tone-6"                  // absent = the look's accent
    }}

It takes the leaf's `size` and the block keys (space, hide, enter, hover). Nothing is positioned: a badge sitting on
a card's edge is `shift` or `layer` (UI_ENGINE point 6), later, not a badge option. More shapes and fills are new
words in the same lists; a free colour later comes through the style keys of point 5, not through `tone`.

**Measures:** text on each tone and fill readable in light and dark; a `circle` holds up to three characters and
grows into a pill beyond, never clips; at 360 it wraps inside its column; plain text to a screen reader; no motion
of its own.

**Stored shape:** a new block type is one. It needs "read in one release, written in the next", and today only the
three place keys have that switch. So badge needs a second switch, in the same kernel area: lines reported when built.
**For F:** (a) `tone` and `fill` as props, as above, or as style keys from the start; (b) is `half` a fill word.
