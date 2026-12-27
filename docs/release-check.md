# The release lock (FD-72)

`scripts/promote` tags only when `scripts/release-gate` finds a green verdict for exactly the tree it is about to tag.

    scripts/release-check v0.18.35 origin/dev

It builds both programs from git, runs `scripts/upgrade-all` and `scripts/there-and-back` once per pack and
`deploy/rehearsal` once, and writes `<git dir>/release-check/<tree>.json`. Only invented data, only this machine.
It needs docker, gpg, pnpm and cargo, and about 20 GB of free disk.

- A part is "passed", "failed" or "not run". Only "passed" releases. A skipped step of something a pack has
  is "not run".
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

On `dev` b812767b8 with the parts merged in (27 December): closed. `there_and_back` fails in all 11 packs;
`upgrade` passes in all 11; the rehearsal passes. A full run took 11 minutes with a cold build and 7 to 8 with a
warm one, on 4 cores.
