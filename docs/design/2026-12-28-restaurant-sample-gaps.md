# The restaurant sample, built with today's pieces: what did not work

28 December 2026. Sample: «سایت رستوران، با حرکت» (https://claude.ai/artifact/FQwiw2tYzjR3mztQmiFmNG#play-Site).
Result: `packs/restaurant` on branch `claude/public-restaurant`, from dev 302c6c80. Only the pack changed: no engine code, no new piece, style key or name. All data is invented.

## Pictures

In `2026-12-28-restaurant-sample-gaps/`, sample on the right, result on the left:
`light-360.jpg`, `light-1280.jpg`, `dark-360.jpg`, `dark-1280.jpg`, `reduced-motion.jpg`.
The sample has one look only (dark), so the light pictures set it beside the light result.
The four light and dark pictures were taken with reduced motion on, so every block is whole. `reduced-motion.jpg` shows the same spot with motion (a block still coming in) and without.

## What today's tools did

The display font (Lalezar), the `bento` look, an uneven two-column block (2:1), a picture drawn in code, `enter` (rise, zoom) and `hover` (lift, glow).

**Appearing while scrolling exists.** Seen in Chromium: a card's opacity goes 0, 0.31, 1 as it comes into view; with reduced motion the page has no animation at all and the card is whole. Firefox and Safari were not looked at here (ADR 0046 says Firefox shows the block still).

## What is missing

Kinds: **piece** (a piece was missing), **tool** (a layout or motion tool was missing), **behaviour**. The last column is my estimate, out of the 7 other industry packs; it was not measured.

| In the sample | Kind | Nearest thing today | What a visitor misses without it | Other packs that would use it |
|---|---|---|---|---|
| Rings of the plate turning, steam rising, two labels bobbing | tool: Continuous movement (old rule: endless movement) | a still picture | the page looks alive on first sight | 5 |
| The pulsing dot beside "tonight" | tool: Continuous movement, `pulse` (old rule: endless movement) | bold small text | the sense that the number is current | 4 |
| The band of dish names sliding by | tool: moving band (old rule: endless movement) | a still row of cards | the breadth of the menu in one line, and the movement | 4 |
| The soft light drifting behind the headline | tool: glowing background (old rule: endless movement, for the drifting) | a flat ground | depth; the hero looks plain | 5 |
| Translucent, blurred header that stays | tool: glass header | a solid header; `header stay` exists but a pack cannot switch it on | the booking button stays within reach while reading | 7 |
| The page is dark whatever the visitor's setting | tool | the site follows the visitor's light or dark setting | the restaurant's evening mood for most visitors | 2 |
| Second half of the headline in saffron | tool: colour on part of a text (old rule: free colour) | one colour for a whole heading | the phrase that sells does not stand out | 7 |
| Labels and a huge faint numeral laid over or behind other content | tool: layering (old rule: free canvas) | blocks only follow one another | the composed, designed feel; cards read as plain boxes | 4 |
| Soft light that appears inside a card under the pointer | tool: richer `hover` | `lift`, `glow` (a thin ring) | a flatter answer to the pointer | 5 |
| Picture standing free on the page | tool: a picture without a frame or a 4:3 crop | the image block: 4:3, tinted box | the plate sits in a rectangle | 6 |
| A plate drawn in code with moving parts | piece | `drawing` has three drawings (route, thread, tooth), none for food; I drew a still picture into the pack | a picture that belongs to the business and moves | 6 |
| A rounded status chip with a dot | piece | a line of bold text | it reads as text, not as a status | 5 |
| "Four tables free tonight" in the hero | behaviour: live numbers | a fixed sentence that claims no number | a reason to book now | 4 |
| Choosing a day | behaviour | a button that opens `/rezerv` | picking without leaving the page | 4 |
| Choosing a time | behaviour | the same | the same | 4 |
| The line "a table for tonight at 19:30" following the choices | behaviour | none | seeing the choice before committing | 4 |
| "Continue and book" from inside the page | behaviour: booking inside the page | the `booking` block could be placed on the home page; not done here, as asked | one page instead of two | 4 |
| A whole card being one link to its place on the page | behaviour | only a heading or a button links | a large target, above all on a phone | 6 |

The sample has no tabs and no menu filter, so none is listed. Its header links jump within the page; section anchors exist for that and are not a gap.

## Also seen

- `span` and `span_rows` (a tile wider or taller than its neighbours) are read but cannot be written in this release, so a pack cannot use them.
- The contact and hours blocks were kept as they are so the owner's own data stays in one place; the sample's footer sets the hours much larger.
- The content the pack already had (menu, takeaway, questions, message form, address) stays below the sample's parts, so the result is longer than the sample.

## Start it locally

From the repository, on this branch, with the dashboard built (`pnpm -C web/dashboard install && pnpm -C web/dashboard build`):

```bash
cargo build -p karb-server --bin karb
printf 'data_dir = "/tmp/narenj/data"\nbind = "127.0.0.1:4710"\nbase_url = "http://127.0.0.1:4710/"\n' > /tmp/narenj.toml
printf 'business_name=نارنج\ncity=شیراز\n' > /tmp/narenj.vars
mkdir -p /tmp/narenj/data
target/debug/karb pack apply --config /tmp/narenj.toml --pack packs/restaurant --vars /tmp/narenj.vars --demo
target/debug/karb serve --config /tmp/narenj.toml
```

Then open http://127.0.0.1:4710/.

## Checks

- Golden file changed: `crates/server/tests/fixtures/golden/packs_v2.txt` (restaurant about, contact, home, privacy; the theme changed all four).
- `page_snapshots`, `demo_packs`, `pack_demo`, `pack_targets`, `pack_vars`, `booking_flow`, `node_style`, `looks` pass.
- The new home page: no accessibility findings (axe) and no sideways scroll, light and dark, 360 and 1280.
- Not run: the whole suite, and the browser picture tests. `packs-v2.spec.ts` holds two restaurant pictures that will now differ; they were not renewed.
