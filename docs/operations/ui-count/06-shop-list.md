# Interface count 6 of 10: the shop's product list (#670)

1. The tree draws a working table of products (search, paging, row detail, create) with today's views; it does not draw today's page.
2. Nothing on a card comes out of the tree: no card, no picture, no money, no stock or published badge, no category name.
3. The page is one `list-detail` node: the document is 17 lines, today's `routes/shop/+page.svelte` is 177. The route still needs 36 lines to feed it.
4. The biggest gaps are in the `list-detail` view (which columns, order, cards, empty state) and in what the read says about a column (image, money, reference).
5. Also found: today's search hint says «name or code», but searching a code finds nothing; the tree's search finds it.

| Part | Drawn from the tree | What is missing, exactly | Where it would go | Other pages that probably need the same |
|---|---|---|---|---|
| Header (title, line under it, guide, new button) | no | The route keeps the header (ADR 0670, decision 3); no view draws a page header with actions | list | almost every screen (68 route pages) |
| Search | partly | Works over `daftar.browse`. No prop for the label or the hint | list | 5 pages have their own search box |
| Filter by category | partly | Only the generic «add filter» on a column; the category is a raw id, so the owner would have to type an id. The read gives no reference or titles for `data.category`; no prop shows a ready choice | read, list | 4 pages have a filter row |
| Row (the card) | partly | Table rows, not cards: no view draws records as cards. All 17 columns show (id, version, search_key, who); no prop for columns, their order or the sort (tree: oldest first; today: newest first) | list | cards: 1 page today; columns and sort: the 10 pages with a record list |
| Picture | no | `data.photos` prints as JSON text. No column kind «image» (first of a list of `{image, alt}`) and nothing draws one | read, list | 2 to 4 (guess) |
| Price | partly | A grouped number with no currency; a price of 0 would show as 0, not «تماس بگیرید» (not looked at). No column kind «money», no words for zero | read, list | about 5: orders, delivery, charges, plans, wallet |
| Stock | partly | «بله / خیر» in a column, not «موجود / ناموجود» with a tone. No way to name a boolean's two values as a badge | list | many (30 route files use a badge) |
| State (published, draft) | partly | The same as stock | list | the same |
| Action | partly | A row opens a sheet with every field and the generic form; «افزودن کالا» runs `shop_product.create`. Neither opens the shop's own editor (`/shop/products/…`): no view takes a row link or a «new» address, and `check_view` refuses `on` on a view node. The generic form was not tried with photos | list (a link pattern), or kernel if done as `on` | most lists that have their own detail page |
| Paging | yes | Pages of 25 with next and previous. No «N products» line (today shows all, up to 1,000, and counts them) | read, list | the shop screens at least |
| Waiting | partly | The route's skeleton, then the table's own. The route still loads the products for its empty state, so they are asked twice; a tree has no whole-screen state (ADR 0670, «What waits») | list (renderer) | every screen on the tree |
| Empty | partly | With no products the route draws today's empty state. «No match» is the table's generic one: no title, text or «clear filters» prop | list | every list |
| Error | partly | The route draws a failed first load; the table draws its own for rows. Not tried | nothing found | — |

## Notes

- The document names the table by its storage name, `shop_shop_product`; no read gives «the shop's products» by a module name.
- The counts in the last column come from searching `routes/` by component and class name. They are estimates, not a reading of each page.
- To try it: `localStorage.setItem('karb.screens.tree', '1')`, then open `/admin/shop`. The switch is off by default.
- On this branch: `screens/shop-list.json`, the tree path in `routes/shop/+page.svelte`, and the counts in the two screen tests. Not for merge.
- Checked: dashboard unit tests 1880 passed, `svelte-check` clean, `cargo test --test screens` 5 passed. Browser suite not run.

## Pictures (made-up products; left today, right tree)

![1280 wide](06-shop-list-1280.png)

![360 wide](06-shop-list-360.png)
