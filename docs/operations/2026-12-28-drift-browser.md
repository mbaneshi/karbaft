# Drift, 693166976 (claude/scroll-drift, on line A 01ed37cf2) in both browser suites (2026-12-28)

**GREEN, and the existing pages look as on dev.** CI throughput; not its own work. dev is 67052936f. Nothing was updated or repaired. The Rust second run is not part of
this: it comes once, on the head that joins line A's final one.

| Check | Result |
|---|---|
| public site suite | 174 of 174 green, the two of drift.spec.ts among them |
| dashboard suite | 1,044 of 1,044 green |
| reference pictures of existing pages | none changed in the branch |
| new reference pictures of drift's own | **none, as its author says.** The eight new ones against dev are line A's (badge 4, surface 4). Four more pictures are in `docs/design/2026-12-28-drift/`; no test reads them |

## Every existing page drawn again, pixel by pixel against dev

All 155 pictures were drawn twice with drift, in two full runs, and compared with three full renders of dev. **143 are the same in every one of these runs**, drift's and dev's.
The other twelve:

| Picture | Drift | dev |
|---|---|---|
| look-minimal-law (8 pixels, 1 step of colour) | other form in one full run; like dev in the second and in 6 of 6 repeats | always one form |
| proof-houshkar-home-360 (13 pixels, 2 steps) | the same: once, then like dev, and 6 of 6 | always one form |
| look-civic-karbaft (29 pixels, the moon in the header) | in one of two full runs | not seen on this look; the same 29 pixels in the same place on look-soft |
| look-soft-karbaft | like dev's usual form, twice | the moon, in one of three |
| shop-checkout-1280 | the usual form, twice | other form in one of three: the late font |
| shop-status-360 and -1280 | random order address | the same |
| packs-v2-mobile-shop-1280 | both forms | both forms |
| offer-360 and -1280, light and dark (a thin line, 30 pixels, 1 step) | in one of two | dev differs from itself by more: 560 pixels, 10 steps |

- For the first three I have not seen the very same form on dev. What speaks against drift as the cause: with the same program they come out like dev, byte for byte, in every
  other run. A changed style would show each time.
- None of them comes near a limit.
