# Interface count 10: the base line

- Every one of the 68 routes opened. The 69th address, `/analytics`, only forwards to `/bazdid`.
- A first opening loads 352.5 kB of script and style at the median (gzip); 327.8 kB of that, 93%, is the same on every route.
- On a wide light window axe-core finds nothing. On a narrow dark one it finds one rule broken, critical, on three routes: `/shop/delivery`, `/shop/orders`, `/usage`. All three come from the shared `DataTable`.
- Own states instead of the shared ones: waiting 7 places in 7 files, empty 31 in 26, error 95 in 64, of 161 files read.
- 18 routes were checked with an empty state on the screen, so axe did not see all of their content; they are listed below.

| route | script gzip | style gzip | axe serious and critical | axe others | own waiting | own empty | own error |
|---|---:|---:|---:|---:|---:|---:|---:|
| `/` | 450,513 | 22,722 | 0 / 0 | 0 / 0 | 0 | 4 | 6 |
| `/account` | 322,671 | 9,518 | 0 / 0 | 0 / 0 | 0 | 1 | 5 |
| `/agent` | 441,277 | 22,674 | 0 / 0 | 0 / 0 | 1 | 2 | 4 |
| `/analytics` | 437,104 | 21,447 | 0 / 0 | 0 / 0 | – | – | – |
| `/appointments` | 326,605 | 9,956 | 0 / 0 | 0 / 0 | 0 | 3 | 1 |
| `/appointments/all` | 322,258 | 9,454 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/appointments/closed` | 324,519 | 9,685 | 0 / 0 | 0 / 0 | 0 | 1 | 1 |
| `/appointments/settings` | 358,854 | 14,001 | 0 / 0 | 0 / 0 | 0 | 1 | 3 |
| `/bazdid` | 436,923 | 21,447 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/clicks` | 349,569 | 12,568 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/devices` | 349,674 | 12,707 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/live` | 378,892 | 14,317 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/pages` | 349,558 | 12,568 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/paths` | 378,473 | 13,956 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/places` | 378,933 | 13,987 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/bazdid/sources` | 349,757 | 12,568 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/channels` | 324,399 | 9,656 | 0 / 0 | 0 / 0 | 0 | 3 | 1 |
| `/charges` | 327,782 | 9,492 | 0 / 0 | 0 / 0 | 0 | 1 | 7 |
| `/charges/setup` | 323,841 | 9,339 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/charges/unit/[id]` | 323,580 | 9,263 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/colleagues` | 321,979 | 9,468 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/content/week` | 323,838 | 9,451 | 0 / 0 | 0 / 0 | 0 | 2 | 4 |
| `/control` | 436,106 | 21,172 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/crm` | 336,085 | 9,828 | 0 / 0 | 0 / 0 | 0 | 2 | 4 |
| `/crm/import` | 325,900 | 9,561 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/crm/notice` | 322,414 | 9,572 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/crm/queue` | 327,007 | 9,554 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/daftar` | 321,365 | 9,887 | 0 / 0 | 0 / 0 | 0 | 1 | 0 |
| `/daftar/query` | 432,855 | 21,033 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/daftar/t/[table]` | 435,399 | 20,991 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/dev-kit` | 321,834 | 9,357 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/dev-kit/catalog` | 465,544 | 21,189 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/dev-kit/catalog/[id]` | 469,679 | 21,266 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/e/[type]` | 413,210 | 18,428 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/e/[type]/[id]` | 444,589 | 23,300 | 0 / 0 | 0 / 0 | 2 | 0 | 1 |
| `/end-users` | 374,606 | 13,172 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/files` | 324,939 | 10,195 | 0 / 0 | 0 / 0 | 1 | 0 | 1 |
| `/fleet` | 325,688 | 9,550 | 0 / 0 | 0 / 0 | 0 | 1 | 2 |
| `/fleet/requests` | 334,105 | 10,483 | 0 / 0 | 0 / 0 | 0 | 0 | 5 |
| `/guide` | 319,229 | 9,260 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/guide/[id]` | 431,463 | 20,826 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/inbox` | 334,128 | 10,593 | 0 / 0 | 0 / 0 | 0 | 1 | 2 |
| `/languages` | 320,325 | 9,432 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/login` | 320,964 | 9,437 | 0 / 0 | 0 / 0 | 0 | 0 | 3 |
| `/mcp` | 323,404 | 9,633 | 0 / 0 | 0 / 0 | 0 | 1 | 1 |
| `/modules` | 323,160 | 9,430 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/outbox` | 321,593 | 9,536 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/overview` | 446,169 | 22,513 | 0 / 0 | 0 / 0 | 0 | 4 | 6 |
| `/plans` | 323,744 | 9,544 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/sales` | 341,674 | 10,842 | 0 / 0 | 0 / 0 | 1 | 3 | 3 |
| `/sales/numbers` | 329,748 | 9,790 | 0 / 0 | 0 / 0 | 0 | 2 | 0 |
| `/settings/[group]` | 440,382 | 22,959 | 0 / 0 | 0 / 0 | 2 | 0 | 2 |
| `/setup` | 320,102 | 9,397 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/shop` | 324,586 | 9,431 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/categories` | 378,126 | 13,070 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/categories/[id]` | 437,972 | 21,732 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/delivery` | 378,103 | 13,070 | 0 / 1 | 0 / 0 | 0 | 0 | 0 |
| `/shop/delivery/[id]` | 437,976 | 21,732 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/orders` | 379,228 | 13,424 | 0 / 1 | 0 / 0 | 0 | 0 | 0 |
| `/shop/orders/[id]` | 329,179 | 9,828 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/shop/products/[id]` | 437,968 | 21,732 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/requests` | 378,138 | 13,070 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/requests/[id]` | 437,971 | 21,732 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/shop/settings` | 441,611 | 21,865 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/studio` | 324,346 | 9,323 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |
| `/studio/[id]` | 328,564 | 10,429 | 0 / 0 | 0 / 0 | 0 | 0 | 2 |
| `/translations` | 321,908 | 9,703 | 0 / 0 | 0 / 0 | 0 | 0 | 1 |
| `/usage` | 434,022 | 21,226 | 0 / 1 | 0 / 0 | 0 | 0 | 1 |
| `/wallet` | 432,627 | 20,981 | 0 / 0 | 0 / 0 | 0 | 0 | 0 |

How to read it:

- **Sizes** are bytes of the files the browser asked for on a fresh first opening at 1280 px, as the build's own `.gz` files. Fonts, pictures and data are not in them. Raw sizes are in `10-base-line/loaded.json`.
- **axe** is the number of rules broken, as `1280 px light / 360 px dark`. "Others" is moderate and minor.
- **Own states** are the places in the route's page and the route files it imports. A file two routes import counts in both, so the columns do not add up to the totals below. `/analytics` has no screen, so it has no count.

## Size

| | files | raw | gzip |
|---|---:|---:|---:|
| script on every route | 31 | 1,001,662 | 318,740 |
| style on every route | 7 | 36,424 | 9,059 |

The lightest route for script is `/guide` (489 bytes gzip beyond the shared part). The heaviest is `/dev-kit/catalog/[id]` (150,939 beyond it); among the screens an owner uses it is the home page `/` (131,773 beyond it). `/login` and `/setup` load the whole shared part too.

## Accessibility

| rule | severity | view | routes (elements) |
|---|---|---|---|
| aria-required-children | critical | 360-dark | `/shop/delivery` (1), `/shop/orders` (1), `/usage` (2) |

At 360 px the table hides the headings that cannot be sorted. Where no heading can be sorted, the heading row is left with nothing in it (`DataTable.svelte:439`, `:808`).

axe could not decide, so a person has to look: colour contrast on 23 routes, a control's name against its visible text on 7, one attribute value on `/shop/products/[id]`, and the page inside the preview frame on `/settings/[group]`, which was not checked.

Opened with an empty state on the screen, in whole or in part: `/`, `/appointments`, `/bazdid/clicks`, `/bazdid/paths`, `/channels`, `/control`, `/crm/notice`, `/crm/queue`, `/dev-kit`, `/dev-kit/catalog/[id]`, `/end-users`, `/fleet/requests`, `/inbox`, `/mcp`, `/outbox`, `/plans`, `/translations`, `/usage`. The two `dev-kit` screens show it as a sample. `/agent` opened with the assistant switched off, and `/fleet` with one host that has never reported. Dialogs and menus were not opened.

Seen on the way: `/daftar/t/[table]` is 337 px wider than a 1280 px window.

## Own states

| where | files read | waiting | empty | error |
|---|---:|---:|---:|---:|
| route pages | 65 | 1 in 1 | 14 in 11 | 40 in 24 |
| components beside a route | 51 | 5 in 5 | 14 in 12 | 36 in 27 |
| shared components outside the kit | 45 | 1 in 1 | 3 in 3 | 19 in 13 |
| all | 161 | 7 in 7 | 31 in 26 | 95 in 64 |

Files that use the shared one: `Skeleton` 52, `EmptyState` 39, `ErrorPanel` 52.

- **Waiting**: an element marked busy, or one that prints a "loading" text, with no `Skeleton`.
- **Empty**: what is shown when a list has no rows, or a line that only says there is none, with no `EmptyState`.
- **Error**: an alert, or an element styled as an error, that is not an `ErrorPanel`. Most of the 95 are one line under a form after a failed save. `ErrorPanel` is a box for a screen that failed to load, so not each of them is a wrong choice.

Left out: the kit itself (`src/lib/components`) and the `dev-kit` screens. The waiting and empty places, and the error list, were read by hand once; 17 that fit a rule and are something else are named in `states.mjs`. The list with line numbers is in `10-base-line/states.json`.

## Taking the numbers again

Base: `a76d408cc` (`train/v0.18.37`), 28 December 2026, Chromium 159.0.8154.112, a debug build of `karb`. The sizes were the same in two runs. A run takes about two minutes.

The script makes a throwaway site on this computer from the `dental` and `mobile-shop` packs with their sample people, adds made-up records, and removes it at the end. It refuses any address outside this computer.

```bash
cd web/dashboard && pnpm install --frozen-lockfile && pnpm exec vite build && cd ../..
```

```bash
cargo build --locked -p karb-server --features content,charges,channels,mcp
```

```bash
KARB_BIN=target/debug/karb node docs/operations/ui-count/10-base-line/measure.mjs docs/operations/ui-count/10-base-line/loaded.json
```

```bash
node docs/operations/ui-count/10-base-line/states.mjs > docs/operations/ui-count/10-base-line/states.json
```

```bash
node docs/operations/ui-count/10-base-line/table.mjs
```

If the project's own test browser is not installed, set `CHROMIUM` to a Chromium program. A folder name after `loaded.json` keeps a picture of every screen. The build must be made before `karb` starts: a debug `karb` reads it from the folder.
