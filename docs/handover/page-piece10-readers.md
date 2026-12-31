# Piece 10: who reads the SITE and CHROME settings groups

For F. Read on `e2077a255`. Paper only: nothing was built or run, so this is
reading, not proof. SITE is `SiteSettings`, stored as `site`
(`crates/core/src/settings/site.rs`). CHROME is `ChromeSettings`, stored as
`chrome` (`crates/core/src/site/chrome.rs`).

## Short answer

- Every production reader runs in the one `karb` program: the web server, or a
  `karb` command (marked "command" below).
- No reader of either group was found in `crates/engine`, `crates/hub` or
  `crates/agent`. No module reads either group from the database. Modules get
  values from two places: the `site` object their templates are drawn with, and
  the `Brand` the server hands to `modules/studio`.
- The kernel itself has four readers: `site_facts`, `notify`, `translation` and
  the generic `SettingsStore` (A below). These are the ones that break when the
  two types leave the kernel.
- Neither group holds a phone number or a street address. Nobody can want one
  from them. "Address" in `Site` facts and in `Brand` is the config's
  `base_url`.
- SITE `primary_color` has no production reader; colour comes from the `theme`
  group.

## How this was searched

1. By type: `git grep -w 'SiteSettings|ChromeSettings'`.
2. By stored name: every quoted `site` and `chrome` in `.rs`, `.sql` and
   `.toml`; every `FROM|JOIN|INTO|UPDATE settings`; `json_extract`; the generic
   readers (`get`, `get_in_tx`, `get_typed`, `read_group`, `revisions`,
   `version_in_tx`).
3. By what flows on: callers of `live.site()`, `.site()` facts, `base_ctx*`,
   `for_lang*`; then each field name (`name`, `tagline`, `logo_file`,
   `favicon_file`, `primary_color`, `menu`, `footer_*`, `header_*`, `enamad_*`,
   `credit_hidden`) in Rust, in `themes/` and in module templates.
4. `web/dashboard`, `scripts/`, `tools/`, `sites/`, `showcases/`, `brand/`,
   `packs/` were searched by name only.

