# Line A, 01ed37cf2 (claude/line-a-look-2) in both browser suites (2026-12-28)

**GREEN, pictures of the existing pages included.** CI throughput; not its own work. dev is 67052936f; nothing was updated or repaired.

| Check | Result |
|---|---|
| public site suite | 172 of 172 green (the head before, 2e45b8764: 155 green, 3 red, 14 not run) |
| looks.spec.ts (3) · scales.spec.ts (4) | green, and both files are the same as on dev |
| dashboard suite | 1,044 of 1,044 green |
| reference pictures of existing pages | none changed in the branch |

## Every existing page drawn again, pixel by pixel against dev

155 pictures, compared with two full renders of dev:

- 152 are identical, byte for byte or pixel for pixel, to at least one of the two. Among them `packs-v2-mobile-shop-1280`, `look-soft-karbaft` and
  `shop-checkout-1280`, which match one dev render and not the other: dev's own flicker.
- `shop-status-360` and `shop-status-1280` differ by 2 to 9 pixels, in a place where dev's own two renders differ too.
- **`shop-checkout-360` matched neither**: the words in the province field stand one pixel lower (757 pixels). So the shop's pictures were drawn six more times with each program:

| | dev | line A |
|---|---|---|
| checkout-360 like dev's first render | 6 of 6 | 5 of 6, byte for byte |
| checkout-1280 like dev's first render | 6 of 6 | 4 of 6, byte for byte |

  The other form is the same 757-pixel shift each time. dev shows it at 1280 too, in its second full render. At 360 I have not seen it on dev in 8 renders, so
  "flicker of the browser" is the likely reading there, not a proved one. A changed style would show every time, and it doesn't.

## The new pictures, one by one

All in `web/dashboard/e2e-site/__screenshots__/`, all new pages made for the tests. No existing page is among them.

1. `badge.spec.ts/badge-light-360.png`
2. `badge.spec.ts/badge-light-1280.png`
3. `badge.spec.ts/badge-dark-360.png`
4. `badge.spec.ts/badge-dark-1280.png`
5. `surface.spec.ts/surface-light-360.png`
6. `surface.spec.ts/surface-light-1280.png`
7. `surface.spec.ts/surface-dark-360.png`
8. `surface.spec.ts/surface-dark-1280.png`

They are new reference pictures: by the rule they go into a version or dev only after the founder's yes. Seen by eye in four of them (1280 light and 360 dark of each):
nothing cut off. For whoever judges the look: "۱۰۰" nearly fills the smallest round badges, and "در حال ساخت" breaks into two lines at 360.
