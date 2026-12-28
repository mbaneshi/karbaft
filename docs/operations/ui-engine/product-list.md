# The shop's product list as a screen from data (UI_ENGINE.md, point 8 "C")

Base: `dev` `67052936f`. Branch `claude/ui-product-list`. The shop's side.

## Where this starts

Not counted again here, only used:

- `claude/ui-count-06-shop-list`, `docs/operations/ui-count/06-shop-list.md` (cell-design): the list drawn from a
  tree over `daftar.browse` gives a working table (search, paging, row detail, create), not today's page.
- `claude/ui-count-03-pages`, `00-pages.md`: `shop` is class C (grid of photo cards from a read; search and category
  filter; products with photo, category name and badges, drafts included).
- `claude/ui-count-04-programme`, `04-programme.md`: six things are missing for "a module's page from data"
  (a module cannot declare a view or a dashboard read; each read needs dashboard code; the list of screen documents
  is fixed; no action in a document; a tree has no shared request or retry).
- Platform audit, `claude/ui-count-10-repairs` (`10-repairs.md`): the visits overview and the table page drawn from
  their documents, the shared table's narrow layout repaired. Not in `dev`. No separate audit page on "screens from
  data" was found on the remote branches beyond the `10-*` files.

## Today's page (`web/dashboard/src/routes/shop/+page.svelte`)

Shows: the header with the guide line and «کالای تازه»; a search box (runs on the server, 300 ms after typing) and a
category select (narrows what was loaded); «۶ کالا» or «۲ از ۶ کالا»; a note above 1,000 products; one card per
product with its first photo, name, category name, price in the site's currency («تماس بگیرید» for zero),
«موجود / ناموجود» and «منتشرشده / پیش‌نویس» badges; newest first.
Does: a card opens the shop's own editor (`/shop/products/<id>`), «کالای تازه» opens the same editor empty.
States: module off, failed with retry, waiting, no product yet (with a button unless read-only), nothing matches
(with "show all").

## What a screen from data could do on `dev` (first step, before this branch's kinds)

| Part | With what is in `dev` | Missing | Smallest thing that would close it |
|---|---|---|---|
| Read | `daftar.browse` over `shop_shop_product`: every field is visible to who may read the type; keyset pages; server search; sort by a column | The document names a storage table; the read gives no category names, only ids; no read of "the shop's products" by a module name | A module declares a dashboard read (a `ModuleBuilder` door to `view::register_read`) with a generic dashboard side |
| Table | `list-detail`: a table that becomes cards when narrow; a row opens a sheet with fields, history and the form | No choice of columns, their order, or the first sort: all 17 columns, oldest first | A `columns` and a `sort` prop on `list-detail` |
| Cards with a photo | Nothing draws records as cards; `data.photos` is JSON text | An image column and a card shape | A column kind `image`, or a record-card view |
| Price, words for yes and no | Grouped number; «بله / خیر» | Currency, words for zero, named values with a tone | Read the schema's `x-money` in the table; a label pair for a boolean |
| Filter by category | The table's generic filter, on the raw id | A ready choice of categories | A reference column that shows titles and filters by choice |
| Search | `list-detail`'s box, label «جست‌وجو», searches name, code, description and the JSON fields | Its own label and hint | `label` and `hint` props |
| Count | none | «۶ کالا», «۲ از ۶» | A total in the read's answer |
| Action (name of a command) | The sheet's form saves and deletes by `shop_product.update` / `.delete`, the record's create by `.create` | A document cannot name a command (`check_view` refuses `on`); no row link and no "new" address, so the shop's editor is not reached | `on` in a screen document (a kernel change), or a row-link pattern prop |
| Empty | The table's generic "no rows" and "no match" | Title, text, button | `emptyTitle`, `emptyText` props and an action |
| Loading, error | The tree's own skeleton, the table's own error with retry | One state for the whole screen | Already listed in ADR 0670 "What waits" |
| Where the document lives | A file the route imports | The kernel check (`crates/server/tests/screens.rs`) reads only `lib/screens/` | The check also reads `routes/*/` screen files, or a module hands its documents to the server |

