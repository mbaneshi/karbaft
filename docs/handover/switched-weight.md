# The weight of a screen drawn from its document: what was tried (31 December 2026)

First visit, JavaScript gzipped, KB. "On" means the screen's switch is on. Three levers were measured; one is in, two are not to be tried again without a new reason.

## In: no chart or viewer a screen does not draw

One import through the data components' index brought every chart, the history diff and the JSON view to every drawn screen. Importing by file: a switched-on page adds about 33 KB instead of about 53 (`e2e/weight.spec.ts` prints on against off + 35).

Left in that extra: the drawing engine (about 16), the list of all screens (about 6), the routes' logic and API clients of all reads (about 8). A page's own hand drawing is about 2.5 KB, so dropping it would give back little.

## The size marks are printed, not enforced

The founder's word to session 5, 1 January 2027, 01:22 Tehran: page weight must not hold work back ("in the future there are a thousand ways to optimise it"). The dashboard's size marks in `e2e/weight.spec.ts` are printed lines now; no further weight work before the refactoring is finished. Loading a chart or map data on a page that draws none still fails. Public pages are not touched.

## Out: each screen's document in a file of its own

Built and measured, one file per screen and one per module. Both make the bundler cut shared code into many small files, and pages that never use the switch got 3 to 8 KB heavier; switched pages did not get lighter (`/modules` 260 before, 263 per screen, 261 per module).

## Out: merging the small files

181 of 314 built files are under 1 KB. Rolldown's `codeSplitting` group with `entriesAware`, at three merge sizes; medians over 8 pages.

| Merge under | fa | en | pt | fa on | Second page | Fetched again after one small change (fa) |
|---|---|---|---|---|---|---|
| not merged | 259 | 359 | 408 | 274 | +25 | 110 |
| 2 KB | 328 | 462 | 511 | 330 | +4 | 283 |
| 8 KB | 338 | 506 | 552 | 347 | +15 | 301 |
| 30 KB | 528 | 705 | 728 | 530 | +5 | 491 |

All three also showed less text than today on some English and Portuguese pages (looks broken; not looked into). Other ways of grouping were not tried.

## Against `dev` as it was (7d869ee3d), all 28 switched screens, switched on

| Language | Lighter than `dev` | Median | Best to worst |
|---|---|---|---|
| fa | 28 of 28 | -66 | -82 to -23 |
| en | 22 of 28 | -6 | -23 to +37 |
| pt | 6 of 28 | +3 | -14 to +46 |

The gain is from each language loading its own words, not from the switch: on the same head, on is about 32 KB over off.
