# The dashboard's pages, drawn from documents: who, what, and where each stands

The order: every page that can be, none left half done. 68 pages: 63 here, 5 stay by hand (below), and one of the 63 as well (`/bazdid/paths`). Whoever finishes a step on a page changes its line here in the same commit.
Based on the [survey of 28 December](2026-12-28-dashboard-pages-from-documents.md), read again on `dev` 8072a7405: no page has come or gone since. **Written 31 December, 07:25 UTC.**

## Where it stands

| State | Pages | Means |
|---|---|---|
| switched on | 4 | drawn from its document and by nothing else, in `dev` |
| in dev, switch off | 1 | its document is in `dev`; the page's own drawing is what people see |
| read by G | 0 | G has said yes to the document; not in `dev` yet |
| document | 7 | its document is on the named branch |
| pinned | 4 | today's behaviour is held by a test of its own, on the named branch |
| stays by hand | 1 | `/bazdid/paths` |
| begun | 2 | a part of the page is drawn from its document, on the named branch; the page is not whole |
| – | 44 | nothing yet |

The states follow in this order: pinned, document, read by G, in dev, switched on.

**"Opened today by" is not "pinned".** It names the tests in `dev` that open the page at all, found by a search of the tests. Whether they hold its waiting, empty, failed, refused and switched-off states is for the owner to look at first, and only then does the line say pinned.
A few may be missed where a test builds the address. **Six pages had no such test:** `/appointments/all` (pinned since), `/studio`, `/studio/[id]`, `/shop/categories/[id]`, `/shop/delivery/[id]`, `/shop/requests/[id]` (pinned on a branch since). They cannot be moved safely before they have one. A test that is to outlive the change lets the network answer, at the old address and the new, and replaces nothing of the page: `appointments/all/all.test.ts` is one to copy. The shop's `[id]` pages share one editor, which `editor.test.ts` opens by itself.

## A page's way

1. Today's tests first: data, waiting, empty, failed, no right, module off. Commit: pinned.
2. The document, with the same tests green and **unchanged**.
3. G reads it.
4. Old beside new, phone and desktop, light and dark, in rounds of ten for the founder.
5. Into `dev` by 1; the switch goes on, then the old drawing goes out.

## The pages

Pieces in *italics* exist: `view-tabs` and `view-footnote` in `dev`; `view-range` on `claude/report-frame`; `view-head` and `view-action` on `claude/view-writing-row`; `record-view` on `claude/record-view-build`. The other names are the survey's, a judgement from reading. The reads a page needs are in the survey;
for booking, charges and wallet the present state is in `docs/architecture/pages-without-a-read.md` (`claude/pages-without-a-read`).

The four owners are 5's. The pages of group 5, and those 5's words did not name, were laid under the owner whose pieces they use most: a proposal; an owner who disagrees moves the line.

### modular: booking, building charges, wallet (9)

| Group | Page | Pieces | Opened today by | State |
|---|---|---|---|---|
| 2 | `/charges/unit/[id]` | *view-head*, dialog-form, *record-view*, row-actions | unit, account | begun: balance and lines (`charges-unit-page`) |
| 2 | `/usage` | notice, *record-view* | e2e/content, e2e/operator-home, usage | – |
| 3 | `/appointments/all` | *view-head*, *view-tabs* | all, document | document (`appointments-all`) |
| 4 | `/appointments/closed` | command-form, notice, row-actions | closed, readonly | – |
| 4 | `/appointments/settings` | *view-head*, command-form, notice, settings-form | readonly, settings | – |
| 4 | `/wallet` | command-form, *view-head*, notice | e2e/content, e2e/frame, e2e/money, wallet | – |
| 5 | `/charges` | *view-action*, dialog-form, filter-bar, *view-head*, notice, *record-view*, row-actions, *view-tabs*, wizard | charges, e2e/rent, lists | begun: lists and sums (`charges-lists`) |
| 5 | `/appointments` | board, dialog-form, filter-bar, *view-head*, notice, row-actions, slot-picker | appointments, readonly | – |
| 5 | `/charges/setup` | *view-head*, command-form, filter-bar, paste-import | e2e/rent | pinned (`charges-pages`) |

### the reports session ("Stop Bale messages from going out twice"), on the frame of 8ecf38d8a (9)

