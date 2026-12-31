# The report pages from documents: what stands, and what waits

For F, G, cell-spec and 13. By the reports session, 31 December. Nine pages; `docs/operations/pages-from-documents.md` has the table.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents, `claude/report-pages` (#1574): the frame of 8ecf38d8a on batch 3 |
| **paths** | **from its document, `claude/report-pages-2`.** No longer an exception |
| **places** | **from its document, `claude/report-pages-2`** |
| `/sales/numbers` | pinned; next, with `"shape": "table"` (F c21889336, G 588d1ff6f) |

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

**The existing views alone make this page worse.** Tried in a picture with the page's own test data (`stat-card`, `report-panel`; not committed):

| | Today | From the existing views |
|---|---|---|
| Height at 1280 | 2,605 | 4,535 |
| Height at 360 | 3,869 | 10,088 |
| Days | newest first | most calls first: a ranking sorts |
| 14 days, 13 stages | all at once | ten, then a second page |
| A step nobody entered | "unknown" | 0 of 0 |

A `report-panel` is made to rank many rows; here most lists have a handful, or an order of their own. What would keep today's page: one more way for
`report-panel` to show rows, `plain`: in the order given, all of them, no tools, a missing value as "unknown", on a phone still a table. Then tiles stay
`stat-card`s, and the head comes with `view-head`. **For F and G:** is that a word on `report-panel`, or a view of its own? The founder sees the
pictures first.

It also waits for `view-head` and for documents that ask a module's read; both are on other branches.
