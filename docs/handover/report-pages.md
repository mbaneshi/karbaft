# The report pages from documents: what stands, and what waits

For F, G, cell-spec and 13. By the reports session, 31 December. Nine pages; `docs/operations/pages-from-documents.md` has the table.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents, `claude/report-pages` (#1574): the frame of 8ecf38d8a on batch 3 |
| **paths** | **from its document, `claude/report-pages-2`.** No longer an exception |
| **places** | **from its document, `claude/report-pages-2`** |
| `/sales/numbers` | pinned; its table is built (`claude/report-table`); waits for the founder's look at the pictures |

**Pinned** means `page.test.ts` beside the page: order, waiting, empty, failed, refused, one read answered before the other. Thirteen small
faults planted in the three pages were all caught.

## paths: no new name was needed

Its two reads interleave (entries, flows, exits), which one read for the whole document could not draw. Now each view of a report page
gets the read its own `bind` names, with that read's waiting and failure, as on the operator's home. `ReportScreen` asks every read the
document names, once. The pinned tests are green unchanged. The two totals are left out without a visit, by the rule that is there: a
card whose value is missing is not drawn; an empty `view-grid` now takes no room.

For G to look at: `bazdid.pages` declares two more fields, `entries` and `exits`, which the dashboard makes from `rows`. The test that a
visit read names only what its route answers lists them beside the sources' `kinds`, as made by the dashboard until the server makes them.

Pictures, old beside new: all six pages the host draws, with data, empty and failed, 360 and 1280, light and dark: 72 pairs, 63 the same to the
pixel, nine with a dozen pixels of drawing noise.

## places: from its document, with `view-map`

Built after F's and G's yes (`claude/f-answers` 07:47, `claude/g-answers` 620254d97).

- The country is the site's: `/v1/site/info` says `country`, from the config. `web/dashboard/src/lib/view/insideMaps.ts` is the one list, country to map; one row
  today. Another country, or one the server does not say: the world alone, no tab. `inside` may hold every country's provinces; the node takes its own.
- The map says it too when rows were left out. The list under it always stays; three `view-footnote`s, also when empty or failed.
- The shapes load only where a map is drawn: 2 of 72 pages carry the world's at load, 32 before.
- `bazdid.places` declares `countries` and `provinces`, made by the dashboard from `rows` and listed so in the server's test.
- The pinned tests hold with one change of setup, not of what they expect: the site's country is asked now. One expectation is wider: the "rows left out" line may
  stand more than once. New: a Portuguese site, a site whose country is not known.
- Old beside new: the map, the overview, paths and live, 50 pictures; no difference a person can see. **Seen by people:** a site outside Iran no longer has the tab "Iran".

## `/sales/numbers`: the behaviour is answered, the look is not

F's rule, for every page: no right to one part, it is not drawn and one line says that some parts are not shown; no right to any, the "no access" page;
broken, an error with "again" in that part's place, never shown as a missing right (today a broken `crm.sales_activity` is). The week's won deals come from
`crm.sales_numbers`, a table of their own.

**With the views that were there the page got worse** (1.7 times as long at 1280, 2.6 times at 360, days sorted by calls). So `report-panel` has a fourth
shape of data, `"shape": "table"` (F c21889336, G 588d1ff6f), on `claude/report-table`:

- the rows in the order given, all of them, no tools; a `null` reads as unknown and zero as zero; a week of zeros is a row, not "empty"
- a real table with column heads; on a phone it stays one, and when it is wider than the screen it scrolls inside itself with the first column in place, as one tab stop
- at most 50 rows: more throws where it is built (development and tests), and is never cut for a reader
- the assistant cannot reach it: it may bind only `trend` of `bazdid.overview` to a panel's data

**The page with it, second try** (made-up data; the trial is not committed; G's three points on 037c02841 are in it: today's order, the line that explains
the figures, toman): `docs/handover/pictures/sales-numbers-1280-today-and-table.png` and `-360-`, today on the left.

| Height | Today | `view-grid` `figure` (in the pictures) | `card` |
|---|---|---|---|
| 1280 | 2,605 | 2,590 | 2,512 |
| 360 | 3,869 | 4,936 | 4,208 |

`stat-card` is taller than today's tile, so seventeen of them one under the other make the phone's page longer. With `card` two stand side by side, but an amount
of money spills out of the tile (seen at 1280 with nine digits).

**For F and G, two small words:**

1. `"format": "money"` on `stat-card` and on a measure: the site's own money as people say it (`showAmount` in `lib/money.ts`: toman on a rial site, euro on a
   euro site). Today there is only `rial`, which would show ten times the figure under a label that says toman.
2. A low `stat-card`, for a figure with nothing to compare: label and number at the size of today's tile. Or `card` with a number that wraps. I propose the
   first; `/usage` and the operator's wallet have such figures too.

**Before the page is built:** `view-head`, the rule for a refused part and a document that asks a module's read come from
`claude/screens-from-documents`.

Afterwards: the two small tables of `/usage`.
