# The direct writes that are left

Counted on `claude/engine-store` `6bfba91ad` by the guard's own rule
(`sql_that_writes_outside_the_kernel`): 127 lines. The engine's 38 and the files
service's 16 (k1, `files-writes.md`) are counted apart and are not here.
"Reason" is one written for these writes by name. "Today" is judged from the
table's shape; none of it is tried.

| Module | Writes | With a reason | Without | Who | Through the kernel today |
|---|---|---|---|---|---|
| crm | 45 | 0 | 45 | steward's m1, m2 | not judged here |
| licenses | 16 | 0 | 16 | worker 1 | the finder's 2 (program's own text); official text may stand in a side table (F2, `answers-f2.md`); derive's 3 take a whole table, which a side call refuses |
| charges | 10 | 0 | 10 | none named | 1, the lease's title (already gone in batch 10); 9 write rows the database numbers |
| fleet | 8 | 0 | 8 | accounts | 4 go with batch 10; `fleet_demo_check` (3) has a side table's shape |
| shop | 7 | 0 | 7 | none | `shop_order_move` (2) has a side table's shape; the counter (1) adds and reads in one statement; 4 write records inside record hooks |
| knowledge | 4 | 0 | 4 | none | no: rows the database numbers and a full-text index |
| channels | 3 | 0 | 3 | none | no: `channels_seal` has no key |
| content | 3 | 0 | 3 | none | no: a post's text is a person's words; a record would change the stored shape |
| mcp | 3 | 3 (`../handover/mcp-tables.md`) | 0 | none | no: the label is a person's words |
| **modules** | **99** | **3** | **96** | | |

Not modules, 28: the hub 13 (a program with its own database), the visit counter
10 (counters added to in one statement), the server 3 (`heartbeat`,
`proactive_case`: no module owns them), daftar 1, packs 1.
