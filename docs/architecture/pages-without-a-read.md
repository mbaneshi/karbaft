# Which pages need a named read, and which only a record type

31 December 2026, by modular, for cell-design and F. On `claude/dashboard-sales-numbers` (`39c318c38`). For the pages of shop, charges and appointments in
`docs/operations/2026-12-28-dashboard-pages-from-documents.md`: what each reads today was taken from its code, and the two routes were asked in a running program.

## Half a page for F: one general read, for every page that lists or shows one record type

**A document may name the record type itself; who may see it is the right of its find.** `/shop/categories`:

```json
{ "type": "data-table", "bind": { "from": "entities.list", "where": { "type": "shop_category" } } }
```

| | |
|---|---|
| Two reads, declared once in `server/src/views.rs` | `entities.list`: records, `where` `type`, `q`, over `GET /v1/entities/{type}` · `entities.row`: `where` `type`, `key`, over `GET /v1/entities/{type}/{id}` and `/revisions` |
| What they give | `id`, `version`, `updated_at`, the row's `data` as stored, the titles of the records it points at; 25 to 200 a page, by last change or newest |
| Who may | `<type>:read`; without it 403. Module off: 404 `module.disabled`. Subscription ended: still read, as today. All of it by the route that is there; nothing new to guard |
| What a document is checked for | `type` is written in the document and is a record type of the build; `{{item.x}}` is `id`, `updated_at` or a field of that type's schema |
| Serves | 11 pages of the shop at once, `/charges/setup`, most of `/appointments/closed`, `/e/[type]`, and lists in crm and work of the same kind (those two not looked at one by one) |

**Three single named reads would not do it.** `data-table`, `list-detail` and `entity-form` each take one read by name (`daftar.browse`, `daftar.row`), and `"any"` takes only a read of one
value (`view.rs`, `bind_check`). A named read is of that kind, so a table cannot draw it, with or without pages. Something in `view.rs` has to change in either case.

**Built** on `claude/record-reads` after F's yes (04:18 UTC). Two rules for whoever draws a page with it:

- **A page that reads `daftar.browse` today is not changed to `entities.*`.** There a phone is masked and opened one by one; here it is as stored.
- **A phone and long text start closed** in the table and are opened under "columns". A document that names such a column opens it for everyone who may see the list: do so only where the page of today shows it.

**The three questions, as they were asked** (1 and 2 yes, 3 later):

1. **`"reads": "records"`** for those three blocks, beside `"any"`: any declared read of rows. A few lines in core's `view.rs`. The other way, a second table block that differs only in its read, needs none; I would not.
2. **Not for the assistant.** `entities.list` gives a phone as stored, `daftar.browse` masks it. With 1 the assistant's offer for `data-table` must name `daftar.browse`, as `stat-card` names its one read under `"any"`.
   A test: an answer that names `entities.list` is refused.
3. **A filter by one field** (`where: { "order": … }`): later. Four pages want it; today they read up to 1,000 rows and sort them out themselves.

Not begun. The first page is small: `/shop/categories` has no command and nothing masked, so **it can be drawn today with `daftar.browse` and `where: { "table": "shop_shop_category" }`**, and so can
`/shop/delivery` (`shop_shop_delivery_method`). What differs then: with the shop off it shows the rows. `/shop/requests` cannot: who asked would be masked.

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

**So: the two reads of the half page above.** The right, the module's switch, search, pages and titles are then what they are today, because the route is the same. `fleet.requests` already names that
route for one type. On the dashboard one branch in `lib/view/apiReads.ts`, beside `daftar.browse`. No line in any module.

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

No `src/reads.rs` for the shop.

## The named reads: there and left

All say `of` a type (`claude/read-of`), so a page knows each field's label and format.

| Read | State | Page |
|---|---|---|
| `charges.month`, `charges.unit_account`, `charges.expenses`, `charges.leases_ending` | there, `claude/read-of` | `/charges`, `/charges/unit/[id]` |
| `appointments.upcoming` | there | `/appointments/all`, a part of `/appointments` |
| `appointments.day` | there | `/appointments`, `/appointments/closed` |
| `appointments.hours` | there | `/appointments/settings` |
| `appointments.slots` | there, for who may book for a patient (`booking:write`) | `/appointments` (a new booking, moving one) |

All eight stand on `claude/appointments-reads-3`, and joined with `train/3` on `claude/reads-on-train-3`.

The last three answer flat, each inner row with the id of the outer one:

- **`appointments.day`**: value `day` (date in words, the site's word for a provider) · rows `providers` (id, name) · rows `bookings` (its provider's id, times, service, name, status, may it be moved, how its reminder stands) ·
  rows `moves` (a booking's id, a status it may go to). The mobile: the board shows it today, so it is given, and stands in the list of what is given about a person.
- **`appointments.hours`**: value `week` (do all share the same hours, how many without) · rows `providers` (id, name, rules with a date) · rows `ranges` (a provider's id, the weekday, from, to).
- **`appointments.slots`**: value `free` (the site's word for a provider, is "whoever is free" offered, nothing free) · rows `services`, `providers`, `slots`. Less than was proposed: the staff's dialog shows no questions and no cards of
  days, so the read gives none.

**The lists, by cell-spec (31 December, branch `claude/screens-from-documents`):** drawn from a document, switched off: `/shop/categories`, `/shop/delivery`. Needs columns only and is next, mine: `/shop/requests`. `/shop` (cards, a filter by category and sold out) and `/shop/orders` (a filter by state) wait for a filter on a field. There is no brands page. The record pages (`/[id]`) are cell-design's.
