# The modules' writes: the common forms, and what stays outside

For: session 5. On `train/b2` `d9f7a3ec9`: 108 write statements under `crates/modules` (G counts the same). Sorted by a
script over the SQL text and spot-checked; not run.

| Form | How often | Kernel |
| --- | --- | --- |
| add one row | 26 | record create, side `add_row` |
| remove by one column | 26 | side `drop_rows`; a record only by its id |
| insert or change | 15 | two calls, `add_row` then `set_row` (one key column) |
| change one row by id | 12 | record update, side `set_row` |
| change only if it still is so | 7 | record update with the version; side: `set_rows` on `claude/set-rows` |
| the rest (subquery or list, one field inside a record, insert unless there, every row, several conditions, from a select) | 22 | partly |

Side tables hold no free text, so a table with text reaches the side calls only as a record.

## `put_row` (insert or change): not built

F agreed the name. No first user exists today: the upserts whose values a side table can hold run in record hooks, which
get a connection and no `Tx`, or are keyed by a number; the others write free text.

## Outside by name (F, 31 December, 03:10 UTC)

- `crm_offer`, `crm_payment`, `content_publication`: become records, after shape changes exist.
- `charges_line` (the money ledger), the licences import, `shop_order_counter` (order numbers).
- Silent writes into a record's JSON: the lease title (`charges/records.rs`), the count of presses (`crm/offer.rs`), a
  contact's "no" (`crm/said_no.rs`). They want their own half page.
- The one-time statements in `SETUP`.
- Deleting records by a field: find, then delete one by one, each with its event. No new form.
