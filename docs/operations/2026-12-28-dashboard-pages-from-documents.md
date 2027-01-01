# The 68 dashboard pages: which can be drawn from a document

Surveyed on v0.18.49 (d0d7891c7) by reading each page; no code. The verdicts and block names are a judgement from reading, not tried. `Lines` is the page and the components only it uses, so pages built on a shared component (shop editor, site overview) look small.

## Result

| Verdict | Pages |
|---|---|
| (a) drawn today, as it is | 0 |
| (b) needs a block or a state | 63 |
| (c) stays a page of its own | 5 |

**No single block frees more than two pages**: only two pages lack just one. Most pages lack several. Needed most often: `notice` (42), `row-actions` (29), `header-actions` (28), `command-button` (24), `record-view` (21), `dialog-form` (21), `tabs` (14), `back-link` (14).

## Order: blocks in groups, by pages freed

| Group | Blocks | Pages freed | Total |
|---|---|---|---|
| 1. Writing | notice, command-button, row-actions, header-actions, dialog-form | 5 | 5 |
| 2. A record and its way back | record-view, back-link, revision-history | 7 | 12 |
| 3. The report frame | tabs, range-bar, footnote, auto-refresh | 8 | 20 |
| 4. Lists and forms | command-form, search-box, filter-bar, card-grid, row-link, settings-form, copy-secret, toggle-list | 15 | 35 |
| 5. The rest, one by one | 26 blocks | 28 | 63 |

Group 1 is needed by most of the pages that follow, so it goes first although group 3 frees more pages with fewer blocks. Group 3 looks the cheapest: the seven visitor-report pages share one frame.

**18 blocks have one page each**: `approval-card`, `calendar`, `collapsible`, `command-result`, `diff-view`, `drill-down`, `language-switch`, `lesson`, `map`, `page-editor`, `paste-import`, `proposal-review`, `quota-meter`, `side-panel`, `slot-picker`, `stepper`, `timeline`, `translation-editor`. A block with one page is that page under another name. For the large ones (`page-editor`, `translation-editor`) listing the page as an exception may be more honest; that is the founder's definition to apply, so they are left in (b).

## (c): stays a page of its own

| Page | Lines | Why |
|---|---|---|
| `/dev-kit` | 186 | Developer tool that shows the blocks themselves; not for owners. |
| `/dev-kit/catalog` | 54 | Developer tool that shows the blocks themselves; not for owners. |
| `/dev-kit/catalog/[id]` | 199 | Developer tool that shows the blocks themselves; not for owners. |
| `/login` | 229 | Runs before sign-in: there is no signed-in read and no kernel permission check. |
| `/setup` | 109 | Runs before sign-in on a one-time link: the same reason. |
| `/bazdid/paths` | | Entry pages, flows, exit pages: two reads that interleave; two documents would lose that order. |

## (b): the pages in build order (122 distinct reads named in all; `*` exists)

