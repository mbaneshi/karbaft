# The report pages from documents: what stands, and what waits

For F, G, cell-spec and 13. By the reports session, 31 December. Nine pages; `docs/operations/pages-from-documents.md` has the table.

| Page | State |
|---|---|
| overview, live, sources | from documents before this |
| pages, clicks, devices | from documents, `claude/report-pages` (#1574): the frame of 8ecf38d8a on batch 3 |
| **paths** | **from its document, `claude/report-pages-2`.** No longer an exception |
| **places** | **from its document, `claude/report-pages-2`** |
| `/sales/numbers` | from its document, `claude/reports-sales` on `claude/reports-1`; the founder saw the pictures and said yes |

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

**The two words, answered by F** (`claude/f-answers` 6d413c5b2, 10:09 UTC) and built here:

- `"format": "money"` on `stat-card` and the charts: the site's own money, by the one function `showAmount`; the bare number until the currency is known. Tests: rial
  site, euro site, not known; no unit in the label over it, in three languages; `rial` only in a document of our wallet, `money` never in one.
- How tall a card is, its row says (G, `claude/g-answers` 0f96e2e13): low when no card of the row has a comparison or a strip, one height for all; a period that is not
  there yet counts as a comparison; a card in no row is the page's own number and stays tall. `data-cards` marks a row (`view-grid`, the wallet's figures, `/usage`, the
  home). A browser without `:has` keeps the tall card.
- An empty `table` is one line, not the box of an empty report.

**The page with them, fourth try** (made-up data; the trial is not committed): `docs/handover/pictures/sales-numbers-1280-today-and-table.png` and `-360-`, today
on the left. 2,399 high at 1280 (today 2,605), 4,469 at 360 (today 3,869). What is left at 360: a heading row for each list and the won deals' own table. "Paying
customers" says "1 of 10" once when the page is built (G). The label "collected (toman)" loses its unit when the page is built.

**What people will see change elsewhere:** `/usage` and the control room's money, whose cards are lower and whose long amounts stand on one line.
`docs/handover/pictures/low-cards-usage-<width>.png` and `low-cards-operator-<width>.png`, before on the left. The home and `/bazdid/live` are as they were, compared
picture by picture at 1280 and 360. **The founder saw these and the pictures of `/sales/numbers` on 31 December and said yes to all three.** The reference pictures of the control room
and `/usage` may be made anew; that needs the Playwright image (`pnpm e2e:update`), which this session's machine does not have.

**The page as built** (`claude/reports-sales`): `lib/screens/sales-numbers.json`, the first document that names a module's own reads, so `screens.rs` starts a site once to
have them listed. Against the picture the founder saw, two words differ, both G's: "collected" without its unit, and "of 10" under the 1.

- Refused: the view tree's rule, said once; both refused is the "no access" page. Its count of the parts that read goes by promises: a provider that answers at once makes
  one refused read look like all of them. For cell-spec: worth a line at `ReadProvider`, or a count that does not depend on it.
- Broken (F, a893167d1, the rule for all pages): one error per broken read, not per part, above the place of its parts. It says what is missing, then why, then "again";
  both broken is one error with both names. Asked again, what did answer stays where it is and the error's place says it is reading.
- Conversations are unknown to a person without the activities, as before: the server counts them whatever the person may read.
- F's four people, each sound and cut, and both cut: nine tests in `numbers/page.test.ts`.
- `stat-card` takes `null`, a number nobody could count: "unknown", never zero. `view-action` has the icon `phone` and the look `quiet`.
- The plain table's scrolling box is a group, not a region: it had its panel's name a second time (axe, at 360).

## `/usage`: one of its two small tables (`claude/reports-usage`)

"Used per capability" is a plain table. The open holds are not: the server answers up to a hundred of them, over the plain table's fifty, so they keep the table with pages.
Nothing in either is one line in place of a box. Heights, made-up data, before and after: with rows 1,101 and 1,094 at 1280, 1,798 and 1,566 at 360; empty 1,229 and 963,
1,571 and 1,306. `docs/handover/pictures/usage-tables-<full|empty>-<width>.png`, before on the left; the red errors there are lists the pictures' made-up server does not
answer. **The founder saw these on 31 December and said yes**, knowing that at 1280 two looks of table stand under each other. The reference pictures of `/usage` change once more with this.

With this the reports are done: nothing of the nine pages is left here. `claude/reports-2` holds the sales numbers and `/usage` together, on `claude/reports-1b` (the pictures)
with `claude/screens-3b` and dev in it. Still to be made anew in the Playwright image: `sales-numbers-*`, and `/usage`'s once more for its plain table.
