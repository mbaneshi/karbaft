# The named reads the visit pages need

For F and `mcp`, to settle the named read's form on. Read from the pages and `api/bazdid.rs`; not tried. "Range" is `from` and `to`, inclusive local days, chosen in the address.

| Page | Read | Goes in | Comes out |
|---|---|---|---|
| clicks | `bazdid.clicks` | range, limit 200 | rows (path, kind, target, clicks) and one value: how many rows are left out |
| devices | `bazdid.devices` | range | four row sets (class, system, browser, screen; each views, visitors) |
| pages | `bazdid.pages` | range, limit 200 | rows (path, views, visitors, avg seconds, entries, exits) and the left-out count |
| sources | `bazdid.sources` | range, limit 200 | rows (host, kind, views, visitors), the left-out count, **and totals by kind** (a second row set) |
| paths | `bazdid.paths` | range, limit 200 | both: two values (sessions, avg session seconds) and rows (steps, sessions) |
| paths | `bazdid.entries`, `bazdid.exits` (today: `pages`) | range, 5 | rows (path, count) |
| live | `bazdid.live` | nothing; asked again every 15 s, not while hidden | both: two values (visitors now, last seen; plus the answer's time) and rows (path, visitors) |

`places` (not asked for): range, limit 200; rows (country, province, city, views, visitors) and the left-out count; the map needs the country and province rows.

The `overview` read also takes `compare` (the previous period); none of the above does.

## Two things the form has to allow, found by reading

- **Totals the page adds up itself.** The sources page sums its at most 200 rows by kind, so past 200 hosts the chart leaves some out. The read should answer the totals.
- **Entry and exit pages** are the top 5 picked from the 200 *most viewed* pages, so a busy entry page outside those 200 is missed. A read of its own answers it.

Both are today's behaviour; changing either changes what a person sees only on a large site.
