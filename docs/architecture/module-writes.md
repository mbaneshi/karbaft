# The modules' writes: the common forms, and what stays outside

For: session 5. Counted on `train/b2` `f34ba46ea` and `dev` `86b9d4568` by a script over the SQL text of
`crates/modules`, tests left out; not run. **118 write statements, not the 108 written here before:** the script cut
two files short and missed `mcp` (7) and `content_publication` (3).

## The count (31 December, about 04:20 UTC)

**Left** = writes past the kernel that still have to move. **Done** = moved, on a branch; **none of it is in `dev` yet.**
**Exception** = stays, by name, with its reason below.

| Module | Who | At the start | Done | Exception | Left |
| --- | --- | ---: | ---: | ---: | ---: |
| appointments | steward's team | 15 | 0 | 0 | 15 |
| channels | modular | 2 | 0 | 0 | 2 |
| charges | accounts | 10 | 0 | 5 | 5 |
| content | accounts | 6 | 3 | 0 | 3 |
| crm | steward's team | 43 | 2 | 0 | 41 |
| fleet | accounts | 8 | 0 | 0 | 8 |
| knowledge | not named | 3 | 0 | 1 | 2 |
| licenses | accounts | 16 | 0 | 10 | 6 |
| mcp | mcp | 7 | 3 | 0 | 4 |
| shop | steward's team | 8 | 0 | 1 | 7 |
| **all** | | **118** | **8** | **17** | **93** |

Done sits on `claude/content-plan-side` (content 3), `claude/set-rows` (crm 2) and `claude/mcp-side-tables` (mcp 3).

## Why none of accounts' 19 (charges, fleet, licences) moves today

Read against `f34ba46ea` with `set_rows`; nothing run. `charges_reminder` was to be first: it numbers its own rows, and
`add_row` takes a text key from the caller.

| What is missing | Writes | Which |
| --- | ---: | --- |
| a side table whose rows the table numbers | 4 | `charges_reminder` 1, `charges_run` 1, `charges_expense` 2 |
| a `Tx` in record hooks | 4 | `fleet_demo_check` 3, the check fields of `fleet_fleet_demo` 1 |
| a commit without an event | 4 | `fleet_host_report` 2, `fleet_site_day` 2: a poller writes them; an event each time would fill the log |
| a way for a silent write into a record | 1 | the lease title |
| text, so a record; and "every row" | 6 | `licenses/src/derive_cmd.rs` |

`charges_reminder` and `charges_expense` also hold a person's login name (`by_user`), and a side table holds no personal
data: a numbered key alone would not move them.

## Exceptions by name (the list a guard will hold)

| What | Writes | Why it stays |
| --- | ---: | --- |
| `knowledge_chunk_fts` | 1 | a search index: a virtual table, rebuilt from the chunks |
| `charges_line` | 5 | the money ledger: its own rules of adding, reversing and blanking |
| `shop_order_counter` | 1 | the order number: it must count without a gap or a repeat |
| `licenses/src/import.rs` | 10 | the import of licences: a whole public list replaced at once |

I add none. `knowledge_chunk` (2) waits for hooks on `Tx` and is in Left; so are the 6 writes that rebuild families and
checks in `licenses/src/derive_cmd.rs`, and the silent writes into a record's JSON.

## The forms (of the 108 counted first; the 10 missed ones are not sorted)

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

F agreed the name. No user today: what a side table could hold runs in record hooks or has a number as key, and the other
upserts write free text. Closed until a user comes.

## `content` and `knowledge`

| Writes | Where they stand |
| --- | --- |
| `content_plan`, 3 (add, move, cancel) | moved, on `claude/content-plan-side` |
| `content_publication`, 3 | outside: becomes a record (F) |
| `knowledge_chunk`, 2 (add, remove) | stay: record hooks only (a connection, no `Tx`), free text, a number as key |
| `knowledge_chunk_fts`, 1 | stays: a search index, a virtual table |

## Also named by F (31 December, 03:10 UTC)

- `crm_offer`, `crm_payment`, `content_publication`: become records, after shape changes exist (counted in Left).
- Silent writes into a record's JSON: the lease title (`charges/records.rs`), the count of presses (`crm/offer.rs`), a
  contact's "no" (`crm/said_no.rs`). They want their own half page.
- The one-time statements in `SETUP`.
- Deleting records by a field: find, then delete one by one, each with its event. No new form.
