# The four cases against `claude/cut-proof-rollback` 71287e50 (2026-12-28)

`scripts/update-costs-nothing`: **4 of 4 green** with that `karb-ctl`; 4 of 4 red with v0.18.36's.
Its own `deploy/test-cut.sh`: 0 failures.

| Sweep | Cuts | Result |
|---|---|---|
| rollback, every step, three kinds of cut (`cut-upgrade --mode=all --proof`) | 156 + the uncut run | nothing lost in any |
| restore, before and after every step (`pull-the-plug restore`) | 52 | the site starts every time, database and files always from the same side, the second restore succeeds |

Limits: a cut is `kill -9` after or before a command, not a real loss of power. The proof file in the rollback
sweep was **written by the harness**, so this shows the switch is safe, not that the old program reads everything.
Without a proof, rollback changes nothing and says so. Binaries: v0.18.35 and a `dev` build from before v0.18.37.
**Not rerun:** the leftovers, home, payment, message and backup trials.

The harness had to learn the new tool: install its unit files, run `upgrade-recover --pre-start` before a start
(as the unit does), and accept the step that replaced a removed one in two of the four patterns.

13's question (may the four cases stand in a commit with trial, loss, frequency, program?): they do, in
`docs/pull-the-plug/FOUR-CASES.md` (e28c4254).
