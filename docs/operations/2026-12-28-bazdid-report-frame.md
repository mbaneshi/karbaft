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

## Order

1. `view-tabs`, `date-range`, `view-footnote` in the frame of the overview, with the weight measured first: today there is no room for them (29 bytes). The hand-written layout goes only when the last page has moved.
2. The report panel as a block, with `pages` as the first page; then `clicks`, `devices`, `sources`, `paths`, `live` last.

## Open for F

- Who repeats a read every 15 s on `live`: the document says it, or the read does?
- Names for the eight screens, needed by the tabs.
