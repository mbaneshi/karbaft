# The release lock (FD-72)

`scripts/promote` tags only when `scripts/release-gate` finds a green verdict for exactly the tree it is about to tag.

    scripts/release-check v0.18.35 origin/dev

It builds both programs from git, runs `scripts/upgrade-all` and `scripts/there-and-back` once per pack and
`deploy/rehearsal` once and `crates/server/tests/only_read.rs` once, and writes `<git dir>/release-check/<tree>.json`. Only invented data, only this machine.
It needs docker, gpg, pnpm and cargo, and about 20 GB of free disk.

- A part is "passed", "failed" or "not run". Only "passed" releases. A skipped step of something a pack has
  is "not run".
- A part passes only when every step that must be there says PASS: the rehearsal's steps and counts are in
  `release-check`, the steps of the two pack parts in `release-steps.txt`. A missing step, a skip of something
  the pack has, or a line the lock does not know closes it. The exit status alone proves nothing.
  When a part's words change, the lock stays closed until they are written there.
- The `assistant` part requires `the_assistant_cannot_add_one`, `the_assistant_cannot_add_one_in_a_durable_run`
  and `a_stored_one_is_drawn_kept_and_can_be_removed` to say ok by name: what `there-and-back` cannot try.
- **Proposal, not adopted.** "Lost nothing" is rule 4, read per way. The plain way (`karb-ctl rollback`):
  any LOST line is "failed", even when the script that reports it exits 0. The way over the backup
  (`rollback --with-backup`, step 3 of `there-and-back`): its losses are printed and must be exactly those in
  `release-losses.txt` for that pack; one more or one fewer is "failed". The upgrade part has no such list.
- Every pack of the tree must be in the verdict. A pack the last release did not ship has no old site, so it
  is "not run" and closes the gate. Today there is no such pack.
- `scripts/there-and-back` has its old tag written in it (v0.18.35). After the next release its parts are
  "not run" until it takes the tag from its caller.
- No switch and no variable opens the gate. The verdict is a local file: it stops a forgotten check, not a
  person who writes the file by hand.
- CI runs `scripts/test-release-lock.sh`: the lock holds, and it turns red when `promote` stops asking, when a
  pack is left out, and when "not run" counts as passed.

On `dev` b812767b8 with these parts only (27 December): closed. `deploy/rehearsal` is not on `dev` yet, so it
is "not run"; it is judged once its branch joins. `upgrade` passes and `there_and_back` fails in every pack.
A full run takes 7 to 11 minutes on 4 cores.
