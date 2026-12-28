# `scroll: drift` and `hold`: what is written, what was run, what was never proven

For cell-design, who takes these two over (28 December 2026, session 2). Code: this branch, `local/any-motion` f3e071639 (on lane A `1228b0a8a`). Both are
**written and unit-tested, and have been looked at only in Chrome, on one page of mine.** Treat everything in the second list as unproven.

## What they are (in the code, `crates/server/src/style.rs`)

- **`scroll: drift`** (a page block): a block moves a little slower than the page. One animation, `animation-timeline: view()` over the block's whole crossing
  (`cover 0%` to `cover 100%`), moving the individual `translate` property from `-4 x --motion-distance` to `+4 x --motion-distance`, **never further than the
  site's `--space-gap-section`** (a `max()` and a `min()` clamp, so it cannot run into the next section). Inside `prefers-reduced-motion:no-preference` and
  `@supports (animation-timeline:view())`. It may not sit on a block that has `enter` (`check_layout` refuses both).
- **`hold`** (`short`, `long`; a section): the section is `200svh` or `300svh` tall and its block stays in view while the visitor scrolls on:
  `position:sticky` by the block's **bottom** edge, `min-block-size: calc(100svh - var(--stay-offset,0px))` (so a stay-in-view header is respected).
  The scene is a `view-timeline` on the section; the first entering block plays over `entry 50% entry 100%`, the rest share `contain a% contain b%`.
  **Only on a screen at least tablet wide *and* tall** (`min-width` and `min-height` of the tablet step), and only with scroll timelines and no reduced motion.
  **Released by the keyboard only:** `:has(:focus-visible:not(input,textarea,select))` sets the section's `min-block-size` to 0 and the animations to none, so a
  tab key never leaves the focused control off-screen. `check_layout` refuses a held section unless it has exactly one block with at least two entering blocks.
- Both are cleared by `karb pages unmotion`. Kernel claims: `crates/core/line-budget/670-scroll-drift.txt` (16) and `670-hold.txt` (36).

## What was run

`cargo test -p karb-core --no-fail-fast` green; in `karb-server`: `cli` 43, `node_style` 38, `motion` 4, `page_snapshots` 7, `compositions` 19; the assistant's `engine` 100;
clippy and fmt clean. Browser: **Chrome only, one page of mine, by eye** (a held section with three entering blocks; a drifting block; 1280 px and 360 px).
The direction of drift was corrected once, after reading it against the seven sketches (it lags the page; it does not outrun it).

## What was never proven

1. **Firefox and Safari were never looked at.** Without scroll timelines both show the block still and whole *by design* (the `@supports` gate); that was reasoned, never seen. For `hold`, the page is then simply a normal page; not confirmed.
2. **No browser picture test and no `axe` run** was written for either. The Docker browser suite does not exercise a page with `hold` or `drift`. The only checker that covers them is `motion_breaches` (reduced motion), and it was run on the Rust side.
3. **`hold` on a real phone, or a landscape phone.** The gate (tablet width *and* height) was chosen because the sketches' held scenes both gate on a tall screen; it was never tried on a device. Mobile browsers' moving address bar changes `svh`: whether the held block jumps is unknown.
4. **A held block taller than the screen:** `min-block-size` is one screen; a taller block sticks by its bottom edge, so its top could be unreachable. Not tried.
5. **The keyboard release** (`:focus-visible`) works in Chrome by hand. With a screen reader, with a pointer (a mouse click does not match `:focus-visible` on most controls), and in a form field it was never tried: the `input, textarea, select` exception was reasoned, not tested.
6. **Composition.** Drift uses `translate`, hover `lift` uses `transform`, the lean (tilt) is meant to use `rotate`: three properties that compose by design. Never looked at together in a browser, nor drift under a sticky header (`--stay-offset`) or a block inside a held section.
7. **RTL.** Both are vertical, so they should not care; never looked at on a Persian page with the stay-in-view header.
8. **The clamp** ("never further than the gap under the block") is arithmetic on `--space-gap-section`; a block with a larger gap or none (`space_after`), and a very tall block (`cover` is then long and the ramp slow), were not tried.
9. **Cost on a cheap phone was never measured** (many scroll-driven animations at once; `hold` adds one per entering block).
10. **`hold` alone makes no sketched section whole:** each of the four sections that want it also waits for overlap, page-local state or a width that follows the container (`docs/research/2026-12-27-any-look-count.md`); so no real page has exercised it.

## What to look at first

A page with one held section (three entering blocks) and one drifting block; Chrome, Firefox and Safari; 1280, 768 landscape and 360 px; Tab through the held section; reduced motion on and off; a Persian page with `header.stay` on.

Handover: docs/design/2026-12-28-drift-and-hold-unproven.md | for: cell-design | run: cargo test -p karb-server --test motion --test node_style --test page_snapshots