## What the branch builds (second step: column kinds and cards)

`/shop/tree`: a route nobody is sent to (no menu entry, no link). Today's page is not touched and **stays**: it is
replaced only when all six points below are gone, and three are not.

- **Kinds come from the record's schema** (`data/kinds.ts`): a picture (`x-widget` `image`, `image_file`, or a list
  of objects holding one), money (`x-money`), a reference by its title (`x-ref`), a yes or no with the field's two
  words (`x-labels`). Nothing in them names a module or a field.
- **Cards are a mode of the same list**: `list-detail` `layout: "cards"`. Columns, search, filters, pages, loading,
  empty and error are the table's; only the rows are drawn by `data/RecordCards.svelte`. A list with no picture
  column has no picture area.
- **The document is data only**: `routes/shop/tree/screen.json` says the list, its table and `layout`. `source.ts`
  (63 lines) is gone; **no line in the route shapes data**. `+page.svelte` (69 lines) is the frame: header and guide,
  module off, failed, waiting, no product yet, and a read-only provider on a read-only site.
- The document does **not** say which columns in which order: that needs the `columns` prop, which is the platform
  audit's. Until then the columns are all of the table's, in its order; a card shows the title and those with a kind.
- **Second list**, to show the same code on another module: `/appointments/tree` (who takes bookings: photo, branch,
  active).

The shop module's two yes-or-no fields gained their words (`x-labels`): «موجود / ناموجود»,
«منتشرشده / پیش‌نویس».

## The six points from the first step

| Worse than today | Now |
|---|---|
| 1. No photos in the list | **Gone** |
| 2. Stock and draft do not stand out (no words, no tone) | **Not gone**: the words are there, the tone is not. No schema keyword says a tone |
| 3. No «۶ کالا» count | **Not gone** (the total is not this step's) |
| 4. Category filter needs typing | **Gone**: a ready choice above the cards, and one each for stock and published |
| 5. A product does not open in the shop's editor | **Not gone** (the row link is the platform audit's) |
| 6. The guide line speaks of cards that are not there; the guide card is missing | **Gone** |

### Also worse than today

- Oldest first, not newest first (the first sort is the platform audit's).
- A price of zero reads «۰ ریال», not «تماس بگیرید»: no keyword says words for zero.
- «کالای تازه» is the list's own «افزودن کالا», which opens the generic form (slug and code by hand), not the shop's
  editor. The "new" link is the platform audit's.
- Three filter choices and two tool buttons stand above the first product on a phone.
- No search hint; the label is «جست‌وجو».
- The two shared faults stay: after «ویرایش» the focus is on «افزودن مورد», and after a save and Escape on the body.

## Pictures (made-up data, mocked API)

In each product pair, **left is today, right is new.**

- 360 px, light pair then dark pair: [full](product-list-360-full.png), [empty](product-list-360-empty.png)
- 1280 px, light above dark: [full](product-list-1280-full.png), [empty](product-list-1280-empty.png)
- New page only: [a row's sheet, and a category chosen](product-list-actions.png)
- Second list, full then empty: [360](product-list-second-360.png), [1280](product-list-second-1280.png). **On a real
  server it does not look like this**, see below.

Old and new, both widths, both modes, full and empty, and the second list: axe found nothing, no sideways scroll.

## By keyboard (Tab presses, counted in the browser)

| Step | Today 360 / 1280 | New 360 / 1280 |
|---|---|---|
| from the top to search | 10 / 22 | 10 / 22 |
| to "new product" | 8 / 20 (before search) | one after search |
| to the first product | 2 after search (category, card) | 7 after search |
| open and edit | Enter on the card: the editor | Enter: sheet; Tab, Enter: form |

All of it works without a pointer; the choices open and pick with Enter and the arrows.

## Checked on a real server (a `karb` built from this branch, `mobile-shop` and `dental` sample data)

At 1280 light and 360 dark: 12 product cards with their photos, category titles, prices and words; each of the three
choices sends an `eq` filter (the category by id, the others as true or false) and the server narrows by it; search;
"nothing found"; the row's sheet; no failed request, no sideways scroll. A list of another table (delivery methods,
through a temporary route not kept) showed money and yes-or-no cards.

**The second list is not usable on a real server.** `daftar.browse` masks every field of a record that does not list
it in its audit values: a provider's name, photo, branch and state are all «پوشیده», so its cards say only that and
there is nothing to choose by. Posts and FAQ items are visible but have only a yes or no; customers are masked like
providers. A module list as a screen needs a read that follows the record's own read permission (as `/v1/entities`
does), or a declared decision per field. Products work because the shop lists all its fields.

