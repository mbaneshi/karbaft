# Rule for every horizontal block: a bleeding row is cut at the edge, on purpose

**What exists now** (read in the code at `a76d408cc`, 2026-12-28): the `rail` this rule comes from is built, with `edge: contained` or `bleed`. No other horizontal block follows the rule yet.

Status: local note, to be pushed after "tagged" with the other shape notes. It records what `cell-design` built for the rail (`edge: contained | bleed`, no kernel line, 62 browser tests green in CI's image) so the next horizontal block (a carousel, a tab strip, a gallery row) follows it. No kernel change.

## The rule

1. **A bleeding row sizes its tiles from the width of the screen, not from the width of the container.** The tile width is chosen so that, at every screen width, exactly one tile is cut by the edge. A row whose last tile happens to fit whole looks finished and hides that there is more to scroll to; a cut tile says "this moves", with no label and no script.
2. **The cut is on the end side of the reading direction.** In right-to-left the next tile peeks in from the left edge; in left-to-right from the right edge. Use logical properties (`inline-start`, `inline-end`, `margin-inline`, `padding-inline`, `scroll-padding-inline`); no physical side in the rules.
3. **The arrows change sides in right-to-left.** The "next" arrow is on the end side, and its glyph points toward it; a page in Persian never shows a "next" arrow pointing the English way. Arrows are real buttons with names, reachable by keyboard, and are not the only way to move: the row itself scrolls by touch, wheel and keyboard (scroll snapping on the start edge of a tile).
4. **A contained row** (`edge: contained`) stays inside the content width, tiles sized from the container as before; nothing in this rule applies to it.
5. **Reduced motion and no script:** the row moves by native scrolling only; any smooth scroll from the arrows is gated by the site's motion setting and the visitor's reduced-movement choice.

## What the next block must show a reviewer

- A picture at 360 and at 1280 in right-to-left and in left-to-right with a bleeding row: one cut tile in each.
- A test that the tile width comes from the screen width (change the container width, tile width unchanged).
- The arrow sides asserted in both directions.
