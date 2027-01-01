# The dashboard's pages, drawn from documents: who, what, and where each stands

The order: every page that can be, none left half done. 68 pages: 63 here and the ones that stay by hand (below). Whoever finishes a step on a page changes its line here in the same commit.
Based on the [survey of 28 December](2026-12-28-dashboard-pages-from-documents.md). **Brought up to date 31 December, about 23:00 UTC**, against `dev` 3f7c3438d.

## Where it stands

The State column below says it; the ten of “Stay by hand” have left that table.

## A page's way

1. Today's tests first: data, waiting, empty, failed, no right, module off. Commit: pinned.
2. The document, with the same tests green and **unchanged**.
3. G reads it.
4. Old beside new, phone and desktop, light and dark, in rounds of ten for the founder.
5. Into `dev` by 1; the switch goes on, then the old drawing goes out.

## The pages

One line per page. **Holder**: who has it now; on a line with `–`, whose list it stood in, not that anybody works on it. A branch name without `claude/` before it has it. `ui-3-join` was read at 62982a7d0.

| Page | Holder | State | Branch | Before its switch goes on |
|---|---|---|---|---|
| `/bazdid` | reports | **on** | dev |  |
| `/bazdid/live` | reports | **on** | dev |  |
| `/bazdid/sources` | reports | **on** | dev | (later: sums past 200 sources on the server, G) |
| `/control` | cell-design | **on** | dev |  |
| `/daftar/t/[table]` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/shop/categories` | cell-design | in dev, off | dev | stays off: today’s page words the count («۲ ویژگی»), the drawn one says a bare number; no new field-schema key for one sentence |
| `/shop/categories/[id]` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/shop/delivery` | cell-design | in dev, off | dev | stays off: in Portuguese the drawn table says “Desligado” where today’s says “Desativado”; the word is shared and is not changed |
| `/shop/delivery/[id]` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/shop/products/[id]` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/shop/requests` | cell-design | in dev, off | dev | stays off: its recorded 360px light picture is 12px shorter drawn |
| `/shop/requests/[id]` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/appointments/all, /past` | cell-design | branch, off | `ui-3-join` | G yes; join reaches dev; founder’s look |
| `/appointments/closed` | cell-design | branch, off | `ui-3-join` | G’s three done in 6c0292f31; join reaches dev; founder’s look |
| `/appointments` | cell-design | branch, off | `ui-3-join` | G yes (off); join reaches dev; founder’s look; first visit ~120 KB heavier on (measured before `views-by-address`) |
| `/bazdid/pages` | reports | branch, no switch | `ui-3-join` | goes live with the join: founder’s look first; G yes |
| `/bazdid/clicks` | reports | branch, no switch | `ui-3-join` | goes live with the join: founder’s look first; G yes |
| `/bazdid/devices` | reports | branch, no switch | `ui-3-join` | goes live with the join: founder’s look first; G yes |
| `/bazdid/paths` | reports | branch, no switch | `ui-3-join` | goes live with the join: founder’s look; G on `entries`/`exits` (no verdict found) |
| `/bazdid/places` | reports | branch, no switch | `ui-3-join` | goes live with the join: founder’s look; G’s verdict on the built page (none found) |
| `/sales/numbers` | reports | branch, no switch | `ui-3-join` | founder said yes to the pictures; G yes; join reaches dev |
| `/charges (+ /expenses, /leases)` | modular | begun, off | `ui-3-join` | not whole: «پرداخت شد», «ماه تازه», «هزینهٔ تازه», «برگشت» wait for `x-once` (F); reminder, new and edit lease; phone rows twice as long |
| `/charges/unit/[id]` | modular | begun, off | `charges-unit-page` 8e67fa143 | not whole: «افزودن مبلغ», «برگشت» wait for `x-once` (F); put-back mark; phone rows; after the lighter loading |
| `/charges/setup` | cell-design | branch, off | `ui-3-join` | G yes; join reaches dev; founder’s look |
| `/content/week` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch; the head is the document’s now, so the gallery preview has no planning button |
| `/crm` | cell-design | branch, off | `ui-3-join` | G yes (off); toman before the currency is known on a euro site (`crm-currency`, G yes); join reaches dev; founder’s look; first visit ~120 KB heavier on (measured before `views-by-address`) |
| `/crm/import` | cell-design | branch, off | `ui-3-join` | G yes; join reaches dev; founder’s look |
| `/crm/queue` | cell-design | branch, off | `ui-3-join` | G yes (off); join reaches dev; founder’s look |
| `/modules` | cell-design | branch, off | `ui-3-join` | G yes (off); join reaches dev; founder’s look |
| `/shop/orders` | cell-design | branch, off | `ui-3-join` | G yes (off); join reaches dev; founder’s look |
| `/guide` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/outbox` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/translations` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/daftar` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/daftar/query` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/mcp` | cell-design | branch, off | `mcp-screen` 981293a15 | Persian names for types and program calls (the read gives ids); G; join; founder saw the pictures: fine |
| `/studio` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch; a person without the right no longer sees the button |
| `/shop/settings` | cell-spec | branch, off | `shop-settings-document` | G; founder’s look: buyers’ details line stands above the form |
| `/colleagues` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/crm/notice` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch |
| `/end-users` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/files` | cell-spec | branch, off | `files-document` | G; join reaches dev; founder’s look; without `storage:write` the upload button is not drawn |
| `/fleet` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch |
| `/fleet/requests` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch |
| `/languages` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/ (site) and /overview` | cell-design | – |  |  |
| `/plans` | cell-design | branch, off | `pages-last` | G tries it; then switched on with the others of this branch; a person without `plans:write` no longer sees the button |
| `/sales` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/settings/[group]` | cell-spec | – |  |  |
| `/shop` | cell-spec | branch, off | `shop-document` | G; join reaches dev; founder’s look |
| `/usage` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/appointments/settings` | cell-design | on in claude/switched-on | claude/switched-on | nothing; goes up behind ui-3 |
| `/wallet` | modular | branch, on | `wallet-on` | join reaches dev (G: the same, 69 of 69, 1 January 2027, `docs/answers-g.md`) |

- `/` and `/overview` are one screen, so one line: the table has 62 lines for 63 pages. `/` also draws the operator's home (a document already) and a small page for staff.
- `/shop`: an old trial stands on `claude/ui-count-06-shop-list` (28 December), on another base; counted as nothing yet.
- `views-by-address` (lighter first visit) is in `ui-3-join`. The weight with a switch on was last measured before it: measure again before any switch.
- **Hold each column of the page against the read** before the founder looks.

## Weight, and the founder's round

Measured on `claude/pieces-own-words` dc3da01b6 (the six pages with `own-words` inside): JavaScript gzipped, in KB. **First**: the address opened directly. **Second**: reached from a page already open (from `/languages`; `/languages` from `/usage`), with the switch in the same position for both.

| Page | First, off | First, on | Second, off | Second, on | Today beside drawn |
|---|---|---|---|---|---|
| `/languages` | 225 | 279 | 2 | 2 | ready: the same |
| `/usage` | 295 | 325 | 73 | 48 | ready: the same |
| `/end-users` | 249 | 280 | 26 | 3 | ready: the same |
| `/sales` | 246 | 297 | 23 | 20 | ready: the same |
| `/colleagues` | 226 | 281 | 4 | 4 | ready: the same |
| `/appointments/settings` | 264 | 315 | 41 | 38 | ready: the same |

The extra on a first visit, 30 to 55 KB, is paid once: a second page is no heavier with the switch on, and sometimes lighter. The pictures are with cell-design.

## Question for F

`view-action`'s `icon` is a closed list of six in its schema (`plus`, `pencil`, `chevron-end`, `phone`, `calendar`, `trash`), and `/sales` needs `chart`, `columns`, `table`. **May `view-action` take any icon of the kit's own list (`design/icons/icons.json`) instead, held against that list, so that no page adds a word for an icon again; or is each icon a word of the language, to be said one by one?**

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

The test `web/dashboard/src/lib/screens/handPages.test.ts` keeps this list, with the pages still waiting for their document: a page with neither a document nor a line there turns it red.

Ten pages by F’s ruling (docs/answers.md 036b5e084), with G’s reasons (docs/answers-g.md 139097c4e). The list is closed: an eleventh only by asking.

| Page | Why |
|---|---|
| `/account` | password, phone code, devices, chat code: as `/login`, no place for a document to put together |
| `/agent` | a conversation, with proposals beside it |
| `/channels` | a list of talks and one open beside it. **Until** receiving messages arrives |
| `/e/[type]` | one frame for every record type; title, line and guide come from the type, and a new type needs no new page |
| `/e/[type]/[id]` | the same frame; for a page it is also the editor, with talk and preview |
| `/guide/[id]` | thirty lines around one lesson, and the lesson is data already |
| `/inbox` | the title holds a number no document can say; each card is a decision with its own preview |
| `/shop/orders/[id]` | which button stands there follows from the order’s state and its money: the shop’s rules, not words |
| `/studio/[id]` | a page editor |
| `/` | the site’s name as its title needs no new word now; **until** the home can be arranged by a person (`/overview`’s body is a document already) |
| `/dev-kit`, `/dev-kit/catalog`, `/dev-kit/catalog/[id]` | They show the pieces themselves, to developers |
| `/login`, `/setup` | Before sign-in: no read and no right to ask by |
- A counting column says a bare number where today's page says words (`/shop/categories`: «۱ ویژگی», «بدون ویژگی»). Proposed, not built, for F and G: on a data-table column, `{field, label, count: "text:…", none: "text:…"}`, where `count` holds `{n}` and `none` stands for zero; the words are the page's own, in its three languages. Until then that page's switch stays off.