## Shared lines touched (to order with the platform audit's work)

| File | What |
|---|---|
| `patterns/ListDetail.svelte` | 4 imports; the `layout` prop (name and type); `drawn = kindColumns(...)`; `ColumnChoices` and the `cardRows` snippet before the table; `columns={drawn.columns}` and `drawRows=` on `DataTable`; in the detail list `drawn.columns` and one `KindValue` branch |
| `data/DataTable.svelte` | 2 imports; the `drawRows` prop; one branch that calls it in place of the table; a `KindValue` cell branch; a `Select` of choices in the filter editor |
| `data/table.ts` | `TableColumn.show`; two operator cases; a filter chip shows the choice's words |
| `view/adapters.ts` | `layout` passed through |
| `crates/server/src/views/list-detail.json` | the `layout` property |

Not touched: `columns`, `sort`, row and new links, search label and hint, empty texts, the focus code.

## Not checked

No real phone and no screen reader; no English or Portuguese pictures (three words were added to their name files);
the other browsers of the full suite (chromium only, 987 passed, no reference picture changed; the last change after
that run, hiding an empty picture area and the masked title in the cards, was checked on the real server).

## Draft names, and what is missing: for F

Nothing goes into `dev` before F reads these. No new name in `karb_core::sdk`, no stored shape, no library.

Drafts: `list-detail` prop `layout` (`table`, `cards`; absent: the old plain table); in the dashboard `TableColumn.show`
(`image`, `money`, `reference`, `yesno`), `DataTable.drawRows`, and the files `kinds.ts`, `references.svelte.ts`,
`KindValue.svelte`, `RecordCards.svelte`, `ColumnChoices.svelte`.

Questions and gaps:

1. `x-labels` is declared "per enum value" (`crates/core/src/definition.rs`). The branch reads it on a boolean, yes
   first. No new name, but a wider meaning of one: F's to allow, and then that line of the vocabulary should say so.
2. **A tone** for the two words needs a new keyword (for example `x-tones`) in the closed vocabulary: a kernel change,
   not made. **Words for zero** need the same.
3. A title for a referenced row is read from that type's list (up to 1,000 rows); past that the id shows.
4. A read for a module's list that does not mask what the viewer may read (above).
5. Still others': `columns`, `sort`, links, texts, focus (platform audit); module read, view and screen document,
   total, `on` (F, then the founder).

## Trial: the module declares its own read (branch `claude/ui-module-read`, not for `dev`)

**For the session that leads point C (`modular`):** `m.dashboard(Dashboard { screens, reads, views })` is built and
used by `shop` and `appointments`; take it or change it from here. It is one question for the founder together with
the page, so no commit carries a `Raises:` line and the guard numbers are not edited.

