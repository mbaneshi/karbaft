# A picture takes a copy that covers the place it is drawn in

**Status (2026-12-28):** finished on branch `claude/picture-sizes`, base
`origin/train/v0.18.44` (8a78d4726). Not merged, no pull request. **Waits for the
founder:** one expected page hash differs (below). Next, on a yes: refresh that one
line and merge. One test is red on this branch until then.

## Cause and repair

A template tells the browser how wide a picture will be drawn (`sizes`), and the
browser picks the stored copy from that. Two lists claimed more than the grids draw:
a gallery tile and a before and after pair. `crates/server/src/render.rs` corrects
those two; every other list is as before. A theme may crop a box to a square (the
storefront theme does), so each length covers that crop. No `sizes="auto"`: it reads
a box's width only, and every picture box here can crop. No script, no kernel
change, nothing stored.

## Copies taken

`S` 320, `M` 640, `L` 1280; one letter per 1x, 2x, 3x; `before → **after**`, no
arrow where nothing changed. "Drawn" is the width in Chromium. `*` = fewer pixels
than the box shows after its crop: today's copy, not changed here.

### Default theme

| block | 360: drawn; copies | 390 | 768 | 1280 |
|---|---|---|---|---|
| hero, split | 280; SML | 310; MLL | 336; MLL | 400; MLL |
| picture and text | 320; SML | 350; MLL | 356; MLL | 420; MLL |
| single picture | 320; SML | 350; MLL | 728; LLL | 856; LLL |
| gallery grid | 320; SML | 350; MLL | 232; MLL → **SML** | 202; MLL → **SML** |
| gallery, scrolling | 256; SML | 280; SML | 288; SML | 288; SML |
| cards, 3 and 6 | 278; SML | 308; MLL | 190; MLL | 233; MLL |
| cards, 2 | 278; SML | 308; MLL | 314; MLL | 378; MLL |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SMM** | 171; MLL → **SML** | 360; MLL | 424; MLL |

### Storefront theme

| block | 360: drawn; copies | 390 | 768 | 1280 |
|---|---|---|---|---|
| picture and text | 320; S*M*L | 350; MLL | 356; MLL | 484; MLL |
| single picture | 320; S*M*L | 350; MLL | 728; LLL | 984; LLL |
| gallery grid | 154; SML | 169; MLL | 173; MLL → **SML** | 237; MLL → **SML** |
| photo cards | 318; S*M*L | 348; MLL | 352; MLL | 229; SML |
| team portrait | 72; SSS | 72; SSS | 72; SSS | 72; SSS |
| before and after | 156; SML → **SMM** | 171; MLL → **SML** | 360; MLL | 488; MLL |

**Cells short on today's build and still short** (storefront, 360 px): picture and
text, single picture and photo cards, each 320 at 1x and 640 at 2x. The storefront's
scrolling gallery is left out of the table (its tiles collapse; see
`claude/gallery-scroll`); it takes today's copy, which after that repair is also
short of its square crop at 1x and 2x.

The new copies were read in Chromium from the two new lists; the drawn widths from a
probe of every picture block.

**What the table does not cover:** it is for 4:3 pictures. A wider picture loses
more to the same crop and needs more pixels; in a tile or a pair, where the lengths
are narrower now, such a picture can get one copy smaller than today.

## The 24-photo gallery at 360 px, 2x

Invented 2400×1800 pictures (plain: light grain; detailed: heavy), uploaded by
`karb pack apply`; made anew, not the files of `page-weight.md`. KiB of pictures,
the same before and after:

| theme | plain: at once | plain: whole | detailed: at once | detailed: whole |
|---|---|---|---|---|
| default | 15 pictures, 595 | 24, 950 | 15 pictures, 1335 | 24, 2134 |
| storefront | 24 pictures, 950 | 24, 950 | 24 pictures, 2134 | 24, 2134 |

## A stored width between 640 and 1280 (measured only, nothing built)

A 3x phone under the default theme draws the gallery one across and asks for the
screen width less 40 px, times three. Today that is the 1280 copy. The same 24
photos, encoded by the store's own function (JPEG quality 82), KiB for the gallery:

| width | phones it serves at 3x | plain | saved | detailed | saved | extra stored per photo (plain, detailed) |
|---|---|---|---|---|---|---|
| 750 | none from 360 px up | 1457 | none | 3220 | none | 61, 134 |
| 828 | none from 360 px up | 1892 | none | 4085 | none | 79, 170 |
| 960 | up to 360 px wide | 2812 | 2909 (51%) | 5767 | 4515 (44%) | 117, 240 |
| 1080 | up to 400 px | 3791 | 1930 (34%) | 7586 | 2696 (26%) | 158, 316 |
| 1170 | up to 430 px | 4611 | 1110 (19%) | 8634 | 1648 (16%) | 192, 360 |
| 1280 (today) | | 5721 | | 10282 | | |

Each added width is one more file for every uploaded photo wider than it. Today one
of these photos takes about 3.1 MiB (plain) or 5.2 MiB (detailed) in six files, so
960 adds about 4%, 1080 about 5 to 6%, 1170 about 6 to 7%. It would change the
kernel's stored widths; photos already uploaded have no such copy and would go on
being sent at 1280 until remade. Time to encode was not measured. Camera photos
will differ from these.

## The one expected hash that differs

`crates/server/tests/fixtures/golden/proof.txt`, line `storefront/`: `641ad8d9…` →
`86dd7c2d…`, not refreshed, so `proof_site::every_proof_page_renders_stable` is red.
The whole difference in that page's HTML, four gallery tiles; with `sizes`
attributes removed the two pages are equal:

```diff
--- page before
+++ page after
@@ -317 +317 @@
-<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 24rem, calc(100vw - 2.5rem)" alt="طرح یک میز" loading="lazy" decoding="async"><figcaption>میز</figcaption></figure></li>
+<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 18rem, (min-width: 27.5rem) calc(50vw - 1.5rem), calc(100vw - 2.5rem)" alt="طرح یک میز" loading="lazy" decoding="async"><figcaption>میز</figcaption></figure></li>
@@ -319 +319 @@
-<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 24rem, calc(100vw - 2.5rem)" alt="طرح یک صندلی" loading="lazy" decoding="async"><figcaption>صندلی</figcaption></figure></li>
+<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 18rem, (min-width: 27.5rem) calc(50vw - 1.5rem), calc(100vw - 2.5rem)" alt="طرح یک صندلی" loading="lazy" decoding="async"><figcaption>صندلی</figcaption></figure></li>
@@ -321 +321 @@
-<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 24rem, calc(100vw - 2.5rem)" alt="طرح یک قفسه" loading="lazy" decoding="async"><figcaption>قفسه</figcaption></figure></li>
+<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 18rem, (min-width: 27.5rem) calc(50vw - 1.5rem), calc(100vw - 2.5rem)" alt="طرح یک قفسه" loading="lazy" decoding="async"><figcaption>قفسه</figcaption></figure></li>
@@ -323 +323 @@
-<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 24rem, calc(100vw - 2.5rem)" alt="طرح یک نیمکت" loading="lazy" decoding="async"><figcaption>نیمکت</figcaption></figure></li></ul></div></section>
+<img class="media" src="/media/*" srcset="/media/*?w=320 320w, /media/*?w=640 640w, /media/*?w=1280 1280w" sizes="(min-width: 40rem) 18rem, (min-width: 27.5rem) calc(50vw - 1.5rem), calc(100vw - 2.5rem)" alt="طرح یک نیمکت" loading="lazy" decoding="async"><figcaption>نیمکت</figcaption></figure></li></ul></div></section>
```

On a yes:

```
UPDATE_GOLDEN=1 cargo test -p karb-server --test proof_site every_proof_page_renders_stable
```

## Checks

On the code of this branch, built from this branch's own sources: the whole
workspace with `--features mcp,karb-server/charges,karb-server/content,karb-server/channels`
(`scripts/ci-test`), 4852 passed, 1 failed (the hash above), 12 ignored;
public-site browser suite 153 of 153, reference pictures unchanged;
`boundary-check` passes. Element positions were last compared for an earlier form of
this change, not for this one.

## Test

`crates/server/tests/picture_sizes.rs`: for every block, width and density in the
tables, the copy taken covers the box after its crop or is the copy taken before.
Red with `auto` on the pair (storefront, 360, 2x), with the pair's lengths narrowed,
and with the tile's.

```
cargo test -p karb-server --test picture_sizes
```