| Group | Page | Pieces | Opened today by | State |
|---|---|---|---|---|
| 3 | `/bazdid` | *view-footnote*, *view-range*, *view-tabs* | bazdid, drawing, e2e/bazdid, e2e/screens | switched on |
| 3 | `/bazdid/clicks` | *view-footnote*, *view-range*, *view-tabs* | bazdid | document (`report-frame`) |
| 3 | `/bazdid/devices` | *view-footnote*, *view-range*, *view-tabs* | bazdid | document (`report-frame`) |
| 3 | `/bazdid/live` | auto-refresh, *view-footnote*, *view-tabs* | bazdid, e2e/bazdid | switched on |
| 3 | `/bazdid/pages` | *view-footnote*, *view-range*, *view-tabs* | bazdid | document (`report-frame`) |
| 3 | `/bazdid/paths` | *view-footnote*, *view-range*, *view-tabs* | bazdid | stays by hand |
| 3 | `/bazdid/sources` | *view-footnote*, *view-range*, *view-tabs* | bazdid | switched on |
| 5 | `/sales/numbers` | *view-head*, notice, ranking-list, *record-view* | e2e/sales, numbers | – |
| 5 | `/bazdid/places` | *view-footnote*, map, *view-range*, *view-tabs* | bazdid | – |

### cell-design: record pages and what writes (25)

| Group | Page | Pieces | Opened today by | State |
|---|---|---|---|---|
| 1 | `/control` | *view-action*, dialog-form, *view-head*, row-actions | e2e/operator-home, home | switched on |
| 1 | `/shop/categories` | *view-head*, row-actions | e2e/shop, readonly | document (`screens-from-documents`) |
| 1 | `/shop/delivery` | *view-head*, row-actions | e2e/shop-orders | document (`screens-from-documents`) |
| 1 | `/shop/requests` | row-actions | e2e/shop | document (`screens-from-documents`, by cell-spec) |
| 1 | `/studio` | dialog-form, *view-head*, row-actions | page.test | pinned (`screens-from-documents`, by cell-spec) |
| 2 | `/shop/categories/[id]` | *view-head*, *view-action*, notice, *record-view*, revision-history | **none** | – |
| 2 | `/shop/delivery/[id]` | *view-head*, *view-action*, notice, *record-view*, revision-history | **none** | – |
| 2 | `/shop/products/[id]` | *view-head*, *view-action*, notice, *record-view*, revision-history | e2e/shop | – |
| 2 | `/shop/requests/[id]` | *view-head*, *record-view*, revision-history | **none** | pinned (`record-view-build`) |
| 2 | `/daftar/t/[table]` | *view-head*, *view-action*, *record-view* | daftar, e2e/daftar-table | in dev, switch off |
| 5 | `/crm/notice` | checklist, *view-action*, command-form, dialog-form, notice, wizard | e2e/notice, notice | – |
| 5 | `/` | card-grid, checklist, *view-action*, dialog-form, *view-head*, notice, ranking-list, *record-view*, row-actions | home, home-off | – |
| 5 | `/overview` | card-grid, checklist, *view-action*, *view-head*, notice, ranking-list, *record-view*, row-actions | e2e/bazdid, home | – |
| 5 | `/crm/import` | *view-action*, notice, upload, wizard | readonly | – |
| 5 | `/fleet/requests` | auto-refresh, card-grid, checklist, *view-action*, command-form, dialog-form, notice, row-actions | e2e/fleet-requests, e2e/operator-home, requests | – |
| 5 | `/crm` | board, *view-action*, copy-secret, dialog-form, *view-head*, notice, row-actions | crm, e2e/sales, queue, readonly | – |
| 5 | `/e/[type]/[id]` | *view-head*, *view-action*, conversation, dialog-form, notice, page-preview, proposal-review, *record-view*, revision-history, *view-tabs* | e2e/content, e2e/english, e2e/fleet-demos, entity | – |
| 5 | `/studio/[id]` | *view-head*, *view-action*, notice, page-editor, row-actions | **none** | – |
| 5 | `/guide/[id]` | *view-head*, lesson | e2e/guide, e2e/rent, guide | – |
| 5 | `/account` | *view-action*, command-form, copy-secret, language-switch, notice, *record-view*, row-actions, wizard | account, e2e/content, e2e/daftar-table | – |
| 5 | `/fleet` | card-grid, *view-action*, drill-down, notice, *record-view*, row-actions | e2e/fleet-care, e2e/fleet-demos, e2e/operator-home, fleet | – |
| 5 | `/inbox` | card-grid, *view-action*, diff-view, notice, *record-view*, row-actions | e2e/inbox, e2e/operator-home, page | – |
| 5 | `/content/week` | auto-refresh, calendar, dialog-form, *view-head*, notice, *view-range*, row-actions | publish | – |
| 5 | `/shop/orders/[id]` | *view-head*, *view-action*, dialog-form, notice, *record-view*, stepper, timeline | e2e/shop-orders | – |
| 5 | `/agent` | approval-card, conversation, *view-head*, notice, page-preview, side-panel | agent, e2e/answers, e2e/content, e2e/inbox | – |

