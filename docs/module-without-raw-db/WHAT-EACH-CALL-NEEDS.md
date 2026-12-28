# What each of the 387 raw calls needs to go away (2026-12-28)

Base 5e24f4c14. One verdict per call, read by hand: `scripts/raw-db-verdicts --list` (387 lines: verdict, file:line,
SQL). The script fails if a call has no verdict. Nothing was rewritten to prove a verdict; a `get` or `put` on a side
table assumes that table is declared as a record with that key.

| sort | code | what would make the call go away | calls | where most |
|---|---|---|---:|---|
| plain read or write | `today` | nothing: the SDK has it | 4 | appointments 2, channels 1, leads 1 |
| plain read or write | `get` | read a record by its key on a Tx, page Read or hook | 59 | crm 24, appointments 15, licenses 6 |
| plain read or write | `put` | insert, update, upsert or delete one record by its key | 71 | crm 23, appointments 11, licenses 9 |
| a read the store lacks | `find` | find: rows of one record type by filter, order, limit (or all) | 95 | crm 28, appointments 24, shop 13 |
| a read the store lacks | `count` | count / exists with a filter | 31 | crm 12, appointments 6, charges 4 |
| a read the store lacks | `agg` | sum, max, min or grouped count | 10 | charges 6, licenses 2, shop 2 |
| a read the store lacks | `join` | a join or subquery over two record types or more | 48 | charges 10, licenses 10, shop 10 |
| a read the store lacks | `kernel` | a named kernel read (settings, event log, outbox, site) | 8 | channels 2, content 2, fleet 2 |
| a write the store lacks | `many` | delete or update every record matching a filter | 18 | crm 6, appointments 3, fleet 2 |
| a constraint | `unique` | unique over one or more fields (also: do once per request) | 13 | charges 5, content 2, fleet 2 |
| a constraint | `open` | unique while open (a filtered unique) | 5 | crm 4, fleet 1 |
| a constraint | `overlap` | no overlap | 3 | appointments 2, charges 1 |
| not by a read or constraint | `guard` | write only if the row is still as read, in one statement | 8 | crm 6, mcp 2 |
| not by a read or constraint | `writer` | a record type only its module's commands may write | 8 | channels 3, crm 3, shop 2 |
| not by a read or constraint | `fts` | full-text index and ranked search | 2 | knowledge 2 |
| not by a read or constraint | `seq` | a gapless number | 1 | shop 1 |
| not by a read or constraint | `savepoint` | part of a transaction undone and the rest kept | 1 | crm 1 |
| reaches no table | `sql` | plain Rust (random bytes, a date test) | 2 | shop 2 |
| **all** | | | **387** | |

| in the asked sorts | calls |
|---|---:|
| a plain read or write of a record (4 possible today) | 134 |
| a read the store lacks (`find` 95, `join` 48, `count` 31, `agg` 10, kernel 8) | 192 |
| a write the store lacks: by filter | 18 |
| a constraint between records | 21 |
| not by either, or reaching nothing | 22 |

Raw writes to a module's own entity tables counted as `put` skip the store today (validation, version,
`on_updated`): moving them changes behaviour and each needs its own test.

## For `export`: the constraints
| constraint | calls | already held by an index or key | adds something new |
|---|---:|---|---|
| unique (incl. once per request) | 13 | 10 | site name across requests and customer sites, domain (`fleet/demo.rs:209`, `request.rs:614`); one claim per digits (`shop/order.rs:966`) |
| unique while open | 5 | **none** | one draft offer and one ready offer per opportunity, one unused payment reference, one open outreach draft, one live request per site name |
| no overlap | 3 | 2 (the occupancy key) | lease dates of one unit (`charges/records.rs:134`) |
| balance not below zero | **0** | | no call checks one |
| declared sum | **0** | | no call checks one |

So do not build a balance or a sum constraint. Where an index already holds the rule, the call is the check that
answers the person or replays a request: a constraint replaces it only if it returns the row that is in the way.
(Indexes read from the setup SQL; "none" means none found there.)

## For session 3: what "raw" means
> **A call is raw when the handle it runs on can touch a table that is not the calling module's.**
> The text of the statement does not matter.

Count two numbers, because one can fall while the other does not:
1. **Calls:** every `sqlx` statement in module code (not tests) on such a handle: `query`, `query_as`,
   `query_scalar`, and `raw_sql` or `QueryBuilder` should they appear (none today). Today 387.
2. **Doors:** the ways a module gets such a handle: `Tx::conn()`, `Read::conn()`, the connection given to an entity
   hook, a `SqlitePool` passed in (`aliases`, `fleet`, `mcp`, `redirects`), and the `sdk::sqlx` re-export.
   **Reach is gone only when no door is left**, whatever the first number says. Module setup SQL is in neither count.

A statement on a handle the kernel has confined to the module's own tables is SQL, not raw.

## What should stay SQL on purpose, and what reaches further
Stay as SQL (own tables; raw today only because the handle is open):
- full-text index and ranked search (`knowledge/store.rs:81,202`);
- the shop's filtered, sorted, paged search and its count (`catalogue.rs:318,341`);
- the debtor report and the building's figures (`charges/views.rs:57,64`), the shop's work figures
  (`order_commands.rs:668`);
- the partial rollback inside a tick (`crm/pulse.rs:311`).

A kernel record type for any of these would be a query language. **None of them needs reach beyond its own module.**

**Reach beyond the module's own tables is 11 calls**, and each should become a named kernel read, not stay raw:
`settings` (2), `site_modules`, `proposal`, `event_log` (2), `site_post`, `outbox` in two joins
(`crm/notice.rs:661`, `outreach.rs:1137`), and `sqlite_master` (2, asking whether the module's own table exists).
