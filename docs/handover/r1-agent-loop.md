# r1: the assistant's chat loop leaves the kernel

31 December 2026. Branch `claude/row-agent-loop`, base `dev` `a26f48e6a`. For 13 (join), steward worker 3 (run by use), G (the guard's form). Its own file, because `r1.md` stands on `claude/row-markdown`.

| Commit | What |
|---|---|
| `a8d59254c` | change: `command_tools` and `OUR_NOTES` stand beside the command list, in the kernel |
| next | change: three kernel names open for the move |
| `67a24da94` | **move**: `core/agent/` to `engine/agent/`, with `agent_turn` and `agent_answer`. The five files differ in `crate::` -> `karb_core::` and the order of `use` lines, the tests in their `use` lines |
| next | repair: one moved test reads the shared list `page_ops.json` where it stands (red in `67a24da94`) |
| next | change: the queries behind one door, counted |
| next | tests: core no longer names the engine, not even as a dev-dependency |
| last | the two names opened only for the move are closed again; this page |

**What really left.** `crates/core/src` 44,664 -> 42,901 lines: 1,763, not 1,819, because `command_tools` stays. The room is taken back in `line-budget/chat-loop-to-engine.txt`. "Agent and brief" in `LEAVES.md`: 7,269 -> 5,450 lines, 106 -> 79 doors.

**The queries.** 8 came out of the kernel. The engine had 6 of its own for the same two tables. Together they are 10 now, in `crates/engine/src/store/chat.rs`; doubles are one. Two answers were looked at closely: a stored reply is found by conversation and number, the table's key, and its owner is compared after the read, not in the query; an unreadable or foreign one is refused as before.

**The guard, for G.** `debt_guard.rs` counts the engine's `sqlx::query` calls in two numbers: in `src/store/` (10) and beside it (72). Both may only fall; a query that goes into the folder raises one, with its `Raises:` line, and lowers the other. The rule "one folder only" is reached when the second is 0. Both are new names, so `join-counts` takes them exactly as written here or is red.

**Small check, green:** all of `karb-engine` (25 files; `agent_turn` 71, `agent_answer` 21, `assistant` 100, `assistant_answers` 24) · core: `site`, `ai_gate`, `retention`, `ai_observability` · server: `agent_answers`, `agent_api`, `agent_tools`, `assistant_parity`, `bot_api`, `bot_logs`, `chat_documents`, `onboarding`, `stop_kernel_chat`, `roles`, `boundary_ratchet` · `scripts/boundary-check` · clippy with `-D warnings`, fmt.
**Not run:** the 22 parts, the browser, a real model.
