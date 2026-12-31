# A unit's account from a document: the balance and the lines, no button that writes

`/charges/unit/[id]`, document `web/dashboard/src/lib/screens/charges-unit.json`. The switch is off and must stay off: the page is not whole. It stands on `claude/charges-lists` and `claude/x-month`, and is handed in after the lighter loading (`claude/whole-pieces`) is in dev.

**Compared** in the running program with invented names: fa, en, pt, 1280 and 360, dark in fa, and a unit without lines. 9 views, every amount and every month the same as on today's page. On a first visit: 290 KB with the switch off, 404 with it on.

**Today's page is pinned** (`unit/account.test.ts`, 7 cases); the document is held to the same answers (`unit/document.test.ts`).

**Found by looking:** an amount below zero read «تومان ۵٬۰۰۰٬۰۰۰−». Persian writes a negative with a hidden left-to-right mark first, and a cell takes its direction from its first letter. Mended in `showAmount`, for every list.

| Missing | Waits for |
|---|---|
| «افزودن مبلغ», «برگشت» | money: the once-only id said by the command's schema (`x-once`, F) |
| A line that was put back stands out | today a word in place of the button; here a column yes/no |
| On a phone a line is a card of six rows, today two lines | the denser row, cell-design (as in `charges-lists.md`) |

The unit's name is read from its record by the route and given to the document as its title.
