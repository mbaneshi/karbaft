# `/charges` and `/charges/unit/[id]` from documents: what stops it

Read on `claude/charges-reads` 8e481b090. Nothing built.

**1. A read's fields have no format.** `NamedRead::gives` and `ReadDecl.fields` hold names only. The answer of 04:47 ("the schema says the format, the document names the order") has a schema to read for a record type. `charges.month` and `charges.unit_account` answer rows that are no record type, so `owed_rial`, `month` and `paid_on` would be drawn as bare numbers and text.

**2. The dashboard cannot draw a module's read in a screen document.** `/v1/reads/{name}` answers on the server; `lib/view` has providers for named routes and for record types (`entities.list`, `entities.row`), none for a module's read. No branch I searched has one.

**3. The two pages are not tables.** Each row is a sentence with its own buttons («یادآوری», «پرداخت شد», «برگشت»), under three sums. "Same look" needs a list piece with row actions and a sums piece, not columns alone.

## The choice for 1

| | What it means | Cost |
|---|---|---|
| **A (proposed)** | A read declares each field's format in the schema's own words (`x-money`, `x-widget: date`, `x-labels`) | a small addition to `core::named_read`; F's yes |
| B | The dashboard guesses from the name (`_rial`, `_on`) | no kernel change; wrong silently when a name lies |
| C | The two pages stay Svelte for now | no cost; the pages do not move |

With A, the module-read provider (2) is mine to write. 3 waits for cell-design's pieces and may need one more (a row with its actions).

## `/charges/setup` (added after F's answer: it goes, the other two wait)

Today's behaviour is pinned in `web/dashboard/src/routes/charges/setup/setup.test.ts` (10 tests; it must stay green, unchanged). Its document is **not written**: `view-head` and `view-action` are on no branch yet, so there is nothing to check a document against.

Besides those two, the page is more than one record type. It reads one (`charges_building`), but it also:

1. runs `charges.setup.units` with two typed numbers (a form that runs a command);
2. reads a pasted spreadsheet table **in the browser** (Jalali days, toman to rials, a heading line, a fault per line), sends it to `charges.setup.leases`, and marks the lines the server refused.

No planned piece does 2. Either the setup page gets one piece of its own for the pasted table, or it stays Svelte with the other two.

## What a list lacks for a row with its own actions (for cell-design)

1. A row's action is given by the route (`ROW_ACTIONS`, `lib/view/rowActions.ts`), one per row; only `StatusList` asks for it, `data-table` does not.
2. These pages need up to two per row («یادآوری» and «پرداخت شد»), and a text in place of a button (no phone; «برگشت» already done).
3. So: `data-table` to ask `ROW_ACTIONS`, and a row to be allowed a list of them, each either a button or a word.

For 13, batch 4, tests only: take `web/dashboard/src/routes/charges/setup/setup.test.ts` from `db659b63c` and nothing else; its 10 tests pass on `train/2` at `55924c08f`.
