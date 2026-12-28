# Endless motion, first slice: `floating` and the page's one stop button

Branch `claude/endless-motion`, on `claude/scroll-drift` 693166976. **Read and drawn, not written:** no screen, command or assistant adds it.

## What it does

- `motion: floating` on a badge, icon, image, button or drawing (never words or a form; not with `enter` or `scroll`): it rises and falls, by the site's motion distance, never out of the free space around it.
- A page that holds it shows one button, «توقف حرکت», in the frame under the header. It stops by taking the animation away, so the block rests in its own place and no entrance is frozen half way. The choice is kept for the next page (`localStorage`, `site.motion`).
- Reduced motion, or a site with motion off: nothing moves and there is no button.

## Measured

- Script, on a page with endless motion only: 115 bytes before first paint and 378 for the button, 493 together (raw); the page's decorative scripts stay under 2,048. A page without it gets none.
- At rest (`docs/design/2026-12-28-floating/`, invented data, 360 and 1280): under reduced motion the page is the same as one without motion except the theme's own 3 px header line, which runs once and is held still. **Stopped by the button it is not the same: the button has its own line, so what follows stands 52 px lower.** Whether the button takes a line or lies over a corner is open.
- `e2e-site/floating.spec.ts`: moves, stops from the keyboard, stays stopped after a reload, starts again, no sideways scroll; reduced motion: no movement, no button. 3 of 3, Chromium only.
- Not measured: a real phone, Firefox, Safari, a screen reader.

## The kernel's numbers

Line claim +60. `LINES_IN_A_CIRCLE` **rises** 17,936 to 17,954, 12 over `dev`'s 17,942: the word, its field and its layout refusal stand in areas that are already in the circle, and no self-contained helper was found to move out. It belongs to the one question to the founder about the map and the interface engine; the raise is its own commit.

## Waits for the founder's yes: changed expectations of existing tests (over `drift`)

- Expects less: none.
- Lists grow: `core/tests/layout.rs` and `node.rs` (motion keys 4, style keys 29, `size` at 24), `schemas.json`, `names.txt` and `shapes_allowed.txt` (`motion`).
- `architecture.rs`: the circle's number, as above (looser).
