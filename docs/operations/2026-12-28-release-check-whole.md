# release-check run whole on claude/cut-proof-for-dev

For session 5. Written by session accounts, 28 December. `scripts/release-check v0.18.37 57f95c4de`, 15
minutes, this cloud machine, stand-in systemd. Verdict: **the gate is CLOSED**.

| part | result | why |
|---|---|---|
| there_and_back, 11 packs | failed | no FAIL line in any pack; each counts what going back **over the backup** loses, and this branch allows no loss on any way |
| upgrade, 11 packs | not run | one skip in each: "a style only NEW has". The new program only reads the new block styles, so none can be written |
| rehearsal | not run | `deploy/rehearsal` is on claude/rehearsal, not in this tree |
| assistant | passed | |

- With the rule-4 proposal's reader and loss list (claude/release-proof-common), the same 11
  there_and_back logs judge as **passed**. That rule is the founder's.
- The other two would still close it: `upgrade-check` has to stop counting that skip (or write an older
  new style), and the rehearsal has to be joined. Both are in contract-file's lane.
- So on this branch `scripts/promote` would refuse every release. Joining the lock turns it on.
- `test-release-lock.sh` fails here on one line, "CI no longer runs this test": the CI step is left out,
  being the founder's. With the step put back it passes.
- Never tried in there_and_back: orders (7 packs, shop off), bookings (6, no booking page), a module
  switched off after the update (6). A module switched off before it: all 11.
