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
