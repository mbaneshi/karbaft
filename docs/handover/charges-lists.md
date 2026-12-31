# `/charges` from documents: the lists and the sums, no button that writes

With the switches off nothing of the documents is loaded: 295 KB on a first visit, 409 with them on (measured as in `appointments-all.md`; `e2e/switch-off.spec.ts` holds it).

Three documents, one for each of today's tabs: `/charges`, `/charges/expenses`, `/charges/leases`. The switches are off and must stay off: the page is not whole.

**Compared** in the running program, invented names, fa, en, pt, 1280 and 360, dark in fa: 24 views, every amount the same as on today's page. In Portuguese the thousands are parted by a space, as Portuguese does; today's page has a comma.

**Money is in toman, and unknown until the site's currency is known.** The table for records writes rials, as a record's form takes them; for a module's read it writes what pages say. A cell keeps the stored number (column kind `money` or `money-form`) and is written where it is drawn, for the currency may come after the rows: before, the card said 25,500,000 toman and the row beside it 255,000,000 (found by G). While it is not known, and if its answer fails, an amount says "unknown", never a bare number. Tried in a browser on the three pages, the answer late and failing.

The repair is in the shared table and in `showAmount`, so every list has it. **In dev two more lists had it:** every list of records from a document (`recordReads.ts`) and the shop's delivery methods by hand (`methodRow`). They write rials, so only the unit was missing; on a site in euro it would have been cents read as euro.

**All expenses, not the month's.** The chosen building and month reach every read that declares such a filter; the expenses' document says `"month": ""`, so it lists all, as today.

## What is missing before a switch can go on

| Missing | Waits for |
|---|---|
| «پرداخت شد», «ماه تازه», «هزینهٔ تازه», «برگشت» | money: the once-only id said by the command's schema (`x-once`, F) |
| «یادآوری» for who has a number | a button on a row that runs a command; it sends a text message, so the same care |
| «قرارداد تازه» and «ویرایش» | a dialog's form in toman (cell-design); the record's own form takes rials |
| "This month is posted" | goes with «ماه تازه»: today one shows where the other does not |

## What is worse than today, for cell-design

1. **On a phone the month is about twice as long:** each debtor is a card of five lines where today it is two. Wanted: a row of a list, its name and amount on one line.
2. The links to the units' accounts are a table of one column; today they are one line of links.

The building and the month are drawn by the route, under the head (`ViewTree`, `choices`), and stand in the address. A view for a choice does not exist.