- A read is a name, a label, a record of the module, a `Find` (READ-SHAPE.md's; only `Find`, not `Records` or `Hook`)
  and the fields a caller may narrow by. `GET /v1/dashboard` gives screens and reads; `GET /v1/reads/{name}` answers,
  and counts only with `count=true` («۵۰۰۰ کالا», «۱۶۶۴ از ۵۰۰۰ کالا»).
- **Right:** the route calls the same `readable` function as `/v1/entities`, before it looks at the request, and the
  same `ref_titles` gate. There is no field-level restriction in `/v1/entities`, so none is applied here: who may read
  the record gets all of `data`. Narrowing is limited to the declared fields, values are bound, the order is the
  module's. `daftar.browse` is unchanged and still masks. Tests: `crates/server/tests/dashboard_reads.rs`. Seen on a
  running server with a role that reads products only: products whole, providers, their count and search: 403.
- Added to each item beside what `/v1/entities` gives: `created_at`, `updated_at`.

### Cost (release build, one machine, 5,000 products, page of 25)

| Request | SQL statements | Median |
|---|---|---|
| read | 6 | 10 ms |
| read with count | 7 | 11 ms |
| narrowed (filter or search) with count | 8 (two counts) | 4 to 17 ms |
| `/v1/entities`, same page size | 6 | 2 ms |

All 200 pages walked in 1.9 s: 5,000 rows, none twice. Order by `created_at` scans and sorts the table (no index),
as does each count. The whole page `/shop/tree`: 17 requests, 95 statements, first card in about 250 ms; `/shop`
today: 16, 92, about 580 ms (it loads 1,000 products).

### What it takes in the kernel

`WAYS_TO_REGISTER` 16 to 17. `SDK_NAMES` 93 to 96 (`Dashboard`, `DashboardRead`, `Find`). Core 337 lines more
(`records.rs` 228, `dashboard.rs` 46, `view.rs` 41, `module.rs` 18, `lib.rs` 2, `sdk.rs` 2). Lines in a circle of
areas 17942 to 18001. One rule changed: a view of rows may bind a module's read of records.
Failing only because of these numbers: `architecture` (`f20_core_stays_within_its_line_budget`,
`the_kernel_circle_may_only_shrink`), `debt_guard` (`the_sdk_may_only_shrink`, `the_ways_to_register_may_only_fall`).

### Seen and left

- `views` in `Dashboard` is registered but no module uses it and nothing draws it.
- Without the right to a referenced record (categories), a card shows the id.
- The providers page tells a user without the right that the module is off (the menu's module list leaves it out).
- `count` is a new prop of `list-detail` (draft name).

## After F's answers, and the picture review (same branch)

- `layout: "table" | "cards"` approved: as it was.
- **`x-labels` of a yes or no holds wording keys:** `{"true": "shop.in_stock", "false": "shop.out_of_stock"}`, also
  `shop.published` / `shop.draft`. The record's schema and the API keep the keys; `GET /v1/dashboard?lang=` gives the
  words. They are in the shop's wording (Persian, Arabic, English) and `wording_pt.rs` (Portuguese); no language
  counter moved. `dev`'s wording table is still key to three languages: move them when the language-first table
  lands. The vocabulary check accepts an object on a boolean only; enum `x-labels` lists are as they were.
- **«تماس بگیرید» for no price:** the rule is in the shop's screen document,
  `"zeroWords": {"data.price_rial": "shop.ask_price"}`. The money column knows nothing of it. It needed one new
  `list-detail` prop, `zeroWords`: a draft name, F's to keep or strike (without it the point stays open). The card and
  the row's sheet say it; the edit form and stored values are unchanged.
- **Cards only where most records have a picture** (`layout: "cards"`): decided from the unnarrowed first page;
  otherwise plain rows without the picture column, as the providers without photos now are. A list that names no
  `layout` is as before: changing that would change other tables.
- **The sheet** (lists with a `layout`) leaves out empty rows. `id`, `version` and `updated_at` are not columns of a
  module read. «نشانی» (the slug) stays: the schema does not mark it read-only.
- **Filter choices** stand in one row of equal columns.

## Joined with the platform audit's list parts (`claude/list-page-parts` c60de946b)

`columns`, the header's "new", the row and "new" links to the shop's editor, the search words, the empty-list step and
the tools button that counts filters on a phone («فیلتر و ستون‌ها (۱)») are theirs and are used as they are. `sort` is
not set: the module's read has its own order, newest first. Their `list-detail` props had no English or Portuguese
names (`english_names` failed on their head); ten were added to each file.

### The tone, on the record

    "x-labels": {"true": "shop.in_stock", "false": "shop.out_of_stock"},
    "x-tones":  {"true": "good", "false": "attention"}

`x-tones`: per value, `normal`, `good` or `attention`; a value not named is `normal`. Never a colour: the kit maps
them to its badge tones. Built for a yes or no only; an enum would be keyed by its value (not built), and no screen can
switch tones off (not built). `published` is `{"true": "good"}`, as today's page colours it.

### For `modular`: names

Keep using this trial form until yours exists; nothing is renamed here. F: no `views` (the field is unused: drop it);
the named read is a thing of its own that public pages could also use, so its name should not carry "Dashboard"
(here `DashboardRead`, `dashboard_reads()`, `GET /v1/dashboard`); `Find` belongs with `Records` first.

### Guards, on the joined tree

Failing, numbers not edited: `architecture` (`f20_core_stays_within_its_line_budget`: 43665 of 43302,
`the_kernel_circle_may_only_shrink`: 18001 of 17942), `debt_guard` (sdk 96 of 93, ways to register 17 of 16),
`definition` (`every_keyword_is_listed_once_and_starts_with_x`: 28 of 27, `x-tones`), `leaves_map`
(`core/dashboard.rs`, `core/records.rs`, `server/api/reads.rs` stand in no row of `LEAVES.md`).

### Second round of picture verdicts

- **No id is ever shown** for a referenced row, in a card, a table cell, the row's sheet or its history: without the
  right to it (or past the 1,000 titles that are read) the place is empty.
- **Beside the search: two ready choices**, the first two of the screen document's `columns` that have known values
  and a declared filter (for the shop: category, stock). The third is under «افزودن فیلتر». The two is `list-detail`'s
  own number, the same for every list; which two is the document's.
- At 360 the category is the first thing the tools button opens. Visible without it is not said by any property.
- «نمایش همه»: the empty-search state has its button (it clears the search and the filters), in other words than today.

**For F, with `zeroWords`: what a screen document cannot say today (none of these is added)**

- `filtersInSight`: which filters stay in sight on a phone (the shop: category); doctors (branch), orders and
  requests (state).
- `newLabel`: the words of the "new" button («کالای تازه»); doctors, orders, requests.
- `noMatchText` / `noMatchAction`: the words of "nothing matches" and its button («نمایش همهٔ کالاها»); the same three.

### Pictures (a real server, `mobile-shop` and `dental` sample data)

**Left is today, then new.**

- [360: today, new, new with the tools button opened](module-read/before-after-360.png), [1280](module-read/before-after-1280.png)
- [360: nothing found today, nothing found new, no product yet, a user without the right to categories](module-read/states-360.png),
  [1280](module-read/states-1280.png)
- Above 1,000 products (1,012): [360](module-read/over-1000-360.png), [1280](module-read/over-1000-1280.png). Today
  loads 1,000 and says so; the new list pages on the server, counts all and has nothing to say.

A product with no price is among the first cards («تماس بگیرید»); the first has «ناموجود».

### Still unlike today's page

- «افزودن کالا» where today (and the guide) says «کالای تازه».
- At 360 the category choice is one tap further.
- At 1280 the stock choice and two tool buttons share the search's line besides the category.

### The full server suite on the joined head

All 188 test programs and the unit tests, features `mcp,charges,content,channels`, in batches: 1,914 passed and 7
failed in the first run, 2 ignored.

- **Fixed:** `role_reads` and `roles` (6): `GET /v1/dashboard` told a person with no right the names, records and
  filters of every module read. It now gives only the reads of records the caller may read, their screens and their
  words; `/v1/reads/{name}` has its row in both role tables. Re-run green.
- **Left red, for the one who decides:** `api_contract` (`a_changed_input_moves_the_version`). The input schema of
  `shop_product.create` and `.update` carries `x-labels` and `x-tones`, which changed: the test asks for a new
  `API_VERSION` and a new `api_contract.json`. What a program sends is unchanged. The other side of the same change: an
  agent now reads wording keys there, not «موجود / ناموجود».
- **Count and listing tests (`karb-core`), numbers not edited:** the two of `architecture`, the two of `debt_guard`,
  `definition` and `leaves_map`, as named above.