### cell-spec: lists and forms (20)

| Group | Page | Pieces | Opened today by | State |
|---|---|---|---|---|
| 4 | `/shop` | card-grid, filter-bar, *view-head*, notice, search-box | e2e/shop, e2e/shop-orders, readonly, shop | – |
| 4 | `/shop/orders` | filter-bar, notice, row-actions, search-box | e2e/shop-orders, orders | – |
| 4 | `/shop/settings` | *view-head*, notice, *record-view*, revision-history, settings-form | e2e/shop-orders | pinned (`screens-from-documents`, by cell-spec) |
| 4 | `/e/[type]` | dialog-form, *view-head*, notice, row-actions, row-link, search-box | e2e/answers, e2e/content, e2e/daftar-table, e2e/fleet-demos, entity, status | – |
| 4 | `/guide` | row-link | e2e/guide, guide | – |
| 4 | `/outbox` | card-grid, *view-action*, notice, *record-view*, row-actions | e2e/content, outbox | – |
| 4 | `/colleagues` | *view-action*, copy-secret, dialog-form, notice, *record-view*, row-actions | colleagues, e2e/colleagues | – |
| 4 | `/mcp` | card-grid, command-form, copy-secret, notice, row-actions | mcp | – |
| 4 | `/crm/queue` | card-grid, dialog-form, notice, row-actions, settings-form | e2e/inbox, queue | – |
| 4 | `/end-users` | *view-action*, dialog-form, notice, row-actions, search-box | e2e/end-users, end-users | – |
| 4 | `/languages` | notice, *record-view*, toggle-list | languages | – |
| 4 | `/modules` | card-grid, *view-action*, dialog-form, notice, toggle-list | e2e/first-screen-requests, modules | – |
| 5 | `/sales` | command-form, copy-secret, dialog-form, filter-bar, *view-head*, notice, pager, row-actions, search-box, upload | e2e/patterns, e2e/sales, sales | – |
| 5 | `/plans` | card-grid, dialog-form, filter-bar, *view-head*, notice, pager, row-actions, *view-tabs* | e2e/plans, plans | – |
| 5 | `/settings/[group]` | *view-head*, notice, page-preview, revision-history, settings-form | e2e/first-screen-requests, e2e/guide, e2e/settings, notifyShop | – |
| 5 | `/channels` | conversation, dialog-form, filter-bar, *view-head*, notice, search-box, *view-tabs* | channels | – |
| 5 | `/translations` | *view-action*, notice, *view-tabs*, translation-editor | translations | – |
| 5 | `/files` | card-grid, *view-action*, copy-secret, dialog-form, *view-head*, notice, pager, quota-meter, *record-view*, row-actions, upload | e2e/content, files | – |
| 5 | `/daftar/query` | *view-head*, command-form, command-result, notice | daftar | – |
| 5 | `/daftar` | collapsible, *view-head*, row-link, search-box | daftar, e2e/content | – |

Notes:
- `/shop/categories`, `/shop/delivery`: G said "not yet" to 2826294b7 (`docs/answers-g.md` on `claude/g-answers`, five repairs; a test of the assistant was red). The branch has a newer head, 36278a1e0, that G has not answered. Two branches also made the empty and
  switched-off list in two ways; one is to be chosen.
