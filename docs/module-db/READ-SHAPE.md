# A read by key and a read by simple filter (proposal; no code)

For the founder, after session F. Counted on `claude/module-db-1` (#1459, 375 raw calls), from the SQL text and the verdicts of
`e8983452c`. No call was rewritten to prove it fits, so every number is an upper bound.

## The shape: three new names in `core::sdk`
```rust
pub trait Records {   // implemented by Db, Tx, Read and Hook
    async fn get(&mut self, type_: &str, id: &str) -> Result<Option<Value>, CommandError>;
    async fn find(&mut self, type_: &str, find: &Find) -> Result<Vec<Value>, CommandError>;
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
| `Hook` | 3 more | changes the signature of `on_created`, `on_updated`, `on_deleted` (up to 48 lines of module source) |
| no name: the server passes a `Read` to functions that take a pool | 5 more | a server change (aliases, seo) |
| **all** | **74 of 375** | 28 of the 66 in the first two rows are in appointments |

The rows are not independent: a helper that a hook or a pool reader shares with others needs that row too. Redirects'
one call, counted under `Find`, is such a case (the example below).

## What it refuses
- A type this module did not register, another module's included; a handle that carries no module (a `Read` a module
  opened from a pool itself) refuses everything.
- A field the type's schema does not have (`id`, `created_at`, `updated_at` aside); a value other than text, number, yes/no.
- `OR`, `IN`, `LIKE`, `IS NULL`, expressions, `rowid` order, a join, a count, a sum, chosen columns, any write.

It does not cover 25 reads by filter for these reasons (among them `views.rs` and `outreach.rs:1029`, which break ties
by `rowid`), nor crm's two reads by key in `direct.rs`: other modules call those on their own transaction, so the
handle would be theirs and be refused.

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
1. `Records` and `Find` (66 calls). 2. `Hook` as well (3 calls, a changed hook signature). 3. The server change for
pool readers (5 calls). Each name raises `SDK_NAMES` (93), which the guard lets only fall, so the commit that adds it
needs a `Raises:` line.
