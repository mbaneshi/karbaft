# The modules' queries: what goes now, what waits

By `accounts`, 30 December. A list, no code. For F to read before anybody
writes.

Counted on `claude/seo-without-sql` (redirects and seo gone): every
`sqlx::query` in a module's source outside its tests, 352. crm (110) and
appointments (60) are left out. Each was sorted by reading its SQL; the code
around it was read only here and there, so a row can be off by a few.

**Corrected after:** the "side table" column (11) is wrong. A side table holds
only ids and moments and must go with a record, so those tables cannot be
declared as they are. Read the 11 as "not yet": 25 go now, 117 need a piece.

## By module

"Now" is `find`, `find_as`, `count`, `get`, records in hooks. "Side table" is
the one-key row read, add and set the kernel already has, once the table is
declared as one. "Not yet" needs a piece below.

| module | queries | now | side table | not yet |
|---|---|---|---|---|
| aliases | 2 | 2 | | |
| work | 1 | 1 | | |
| channels | 12 | 6 | | 6 |
| fleet | 23 | 7 | 3 | 13 |
| content | 15 | 1 | 6 | 8 |
| charges | 40 | 8 | | 32 |
| mcp | 12 | | 2 | 10 |
| knowledge | 4 | | | 4 |
| licenses | 33 | | | 33 |
| sum | 142 | 25 | 11 | 106 |
| shop, rough, looked at only | 40 | about 19 | | about 21 |

"Now" is not free everywhere: where SQL used `OR`, `IN`, `lower` or `trim`,
it is one or two finds and a filter in Rust. Fine for a short list, not for a
long one. Where SQL broke a tie by `rowid`, `find` breaks it by `id`.

## What is missing, by kind

| piece | what it is | who needs it |
|---|---|---|
| more of a side table | list by a column, delete, a key of two or three columns, rows numbered by the database | charges' ledger, expense, run and reminder tables (most of its 32); fleet 8; content 5; mcp most of 10; channels 3 (a table with no key); licenses all |
| sum and group | a total, a total per lease | charges 6, licenses 1 |
| join inside one module | two of its own tables in one read | licenses 10, shop about 9, charges 2, fleet 2 |
| write of many rows | replace or clear a set at once | licenses 11 (the import and the derive), mcp 2, charges 1 |
| quiet write | change a field of its own record with no event and no new version | charges 1, fleet 1 |
| read what another owns | settings, the event log, proposals, the module switch, the site's posts | content 3 (one of them a join), fleet 2, channels 2 |
| order by a worked-out value | newest of three times | channels 1 |
| text search | a full-text index | knowledge 2 (its other 2 are the table behind it) |

The kinds overlap (a sum over a join counts in both), so the rows do not add up
to 106. Not checked: whether `Entity::updated` hands over the old values; if it
does, one of fleet's two goes.

## Which next

1. **aliases and work together**: 3 queries, all with what is there. Nothing new
   in the kernel. Both end with no SQL.
2. **channels**: 6 go with nothing new. It ends with no SQL only with three
   small things: its one keyless table, two reads of what the kernel keeps, one
   worked-out order.
3. **fleet or content**, after the side table can list and delete. That one
   piece frees the most outside licenses and charges.

**Waits:** licenses (no records at all, eight tables of its own, joins,
whole-table writes: the biggest single piece); charges (a ledger: needs sums and
numbered rows, and money should not move on a first try); knowledge (text
search); mcp (writes that carry a condition). shop is contract-crate's ground.
