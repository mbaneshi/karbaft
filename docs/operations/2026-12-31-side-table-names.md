# Side tables: the names, to write a module against

By `accounts`, 31 December. As the code is at `21fd4587b` (`claude/side-table`); it replaces the page written before
the inside was built.

## Declaring

```rust
// in the module's `register`
m.setup(
    SideTable::new("fleet_site_day")
        .key("host_id", Column::Id) // one to three of these
        .key("site", Column::Id)
        .key("day", Column::Day)
        .required("line_json", Column::Machine { max: 4096, made_by: "The host agent writes it." })
        .optional("seen", Column::Flag)
        .unique(&["host_id", "day"]) // a rule over several columns, if there is one
        .kept_for_ever("why the rows stay"),
);
```

A table says one of two things, or the program does not start:

- `.goes_with(TYPE)`: the row goes when the module's record of the same key is deleted. A table with one key column only.
- `.kept_for_ever("why")`: the rows stay.

Names of tables and columns are `a-z`, `0-9` and `_`. `.shape` stays 1: the kernel cannot add a later column yet.

| kind | holds | given and read back as |
|---|---|---|
| `Id` | up to 100 bytes, no space or control character | text |
| `Moment` | RFC 3339 | text |
| `Day` | `2026-12-31` | text |
| `Number` | a whole number | number |
| `Flag` | yes or no | true or false |
| `Word(&["a", "b"])` | these words, nothing else | text |
| `Hash` | up to 128 bytes, no space | text |
| `Machine { max, made_by }` | text a program made, at most `max` bytes; `made_by` says who | text |

A person's words, never. No numbering by the database.

## Reading and writing

```rust
// Read and Tx
row(&t, key)                     // a table with one key column; the row without its key
rows(&t, &find)                  // whole rows; equal ones come by the key columns
// Tx only
add_row(&t, first_key, values)   // the other key columns are in `values`
set_row(&t, key, values)         // a table with one key column; false: no such row
drop_rows(&t, &find)             // how many went
```

`values` is `&[(&str, Value)]`, as in `Find`: `json!("text")`, `json!(3)`, `json!(true)`, and `Value::Null` for no value
(an optional column). Empty text is a value, not "no value".

`add_row` answers `false` when the key or a uniqueness is taken, and leaves that row as it is. Anything else that is
wrong is an error.

`find` is the records' `Find` (`eq ne lt le gt ge`, `order_by`, `descending`, `limit`). `drop_rows` needs at least one
condition and takes no order or limit. There is no `IN`, no `OR`, no join, no sum, one sort column.

## Not there until its first user

`set_rows` (many rows at once), `Find::empty` (a column that holds nothing) and `kept_for` (rows that go after so many
days). Their code and tests are on `claude/side-table-later`. A table inside a record hook comes with its first user
from `crm` or `booking`.

## For a maker

**The kernel writes `CREATE TABLE`.** Take the module's own statement out. A site that already has the table keeps it:
at start the stored table must mean what is declared (columns, their types, which may be empty, the key, what is
unique), or the program does not start and names the column. A column the declaration does not know, which a row can be
written without, is only logged: a newer version added it.

So a declaration for an existing table copies its meaning exactly. If the old table has something a declaration cannot
say (a `CHECK`, a default on a declared column, another type), say so before writing: a new site would be made without
it.

**First:** `mcp_api_grant`, `mcp_api_request`, `mcp_api_idempotency`, `mcp_key_unpublished`, `content_plan`.
**Stay SQL** because the database numbers their rows: `charges_reminder`, `crm_stage_change`. `occupancy` last (it asks
for several calendars at once).
