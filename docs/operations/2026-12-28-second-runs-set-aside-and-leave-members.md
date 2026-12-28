# Second runs: claude/set-aside-pair 002477f49 and claude/leave-members-1 1c9149d0b (2026-12-28)

**Both GREEN; one line to add when leave-members-1 is joined. The gap found in the tests of set-aside-pair is closed on cac7344a8, run here too.** CI throughput; neither is its own work. Nothing was installed anywhere.

## 1. claude/set-aside-pair, on dev 67052936f

| Check | Result |
|---|---|
| deploy/test-ctl.sh | green, 785 lines ok |
| test-ops · test-host-ops · test-job-runner | green, 418 · 150 · 297 |
| also test-restore-drill, test-rollout-backup, test-care, test-home, test-offsite | green |
| shellcheck of karb-ctl and test-ctl.sh (0.12.0) | clean |
| `stop_folds_wal` | green |
| all tests of karb-server | 1,862 with the line above, 0 failed; fmt and clippy clean |
| scripts/there-and-back, pack mobile-shop | everything about the set-aside database is green: 84 PASS. Two FAIL that **dev has too**, see below |
| commit texts and README | say what is done; nothing about an event or a site |

**The changed assertion in test-ctl still checks the same**: the wal's and the shm's whole content after `restore --damaged`. Only the names in it are new.

Planted faults, each taken back:

| Commit | Fault | Red |
|---|---|---|
| names | the wal and shm get the old, separate names | 4 checks |
| names | no word on what belongs together | 1 |
| names | a time already used by a lone `-wal` is taken again | **none: this half of the new condition in `aside_stamp` is not tested** |
| restore | the wal beside the chosen database is ignored | 6 |
| restore | the older spelling is not looked for | 5 |
| restore | a wal that can't be brought in is passed over | 3 |
| restore | works on the chosen file, not on a copy | 3 |
| stop | nothing is closed · only the read pool is closed | `stop_folds_wal`, both times |

there-and-back, the changed lookup:

- With this branch's program the wal is already folded in, so the lookup has nothing to find: the set-aside file alone holds 302 of 302 events.
- So it was run again with a program that doesn't close on stopping: alone 269, with its wal 300 of 300. **The new lookup works.** With only the old spelling in it: 269, red.
- The two FAIL, `up:` and `direct: the same pages: status and words`, name /blog and its posts. The same two come on dev 67052936f with dev's own script and karb-ctl.
  Probably the list with date and summary (007cc1683), which v0.18.35 didn't have; read in the history, not proved. For whoever keeps the script: it expects the words of v0.18.35.
- Not tested by anything: that a stop goes on after 10 seconds when a connection stays in use.

## 2. claude/leave-members-1, joined with v0.18.44's head 8a78d4726 (no conflict)

| Check | Result |
|---|---|
| boundary_ratchet · debt_guard · architecture · leaves_map | green |
| boundary-check · boundary-rises | green, no rise |
| Members and plans | 54 doors counted, the page says 55 |
| Sign-in and staff | 42 doors counted, the page says 43 |
| all of karb-core | 0 failed |
| karb-server with mcp, charges, content, channels | 1919 tests, 0 failed |
| clippy with these features, fmt | clean |
| planted: the currency question at checkout taken out | `a_checkout_is_closed_on_a_site_that_is_not_rial` red |

- Same answer and same error as before: `ensure_rial_site` did the same two steps, and both ways make `CommandError::Other` of a failed connection. `User` was another name for `Actor`.
- **To add at the join:** `UPDATE_LEAVES=1 scripts/boundary-check`. A fall passes without being written down, so while `LEAVES.md` says 55 and 43 each door could come back unseen.
- Four test programs (entitlement, jobs, module_blocks, plans) were red at first: I had deleted their files to make room on the disk. Built and run again: 59 of 59 green.

## Added: set-aside-pair cac7344a8 (only test-ctl.sh changed, 12 lines)

took up cac7344a8. test-ctl green, 789 lines ok (four more), shellcheck clean. The fault that nothing caught before, a time already used by a lone `-wal` taken again, now turns 2 checks red.
The other runs above are of 002477f49; the program and karb-ctl are the same in both, so they weren't repeated.
