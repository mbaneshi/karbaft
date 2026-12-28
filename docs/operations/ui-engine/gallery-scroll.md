# The storefront theme's scrolling gallery is one row of full tiles

**Status (2026-12-28):** repaired on branch `claude/gallery-scroll`, base
`origin/train/v0.18.44` (8a78d4726). Not merged, no pull request. **Waits for the
founder:** it changes what a page shows at rest.

## What was wrong

The storefront theme gives every gallery a grid of columns (four, two on a phone).
The scrolling strip is a gallery too, so its first tiles were squeezed into those
columns. Six square pictures, tile widths in px:

| screen | before | after |
|---|---|---|
| 360 | 0, 0, 256, 256, 256, 256 | 256 each |
| 1280 | 87, 87, 87, 87, 288, 288 | 288 each |

At 360 the first two pictures were not to be seen at all.

| | before | after |
|---|---|---|
| 360 | ![before, 360](gallery-scroll/scroll-gallery-360-before.jpg) | ![after, 360](gallery-scroll/scroll-gallery-360-after.jpg) |
| 1280 | ![before, 1280](gallery-scroll/scroll-gallery-1280-before.jpg) | ![after, 1280](gallery-scroll/scroll-gallery-1280-after.jpg) |

## Captions

A short and a long caption under the tiles, invented content: neither is cut at 360
or 1280. The long one wraps (4 lines at 360, 3 at 1280) and the strip grows with it.
Drawn from the test page with every block (`golden/every_block.html`) and the
theme's `look.css` after it, in Chromium; not from an installed theme.

| 360 | 1280 |
|---|---|
| ![captions, 360](gallery-scroll/scroll-gallery-360-captions.jpg) | ![captions, 1280](gallery-scroll/scroll-gallery-1280-captions.jpg) |

Later step, not done here: let the strip run to the screen's edge. No pack uses the
strip today.

## Repair

One rule in `themes/storefront/css/look.css`: the strip has no columns, as in the
default theme. A site gets it when its theme is composed and installed again.

## Who uses it

No industry pack, proof site or test page under `packs/` or
`crates/server/tests/fixtures/` sets a gallery to scroll (the salon pack's two
galleries are grids). An owner can choose it in the editor. Sites on customer
machines were not looked at.

## Reference files

None changed. The public-site reference pictures come from sites without the
storefront theme's stylesheet.

## Test

`crates/server/tests/storefront_strip.rs` reads the stylesheet: the last rule on the
strip's columns is the one that gives it none. Red without the rule. The widths
above were read in Chromium from a composed theme; no automated browser test draws
this theme.

```
cargo test -p karb-server --test storefront_strip
```

The whole workspace passes on this branch with
`--features mcp,karb-server/charges,karb-server/content,karb-server/channels`
(`scripts/ci-test`): 4853 passed, 0 failed, 12 ignored. `boundary-check` passes.
