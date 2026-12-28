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

## What a screen from data can do today, and what it cannot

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

## What the branch builds

`/shop/tree`: a second route nobody is sent to (no menu entry, no link). Today's page is not touched.
The content is the module's own document `routes/shop/tree/screen.json` (one `list-detail` node), drawn by
`ViewTree`. The route keeps what ADR 0670 calls the frame: header, «کالای تازه», module-off, failed, waiting and empty
states, and the category select. The route also narrows what the read gives (`source.ts`): six columns, newest first,
category names, price words. **Those three are code, not data**; each is a row in the table above.

## For F: names and abilities that are not in `dev`

Nothing was added. No new name in `karb_core::sdk`, no stored shape, no library.

1. A module's dashboard read (sdk door beside `source`), and a dashboard side that needs no code per read.
2. A module's view (`ModuleBuilder::view`), if a product card is a module's own view.
3. A module's screen document and its place, given with the module's one registration.
4. `list-detail` props: columns, sort, row link, new link, search label and hint, empty title, text and action.
5. Column kinds: image, money, reference with title, boolean with two named values and a tone.
6. A records-as-cards view.
7. A total count in a records read.
8. `on` in a screen document (kernel).
