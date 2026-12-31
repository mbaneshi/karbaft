# A unit's account from a document: one word is missing, for F

`/charges/unit/[id]` is pinned as it is today (`web/dashboard/src/routes/charges/unit/account.test.ts`). The document is not written. All it needs is there (the read `charges.unit_account`, a head, a figure, a list), but for one thing.

**The question.** Each line of the account belongs to a Jalali month, stored as `1405-10` and shown as «دی ۱۴۰۵». In a list from a read a field is written as its schema says, and no word of the vocabulary (`crates/tree/src/definition.rs`) says "this text is a Jalali month". To know it by its form would be a guess, as the length of a number was.

| | What it means |
|---|---|
| **A (proposed)** | A keyword on a field, `x-month`, yes: "a Jalali month, `YYYY-MM`". Read by the dashboard's lists. One line in the vocabulary. First uses: `charges.unit_account` (month), `charges.month` (month) |
| B | The read gives the words beside it (`month_label`), as `appointments.upcoming` gives `day_label` |
| C | The list shows `1405-10` |

B would put Persian words in the answer again, and the English page would have to undo them, as it does for the day. C is worse than today.

**After that**, as with the other rent pages: lists and figures only, no button that writes, the switch off, and not handed in before the lighter loading (`claude/whole-pieces`) is in dev.
