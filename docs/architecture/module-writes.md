# The direct writes that are left

## Where this stands (31 December 2026): the table is closed

Outside the engine's own 38 and the files service's 16, there were 127 lines
of writing SQL. **40 are gone** on branches not all merged yet (licences 16,
crm 11, fleet 8, channels 3, charges 2). **87 are left:**

| Stay | Lines | Why |
|---|---|---|
| By F's decision (`docs/answers.md` on `claude/f-answers`, `d061a6aa5`) | 36 | they hold a person's words, or need the number the database gives; neither a new column kind nor record types before the big version: no customer sees a difference |
| For good | 30 | the hub's own database 13, the visit counter 10, the server's own tables 3, daftar 1, knowledge's full-text index 2, the pack loader's ledger 1 |
| Start-up repairs for earlier versions | 8 | while those versions are supported |
| The rest | 13 | the abilities below would reach them; none is being built |

F's rule for what comes: **a person's words are a record, not a side table and
not new SQL.** The guard's count
(`sql_that_writes_outside_the_kernel`) only falls.

## The first count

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

## What would free the writes that are left

Counted again with the guard's rule on a trial join of `claude/batch-9`,
`claude/batch-10`, `claude/engine-store`, `claude/licenses-writes` and
`claude/channels-command` (test files' conflicts taken from the later branch;
the join is not kept): 127 lines, of which the engine's own 38 are not sorted
here. That leaves 89. Sorted by reading the code; nothing is tried or built.

The three abilities:

- **fill**: a record's own program fields set before its one write
  (`Entity::fill`, batch 10).
- **goes with**: rows or records removed with another record.
- **set a field**: a hook sets one field of another record, with no new version.

| Group | Lines | Which |
|---|---|---|
| Done on `claude/kernel-can` | 2 | crm `notice.rs` the price row and `nudge.rs` `crm_offer_seen`'s row; both needed a kernel fix first (a number key took no row) |
| Something else: written inside another module's transaction | 1 | crm `direct.rs` `queue`: appointments, leads and channels call it, and a side call reaches only the caller's own tables |
| **fill** | **3** | shop `save`, the claim's line (fill alone frees it: its fields are read from its order); shop `save`, the order's line (also needs the counter and the cart's reads); crm offer reply's rewrite of itself (also needs a hook to read `crm_offer`) |
| **goes with** | **2** | shop claims leaving with their order; crm `crm_stage_change` leaving with its deal (a counted table) |
| **set a field** | **3** | shop claim marks its order (a plain set); crm reply's `presses` (adds to a number); crm `said_no` `keep` (also a new version, and appends to notes) |
| Follow, once the shop's claim hook is free | 2 | shop `shop_order_move` |
| Something else: a person's words, or a number the database gives and the caller needs | 36 | crm 20 (`crm_offer` 11 and its `crm_offer_seen` 2, `crm_next_step` 4, `crm_payment` 2, `crm_notice` 1), charges 8, mcp 3, content 3, knowledge 2 |
| Something else: add to a number and read it | 1 | shop `shop_order_counter` |
| Something else: a hook drops the record it is creating | 1 | crm offer reply |
| Start-up SQL, repairs for earlier versions | 8 | crm `guard.rs` 3, `history.rs` 2, `said_no.rs` 2, `offer.rs` 1; they stay while those versions are supported |
| Stays for good | 30 | hub 13 (a program with its own database); visits 10 (its own counters, added in one statement; not a module); server 3 (`heartbeat`, `proactive_case`: no module owns them); daftar 1 (writes any table by its description); packs `pack_seed` (the kernel's table, written by the pack loader, which is no module); knowledge 2 (a full-text index and its trigger) |

So fill would reach 3 (1 by itself), goes with 2, a field set 3 (1 by itself):
8 of 89, and 2 more follow them. The largest group, 36, waits on none of the
three: it is the rule that a side table holds no person's words, and numbers
that are not given back. Whether the kernel gets one more ability, or none, is
F's and the founder's to decide.

Fleet: batch 10 already holds none of its 8 (what is left is in its tests).

## Leftover: a refusal that answers 500

The generic `channels_thread.*` and `channels_message.*` create, update, delete
and erase are refused by the record's hook, and the caller gets
`500 internal server error`, before the change of `claude/channels-command` and
after it. A refusal should be a 4xx with a sentence.

## For F: the 36 that wait on words or on a number

Two cases, then what each change would reach. Judged from the code; nothing is
tried.

**A person's words.** `content.publication` queues a post with `text`
(`crates/modules/content/src/lib.rs`, `INSERT INTO content_publication … VALUES`).
The side calls could do the statement (`add_row`, then `set_row` when the row
is there). What they lack is a column that may hold the text: a side column is
an id, a moment, a day, a number, a flag, one of fixed words, a hash, or text a
program made. There is no honest way to say this inside today's names:
`Column::Machine` would be a false statement about who wrote it.

**A number given back.** `charges` records a payment and returns the line's
number, which a later reversal names (`crates/modules/charges/src/book.rs`,
`INSERT INTO charges_line … 'payment'`, `last_insert_rowid`). `append` returns
nothing. The smallest change in an existing call: `append` returns the number
the database gave. But the row also holds what a person typed (the tracking
number), so this alone does not move it.

| Change | Frees, of the 36 |
|---|---|
| `append` returns the number, alone | **0**: every write that needs the number also holds a person's words |
| Words in a side table, alone | **28**: crm 19 (`crm_offer` 10, its `crm_offer_seen` 2, `crm_next_step` 4, `crm_payment` 2, `crm_notice` 1), mcp 3, content 3, charges 2, knowledge 1 |
| Both | **36**: the other 8 are `crm_offer`'s insert 1, charges 6, knowledge's chunk 1 |

The choice for words is not a small one, and it is not in an existing call:
either one new column kind (a person's words), allowed only on a table that
says how those words are erased; or these tables become record types
(`Entity`), which already hold words and are erased, at the price of a changed
stored shape and a move of the data. The rule that a side table holds no
person's words is a protection; loosening it is F's to decide.

Some of the crm writes also run inside record hooks that hold a connection;
those hooks must move to the newer form (`deleted`, `updated`) as well.

The writes that stay have their reason beside each in the code
(`claude/write-reasons`), the hub's, the visit counter's, the server's,
daftar's, the pack loader's and knowledge's two among them.
