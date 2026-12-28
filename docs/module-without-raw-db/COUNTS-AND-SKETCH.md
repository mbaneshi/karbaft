# A module holds no raw database connection: counts and a sketch (2026-12-28)

Base: `origin/train/v0.18.36` (5e24f4c14). Nothing built, nothing moved.

## Short answer
**The first kind is about 4 calls of 387 (1%), under the tenth, so no module was moved.**
The SDK reads with `Db::get` and `Db::list` only, on the `Db` handle. `Tx`, a public page's `Read` and the
entity hooks hand out a bare connection with no read of any kind.

The four, read by hand: `channels/src/views.rs:253`, `leads/src/follow_up.rs:104`, `appointments/src/approve.rs:52`,
`appointments/src/block.rs:108` (`sdk::base_lang_in`). The middle two share their statement with a write path, so it
stays for that path; and `Db::get` opens its own snapshot, so the first three would read in two snapshots, not one.

## Counts (`scripts/raw-db-calls`, again with `--list` for every call)
The shapes come from the text of the SQL; 6 run-time built statements and the four above were read by hand.
"In a write transaction" means the call is made on a `Tx`; a helper that receives `conn` is sorted by shape even
when some caller passes it a transaction, so that column is a floor.

545 calls: 387 in module code, 158 in test code

| | SDK today | join, sum, count | in a write transaction | other: the SDK offers no such read or write | test code | all |
|---|---:|---:|---:|---:|---:|---:|
| crm | 0 | 11 | 48 | 56 | 57 | 172 |
| appointments | 2 | 10 | 22 | 34 | 33 | 101 |
| shop | 0 | 15 | 19 | 10 | 18 | 62 |
| licenses | 0 | 11 | 1 | 22 | 17 | 51 |
| charges | 0 | 11 | 28 | 1 | 5 | 45 |
| fleet | 0 | 1 | 9 | 13 | 4 | 27 |
| channels | 1 | 1 | 7 | 5 | 5 | 19 |
| content | 0 | 0 | 8 | 7 | 3 | 18 |
| mcp | 0 | 3 | 7 | 2 | 2 | 14 |
| knowledge | 0 | 1 | 0 | 3 | 8 | 12 |
| leads | 1 | 1 | 4 | 1 | 4 | 11 |
| seo | 0 | 0 | 2 | 4 | 0 | 6 |
| aliases | 0 | 0 | 1 | 1 | 0 | 2 |
| studio | 0 | 0 | 0 | 0 | 2 | 2 |
| redirects | 0 | 0 | 0 | 2 | 0 | 2 |
| work | 0 | 0 | 0 | 1 | 0 | 1 |
| **all** | 4 | 65 | 156 | 162 | 158 | 545 |

Writes to the module's own side tables (103): {'update or delete by equality': 32, 'plain insert': 29, 'no': 20, 'upsert': 21, 'delete all': 1}
Own entity reads a get, a find and a count on any connection would carry: {'one row by id': 32, 'rows by simple filter': 59, 'count, simple filter': 4} 95
Calls that name only the module's own tables: 361 

Module code, what it does against whose table:

| | own entity | own side table | kernel | another module's | other | all |
|---|---:|---:|---:|---:|---:|---:|
| write | 7 | 103 | 0 | 0 | 0 | 110 |
| rows by simple filter | 59 | 8 | 0 | 0 | 5 | 72 |
| a filter past the simple form | 18 | 33 | 6 | 0 | 2 | 59 |
| join or subquery | 26 | 28 | 4 | 0 | 0 | 58 |
| one row by id | 35 | 11 | 1 | 0 | 0 | 47 |
| count, sum, max | 15 | 12 | 0 | 0 | 0 | 27 |
| count, simple filter | 4 | 2 | 0 | 0 | 1 | 7 |
| other | 0 | 0 | 0 | 0 | 4 | 4 |
| count | 0 | 0 | 0 | 0 | 3 | 3 |
| **all** | 164 | 197 | 11 | 0 | 15 | 387 |

No module names another module's table (checked also by search). "other" = the table or the SQL is built at run time.

## Sketch for F: three reads, then a choice
Counts are by the shape of the SQL; no call was rewritten to prove it fits.

### 1. The reads asked for: on `Tx`, `Read` and the hook connection, own entity types only
| read | carries |
|---|---:|
| `get(type, id)` | 32 |
| `find(type, [(field, = != < <= > >=, value)] joined by AND, order, limit)` | 59 |
| `count(type, filter)` / `exists` | 4 |
| **all three** | **95 of 387 (25%)** |

With `find` alone the largest share. Joins (26 on own entities), sums and maxima (15) and filters with `IN`, `OR`,
`LIKE`, `COALESCE` (18) stay SQL.

### 2. Side tables are the larger half (197), and entity reads do not touch them
A declared side table (columns as its setup DDL already has them; no new stored shape) with insert, upsert,
update/delete by equality, get, find, count would carry about **104** more (83 of 103 writes, 21 reads).
Together with 1: **199 of 387 (51%)**. The other half needs joins, sums, conditional updates or run-time SQL.

So **no small set of reads makes the sentence "a module holds no raw connection" true.**

### 3. If the aim is that a module cannot touch what is not its own
**361 of 387** calls name only the module's own tables. A connection that the kernel restricts to those tables (and a
short list of kernel reads: 11 calls on `settings`, `site_modules`, `event_log`, `proposal` and others) would keep
their SQL as it is. SQLite's authorizer is the tool. **Not verified:** whether it can be set through our `sqlx`
without `unsafe` code; it acts when a statement is prepared, so a cached statement could pass it; triggers.

**The question for F:** is the fourth step about isolation (then 3) or about modules writing no SQL (then 1 and 2,
and half the calls still remain)?

Also seen, not changed: 7 writes go straight to the module's own entity tables, past the store (no validation,
version or `on_updated` there). Moving them would change behaviour, so they are not of the first kind.
