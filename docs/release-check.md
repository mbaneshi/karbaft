# The release lock (FD-72)

`scripts/promote` tags only when `scripts/release-gate` finds a green verdict for exactly the tree it is about to tag.

    scripts/release-check v0.18.35 origin/dev

It builds both programs from git, runs `scripts/upgrade-all` and `scripts/there-and-back` once per pack and
`deploy/rehearsal` once, and writes `<git dir>/release-check/<tree>.json`. Only invented data, only this machine.
It needs docker, gpg, pnpm and cargo, and about 20 GB of free disk.

- A part is "passed", "failed" or "not run". Only "passed" releases. A skipped step of something a pack has
  is "not run".
- A part passes only when every step that must be there says PASS: the rehearsal's steps and counts are in
  `release-check`, the steps of the two pack parts in `release-steps.txt`. A missing step, a skip of something
  the pack has, or a line the lock does not know closes it. The exit status alone proves nothing.
  When a part's words change, the lock stays closed until they are written there.
- "Lost nothing" is rule 4: a pack whose way back reports something lost is "failed", even when the script
  that reports it exits 0.
- Every pack of the tree must be in the verdict. A pack the last release did not ship has no old site, so it
  is "not run" and closes the gate. Today there is no such pack.
- `scripts/there-and-back` has its old tag written in it (v0.18.35). After the next release its parts are
  "not run" until it takes the tag from its caller.
- No switch and no variable opens the gate. The verdict is a local file: it stops a forgotten check, not a
  person who writes the file by hand.
- CI runs `scripts/test-release-lock.sh`: the lock holds, and it turns red when `promote` stops asking, when a
  pack is left out, and when "not run" counts as passed.

On batch/bundle-5 (1e2118ab0) with the lock and the rehearsal joined (28 December): closed, as it should be.
`upgrade` passes in 11 of 11 packs; `there_and_back` fails in 11 and the rehearsal fails, each naming what going
back loses. With those losses taken out the rehearsal's log reads as passed: no line of it is unknown to the
lock. A full run takes about 8 minutes on 4 cores.

`scripts/there-and-back --pack=restaurant` of claude/lane-f-read-only-styles 6e2b2effc, not yet joined: 90 passed,
0 failed, 2 not tried; the old program reads everything. Step 5: with a `currency` line `karb-ctl rollback` exits 1
and the site is down (that branch's karb-ctl; claude/cut-proof-rollback was not tried). The way back still lists
what it loses, and the lock reads that list as failed. When it is joined here, its renamed steps go into
`release-steps.txt` and its skip "the assistant adding a key" needs a decision: today it closes the lock.
