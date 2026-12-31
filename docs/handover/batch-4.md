# Batch 4: what is in it

Head: `claude/batch-4-tree` 5c142b7e3, on `train/tree` ecfa94df8. `claude/batch-4` (no `-tree`) is the older
line and is not the head: a commit inside one joined branch raised a number with no reason, and that line was
made again on a new branch instead of being rewritten.

On 5c142b7e3: `scripts/join-current` 0, `scripts/boundary-check` 0, `scripts/boundary-rises` 0, `brand_only` green,
the release note's check ok. The whole server and workspace tests were NOT run to the end here: stopped on 5's
word, 13 runs them on the machines.

"Read" is what stands in the readers' pages; "none found" means this session saw no answer for that commit, not
that nobody read it. "By use" is the same: what this session saw written down.

| piece (source) | what it does, for a person or a builder | in the head | read | by use | Raises |
|---|---|---|---|---|---|
| crm and booking, fourth piece (`crm-booking-6` e9b875bdc) | booking and crm ask and write more through the kernel; reads that stay SQL are in `src/sql` | f7fc17bd3 | G yes | m2 and the steward: same | SQL_TEXTS_IN_THE_FOLDERS 6 to 13; SQLITE_ONLY_LINES_IN_THE_FOLDERS 32 to 53 |
| the notice's clients (`crm-booking-7` 8fa3e9fe6) | the clients of a notice are read by SQL again | c94759f91 | G yes | none found (crm and server tests green) | MODULE_CONNECTIONS_TAKEN 332 to 335; RAW_QUERIES 253 to 256; SQLITE_ONLY 343 to 347; SQLITE_TYPES 220 to 221 |
| the agent's door (`door-checks` 6da2c2ccb) | the kernel files what an agent proposes, for an agent only | 0cd57b904 | F2 yes to 1c61c036e; 6da2c2ccb is F2's one line, its own answer none found | none found | keys-and-mcp lines 1112 to 1132 |
| Keys and MCP on side tables (`mcp-side-tables` a322dda41) | the four key tables are declared side tables | 1d3ea841d | F2 yes | none found | keys-and-mcp lines 1132 to 1134 |
| files service (`files-step-files-b` 18ca267c5) | the files service is its own library, `karb-files` | 9588cef1a | F2 yes | worker 2: no difference (5's word) | ASKS_THE_FILES_TABLES end_user.rs 1 to 2 (made at the join) |
| reads for pages (`reads-on-train-3` 9c1cc9dc5) | a dashboard page reads the schedule, the bookings ahead and the charges by name | 252911e1a | F2 yes to 3b9f22a29, 02aafe95d, 6e3c732c6; 31bd52a5a none found | none found | LINES_IN_A_CIRCLE +12; dashboard-shell 2561 to 2585; dashboard-views 3286 to 3315 |
| limits test (`limits-key` 8a90bd007) | a test no longer fails by chance | 7a522719a | none found | tests only | |
| visitor numbers (`row-visitor-numbers` 12556e08c) | visitor numbers are their own library, `karb-visits` | 61ad4760d | G yes | none found (G ran 253 tests) | CONNECTIONS 335 to 339; RAW_QUERIES 256 to 285; SQLITE_TYPES 221 to 239; booking 1670 to 1672; stays-server 9190 to 9228 |
| outbox pause (`outbox-pause-on-dev` 98da4d48f) | a channel waits after a send that got no answer | 827c28771 | F2 yes to c40bfaab1; the clock repair 0a90af2f8 none found | none found | |
| decisions (`decisions-1` 8090454b0) | FD-131 to FD-136 written down | 0a89012b2 | paper | | |
| who-proposed (03a99d2f4) | what waits for a person is told to staff, an agent with the right and timed work only | b89b8228d | F2 yes | none found | |
| languages (596829f29, without its parent) | stored languages that cannot be read leave none, the pages still answer | 21e16837e | F2 yes; its parent 254fef702 is not in (F2: not read) | none found | |
| hooks (`hook-side` 8fc68a3b0, `hook-add-rows` 13d826120) | a record hook sets and cancels jobs and adds many side rows at once | 9e5ff6601, ad3a98bba | F yes; F2 yes to 67d111f08, 8fc68a3b0, 13d826120 | none found | LINES_IN_A_CIRCLE: +12 and +30 |
| customer tests (`customer-guards` 19e99687f, `customer-tests` 64a85fa6e) | tests of what a customer is given, and that no real type is a customer's yet | 970cd0628, 0552faddd | none found | tests only | |
| five test commits (74fb29d4b, db659b63c, f9461c04d, ffdfaa1ed, 0190e08ad) | the payment callback, `/charges/setup` as it is, module pages and POST addresses are tested | 56ff21dd8 to 46a85c198 | G on db659b63c's one changed test; the rest none found | tests only | |

Joins of the bases: ddcfa82cf, e6dcb2807 (e5b4aadd3, LINES_IN_A_CIRCLE 18256 to 18267), f666aa2c8 (b404bd610),
`train/tree` (2d48acb20, LINES_IN_A_CIRCLE 12848 to 12860). Release note lines: 5c142b7e3.

## To look at

- **Side tables of Keys and MCP are in.** 5's first list named them; 5's later list says "mcp" waits and names the
  door checks only. This session read "mcp" as the MCP move, which is not in.
- `f9461c04d` and `ffdfaa1ed` were taken as "0190e08ad with its two parents".
- `69ec89b53` is not in: it only notes a handover of pages that wait.
- `by-use` 96a56affc is not in: it is not in the closed list.
- `db659b63c` came without its handover page.
