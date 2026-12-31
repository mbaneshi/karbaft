# Side tables: the second run, by use

By `contract-crate`, 31 December. Run on `21fd4587b`, invented data only.

**Verdict: yes.** The code does what it should. The names page is behind the
code and should be put right before a module is written against it.

## The product's own table (`leads_follow_up`), real binaries

Built from source: v0.18.35, v0.18.54, `21fd4587b` (`--features leads`).

| case | result |
|---|---|
| site made by either release, started by the candidate, then by the release again | starts each time; earlier rows read, new rows written |
| site made by the candidate, then the release, then the candidate | the same |
| table the kernel makes on a new site | the same text as the releases' own |
| an added column that may be empty | candidate starts and warns |
| a column taken away | candidate does not start |
| an added column, not null, no default | candidate does not start |

The releases started in all three planted cases.

## Declared tables, throwaway tests

- **Key of two columns:** add, taken key, second key left out or empty, not a
  day, `row` and `set_row` refused, a drop with no condition refused, order and
  limit, hostile text in a condition and in an order, a second start.
- **Two writers:** five rounds of twenty at once: one winner for the shared key
  each round, every other write succeeded.
- **Planted tables, refused:** missing column (optional, required, key), wrong
  type (also `VARCHAR`, `INT`, `BOOLEAN`), emptiness that differs, no primary
  key, another key order, extra or missing unique, a view under the name.
- **Planted tables, started:** another spelling of the same table, `WITHOUT
  ROWID`, an extra column that can be left out, an extra partial unique index
  (left to the module, as the piece page says).

## Faults planted in `side_table.rs`, against `tests/side_table.rs`

Caught: missing column accepted, unknown column accepted, unique not compared,
drop with no condition, another module's table, row left after its record,
value not checked, add replacing a row, `row` on a key of several.

Not caught: the check that a required value is given. SQLite refuses the row
anyway where the column is `NOT NULL`. A hand-written table may leave a second
key column without `NOT NULL`; there this check is the only guard.

## To put right

1. `2026-12-31-side-table-names.md` names `kept_for`, `set_rows` and
   `Find::empty`. They are not in this commit.
2. The same page says every value is passed as text and empty text means no
   value. In the code a `Number` takes a JSON number, a `Flag` a boolean, and
   no value is `null`. `"3"` and `""` are refused (tried).
3. A column named `order`, `on`, `group` or `index` passes the declaration and
   stops the start with an SQL syntax error. Names are not quoted.

Not covered: no product module has a key of several columns or a `unique` yet,
so those were run in tests only.
