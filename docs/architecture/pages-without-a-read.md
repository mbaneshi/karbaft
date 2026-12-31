# Which pages need a named read, and which only a record type

31 December 2026, by modular, for cell-design and F. On `claude/dashboard-sales-numbers` (`39c318c38`). For the pages of shop, charges and appointments in
`docs/operations/2026-12-28-dashboard-pages-from-documents.md`: what each reads today was taken from its code, and the two routes were asked in a running program.

## The answer

**The shop needs no named read.** The nine reads the survey names in groups 1 and 2 (`shop.categories`, `shop.delivery-methods`, `shop.requests`, the four single ones and their
revisions) are each one record type, asked today at `GET /v1/entities/{type}`, `/{id}` and `/{id}/revisions`. A document should name the record type. A named read would be worse:
it has no pages, no search and no order, it cannot give a field that is itself a list (a category's attributes), it does not know which titles of other records this person may see,
and history is the event log's, not the module's.

**A named read is for what is counted or put together**: eight in the three modules, all of which exist today as reading commands.

| Module | Pages | Need only record types | Need a named read |
|---|---|---|---|
| shop | 11 | 11, one of them with a filter (below) | none |
| charges | 3 | `/charges/setup` | `/charges/unit/[id]`: unit account · `/charges`: month, expenses, leases that end |
| appointments | 4 | none wholly; `/closed` and `/settings` for most of what they show | `/all`: upcoming · `/closed`: day · `/settings`: hours · `/`: day, upcoming, free slots |

## How a document names a record type: two ways, measured

Asked for all 22 record types of the three modules, by the owner and by a person without the right:

| | `daftar.browse` (declared today) | `/v1/entities/{type}` (what the pages use today; no read names it) |
|---|---|---|
| Person with `<type>:read`, nothing stored | 200, empty | 200, empty |
| Person without it | 403 | 403 |
| **Module switched off** | **200, the rows** | 404, `module.disabled` |
| **Fields about a person** | **masked, each opened one by one**; all fields of a booking, a provider, a branch and an order | as stored |
| Titles of the records it points at | no, a link by key | yes, those the person may read |
| Filter by a column | yes | no, only a search |

**So `daftar.browse` is right for the data browser and for `shop_category`, `shop_delivery_method`, `shop_product` and `charges_unit`, which have nothing masked. For the others it would change
what an owner sees:** the list of purchase requests would hide who asked, and a branch its own name.

**Proposal:** two reads declared once in `crates/server/src/views.rs`, for all modules, over the routes that exist: `entities.list` (`GET /v1/entities/{type}`, `where: {type}`) and `entities.row`
(`GET /v1/entities/{type}/{id}`, with its revisions). The right, the module's switch, search, pages and titles are then what they are today, because the route is the same. `fleet.requests` already
names that route for one type. On the dashboard one branch in `lib/view/apiReads.ts`, beside `daftar.browse`. No line in core, none in any module. It is cell-design's to build and F's to say.

Three small things it does not give:

- **A filter by one field.** `/shop` (category, sold out), `/shop/orders` (state), `/shop/orders/[id]` (the claims of this order) and `/charges/unit/[id]` (the leases of this unit) read up to 1,000 rows and
  sort them out on the page. That works as today; a `where` on a field that is in the type's schema would be better, in the route, for all.
- **Words made from a value**: "3 attributes", "published", an amount in the site's currency. A list from a document (`claude/list-from-document`, not in `train/b2` yet) shows a column by its field's schema.
- **Columns, order, words and the page a row leads to**: that branch has them (`columns`, `sort`, `rowPage`, `emptyTitle`).

## The pages, one by one

| Page | Reads today | A document would name |
|---|---|---|
| `/shop/categories`, `/shop/delivery`, `/shop/requests` | the list of one type, 25 a page, by last change | the type |
| their `/[id]`, `/shop/products/[id]` | one row, its revisions; a product also the categories | the type and the key; `shop_category` for the choice |
| `/shop` | products, categories | two types; a filter |
| `/shop/orders` | orders, delivery methods, settings | three types; a filter |
| `/shop/orders/[id]` | one order, its revisions, its payment claims | the type and the key; claims by order: a filter |
| `/shop/settings` | the one row of settings, delivery methods | two types |
| `/charges/setup` | buildings | the type |
| `/charges/unit/[id]` | one unit, leases, **the unit's account** | two types and `charges.unit_account` |
| `/charges` | buildings, units, tenants, leases, **month, expenses, leases that end** | four types and three reads |
| `/appointments/all` | **the bookings ahead or past** | `appointments.upcoming` |
| `/appointments/closed` | closures, branches, providers, **one day** | three types and `appointments.day` |
| `/appointments/settings` | the one row of settings, **working hours** | the type and `appointments.hours` |
| `/appointments` | **a day, the bookings ahead, free slots** | three reads |

Next by modular: the named reads of charges, then of appointments. No `src/reads.rs` for the shop.