- `/appointments/all` is two documents, ahead and past, and so has a neighbour, `/appointments/past`; with the switch off that address opens today's page on the past ones.
- **Hold each column of the page against the read.** `appointments.upcoming` lacked the last change, which `/appointments/all` shows; it was found by pinning the page, and is given now (fb9a0a4b8).
- `/bazdid/paths` stays by hand (`report-frame` 9b92ea2dc, a listed exception).
- `/charges/setup`: its pasted table needs a piece of its own, or the page stays by hand (`docs/handover/charges-pages.md` on `claude/charges-pages`).
- `/charges`, `/charges/unit/[id]`: that same page said two things stopped them. Both have been answered since: a read's fields carry their format (`NamedRead::of`), and a document can ask a module's read (`charges-pages` d43910188). A row with two actions of its own is still missing.
- `/wallet`, `/usage`: the kernel's own reads have not been begun; the price list waits for F.
- `/` and `/overview` are one screen, `SiteOverview`, so one document. `/` also draws the operator's home, which is a document already, and a small page for staff.

## Group 5: a piece of its own, or a view that already does it?

By reading the pages' code, not by trying. "Own" means one view with one document, which counts as from a document.

| Piece | Pages | Verdict |
|---|---|---|
| approval-card, diff-view, proposal-review | `/agent`, `/inbox`, `/e/[type]/[id]` | **One new view, three pages.** All show what a proposal would change, with yes and no; `ChangesetCard` is shared by two of them today |
| board, calendar | `/crm`, `/appointments`, `/content/week` | **One new view, three pages:** rows put in columns by a field (stage, provider, day) |
| slot-picker | `/appointments` | Own: a service, then who, a day, a time |
| upload, wizard (as an import), paste-import | `/crm/import`, `/charges/setup` | **One new view, two pages:** a table read in the browser, a fault for each line, then sent. What a line means stays with the module |
| upload (a picture or a file) | `/files`, `/sales` | One new view over the file picker that exists; one with the import's if its first step can be shared |
| wizard (steps) | `/charges`, `/crm/notice`, `/account` | No piece: a dialog-form, one after the other. If one of them cannot be, that page says so |
| checklist | `/`, `/overview`, `/crm/notice`, `/fleet/requests` | One new view for the first two (`OnboardingChecklist` exists); in the other two it is a form's yes/no fields |
| ranking-list | `/`, `/overview`, `/sales/numbers` | Exists: `bar-chart` or `data-table`, sorted. To be tried in pictures |
| pager | `/sales`, `/plans`, `/files` | Not a piece: "more" is a list's own. `data-table` has pages; reads that give a `next` need it to ask on |
| conversation | `/agent`, `/channels`, `/e/[type]/[id]` | One new view (`Conversation` exists) |
| page-preview | `/agent`, `/e/[type]/[id]`, `/settings/[group]` | One new view: a frame over a preview's address |
| quota-meter | `/files` | Exists: `stat-card`, with a bar if the founder misses it in the picture |
| side-panel | `/agent` | Exists: `list-detail` |
| drill-down | `/fleet` | Exists: `list-detail` |
| language-switch | `/account` | No piece: a settings form with one field |
| collapsible | `/daftar` | No piece: `view-section` with one new prop, closed at first |
| stepper, timeline | `/shop/orders/[id]` | One small view for the steps (`Stepper` exists). The timeline: the history of `record-view`, if the claims can stand in it; to be tried |
| map | `/bazdid/places` | Own (`ChoroplethMap` exists) |
| lesson | `/guide/[id]` | Own (`Lesson` exists) |
| command-result | `/daftar/query` | Own: a typed question and its table |
| page-editor | `/studio/[id]` | Own: one view, one document. A document gives nothing here but the frame |
| translation-editor | `/translations` | Own: two texts side by side, saved line by line |

**So the 26 names become 14 new views**: 7 that several places share (proposal, board, import, upload, checklist, conversation, preview) and 7 with one page each (slot-picker, steps, map, lesson, query, page editor, translation editor). The other names are views that exist, one new prop, or forms.
Shared ones first: proposal and board each free the hardest part of three pages. The five with a component already (map, lesson, steps, checklist, conversation) are the cheapest.

## Stay by hand

| Page | Why |
|---|---|
| `/dev-kit`, `/dev-kit/catalog`, `/dev-kit/catalog/[id]` | They show the pieces themselves, to developers |
| `/login`, `/setup` | Before sign-in: no read and no right to ask by |
- A counting column says a bare number where today's page says words (`/shop/categories`: «۱ ویژگی», «بدون ویژگی»). Proposed, not built, for F and G: on a data-table column, `{field, label, count: "text:…", none: "text:…"}`, where `count` holds `{n}` and `none` stands for zero; the words are the page's own, in its three languages. Until then that page's switch stays off.
