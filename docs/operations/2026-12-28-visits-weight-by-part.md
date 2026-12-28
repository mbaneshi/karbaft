# What the visit reports' move weighs, part by part (for 5 and F)

Bytes; minus is lighter. "Built" = the whole dashboard built and summed, mean of 15 names, on e571aca53. "Source" = gzip of the file. "Est." = estimated from `live`.

## Paid once (built)

| Part | Bytes |
|---|---|
| `view-tabs` block, replacing the layout's row | +565 |
| `view-footnote` block | +377 |
| `follow-status` block | +552 |
| `date-range` block (earlier sample) | +587 |
| frame rules (a panel shows its read's state; no number, no block) | +103 |
| the layout reading the frame from a document (1,253 − tabs − footnote) | +311 |
| **Total** | **about +2,500** |

## Per page (source)

| Page | Route today | Document | Route, own read | Route, named read | Change, own read | Change, named read |
|---|---|---|---|---|---|---|
| overview | 673 | (already) | – | 366 est. | 0 | −310 est. |
| live | 1,844 | 430 | 1,258 | 366 | **−156** | **−1,048** |
| places | 1,388 | 450 est. | 940 est. | 366 est. | +5 est. | −570 est. |
| paths | 1,071 | 450 est. | 730 est. | 366 est. | +110 est. | −255 est. |
| devices | 876 | 380 est. | 600 est. | 366 est. | +105 est. | −130 est. |
| sources | 865 | 400 est. | 590 est. | 366 est. | +125 est. | −100 est. |
| clicks | 644 | 300 est. | 440 est. | 366 est. | +95 est. | +20 est. |
| pages | 631 | 300 est. | 430 est. | 366 est. | +100 est. | +35 est. |
| **All eight** | | | | | **about +280** | **about −2,350** |

`live` as really written: the built whole step is +496, which is `follow-status` +552 and the rules +103, so the page itself is −159. The source figure says −156, so the two methods agree on the one page that can be checked.

## When is it zero

- **With the pages' own reads: never.** Only `live` gets lighter; paid once plus all eight is about +2,800.
- **With the named read: not shown.** All eight together give about −2,350 against about +2,500 paid once: within a few hundred of zero, on the wrong side as counted.

Not counted, and either could decide it: what is left of the hand-written layout when all eight have moved (saves), the code that turns the named read's rows into labels (costs, once), the map as a block for `places` (costs).

**Do not use single-page removals from the built dashboard:** the bundler regroups shared code, and removing `places` or `paths` made it heavier.

## Later the same night (built, mean of 15 names; samples, not real pages)

| Sample on the frame (ebe34f178) | Against the sample before it |
|---|---|
| tabs and footnote repeated in seven more documents | +178 |
| the tab list written once instead | −36: **not worth it**, repeats compress away |
| `date-range` block added | +242 (the earlier +587 was measured alone) |
| the hand-made layout emptied | **−2,404** (an upper bound) |

With frame, date range and no hand-made layout the build is 715 **below** the reviewed pair; adding `follow-status`, the frame rules and the pages with the named read (−2,350, estimated) gives about −2,400. Not counted: the map block, turning rows into labels.

Giving each screen its own module (#1504) **adds** 555 and saves almost nothing per page.

The half page on the named read for the visits pages and `/sales/numbers` is **not written**.
