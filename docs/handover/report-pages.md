# The report pages from documents: what stands, and what waits

For F, G, cell-spec and 13. By the reports session, 31 December. Nine pages; `docs/operations/pages-from-documents.md` has the table.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents, `claude/report-pages` (#1574): the frame of 8ecf38d8a on batch 3 |
| **paths** | **from its document, `claude/report-pages-2`.** No longer an exception |
| places | pinned; F yes, waits for G |
| `/sales/numbers` | pinned; waits for the founder's look at it |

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

## places: `view-map`, answered by F (`claude/f-answers`, 07:47 UTC); waits for G

One read, a map and a list. The list is a `report-panel`. For the map:

```json
{ "id": "map", "type": "view-map",
  "props": { "title": "text:map", "data": "{{item.countries}}", "inside": "{{item.provinces}}",
             "emptyTitle": "text:emptyTitle", "emptyText": "text:emptyWhy", "insideEmpty": "text:mapInsideNone" },
  "bind": { "from": "bazdid.places" } }
```

- `data` and `inside` are rows of `{key, value}`: an ISO country, a province of the site's own country. The country comes from the site, never from the
  document. A country without a map here: the world alone, no empty tab. The list under it always stays.
- Waiting and failure are its own, as a report panel's.
- **For G:** yes or no to the node; and the three notes under the list: three `view-footnote`s, or one with three lines?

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
