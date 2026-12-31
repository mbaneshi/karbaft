# A read by key and a read by simple filter (proposal; no code)

For the founder, after session F. Counted on `claude/module-db-1` (#1459, 375 raw calls), from the SQL text and the verdicts of
`e8983452c`. No call was rewritten to prove it fits, so every number is an upper bound.

## The shape: three new names in `core::sdk`
```rust
pub trait Records {   // implemented by Db, Tx, Read and Hook
    async fn get(&mut self, type_: &str, id: &str) -> Result<Option<Value>, CommandError>;
    async fn find(&mut self, type_: &str, find: &Find) -> Result<Vec<Value>, CommandError>;
    async fn count(&mut self, type_: &str, find: &Find) -> Result<i64, CommandError>;
}
Find::all()                                   // every row
    .eq(field, v) .ne(..) .lt(..) .le(..) .gt(..) .ge(..)   // joined by AND
    .order_by(field) .descending() .limit(n)  // without order_by: created_at, then id
pub struct Hook<'a>   // what an entity hook gets instead of &mut SqliteConnection
```
A row is `{id, version, data, created_at, updated_at}`. `Db::get` stays as it is. A row whose `data` is not JSON comes
back with `data: null`, so a caller that skips unreadable rows still does.

| name | calls it removes | condition |
|---|---:|---|
| `Records` (`get`) | 26 | the helper takes `&mut impl Records` instead of a connection |
| `Find` (`find`) | 40 | the same |
| no further name: `count` on `Records` | 6 | counts and existence checks by the same filter, one of them a uniqueness check |
| `Hook` | 7 more | changes the signature of `on_created`, `on_updated`, `on_deleted` (up to 48 lines of module source) |
| no name: the server passes a `Read` to functions that take a pool | 5 more | a server change (aliases, seo) |
| **all** | **84 of 375** | 30 of the 72 in the first three rows are in appointments |

The rows are not independent: a helper that a hook or a pool reader shares with others needs that row too. Redirects'
one call, counted under `Find`, is such a case (the example below).

## What it refuses
- A type this module did not register, another module's included; a handle that carries no module (a `Read` a module
  opened from a pool itself) refuses everything.
- A field the type's schema does not have (`id`, `created_at`, `updated_at` aside); a value other than text, number, yes/no.
- `OR`, `IN`, `LIKE`, `IS NULL`, expressions, `rowid` order, a join, a sum or maximum, chosen columns, any write.

It does not cover 25 reads by filter for these reasons (among them `views.rs` and `outreach.rs:1029`, which break ties
by `rowid`), nor crm's two reads by key in `direct.rs`: other modules call those on their own transaction, so the
handle would be theirs and be refused.

## Counts with a filter, and the two with an aggregate
The owner's-work door (`refactor/owner-work-train`, not in `dev`, not among the 375) adds three:

| | what it asks | with this shape |
|---|---|---|
| `work/owner.rs` | open tasks due today, and overdue (two `FILTER` counts) | yes: two `count` calls on one `Read` |
| `leads/owner.rs` | new leads and the oldest one (`COUNT`, `MIN(created_at)`) | no: it reads a missing status as `new` (`COALESCE`). Without that rule: `count`, and `find` by creation with limit 1 |
| `licenses/owner.rs` | any licence that is not a demo's (`id NOT LIKE`) | no: needs a "does not start with" condition |

**No aggregate name is proposed.** Of the 9 raw calls that sum, take a maximum or group, 7 are on side tables and 2
(`shop/facts.rs`, `shop/order_commands.rs`) need `COALESCE` or `OR`. A sum over records would remove none.

## The rest of the list: what names it would take
| what my list shows | of 375 | what it would take | removes |
|---|---:|---|---|
| read by key or filter (`get` 52, `find` 94, `today` 4) | 150 | the above; the rest is on side tables or past the simple form | in the first table |
| counts (`count`) | 30 | the above; the rest the same | in the first table |
| write one row (`put`) | 71 | side tables declared to the kernel, a second family of names | about 104 with their reads and deletes (counted at 387, not again) |
| delete or update by filter (`many`) | 18 | the same family | part of the 104 |
| joins (`join`) | 48 | nothing small; stays SQL | 0 |
| sums, maxima, groups (`agg`) | 9 | see above | 0 |
| constraints (`unique` 13, `open` 5, `overlap` 3) | 21 | a constraint per kind | not counted; `count` answers 3 of the checks |
| the kernel's own tables (`kernel`) | 8 | one named kernel read each (settings, event log, outbox, site) | up to 8, a name for one or two calls each |
| `writer` 8, `guard` 8, `fts` 2, `seq` 1, `savepoint` 1 | 20 | stays the module's own SQL | 0 |

## How a module is kept to its own records
The handle carries the module's list of record types, put there by the kernel: `Db` has it today, `Tx` and `db.read()`
take it from `Db`, `Hook` from the record being saved, a public page's `Read` from the module that declared the page
(a change in the kernel and in the server). The module names a type and fields; the kernel builds the SQL from the
type's table and checked field names, and binds the values. It writes `json_extract(data,'$.f')` as modules do today, so
the indexes on those expressions are still used.

**Limit:** `conn()` stays, so this keeps a module to its own records only through these two methods. The module is
confined when that door is gone too, and these names alone don't remove it.

## Worked example: redirects (1 call to 0)
```rust
// today: used by the save hook (a connection) and by lookup (a pool)
async fn all_rules(conn: &mut SqliteConnection) -> anyhow::Result<Vec<Rule>> {
    sqlx::query_as("SELECT data FROM redirects_redirects_rule").fetch_all(conn).await ...
}
// after
async fn all_rules(records: &mut impl Records) -> anyhow::Result<Vec<Rule>> {
    Ok(parse(records.find(RedirectRule::TYPE, &Find::all()).await?))
}
async fn on_created(hook: &mut Hook<'_>, ..)        // was tx: &mut SqliteConnection
pub async fn lookup(read: &mut Read, path: &str)    // was pool: &SqlitePool; the server makes the Read
```
One thing to test first: today's query has no `ORDER BY`, `find` orders by creation. If two rules share an address,
which one wins must stay the same. Every `find` that replaces an unordered query has this question.

## What the founder is asked
1. `Records` and `Find` (72 calls). 2. `Hook` as well (7 calls, a changed hook signature). 3. The server change for
pool readers (5 calls). Each name raises `SDK_NAMES` (93), which the guard lets only fall, so the commit that adds it
needs a `Raises:` line.
