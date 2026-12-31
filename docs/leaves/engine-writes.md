# The engine's 42 writes: which tables could be side tables (one page, for F)

Read on dev `f806346b5`. Nothing built. A side table may hold no person's
words and no personal data.

| Table | Writes | Could it be a side table |
|---|---|---|
| `engine_control`, `engine_workflow`, `engine_cap_raise` | 4 | Yes, logged: each write already appends its event in the same transaction |
| `engine_spend` | 1 | Yes, `unlogged`: a meter of model calls |
| `engine_alert_sent`, `engine_run_key` | 3 | Yes, `unlogged`: claims |
| `engine_chat_turn`, `bot_turn` | 5 | Yes, `unlogged`: ids and states of a turn (`proposal_ids` as a machine column) |
| `engine_config_version` | 3 | Yes, `unlogged`: kept by its hash, no personal data |
| `engine_run` | 16 | **No** as it stands: `input` holds what the person typed |
| `engine_step` | 6 | **No** as it stands: `output` holds the model's and tools' text |
| `agent_message` | 1 | **No**: the chat itself |
| `engine_approval` | 1 | **No**: its input, summary and result |
| `engine_schema_version` | 1 | No: the schema's own bookkeeping |
| `proposal` (kernel's) | 1 | a kernel function, on the other page |

**16 of 42 could; 26 could not.** For the 26 there are two ways, F's choice:
the words leave these rows (into records, which have rights and erasure), and
the rest becomes side rows; or the engine keeps its own SQL on its own tables
in one folder, counted, as F allowed the files service.

**What stands in the way of the 16.** `setup(SideTable)` is a module's and the
engine is none (the same question as its addresses). A table is named for its
module, so `engine_` asks for that id; `bot_turn` has no such name. These
tables exist: whether a declaration accepts an existing table is not tried, and
a side table cannot gain a column later.

**Cost, measured on one.** One row per transaction, 3 rounds of 3,000, release
build, this machine: plain SQL 253–313 µs, side row (`db.write`, `add_row`,
`commit`, unlogged) 357–432 µs: **0.1 to 0.17 ms more for each write**. A step
of a run writes a few rows and calls a model for seconds, so the cost is not
what decides. A conditional write (the journal writes only while the lease
holds) would also read the lease row first; not measured.
