# A picture takes the copy for the place it is drawn in

**Status (2026-12-28):** finished and measured on branch `claude/picture-sizes`,
base `origin/train/v0.18.44` (8a78d4726). Not merged, no pull request. **Waits for
the founder:** one expected page hash differs (below), and the storefront theme's
square tiles look softer on some phones (below). Next, on a yes: refresh that one
line and merge. One test is red on this branch until then.

## Cause

A template tells the browser how wide a picture will be drawn (`sizes`), and the
browser picks the copy from that. One list of lengths per kind of place could not
follow the grids: before and after stays two across on a phone, a gallery or a card
grid is narrower than claimed from the tablet up, and the storefront theme draws its
gallery two across on a phone.

A gallery under the **default** theme is one across on a phone: 350 px at 390. There
a 3x screen needs 1050 px and the 1280 copy is the right one, before and after.

## Repair

`crates/server/src/render.rs`, nine lines. Every list except the portrait's starts
with `auto`: a lazy picture (all of these are) then takes the copy for the width it
is really drawn at, under any theme. The lengths after it are corrected for browsers
that do not know `auto`. No script, no library, no kernel change, nothing stored,
no layout change (every measured box is the same before and after).

## Copies taken

Real Chromium, invented 2400×1800 pictures uploaded by `karb pack apply`. `S` 320,
`M` 640, `L` 1280; each page read by scrolling it, pictures left lazy. `before → **after**`; a bracket gives what a browser without
`auto` takes where that differs. `*` = fewer pixels than the box can show. A cell
with no arrow did not change.

### Default theme

| block | 360: drawn; 1x 2x 3x | 390: drawn; 1x 2x 3x | 768: drawn; 1x 2x 3x | 1280: drawn; 1x 2x 3x |
|---|---|---|---|---|
| hero, split | 280; SML | 310; MLL | 336; MLL | 400; MLL |
| picture and text | 320; SML | 350; MLL | 356; MLL | 420; MLL |
| single picture | 320; SML | 350; MLL | 728; LLL | 856; LLL |
| gallery grid | 320; SML | 350; MLL | 232; MLL → **SML** | 202; MLL → **SMM** (SML) |
| gallery, scrolling | 256; SML | 280; SML | 288; SML | 288; SML |
| cards, 3 | 278; SML | 308; MLL → **SML** (MLL) | 190; MLL → **SMM** (MLL) | 233; MLL → **SML** (MLL) |
| cards, 6 | 278; SML | 308; MLL → **SML** (MLL) | 190; MLL → **SMM** (MLL) | 233; MLL → **SML** (MLL) |
| cards, 2 | 278; SML | 308; MLL → **SML** (MLL) | 314; MLL → **SML** (MLL) | 378; MLL |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SSM** | 171; MLL → **SMM** | 360; MLL | 424; MLL |

### Storefront theme

| block | 360: drawn; 1x 2x 3x | 390: drawn; 1x 2x 3x | 768: drawn; 1x 2x 3x | 1280: drawn; 1x 2x 3x |
|---|---|---|---|---|
| picture and text | 320; S*M*L | 350; MLL | 356; MLL | 484; MLL |
| single picture | 320; S*M*L | 350; MLL | 728; LLL | 984; LLL |
| gallery grid | 154; SML → **SS*M** (SML) | 169; MLL → **SMM*** (MLL) | 173; MLL → **SMM*** (SML) | 237; MLL → **SML** |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SS*M** | 171; MLL → **SMM*** | 360; MLL | 488; MLL |

One probe picture weighs about 26 KiB (S), 92 KiB (M), 270 KiB (L). 24 of them:
2.2 MiB as M against 6.4 MiB as L. These are noisy pictures; a real photo differs.

## Is it still sharp

- Default theme: yes. No cell of a repaired block takes fewer pixels than it draws.
- Storefront theme: **not everywhere, and this is the founder's to judge.** Its
  gallery tiles and card pictures are square crops of a 4:3 picture, so the box
  needs a third more than its width. `auto` goes by width only. A 2x phone at 360
  takes S where 411 px can be shown (was M): visibly softer in fine detail. At
  390 3x (676) and 768 3x (692) it takes M, 5 to 8 % short. Compared side by side
  with invented line pictures, not on a real phone with real photos.
- Already short before this and unchanged: storefront single picture and picture
  and text at 360, 1x and 2x.

## Where the 1280 copy is still the honest one

Every block drawn across a phone (hero, single picture, picture and text, gallery,
cards under the default theme) at 3x, and at 2x from about 321 px drawn. A plain
24-photo gallery under the default theme therefore weighs the same on a 3x phone as
before. A lighter answer there needs a copy between 640 and 1280, which is a change
in the kernel's stored widths.

## Reference files

**Reference pictures: none changed.** The public-site suite
(`playwright.site.config.ts`, in the CI image) passes with the repair: 153 of 153.
All 155 pictures were also rendered without and with the repair and compared pixel
by pixel; the only differences (the offer page's sample picture, two pixels of the
shop status page) appear the same way between two runs of the unrepaired build.

**One expected page hash differs and was not refreshed**, so
`proof_site::every_proof_page_renders_stable` is red:

| file | page | before | after |
|---|---|---|---|
| `crates/server/tests/fixtures/golden/proof.txt` | `storefront/` | `641ad8d9…` | `752e5384…` |

It is the hash of the page's HTML, which carries the new `sizes` text. Every other
line is the same, and so are the pictures of that page. On a yes:

```
UPDATE_GOLDEN=1 cargo test -p karb-server --test proof_site every_proof_page_renders_stable
```

## Full server suite

With `--features mcp,charges,content,channels`: 1920 passed, 1 failed (the hash
above), 2 ignored. `boundary-check` passes.

## Not covered

- A browser without `auto` (Safari before support, and others) cannot know the
  theme: under the storefront theme its two-across phone gallery still takes the
  one-across copy, as before.
- Shop pages ask for one fixed copy (`?w=640` on a product and its card); not
  touched here.
- Storefront theme, gallery set to scroll: the theme's four-column grid overrides
  the strip and the tiles collapse (0 to 87 px wide). Present before this branch;
  left out of the tables.
- Dashboard browser suite not run (no dashboard file changed). No real phone.

## Test

`crates/server/tests/picture_sizes.rs`: each shared-row list starts with `auto`,
its fallback stays between the drawn width and 1.45 of it at four viewports, and
the picture is lazy. It goes red with `auto` removed or the pair claiming full
width again.

```
cargo test -p karb-server --test picture_sizes
```
