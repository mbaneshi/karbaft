Head 1, the table's repair and the Portuguese words: `782ac85eaf4d64d7f85c5940ec040f45a256aac0`
Head 2, both pages drawn from their documents (on top of head 1): `7ddcc0579ac02b7f4d33ad8f7011a86a868a40a8`
Base: `train/v0.18.39` `927426c563d83d5cbd32d71f369ca17e55451973`. This file is a third commit on the same branch, `claude/ui-count-10-repairs`.
Whole browser suite in the project's official image (`mcr.microsoft.com/playwright:v1.66.0-noble`, offline): head 1 1,042 passed, 6 failed; head 2 1,042 passed, 6 failed. The same six fail on the untouched base; see "Six pictures that fail before this work".
`searchable` stays in `list-detail`: it is the only way a view can leave out the search box, which a table with no visible text column needs because the server answers every search there with nothing (`crates/daftar/src/browse.rs:383`); taking it out of the description and the adapter alone turns `descriptions.test.ts` red.

# Repairs after the interface count (issue 670)

## 1. The shared table on a narrow window

**The fault.** At 360 px a table without a sortable column and without row selection kept a heading row whose cells were all hidden. axe-core calls that `aria-required-children`, critical. It was reported for `/shop/delivery`, `/shop/orders` and `/usage` in dark. The tests found it on `/end-users` as well, and in light as in dark.

**The repair.** One rule in `DataTable.svelte`, inside the narrow layout: a heading row with nothing left to show is hidden as a whole. Nothing changes on screen: `/shop/orders` at 360 px dark is 0 pixels apart before and after.

**The tests.** Every axe test of a route that uses the table now runs at 360 and at 1280 px, plus a new one for the result of a Daftar query.

| planted fault | what turned red |
|---|---|
| the rule taken out of `DataTable.svelte` | 8 axe tests: `/usage`, `/end-users`, `/shop/delivery`, `/shop/orders`, each in light and dark |

## 2. The visits overview in Portuguese

The overview's document has a Portuguese twin (`screens/pt/bazdid-overview.json`), with the words the page's own drawing already used.

| planted fault | what turned red |
|---|---|
| the English words under `pt/` | the words test and the page-load test in `screens.test.ts` |
| the right words, but Portuguese still given the English document | the page-load test |

## 3. Both pages drawn from their documents (head 2)

`TREE_SCREENS` is on for `bazdid-overview` and `daftar-table`. The eight unit tests now set the switch themselves, so both drawings stay tested; the browser test expects the document.

| planted fault | what turned red |
|---|---|
| both switches off again | 2 unit tests in `screens.test.ts` and the overview test in `e2e/screens.spec.ts` |

**Pixels**, in the official image, at allowance 0, in Persian, English and Portuguese, 360 and 1280 px, light and dark:

| compared | visits overview | table page |
|---|---|---|
| page's own drawing against the document, at head 1 | 0 in all 12 | 0 to 50 pixels |
| `505d9304`, page's own drawing, against head 2 | 0 in all 12 | 0 in 10; 50 pixels in 2 |
| control: `505d9304`, before the Portuguese words, own drawing against the document | Portuguese 5,060 to 10,061; the others 0 | 0 to 50 pixels |

The table page's few pixels are a colour step of 1 or 2 out of 255. Two runs of unchanged code differ in the same way, so they do not come from the switch. The "before" pictures are from `505d9304`; the files of these two pages are the same in the base.

**Pictures for the founder**, before and after beside each other, in `10-repairs/`: `visits-overview.png`, `table-page.png`, `visits-overview-portuguese.png`, `orders-narrow.png`. Only the Portuguese one shows a difference, and it compares the document before and after its words, not what a person sees today.

The comment on `TREE_SCREENS` said a screen is switched on "after the founder has looked". That look has not happened yet; head 1 can be taken alone.

## Other checks, at head 2

- Dashboard unit tests: 1,960 passed. svelte-check: 0 errors. Style lint and token check pass.
- Server: `--test screens` 5 passed, `--test views` 6 passed.

## Six pictures that fail before this work

`faq-empty 360`, `posts 360` and `fleet demos list 360`, light and dark, are 22 px taller than their reference pictures. The untouched base fails the same six with the same pixel counts. `9f2bf54f` made the search hint longer, so it takes a second line at 360 px, and its message says the pictures must be refreshed. They are not refreshed here. The train has since shortened the hint (`05900866`), so the pictures can stay as they are.

## Seen, not changed

- The operator home is also drawn from its document and has no Portuguese twin, so it shows English on a Portuguese dashboard.
- With the switch on, no browser test draws the overview's own markup any more; unit tests still do. Whether to keep that markup is a separate choice.
- When a table read has a fixed search text (`where.q`), what a person types replaces it (`web/dashboard/src/lib/view/apiReads.ts:119`).
- No test sets `searchable` to false.

## Not tried

A real server (every answer was mocked with made-up data), real phones, other browsers, a screen reader.
