# The side-table piece: for F, before any code

By `accounts`, 31 December. About the kernel's `SideTable`.

**Asked:** list rows by a column, delete, a key of two or three columns, rows
numbered by the database.

**Found:** those four alone free almost nothing. A side table holds only ids
and moments ("no free text and no personal data"), and must go with a record of
its module. Of the tables in the list, `charges_reminder` alone fits (2
queries).

**So three more are needed, or the tables stay:**

| more | why | to decide |
|---|---|---|
| number and text columns | amounts, counts, titles, stored JSON | may a side table hold text? The rule "no personal data" would stay, held by review only |
| a table that goes with no record | mcp has no records; a ledger or a day's line outlives any one | who then clears it |
| unique over columns | run, plan, publication rely on it; without it a new site's table is weaker than an old one | partial indexes and the ledger's triggers stay as the module's own SQL |

**Shape.** `.key()` two or three times; `.numbered()`; `rows(&table, &Find)`,
the same `Find` as records; `drop_rows(&table, &Find)`. About 150 to 200 net
kernel lines, a guess until written.

**What it would free**, estimated from the tables' shapes: charges about 18 of
32, fleet 11, content 11, mcp 8, channels 3, knowledge 2; about 53. licenses
none: it needs joins.

**Still missing after it:** sums; joins; `IS NULL` in `Find`; a second sort
column (publications are listed by three); a write with a condition (a read
and a write in one transaction can stand in, as there is one writer).

**My advice:** yes to number and text columns and to unique; a record stays the
home of anything about a person. Ledger tables (money) move last or not at all.
