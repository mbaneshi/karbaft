# The frame of the visit reports (design, no code)

For session A, to start once the pair is live and the named read exists. Read from `routes/bazdid/+layout.svelte` and the pages; nothing is built. The aim is today's look, pixel for pixel.

## The frame today, one for all eight pages

| Part | What it is | On which pages |
|---|---|---|
| Heading and line under it | the dashboard's words; the overview's come from its document | all |
| Section tabs | eight links in a row, the current one marked, scrolls sideways on a phone; **the date query is kept** on every link | all |
| Range bar | preset or custom days, kept in the address; "compare" only on the overview | all but `live` |
| Content | the page | all |
| Privacy line | one sentence at the foot | all |

## In a document

| Part | Block | Says | Stays in code |
|---|---|---|---|
| Heading | `header` (exists in shape 1) | `text:` keys | drawing |
| Tabs | `view-tabs` | a list of `{label: text:…, to: <screen name>}`, the same list in every visit document | keeping the query, marking the current screen, the links themselves |
| Range bar | `date-range` | `compare: true` on the overview only; absent on `live` | Jalali picker, reading and writing the address |
| Privacy line | `view-footnote` | one `text:` key | drawing |

- Tab targets are **screen names**, as in `open` (never addresses).
- `from` and `to` are not in the document: they are the screen's inputs, from the address, and every read of the page takes them.
- The list of tabs is repeated in seven or eight documents. A test holds them equal. No include or template is proposed for one list.

## The six pages inside the frame

| Page | Reads | Inside |
|---|---|---|
| pages | `bazdid.pages` | one table |
| sources | `bazdid.sources` | a ring by kind, a table of hosts |
| devices | `bazdid.devices` | four charts in a grid |
| clicks | `bazdid.clicks` | one table |
| paths | `bazdid.paths`, entries, exits | two numbers, three tables |
| live | `bazdid.live` | one number, one table, a "live / paused" line, asked again every 15 s |

All but `live` draw through one block, the report panel (title, the days as its caption, waiting, failed, empty, "N more", the table or chart with its export). `places` has a map and is not in this list.

## What the move must keep (test names it)

The tabs keep the query; the current one is marked in the accent edge colour; no range bar on `live`; each page's empty sentence; "N more" under a cut table; `live` stops asking while the tab is hidden.

## Weight (measured on e571aca53, gzip per file, whole dashboard)

**The rule (5):** the frame never enters by itself, only with as many of the six pages as make the whole step zero or less, because their hand-written code goes with it.

What goes when a page's hand-written code is replaced by a stub that still draws the report panel (the most a move can free):

| Page | Alone | | Group, weighed together | Bytes |
|---|---|---|---|---|
| live | 1,326 | | live, paths | 2,337 |
| paths | 546 | | live, paths, devices | 3,141 |
| devices | 361 | | live, paths, devices, sources | 3,826 |
| sources | 247 | | all six | 4,292 |
| clicks | 57 | | paths, devices, sources | 2,024 |
| pages | 14 | | paths, devices, sources, clicks, pages | 2,227 |

Groups free more than the sum of their pages, because shared code goes only with its last user.

**What comes back**, and takes from those numbers:

| Cost | Bytes |
|---|---|
| `view-tabs` and `view-footnote` (my parked branch, measured) | 1,254 |
| `date-range` block, report panel block | not measured |
| one document per moved page | not measured; today's are 265 to 631 |
| turning each answer into rows, per page | not measured |

**The smallest group that can pay is live with paths** (2,337): 1,083 left after tabs and footnote, for two blocks, two documents and two adapters. That is not shown to be enough. With devices (3,141) the room is 1,887. Without `live`, even five pages (2,227) leave under 1,000.

So `live` cannot be last: it is what pays. That changes the order above and depends on F's answer about its 15-second repeat. **Order:** frame with `live`, `paths`, `devices` in one step, weighed before it is opened; then `sources`, `clicks`, `pages`, which free little and must each cost almost nothing (a shared report block, short documents).

## F's answers

1. The 15 seconds: the **read** says "not sooner than 15 s"; the document says only `"follow": true`; the timer belongs to the frame.
2. Screen names with a hyphen (`bazdid-live`, like `bazdid-overview`).
3. `live`, `paths` and `devices` in one step. First measure the range bar and the report panel with a throwaway sample; the documents and the `follow` code count too. If it does not fit, `sources` and `clicks` join. If it still does not, stop and say so: the ceiling does not rise and nothing is taken off a page.
4. One merge, but each page its own commit and its own pictures. `places` stays on the list; the hand-written frame lives until it goes.

## The numbers above are noisy

Measured later: the build's name alone (the commit) moves the whole dashboard's weight by about 150 bytes, and moves a difference between two builds by more than 100. Treat every number here as ±150 until the way of measuring is settled.

## Throwaway samples, mean of 15 build names (`scripts/weigh-dashboard`), on e571aca53

| Sample | Bytes, mean (range) |
|---|---|
| tabs and footnote blocks (parked branch against its base) | +1,230 (1,209 to 1,253) |
| `date-range` block | +587 (565 to 608) |
| rows-to-table adapter for `report-panel` (the block itself exists) | +23 (10 to 50) |
| three documents and the `follow` timer | +509 (505 to 515) |
| `live`, `paths`, `devices` as empty stubs | -3,229 |
| the same pages as real route pages (read, frame, refusal), with date range, adapter, documents and timer | -1,340 |
| **that, plus tabs and footnote** | **-110 (-155 to -53)** |

**It fits, but barely, and the sample is not whole.** Missing from it: `live`'s "live / paused" line with its dot, the entry and exit reads, each page's own empty words, and the hand-written frame staying for the other pages (it is already in the base). So expect the three alone not to fit; `sources` then joins (it freed about 685 more when weighed with the three, under one build name, less its document).

## Why 2,233 and 3,141 are both right

2,233 is the sum of each of the three pages removed **alone**. 3,141 is the three removed **together**: code that two of them share leaves only when the last of them goes.
