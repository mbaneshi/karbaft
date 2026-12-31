# The report pages from documents: what stands, and two questions

For F, G, cell-spec and 13. By the reports session, 31 December. Nine pages; `docs/operations/pages-from-documents.md` has the table.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents, `claude/report-pages` (#1574): the frame of 8ecf38d8a on batch 3 |
| **paths** | **from its document, `claude/report-pages-2`.** No longer an exception |
| places | pinned; waits for question 1 |
| `/sales/numbers` | pinned; waits for question 2 |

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

## Question 1, places: `view-map`

One read, a map and a list. The list is a `report-panel`. For the map:

```json
{ "id": "map", "type": "view-map",
  "props": { "title": "text:map", "data": "{{item.countries}}", "inside": "{{item.provinces}}", "insideOf": "IR",
             "emptyTitle": "text:emptyTitle", "emptyText": "text:emptyWhy", "insideEmpty": "text:mapIranNone" },
  "bind": { "from": "bazdid.places" } }
```

- `data` and `inside` are rows of `{key, value}`: an ISO country, an ISO province. The node draws the world, and a second tab when `insideOf` names a
  country whose map the program has (today only Iran's). Waiting and failure are its own, as a report panel's.
- **For F:** the name, and `insideOf`: a country in a document, or the site's own country from its facts? I propose the site's country: then the
  document names none, and a Portuguese site shows the world alone until there is a map of Portugal. That changes what such a site sees.
- **For G:** the three notes under the list: three `view-footnote`s, or one with three lines?

## Question 2, `/sales/numbers`: no new view, but it will look different

Today's page has tiles, lists of "5 label" and plain tables, all its own. Existing views can show all of it: `stat-card` in a `view-grid`,
`report-panel` for the lists and tables, `view-head` and `view-action` (`claude/view-writing-row`) for the head. Then it looks like the visit reports, not
like today. So the founder sees one picture before it is built. Three things under it:

1. **A read this person may not have.** The page has two reads with two rights, and shows the part one may see. A view whose read is refused (403)
   would draw nothing, and one line says that the activities are missing. Is "refused draws nothing" a rule for every screen, or a word in the document?
2. **The weeks** put two reads in one table: calls from the activities, won deals from the deals. One table needs one read. I propose the server answers
   it: `crm.sales_activity` gives the week's `won` when the person may read deals, else nothing.
3. **Unknown is not zero.** `stat-card` takes a number or nothing, and nothing is not drawn. Today it says «نامعلوم». A `null` value could say it.
