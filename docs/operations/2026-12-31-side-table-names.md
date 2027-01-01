# Side tables: the names, to write a module against

By `accounts`, 31 December. F's yes of 30 December, 23:49 UTC. The inside is
being built; a name here changes only if the code shows it must, and then it is
said here.

## Declaring

```rust
SideTable::new("fleet_site_day")
    .shape(1)
    .key("host_id", Column::Id)       // one to three of these
    .key("site", Column::Id)
    .key("day", Column::Day)
    .required("line_json", Column::Machine { max: 4096, made_by: "The host agent writes it." })
    .kept_for(400, "day")             // or .goes_with(TYPE), or .kept_for_ever("why")
```

`.unique(&["post_id", "channel"])` for a rule over several columns.

**A column is no stricter than its source.** Say where each column's values come
from in `crates/modules/all/tests/column_sources.rs`: the kernel, the program, a
record's field or a door. A field's schema is held against the column there; a
column without a line is red.

| kind | holds | read back as |
|---|---|---|
| `Id`, `Moment` | as today | text |
| `Day` | `2026-12-31` | text |
| `Number` | a whole number | number |
| `Flag` | `0` or `1` | true or false |
| `Word(&["a", "b"])` | these words, nothing else | text |
| `Hash` | a digest | text |
| `Machine { max, made_by }` | text a program made, at most `max` bytes | text |

A person's words, never. Every value is passed as text, as today (`"3"`, `"1"`);
empty text on an optional column means no value. No numbering by the database.

## Reading and writing, on `Read` and `Tx`

```rust
row(&t, key)                        // as today: a table with one key column
add_row(&t, first_key, values)      // the other key columns are in `values`
set_row(&t, key, values)            // as today
rows(&t, &find)                     // many; equal rows come by the key columns
set_rows(&t, &find, values)         // Tx: how many were changed
drop_rows(&t, &find)                // Tx: how many went
```

`find` is the records' `Find` (`eq ne lt le gt ge`, `order_by`, `descending`,
`limit`) with one more: `.empty(column)`, the column holds nothing. There is no
`IN`, no `OR`, no join, no sum, one sort column.

## For a maker

The module's `CREATE TABLE` stays as it is, so the stored shape does not change
by a byte; the declaration is given beside it and the kernel checks at start
that the two agree.

**First:** `mcp_api_grant`, `mcp_api_request`, `mcp_api_idempotency`,
`mcp_key_unpublished`, `content_plan`. **Stay SQL** because the database numbers
their rows: `charges_reminder`, `crm_stage_change`. `occupancy` last (it asks
for several calendars at once).
