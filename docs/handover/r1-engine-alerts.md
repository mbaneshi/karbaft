# r1: the engine's alerts leave the server

31 December 2026. Branch `claude/row-engine-alerts`, on top of `claude/row-agent-loop` (`ddd851d0`). The founder said yes to this move in r1's window on 31 December, after reading its size and that the 22 parts have not run. It joins behind `claude/row-agent-loop`, after the whole test.

- `server/engine_alerts.rs` (301 lines) is gone from the server. The code is `engine/src/owner_alerts.rs`, moved in its own commit; only the path in one `use` line differs.
- Its seven tests need a whole site and stand in `crates/server/tests/engine_alerts.rs`. No expectation changed. The two event names are written out there, so a renamed event is red.
- Its one query (was this alert logged in the last day) stands in `engine/src/store/alerts.rs`. The engine's count: 11 in the folder, 72 beside it.
- "Agent and brief" in `LEAVES.md`: 5,450 -> 5,149 lines, 79 doors as before.
- Green: `engine_alerts` 7, all of `karb-engine`, `scripts/boundary-check`, clippy with `-D warnings`, fmt. Not run: the 22 parts.
