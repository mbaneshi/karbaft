# Part 8: templates and pages in shared folders (base a76d408cc, reading only)

1. Appointments is the big one: 9 files, 1791 lines (7 templates in themes/default, plus booking.rs and booking_facts.rs inside the server).
2. Elsewhere little module-only markup sits in the shared theme: leads 1 file, shop only the storefront package's 3; base.html itself carries shop and form (leads) parts.
3. karbaft.ir's alone, shipped in the engine: 59 files, 4403 lines, mostly the fleet (control room) screens and the release notes.
4. `/whats-new` and the Karbaft name and mark show on every Iran-lane site that has no brand folder, customers included.
5. Read from the code only; no build, test or server was run. Nothing moved.

## Totals per module
| module | files | lines |
|---|---|---|
| appointments | 9 | 1791 |
| leads | 1 | 16 |
| crm | 1 | 118 |
| shop | 3 | 62 |
| fleet | 19 | 3468 |

fleet is also counted in karbaft.ir's total below.

**karbaft.ir's alone: 59 files, 4403 lines.**

## Table
Lines are `wc -l`; many theme files are one very long line, so bytes are given too.

| file | files | lines | bytes | belongs to | proof (rendered by) | what breaks if the module is absent | what its own folder would need |
|---|---|---|---|---|---|---|---|
| `themes/default/booking/taken.html` | 1 | 3 | 319 | appointments | crates/server/src/booking.rs:655 (the chosen time is gone) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/booking/expired.html` | 1 | 3 | 322 | appointments | crates/server/src/booking.rs:671 (the hold ran out) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/booking/code.html` | 1 | 8 | 1112 | appointments | crates/server/src/booking.rs:1076 (the SMS code step) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/booking/done.html` | 1 | 5 | 869 | appointments | crates/server/src/booking.rs:1303 (booked) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/booking/cancel.html` | 1 | 6 | 1183 | appointments | crates/server/src/booking.rs:1386 (cancel) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/booking/ticket.html` | 1 | 11 | 1295 | appointments | crates/server/src/booking.rs:1457 (the ticket) | Nothing draws it: the handlers stop when the module is off (booking.rs:735, 1140, 1357). | Its booking routes; `bk_` words; `form.lead`, `.price-list`, `.thanks` styles from base.html; no pictures. |
| `themes/default/blocks/booking.html` | 1 | 28 | 5483 | appointments | crates/modules/blocks/src/lib.rs:360; data from booking.rs:340, called at public.rs:1191 | The block stays in the catalogue and draws "booking is off" (booking.rs:347). | Block definition (now in `blocks`), `bk_` words, styles. |
| `crates/server/src/booking.rs` | 1 | 1505 | 52754 | appointments | the file renders notice.html:522 and booking/* | Stays compiled in the server; answers only that the module is off. | Module-owned public routes (POST steps), rate limits, the block reader. |
| `crates/server/src/booking_facts.rs` | 1 | 222 | 8030 | appointments | read by booking.rs (`booking_facts`) | Stays compiled, unused. | Moves with booking.rs. |
| `themes/default/blocks/form.html` | 1 | 16 | 4253 | leads (default target; any intake target may be named) | crates/modules/blocks/src/lib.rs:336; post handled by forms.rs, action.rs:226 | The form is closed unless an enabled module takes the record in (action.rs:225-228). | Route `/f/{page}/{block}`; `form_` and `err_` words; `form.lead` styles; consent line. |
| `crates/server/src/demo_link.rs` | 1 | 118 | 3589 | crm | public.rs:47; command `crm.demo_link.open` (demo_link.rs:1-7) | The route stays; its command has no module to run it (not run). | Route `/d/{tag}`; no style, words or pictures. |
| `themes/storefront/shop/catalogue.html` | 1 | 18 | 2148 | shop (theme package, not embedded) | replaces the module template of the same name (themes/storefront/README.md); crates/server/tests/proof_site.rs:312 | Never asked for. | A theme slot inside the shop module, or stays a theme: it is a look, not the module page. |
| `themes/storefront/shop/product.html` | 1 | 35 | 3483 | shop (theme package, not embedded) | replaces the module template of the same name (themes/storefront/README.md); crates/server/tests/proof_site.rs:312 | Never asked for. | A theme slot inside the shop module, or stays a theme: it is a look, not the module page. |
| `themes/storefront/shop/products_block.html` | 1 | 9 | 2197 | shop (theme package, not embedded) | replaces the module template of the same name (themes/storefront/README.md); crates/server/tests/proof_site.rs:312 | Never asked for. | A theme slot inside the shop module, or stays a theme: it is a look, not the module page. |
| `themes/default/demo_down.html` | 1 | 3 | 432 | fleet · karbaft.ir only | crates/server/src/fleet/demos.rs:582 | `/demo/{trade}` answers not found (demos.rs:546); the module is off on every site without `[control_room]` (app.rs:151). | Route `/demo/{trade}`; `demo_down` words; the still picture is site media. |
| `crates/server/src/fleet/demos.rs` | 1 | 586 | 19669 | fleet · karbaft.ir only | crates/server/src/fleet/demos.rs:525 (route) | Stays compiled; gated at demos.rs:428 and 546. | Its own routes and loop. |
| `web/dashboard/src/routes/fleet/** (not tests)` | 11 | 2034 | 73419 | fleet · karbaft.ir only | dashboard routes `/fleet`, `/fleet/requests` | Screens stay in every dashboard build; menu hidden where the module is off (not run). | Dashboard routes, menu entry, messages. |
| `web/dashboard/src/routes/control/**` | 4 | 172 | 6283 | fleet · karbaft.ir only | dashboard route `/control` (control/gate.ts) | Same. | Dashboard route and menu. |
| `web/dashboard/src/lib/messages/{fleet,en/fleet}.ts` | 2 | 673 | 39583 | fleet · karbaft.ir only | imported by the two route trees | Dead words in every build. | Its own message files (already separate). |
| `themes/default/whats-new.html` | 1 | 8 | 443 | karbaft.ir only | crates/server/src/whats_new.rs:74; route public.rs:41 | No module. Served by any Persian site with the built-in brand (whats_new.rs:61-67), customers included. | Route `/whats-new`; `prose` style. |
| `crates/server/src/whats_new.rs` | 1 | 110 | 3905 | karbaft.ir only | public.rs:41 | Same. | Route and embed. |
| `docs/releases/*.md` | 32 | 752 | 92890 | karbaft.ir only | crates/server/src/whats_new.rs:21-23 (RustEmbed), 40-70 | Without them the page is empty. | The notes as content. |
| `brand/karbaft/brand.toml` | 1 | 21 | 586 | karbaft.ir only (name, links, credit) | crates/server/src/brand.rs:21 (include_str) | A site with a `brand/` folder shows its own (brand.rs:3-4). | Text: names, links, credit, colours. |
| `web/dashboard/static/{manifest.webmanifest,favicon.svg,icons/*}` | 5 | 44 | 11589 | karbaft.ir only (the mark and name) | built into the dashboard served by admin.rs | Replaced by a site brand folder (brand.rs; not run). | Pictures and app name, from the brand. |
| `themes/default/base.html` | 1 | 317 | 33402 | shared, with shop and leads parts | extended by every page | Holds module parts: cart tray (310), consent and form styles (146-160), plan and receipt styles (~176-186). | — |
| `themes/default/looks.html` | 1 | 12 | 6864 | shared | base.html:297 | — | — |
| `themes/default/action_bar.html` | 1 | 2 | 448 | shared | base.html:312 | — | — |
| `themes/default/bazdid.html` | 1 | 2 | 1149 | shared | base.html:315 (bazdid/beacon.rs:3) | — | — |
| `themes/default/home.html` | 1 | 5 | 220 | shared | public.rs:1389; api/theme.rs:217 | — | — |
| `themes/default/page.html` | 1 | 8 | 933 | shared | public.rs:1352 | — | — |
| `themes/default/blog.html` | 1 | 8 | 673 | shared | public.rs:1638, 1731 | — | — |
| `themes/default/post.html` | 1 | 9 | 690 | shared | public.rs:1671, 1736 | — | — |
| `themes/default/error.html` | 1 | 17 | 1194 | shared | render.rs:101 | — | — |
| `themes/default/not_found.html` | 1 | 3 | 294 | shared | public.rs:622; end_users.rs:386 | — | — |
| `themes/default/not_open.html` | 1 | 4 | 339 | shared | module_pages.rs:247 (any module page) | — | — |
| `themes/default/notice.html` | 1 | 3 | 305 | shared | booking.rs:522; forms.rs:317; plans.rs:208 | — | — |
| `themes/default/sample_notice.html` | 1 | 3 | 315 | shared | sample_site.rs:340 | — | — |
| `themes/default/member.html` | 1 | 77 | 5196 | shared | end_users.rs:365 | Kernel end users; no module part found by name. | — |
| `themes/default/plans.html` | 1 | 21 | 1920 | shared | plans.rs:231 | Kernel plans. | — |
| `themes/default/receipt.html` | 1 | 22 | 1815 | shared | plans.rs:402 | Kernel plans. | — |
| `themes/default/blocks/* (other 31)` | 31 | 177 | 27738 | shared | crates/modules/blocks/src/lib.rs and layout.rs; header/footer crates/core/src/site/blocks.rs:679-697 | `posts` reads kernel posts; `services`, `faq` draw their own props, no module read. | — |
| `themes/default/static/drawings/*.svg, drawings.json` | 31 | 25 | 53808 | shared (trade art) | served by public.rs:37; drawings.json read at render.rs:153 and layout_props.rs:214 | Trade pictures (teeth, case file, salon, plot, phone) sit in the engine; shipped packs point at some, none at others. | Pictures would travel with their pack. |
| `themes/default/static/samples/*.svg` | 4 | 4 | 1237 | shared | crates/modules/blocks/src/fixtures.json:7-105, pieces/*.json | — | — |
| `themes/default/static/{fonts,icons.svg,FONTS.md}` | 6 | 1384 | 344542 | shared | base.html:30-41; render.rs:133; studio/src/takumi.rs:21-33 | — | — |
| `themes/storefront/** (without shop/)` | 12 | 494 | 39598 | shared (theme package, not embedded; theme.toml names shop and leads) | crates/server/tests/proof_site.rs:312 | — | — |

## Module texts in the shared word files
`crates/server/src/wording.rs` (fa, ar, en) and `wording_pt.rs` hold module words beside kernel ones. Source lines in wording.rs by key prefix, approximate: `bk_` 237 (appointments), `member_` 103 (kernel), `form_` 19 (leads and forms), `demo_` 6 (fleet). wording_pt.rs has 71 lines naming a `bk_` key and 31 a `member_` key. Not added to the totals.

## Not found / not judged
- No renderer in the server is named for a FAQ, services or posts page of its own module; those three blocks are shared.
- The drawings no shipped pack points at may be used by content held in a site's database; not checked.
- Module templates already in their own folders (shop, licenses, journeys, crm, appointments `services_block`) are not listed.

## Commands
```
git ls-files themes; wc -l <file>; wc -c <file>          # sizes
git grep -nE '\{% *(include|extends)' a76d408cc -- themes crates/modules/*/templates
git grep -nE '<file name>.html' a76d408cc -- crates       # renderer of each template
git grep -niE 'karbaft|کاربافت' a76d408cc -- themes crates web/dashboard brand packs
awk over wording.rs, grouping lines by the key prefix
```