| Group | Page | Lines | LEAVES row | Blocks it needs | Named reads |
|---|---|---|---|---|---|
| 1 | `/control` | 27 | Control room | command-button, dialog-form, header-actions, row-actions | inbox.waiting*, fleet.status*, fleet.requests*, wallet.status*, leads.list |
| 1 | `/shop/categories` | 26 | module:shop | header-actions, row-actions | shop.categories |
| 1 | `/shop/delivery` | 25 | module:shop | header-actions, row-actions | shop.delivery-methods |
| 1 | `/shop/requests` | 31 | module:shop | row-actions | shop.requests |
| 1 | `/studio` | 131 | Studio | dialog-form, header-actions, row-actions | modules.list, studio.compositions |
| 2 | `/charges/unit/[id]` | 181 | module:charges | back-link, dialog-form, header-actions, record-view, row-actions | charges.unit, charges.account, charges.leases |
| 2 | `/shop/categories/[id]` | 7 | module:shop | back-link, command-button, header-actions, notice, record-view, revision-history | shop.category, shop.category-revisions |
| 2 | `/shop/delivery/[id]` | 7 | module:shop | back-link, command-button, notice, record-view, revision-history | shop.delivery-method, shop.delivery-method-revisions |
| 2 | `/shop/products/[id]` | 7 | module:shop | back-link, command-button, header-actions, notice, record-view, revision-history | shop.product, shop.categories, shop.product-revisions |
| 2 | `/shop/requests/[id]` | 7 | module:shop | back-link, record-view, revision-history | shop.request, shop.request-revisions |
| 2 | `/daftar/t/[table]` | 204 | Dashboard shell | back-link, command-button, header-actions, record-view | daftar.browse*, daftar.tables, modules.list |
| 2 | `/usage` | 296 | Wallet's shop front | notice, record-view | wallet.status*, wallet.ledger, ai.invocations, site.info |
| 3 | `/appointments/all` | 129 | module:appointments | header-actions, row-actions, tabs | appointments.upcoming |
| 3 | `/bazdid` | 109 | Visitor numbers | footnote, range-bar, tabs | bazdid.overview* |
| 3 | `/bazdid/clicks` | 42 | Visitor numbers | footnote, range-bar, tabs | bazdid.clicks |
| 3 | `/bazdid/devices` | 62 | Visitor numbers | footnote, range-bar, tabs | bazdid.devices |
| 3 | `/bazdid/live` | 153 | Visitor numbers | auto-refresh, footnote, tabs | bazdid.live |
| 3 | `/bazdid/pages` | 43 | Visitor numbers | footnote, range-bar, tabs | bazdid.pages |
| 3 | `/bazdid/paths` | 67 | Visitor numbers | footnote, range-bar, tabs | bazdid.paths, bazdid.pages |
| 3 | `/bazdid/sources` | 70 | Visitor numbers | footnote, range-bar, tabs | bazdid.sources |
| 4 | `/appointments/closed` | 214 | module:appointments | command-form, notice, row-actions | appointments.closures, appointments.branches, appointments.providers, appointments.day |
| 4 | `/appointments/settings` | 374 | module:appointments | back-link, command-form, notice, settings-form | appointments.settings, appointments.hours, site.overview |
| 4 | `/shop` | 177 | module:shop | card-grid, filter-bar, header-actions, notice, search-box | shop.products, shop.categories |
| 4 | `/shop/orders` | 200 | module:shop | filter-bar, notice, row-actions, search-box | shop.orders, shop.delivery-methods, shop.settings |
| 4 | `/shop/settings` | 66 | module:shop | back-link, notice, record-view, revision-history, settings-form | shop.settings, shop.settings-revisions, shop.delivery-methods |
| 4 | `/e/[type]` | 405 | Stays: server | dialog-form, header-actions, notice, row-actions, row-link, search-box | entities.list, modules.list, compositions.pieces |
| 4 | `/guide` | 54 | Dashboard shell | row-link | modules.list |
| 4 | `/outbox` | 184 | Notices and inbox | card-grid, command-button, notice, record-view, row-actions | outbox.failures |
| 4 | `/colleagues` | 340 | Sign-in and staff | command-button, copy-secret, dialog-form, notice, record-view, row-actions | colleagues.list, colleagues.alerts, auth.me |
| 4 | `/mcp` | 393 | Keys and MCP | card-grid, command-form, copy-secret, notice, row-actions | mcp.keys, mcp.types, mcp.api_names |
| 4 | `/crm/queue` | 447 | module:crm | card-grid, dialog-form, notice, row-actions, settings-form | modules.list, crm.drafts, crm.opportunities, crm.closed_businesses, crm.outreach_check, crm.settings, auth.me |
| 4 | `/wallet` | 114 | Wallet's shop front | command-form, header-actions, notice | modules.list |
| 4 | `/end-users` | 203 | Members and plans | command-button, dialog-form, notice, row-actions, search-box | end_users.list, auth.me, site.info |
| 4 | `/languages` | 146 | Languages | notice, record-view, toggle-list | settings.values |
| 4 | `/modules` | 339 | Stays: server | card-grid, command-button, dialog-form, notice, toggle-list | modules.list, auth.me, wallet.status* |
| 5 | `/charges` | 840 | module:charges | command-button, dialog-form, filter-bar, header-actions, notice, record-view, row-actions, tabs, wizard | charges.buildings, charges.units, charges.month, charges.leases-ending, charges.expenses, charges.leases, charges.tenants |
| 5 | `/crm/notice` | 305 | module:crm | checklist, command-button, command-form, dialog-form, notice, wizard | crm.notice_clients, crm.notice_result |
| 5 | `/` | 69 | Dashboard shell | card-grid, checklist, command-button, dialog-form, header-actions, notice, ranking-list, record-view, row-actions | site.overview, site.onboarding, brief.today, appointments.upcoming, leads.list, work.tasks, crm.opportunities, crm.drafts, crm.businesses, crm.activities, crm.assets, wallet.status*, bazdid.overview*, inbox.waiting*, fleet.status*, fleet.requests* |
| 5 | `/overview` | 11 | Dashboard shell | card-grid, checklist, command-button, header-actions, notice, ranking-list, record-view, row-actions | site.overview, site.onboarding, brief.today, appointments.upcoming, leads.list, work.tasks, crm.opportunities, crm.drafts, crm.businesses, crm.activities, crm.assets, wallet.status*, bazdid.overview* |
| 5 | `/sales/numbers` | 340 | module:crm | header-actions, notice, ranking-list, record-view | modules.list, crm.opportunities, crm.activities, crm.payments, crm.stage_history |
| 5 | `/crm/import` | 243 | module:crm | command-button, notice, upload, wizard | modules.list, crm.businesses |
| 5 | `/sales` | 1292 | module:crm | command-form, copy-secret, dialog-form, filter-bar, header-actions, notice, pager, row-actions, search-box, upload | modules.list, crm.opportunities, crm.businesses, crm.activities, crm.payments, crm.contacts, crm.offer_states, crm.closed_businesses, crm.offers |
| 5 | `/plans` | 384 | Members and plans | card-grid, dialog-form, filter-bar, header-actions, notice, pager, row-actions, tabs | plans.list, plans.purchases |
| 5 | `/fleet/requests` | 1187 | Control room | auto-refresh, card-grid, checklist, command-button, command-form, dialog-form, notice, row-actions | fleet.requests*, fleet.status*, entities.get |
| 5 | `/settings/[group]` | 653 | Stays: server | header-actions, notice, page-preview, revision-history, settings-form | settings.schema, settings.values, settings.theme_revisions, documents.history, documents.version, site.info, overview.site, shop.info |
| 5 | `/channels` | 429 | module:channels | conversation, dialog-form, filter-bar, header-actions, notice, search-box, tabs | channels.threads, channels.thread, channels.contacts, site.overview |
| 5 | `/crm` | 786 | module:crm | board, command-button, copy-secret, dialog-form, header-actions, notice, row-actions | modules.list, crm.opportunities, crm.businesses, crm.assets, crm.contacts |
| 5 | `/translations` | 278 | Languages | command-button, notice, tabs, translation-editor | settings.values, content.pages, content.posts, translations.view |
| 5 | `/appointments` | 484 | module:appointments | board, dialog-form, filter-bar, header-actions, notice, row-actions, slot-picker | appointments.day, appointments.upcoming, appointments.slots |
| 5 | `/files` | 591 | Files | card-grid, command-button, copy-secret, dialog-form, header-actions, notice, pager, quota-meter, record-view, row-actions, upload | storage.files, storage.quota, storage.shares |
| 5 | `/e/[type]/[id]` | 718 | Stays: server | back-link, command-button, conversation, dialog-form, header-actions, notice, page-preview, proposal-review, record-view, revision-history, tabs | entities.get, entities.revisions, modules.list, site.info, documents.history, documents.version, changesets.get, changesets.preview |
| 5 | `/charges/setup` | 157 | module:charges | back-link, command-form, filter-bar, paste-import | charges.buildings |
| 5 | `/studio/[id]` | 592 | Studio | back-link, command-button, header-actions, notice, page-editor, row-actions | studio.composition, studio.page_preview, studio.site_colours, storage.download_url |
| 5 | `/bazdid/places` | 112 | Visitor numbers | footnote, map, range-bar, tabs | bazdid.places |
| 5 | `/guide/[id]` | 30 | Dashboard shell | back-link, lesson | - |
| 5 | `/account` | 347 | Sign-in and staff | command-button, command-form, copy-secret, language-switch, notice, record-view, row-actions, wizard | auth.me, bot.links |
| 5 | `/fleet` | 451 | Control room | card-grid, command-button, drill-down, notice, record-view, row-actions | fleet.status*, fleet.customers, crm.businesses, fleet.requests*, fleet.site-days |
| 5 | `/inbox` | 422 | Notices and inbox | card-grid, command-button, diff-view, notice, record-view, row-actions | inbox.waiting*, modules.list, crm.outreach-check, changesets.get |
| 5 | `/daftar/query` | 163 | Dashboard shell | back-link, command-form, command-result, notice | - |
| 5 | `/daftar` | 236 | Dashboard shell | collapsible, header-actions, row-link, search-box | daftar.tables |
| 5 | `/content/week` | 327 | Content plan | auto-refresh, calendar, dialog-form, header-actions, notice, range-bar, row-actions | content.week, content.post, site.info |
| 5 | `/shop/orders/[id]` | 564 | module:shop | back-link, command-button, dialog-form, notice, record-view, stepper, timeline | shop.order, shop.order-revisions, shop.payment-claims |
| 5 | `/agent` | 659 | Agent and brief | approval-card, conversation, header-actions, notice, page-preview, side-panel | agent.conversations, agent.conversation, agent.changesets, agent.changeset, inbox.waiting*, modules.list, auth.me, site.info |
