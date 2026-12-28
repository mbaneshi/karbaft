# Why some reference pictures flicker (2026-12-28, dev 67052936f)

**The province field: the font races the first layout. None of the flickers can turn a run red today. What can is something else: 13 reference pictures are out of date
and use 90 to 100 % of their allowance.** CI throughput. No picture, threshold or tolerance was changed; no retry added.

## 1. Can a flicker cost a run? No, measured with the suite's own comparator

| Picture | Pixels it counts as different | Allowed (0.2 %) |
|---|---|---|
| shop-checkout-360, words one pixel lower | 203 (757 before its own colour threshold) | 1,561 |
| shop-checkout-1280, the same | 203 | 5,076 |
| packs-v2-mobile-shop-1280, shop-status-360 and -1280 | 0 | |
| look-soft-karbaft | 1,500 in both forms: the flicker adds nothing | 2,304 |

They do get in the way of a comparison pixel by pixel, which is how I met them.

## 2. shop-checkout: cause proved

The font arrives before or after the first layout, as it happens (`font-display: swap`). Chromium's native select keeps its words where the first layout put them,
also when the font changes afterwards. Place and size of the field and the height of the page are the same in both forms.

Other form than the reference, by renders of a probe that opens the page as the test does:

| | 360 | 1280 |
|---|---|---|
| quiet machine | 1 of 20 | 2 of 20 |
| busy machine (8 busy loops, 4 workers, 4 cores) | 8 of 20 | 6 of 20 |
| font held back 300 ms | 0 of 30 | 0 of 30 |
| field laid out again after the font came | 30 of 30 | 30 of 30 |
| one second of waiting before the picture | 8 of 30 | 9 of 30 |

- **Of the four guesses:** the late font and the select's own layout, together. The machine's load only decides how often. The page's height is not it.
- Waiting for `document.fonts.ready` can't help, and two equal pictures in a row don't show it: each page stays in the form it got.
- The reference shows the usual form, the one with the late font. For a visitor it is one pixel, in either direction. The page's CSS was left alone.

## 3. The repair, for 7 and 15 to read: 01769fbdc

One file, `shop.spec.ts`, 8 lines: `open()` holds the font until the page has been drawn once. No fixed wait.

| Other form than the reference | before | after |
|---|---|---|
| probe, quiet | 3 of 40 | 0 of 40 |
| probe, busy | 14 of 40 | 0 of 80 |
| the real shop test, busy, 5 runs, both widths | 5 of 10 | 0 of 10, byte for byte the reference |

- All 11 shop tests green in all 10 runs. svelte-check: no errors. The whole suite was not run on this commit.
- What it gives up: the shop's pictures are now always the page whose font came late. The other form is no longer drawn by chance, and nobody was checking it on purpose.
- It stands on dev, one commit, and is reachable from my branch: I may push to no other. `git cherry-pick 01769fbdc`.

## 4. The others

- **packs-v2-mobile-shop-1280, cause found.** One photo is scaled in two ways, at most 11 of 255 apart. It depends on whether the test's `decode()` runs before or after the
  photo is first drawn: drawn first, 20 of 20 one form (the reference's); decoded first, 18 of 20 the other. As the test is: 33 of 52 the other form, 2 a third one (the photo's edge, 82 pixels). That Chromium scales
  from the full picture kept in memory in the one case and decodes straight to a smaller size in the other is my reading, not measured. Counts as 0, so no repair made.
- **shop-status, cause proved.** Not a flicker: each order has its own random address, and its last letter reaches one pixel out of the mask. Same order: always the same
  picture, 6 of 6 for five orders. With a fixed address the strip is gone. Counts as 0.
- **look-soft-karbaft, not found.** The edge of the moon in the header, 30 pixels. Seen once, in one full render of dev; then 0 of 148 (quiet, busy, new browser each time, late
  icon, late font, and 60 inside a run of the whole suite).
  Added later: the same 29 pixels once on look-civic-karbaft, again in a full run only. So it moves between the looks and seems to need the whole suite beside it.

## 5. The pictures that can cost a run

Of 155 references, 73 differ from what dev draws, every time, and pass because the difference is under the limit; 48 use more than half of it. The top:

| Picture | Counted | Allowed |
|---|---|---|
| two-brands/home-law-light-1280-full and -none | 4,467 | 4,487 |
| two-brands/home-karbaft-light-1280-full and -none, type-pair-vazirmatn | 4,415 | 4,487 |
| type-pair-lalezar-vazirmatn | 4,397 | 4,480 |
| two-brands/home-light-accent-dark-1280-full and -none | 3,650 | 3,770 |
| type-pair-markazi · type-pair-estedad | 4,260 · 4,250 | 4,480 |
| look-neo-light-accent · -karbaft · -law | 2,127 · 2,073 · 2,068 | 2,304 |

I looked at look-soft-karbaft: the reference has the header at the screen's edges and with the logo; dev has it in line with the page's column and without the logo. In the
thirteen above the difference also starts in the header. Two consequences:

- **A harmless change of 21 pixels on the law home page turns the suite red**, and it will look like the fault of whoever made it.
- **A real fault in those pages has a big mask to hide behind**, as long as header and footer aren't in the reference as they are.

Both changes in the header were meant. The mark was Karbaft's own icon (`/admin/favicon.svg`), shown on a site without a logo: in the theme of v0.18.22, no longer in
v0.18.30. The column is 4a1be89d9 and b0aedf1fa; 55aa917ad drew 28 pictures again on 27 December, but not these thirteen, probably because they still passed.

New pictures need the founder's yes. **Waits for the founder: may the outdated references be drawn again as dev is today?**
