# The engine's 83 queries, by file (dev `f806346b5`, tests apart)

**W** write. **S** plain read of one of its own tables. **C** a read that needs
SQL: a sum, a join, a union, `json_extract` ("Why SQL"). **K** a read of a
kernel table. Numbers in brackets are lines.

| File (`crates/engine/src/`) | W | S | C | K |
|---|---|---|---|---|
| `approval.rs` | – | – | 1 (152) | – |
| `assistant/progress.rs` | – | – | 1 (93) | – |
| `assistant/replay.rs` | – | 1 (19) | – | – |
| `assistant/turn.rs` | 1 (585) | 1 (413) | 1 (829) | 5 (310, 365, 858, 1201, 1278) |
| `budget.rs` | 5 (197, 207, 260, 282, 319) | – | 2 (124, 137) | – |
| `config.rs` | 1 (499) | 1 (512) | – | – |
| `control.rs` | 1 (92) | 1 (123) | – | – |
| `credit.rs` | – | – | 1 (189) | – |
| `journal.rs` | 3 (153, 181, 206) | 5 (126, 134, 225, 264, 326) | – | 1 (280) |
| `park.rs` | 2 (57, 88) | 1 (66) | – | – |
| `retention.rs` | 6 (76, 86, 93, 102, 109, 116) | – | 1 (47) | – |
| `run.rs` | 16 (255, 316, 324, 402, 421, 429, 479, 513, 546, 624, 649, 691, 712, 719, 753, 780) | 5 (385, 561, 598, 744, 808) | 2 (301, 579) | – |
| `schema.rs` | 1 (183) | 2 (178, 206) | – | – |
| `store/alerts.rs` | – | – | – | 1 (13) |
| `store/chat.rs` | 4 (82, 148, 175, 191) | 6 (15, 29, 41, 54, 72, 113) | – | – |
| `workflow.rs` | 2 (348, 359) | 2 (386, 409) | – | – |
| **All** | **42** | **25** | **9** | **7** |

**Records can take none of them today.** `Records` reads a module's own record
types; the engine is no module and its rows are not records.

**What can go this week.**
1. **W, S, C on its own tables (76):** into `src/store/`, one file per table,
   as a move, the way the files service keeps its old tables. SQL does not
   become less; it stands in one folder, counted. No new name. `run.rs` (23)
   is one piece of work, the rest another.
2. **K (7):** each needs a kernel function, a new name, asked first:
   the event log by cause or entity (`assistant/turn.rs` 310 and 1278,
   `journal.rs` 280, `store/alerts.rs` 13), a proposal by origin and key
   (365), which changesets were made after a file (858, joins the engine's
   runs), wallet holds by reference (1201).
3. **One write to a kernel table**, counted in W: `retention.rs` 93 deletes
   decided proposals. It needs a kernel function too.

The steps of "Agent and brief" move six more queries of the server into
`store/`, and the brief's two writes to the outbox with them; they are not in
these 83.