Not the SITE group, though the word is the same: the `seo_site` table (its
`name` is what `og:site_name` shows), `shop_shop_settings` and
`booking_settings` rows with key `site`, the fleet request's `site` field, the
file subject `site`, the module id `site`, rate-limiter keys, `karb_packs`
`host.site()` (the program's state).

## A. Kernel (`crates/core/src`)

| Where | Group | Wants | Notes |
|---|---|---|---|
| `site_facts.rs:162`, `:204` | SITE | name | raw SQL and JSON key `name`; blank and the unwritten default count as none. Feeds `Site.name`. |
| `site_facts.rs:178-180` | both | whether each has a published translation in a language | feeds `Site.languages`; reads `translation` rows, not the settings rows |
| `notify.rs:250-258` (SQL at `:266`) | SITE | name | the Bale "chat linked" message; reached from `poll_links`, run by the server |
| `translation.rs:68-75` | both | whole stored value, default if no row | raw SQL; `:97-98`, `:120-121` take the translatable text; `:130-131` check it against each type's schema. Reached from `translation.set` (`:203`) and `base_fields` (`:103`) |
| `settings/mod.rs:499` (`get_in_tx`) | any | whole value | generic; reaches `site`/`chrome` only when a caller names them (C). Changesets cannot: `changeset.rs:53` allows `theme` only |

Who calls `Site` facts (all load the SITE row, few use it):

- use `name`: `crates/public/src/rss.rs:51`.
- use `languages` (so depend on both groups' translations):
  `crates/public/src/sitemap.rs:57`.
- load the row but want nothing from either group: `public/src/page_head.rs:46`
  (address), `public/src/robots.rs:17` (address), `modules/leads/src/lib.rs:180`
  (lang), `modules/work/src/pass.rs:190` (zone),
  `modules/appointments/src/hold.rs:322` and `staff.rs:241` (mobile),
  `messages.rs:241` (messages), `schedule.rs:216` (zone), `core/src/plans.rs:473`
  and `modules/charges` (`ledger.rs:202,283,362,438,518`, `remind.rs:41`,
  `run.rs:199,221`, `setup.rs:158`; all currency).

## B. Server (`crates/server/src`)

| Where | Group | Wants |
|---|---|---|
| `live.rs:32`, `:101` (reload on group `site` at `:80`) | SITE | the whole group, cached; read by the next rows |
| `api/site.rs:91` | SITE | name (`GET /v1/site/info`) |
| `booking.rs:554` (translated at `:559`, used at `:928`) | SITE | name, in the code SMS |
| `end_users.rs:608` | SITE | name, in the visitor sign-in SMS |
| `phone_codes.rs:116` | SITE | name, in the owner sign-in code |
| `proactive.rs:512` | SITE | name, in lead follow-up work |
| `studio_brand.rs:29` (name `:59`, logo `:39`) | SITE | name, logo file; drawn by `modules/studio` (`brand.rs:131-133`, `takumi.rs`) |
| `api/onboarding.rs:295` (`:355`, `:356`) | SITE | name set and not default; logo set |
| `api/onboarding.rs:295`, `:314-326` | both | every string, looking for sample text |
| `api/onboarding.rs:234-245`, `:365`, `:375` | SITE | who last wrote `name` / `logo_file`: `event_log` rows for entity `settings` `site`, not the value |
| `api/theme.rs:180-186`, `:216` | SITE | an unsaved draft from the request, checked as group `site`, then drawn (`public/draw.rs:123,138,204`) |
| `language.rs:564-567` | both | whole groups (SITE from `live`), for a second language |
| `language.rs:568-583` | both | name, tagline overlay; menu, footer links, header button overlay and their addresses localized |
| `language.rs:375-376` | both | translation published (readiness of a language) |
| `translations_view.rs:35`, `:79` | both | translatable text (`GET /v1/translations/...`, `karb translations missing`, a command) |
| `translations_import.rs:63`, `:93` | both | translatable text (`karb translations import`, a command) |
| `public/frame.rs:175-178` | SITE | the whole group becomes the template object `site` |
| `public/frame.rs:302-309` (`chrome()`, used `:157`) | CHROME | whole group |
| `public/frame.rs:162-167` | CHROME | menu, footer links, header button: drops addresses of closed pages |
| `public/frame.rs:228-244` | CHROME | `header_block()`, `footer_block()`, menu, footer links, handed to `karb-public` |
| `api/settings.rs:35` | any | whole value by name (`GET /v1/settings/{group}`, the dashboard form) |

`crates/public` reads neither group from the database. It draws what
`frame.rs` hands it: `chrome.rs:85-118` (menu `:95`, footer links `:102`).
`public/draw.rs:168-180` builds the object page blocks see, and it carries no
SITE field.

The types are also registered at `server/src/app.rs:1052` and `:1055` (schema,
`/v1/schema`, validation). That is not a value read.

## C. Packs (`crates/packs/src`, all `karb` commands or pack apply)

| Where | Group | Wants |
|---|---|---|
| `home.rs:232-243` (list at `:102`) | both | whole stored JSON, raw SQL, into `karb home export` |
| `home.rs:247-257` | both | published translations of the two groups, same export |
| `pack.rs:1339-1347` (`sample_strings`) | both | every string of every group, raw SQL (`server/src/main.rs:1426`) |
| `pack.rs:1612-1616` | both | the version only: is there a row already? |

Writers, not readers, but they need the types: `pack.rs:74-79` (pack file
fields), `:1439-1448`, `:1594-1604`.

## D. Templates (drawn by the server with `site` and the chrome block)

SITE `name`, 41 files:

- Theme titles and headings (`themes/default`): `base.html:17,307,311`,
  `blocks/header.html:7,9,11`, `blocks/footer.html:16,18`, `home.html:3`,
  `booking/ticket.html:2,4`, `booking/{cancel,code,done,expired,taken}.html:2`,
  `member.html:3`, `not_open.html:3`,
  `{blog,demo_down,not_found,notice,page,plans,post,receipt,sample_notice,whats-new}.html:2`.
- `themes/storefront`: `blocks/header.html:4,6`, `blocks/footer.html:6`,
  `blog.html:2`, `post.html:2`, `shop/{catalogue,product}.html:2`.
- Modules, line 3 of each: `crm/offer`, `journeys/{assessment,roadmap}`,
  `licenses/{compare,detail,list,sector,sectors}`,
  `shop/{cart,catalogue,checkout,order,product}`.

Other SITE fields:

| Field | Template lines (`themes/`) |
|---|---|
| `logo_file` | `default/base.html:307,311`, `default/blocks/header.html:7,9,11`, `default/blocks/footer.html:16,18`, `storefront/blocks/header.html:4,6` |
| `favicon_file` | `default/base.html:9-10` |
| `tagline` | `default/base.html:26-27`, `default/home.html:4` |
| `show_tagline` | `default/home.html:4` |

CHROME fields, as `menu`, `links`, `block.props`, `block.variant`:

| Field | Template lines (`themes/`) |
|---|---|
| menu | `default/blocks/header.html:6-11`, `default/blocks/footer.html:16,18`, `storefront/blocks/header.html:4,6`, `storefront/blocks/footer.html:7` |
| footer links | `default/blocks/footer.html:16,18`, `storefront/blocks/footer.html:8` |
| header button | `default/blocks/header.html:4-11`, `storefront/blocks/header.html:4,6` |
| header variant | `default/blocks/header.html:7-8`, `storefront/blocks/header.html:3` |
| footer variant | `default/blocks/footer.html:15` |
| footer note | `default/blocks/footer.html:16,18`, `storefront/blocks/footer.html:6` |
| eNamad id and code | `default/blocks/footer.html:5-7` |
| credit hidden | `default/blocks/footer.html:11`, `storefront/blocks/footer.html:17` |

`site.lang`, `dir`, `home`, `origin`, `currency`, `privacy_page`, `cart`,
`nav_pages` sit on the same object but do not come from the SITE group
(`frame.rs:198-212`, `:246-255`).

## E. Outside the crates (for completeness)

- `web/dashboard` edits both groups through the generic form
  (`/settings/{group}`); the checklist links to `/settings/site` and
  `/settings/chrome`. `site_name` is declared in `src/lib/api/site.ts:5`; no
  other use of it in `src` outside tests was found.
- `scripts/course_site_to_pack.py` writes both groups into a pack and their
  translations (`:541-544`, `:664-676`).

## Unsure

- A site can add its own template files over the theme. Those are on the site,
  not in this repository, and may read any `site.*` field.
- A settings group name built at run time would escape the name search. The
  generic readers were listed for that reason; `get`-style calls spread over
  unusual line breaks could still be missed.
- Lines in templates that hold several fields were counted by file.

## Count per wanted value (production only)

Rust = places that take the value out to use it. Carrying a whole group along
(cache, export, scan, form) is counted once, in the last table. Templates =
files.

| Group | Value | Rust | Templates |
|---|---|---|---|
| SITE | name | 9 (`rss` through `Site`, `notify`, `proactive`, `studio_brand`, `api/site`, `booking`, `end_users`, `phone_codes`, `onboarding`) | 41 |
| SITE | logo file | 2 (`studio_brand`, `onboarding`) | 4 |
| SITE | favicon file | 0 | 1 |
| SITE | tagline | 0 (translation only) | 2 |
| SITE | show tagline | 0 | 1 |
| SITE | primary colour | 0 | 0 |
| CHROME | menu | 3 (`frame` filter, `frame` draw, `language`) | 4 |
| CHROME | footer links | 3 (same three) | 2 |
| CHROME | header button | 3 (`frame` filter, `header_block`, `language`) | 2 |
| CHROME | header variant | 1 (`header_block`) | 2 |
| CHROME | footer variant | 1 (`footer_block`) | 1 |
| CHROME | footer note | 1 (`footer_block`; translated too) | 2 |
| CHROME | eNamad id and code | 1 (`footer_block`) | 1 |
| CHROME | credit hidden | 1 (`footer_block`) | 2 |
| either | phone, street address, colour from these groups | 0 | 0 |

`header_block` and `footer_block` are the type's own methods, called from
`frame.rs:228`.

| Takes a whole group | Places |
|---|---|
| all fields or every string | 7: `live`, `language` overlay, `frame` template object, `api/theme` draft, `onboarding` scan, `home export`, `sample_strings` |
| by name through the generic store | 1: `api/settings` (the dashboard) |
| translatable text | 3 doors over `core/translation`: `translation.set`, `api/translations` with `translations missing`, `translations import` |
| exists or published only | 3: `pack` apply (version), `site_facts` ready languages, `language` readiness |

## Tests (`file: lines`)

Found by type or stored name. Tests that only draw a page and look at the
output are not listed. `crates/core/src/site/chrome.rs:223-299` is the one
test module inside production source.

```
crates/core/tests/changeset.rs: 395
crates/core/tests/changeset_theme.rs: 170
crates/core/tests/command.rs: 11,29,58
crates/core/tests/eventlog.rs: 10,35,50
crates/core/tests/eventlog_golden.rs: 88
crates/core/tests/fixtures/upgrade_seed.sql: 10
crates/core/tests/notify.rs: 12,55,380
crates/core/tests/settings.rs: 9,38,112,210,298
crates/core/tests/settings_tolerant.rs: 13,40,141
crates/core/tests/site_facts.rs: 5,139,149,164,165,167,184,187,191
crates/core/tests/upgrade_fixture.rs: 215,295
crates/engine/tests/settings_form.rs: 11,12,22,24,136,138
crates/server/tests/addresses.rs: 1562,1563
crates/server/tests/admin.rs: 53
crates/server/tests/api.rs: 188,201,212,306,313,338,347,376,383,403,490,497,509,526
crates/server/tests/auto_menu.rs: 139,146
crates/server/tests/binding_snapshots.rs: 123,132,133
crates/server/tests/blocks_catalogue.rs: 88,93
crates/server/tests/blog_memory.rs: 114,116,127,128
crates/server/tests/booking_flow.rs: 802
crates/server/tests/booking_language.rs: 54,65,66,234,245,246
crates/server/tests/commands_api.rs: 64
crates/server/tests/compositions.rs: 513,516,530,534
crates/server/tests/daftar.rs: 788
crates/server/tests/demo_link.rs: 202,209,235,236
crates/server/tests/end_users.rs: 977,1171,1187
crates/server/tests/entitlement.rs: 867,875
crates/server/tests/footer_member_link.rs: 123,147
crates/server/tests/forms_closed_line.rs: 295,307,308
crates/server/tests/h0_safety.rs: 215
crates/server/tests/header_chrome.rs: 94
crates/server/tests/header_ui.rs: 86
crates/server/tests/home_export.rs: 270,275,962,963
crates/server/tests/language_public.rs: 202,209,220,227,422,424,639,645,650,677,721,727,748,1266,1447,1454,1461,1469
crates/server/tests/layout_render.rs: 1334,1338,1339
crates/server/tests/live_reload.rs: 13,42,49
crates/server/tests/onboarding.rs: 207,209,238,406,552,757
crates/server/tests/pack_vars.rs: 255,272,274,305,307,310
crates/server/tests/phone_ui.rs: 200,230,245
crates/server/tests/public.rs: 80,91,154,307,318
crates/server/tests/public_same_bytes.rs: 306,315,316
crates/server/tests/public_site.rs: 531,547
crates/server/tests/restore_proof.rs: 524,532,863
crates/server/tests/role_reads.rs: 108,380
crates/server/tests/roles.rs: 500
crates/server/tests/rss_feed.rs: 156
crates/server/tests/sample_gate.rs: 361,374,375
crates/server/tests/seo_head.rs: 330
crates/server/tests/shop_order_path.rs: 1531,1824,1831,1842,1843
crates/server/tests/studio_api.rs: 739,770
crates/server/tests/twins.rs: 303,308,309
web/dashboard/e2e-site/header-stay.spec.ts: 105,150,173,178,186
web/dashboard/e2e-site/phone.spec.ts: 322,323
```
