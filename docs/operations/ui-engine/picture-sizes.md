# A picture takes the copy for the place it is drawn in

**Status (2026-12-28):** finished and measured on branch `claude/picture-sizes`,
base `origin/train/v0.18.44` (8a78d4726). Not merged, no pull request. **Waits for
the founder:** one expected page hash differs, and before and after under the
storefront theme is softer in two cells (both below). Next, on a yes: refresh that
one line and merge. One test is red on this branch until then.

## Cause

A template tells the browser how wide a picture will be drawn (`sizes`), and the
browser picks the copy from that. One list of lengths per kind of place could not
follow the grids.

## Repair

`crates/server/src/render.rs`. Lists that start with `auto` (a lazy picture then
takes the copy for the width it is drawn at): a half, a before and after pair, the
scrolling strip. `auto` reads no height, so a box that may crop does not have it:
a card, a gallery tile, the storefront's photo card. The tile and photo card lists
have corrected lengths; the card list is as it was. No script, no library, no kernel
change, nothing stored.

## The 24-photo gallery at 360 px, 2x

Invented 2400×1800 pictures, one set plain (light grain), one detailed (heavy,
coarse grain), uploaded by `karb pack apply`. Made anew for this: not the same files
as `page-weight.md`. KiB of pictures, before = after in every cell:

| theme | plain: at once | plain: whole | detailed: at once | detailed: whole |
|---|---|---|---|---|
| default | 15 pictures, 595 | 24, 950 | 15 pictures, 1335 | 24, 2134 |
| storefront | 24 pictures, 950 | 24, 950 | 24 pictures, 2134 | 24, 2134 |

Both themes take the 640 copy here. A 3x phone under the default theme still takes
the 1280 copy (5722 KiB plain, 10288 detailed), honestly: the picture is one across.

## Copies taken

Real Chromium, each page read by scrolling it. `S` 320, `M` 640, `L` 1280.
`before → **after**`; a bracket gives what a browser without `auto` takes where that
differs. `*` = fewer pixels than the box, after its crop, can show. No arrow: same.

### Default theme

| block | 360: drawn; 1x 2x 3x | 390: drawn; 1x 2x 3x | 768: drawn; 1x 2x 3x | 1280: drawn; 1x 2x 3x |
|---|---|---|---|---|
| hero, split | 280; SML | 310; MLL | 336; MLL | 400; MLL |
| picture and text | 320; SML | 350; MLL | 356; MLL | 420; MLL |
| single picture | 320; SML | 350; MLL | 728; LLL | 856; LLL |
| gallery grid | 320; SML | 350; MLL | 232; MLL → **SML** | 202; MLL → **SML** |
| gallery, scrolling | 256; SML | 280; SML | 288; SML | 288; SML |
| cards, 3 | 278; SML | 308; MLL | 190; MLL | 233; MLL |
| cards, 6 | 278; SML | 308; MLL | 190; MLL | 233; MLL |
| cards, 2 | 278; SML | 308; MLL | 314; MLL | 378; MLL |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SSM** | 171; MLL → **SMM** | 360; MLL | 424; MLL |

### Storefront theme

| block | 360: drawn; 1x 2x 3x | 390: drawn; 1x 2x 3x | 768: drawn; 1x 2x 3x | 1280: drawn; 1x 2x 3x |
|---|---|---|---|---|
| picture and text | 320; S*M*L | 350; MLL | 356; MLL | 484; MLL |
| single picture | 320; S*M*L | 350; MLL | 728; LLL | 984; LLL |
| gallery grid | 154; SML | 169; MLL | 173; MLL → **SML** | 237; MLL → **SML** |
| photo cards | 318; S*M*L | 348; MLL | 352; MLL | 229; SML |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SS*M** | 171; MLL → **SMM*** | 360; MLL | 488; MLL |

The storefront's scrolling gallery is left out: its tiles collapse under that theme
(repaired on `claude/gallery-scroll`). With that repair in, before and after take the
same copy at every width and density.

## "No picture gets softer": where it is not true

- Storefront theme, before and after pair: at 360 2x it takes 320 where the square
  crop needs 416 (was 640); at 390 3x, 640 for 684 (was 1280). The pair keeps `auto`
  and its narrower lengths; taking both away would give these two cells back and lose
  the default theme's lighter ones on phones.
- Storefront theme, scrolling gallery as it stands today (collapsed): a tile 0 to
  87 px wide now takes the 320 copy where it took 1280.
- Already short before and unchanged: storefront single picture, picture and text
  and photo cards at 360, 1x and 2x.

## The page at rest

No box moved: the position and size of every element were read before and after,
before any scroll and after it, on a page of every picture block and on the 24-photo
gallery, both themes, at 360, 390, 768 and 1280 px (2x): 32 readings, 5104 boxes,
none differs.

## Reference files

**Reference pictures: none changed** (public-site suite, in the CI image).

**One expected page hash differs and was not refreshed**, so
`proof_site::every_proof_page_renders_stable` is red:

| file | page | before | after |
|---|---|---|---|
| `crates/server/tests/fixtures/golden/proof.txt` | `storefront/` | `641ad8d9…` | `86dd7c2d…` |

It is the hash of the page's HTML, which carries the new `sizes` text. On a yes:

```
UPDATE_GOLDEN=1 cargo test -p karb-server --test proof_site every_proof_page_renders_stable
```

## Checks

On the code of this branch: full server suite with
`--features mcp,charges,content,channels`, 1921 passed, 1 failed (the hash above), 2
ignored; public-site browser suite 153 of 153; `boundary-check` passes.

## Not covered

- No Safari or real phone; "without `auto`" is Chromium with the word removed.
- Shop pages ask for one fixed copy (`?w=640`); not touched.
- Dashboard browser suite not run (no dashboard file changed).

## Test

`crates/server/tests/picture_sizes.rs`: which lists start with `auto`; the lengths
of a shared row stay between the drawn width and 1.45 of it; and with a square crop
of a 4:3 picture a tile and a photo card take no copy smaller than the crop needs
(but the photo card at 360, 1x and 2x, short before). With today's lists from the
base commit the test is red; with `auto` put back on the tile it is red (360, 2x:
takes 320, needs 411).

```
cargo test -p karb-server --test picture_sizes
```
