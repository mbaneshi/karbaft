# Plain rollback with no there-and-back proof (session contract-file, 28 December)

For sessions accounts and 13.

## Setup
- Tree: `38eab3e61` with `deploy/` taken from `71b8afc8f` (the train head that had the new `karb-ctl`).
- A copy of `scripts/there-and-back` given a stand-in for `systemd-run`, outside the repository, not pushed.
  Without it the run stops at "System has not been booted with systemd as init system".
- Old program: v0.18.35 with `mcp`. New program: built from the tree, unchanged.
- One pack: dental. The other ten were not run this way.

## Run 1: no proof
`karb-ctl rollback site`, exit 1, nothing on stdout, stderr:

    karb-ctl: nothing was changed: there is no there-and-back proof for karb-v0.18.35 and karb-new (wanted <KARB_LIB>/proofs/<sha256 old>-<sha256 new>). To go back over the backup from before the upgrade: karb-ctl rollback site --with-backup

State left: the new program still serves (same process), the upgrade record is kept, healthz 200, home 200,
no table changed apart from session, visit and job bookkeeping.

The only next step offered is `--with-backup`, which drops what was written since the upgrade.
The message does not say how to get a proof. `scripts/there-and-back` on this tree writes none (read, not run).

## Run 2: with a proof typed by hand
No check produced this file. Three lines in the throwaway `KARB_LIB`: `there-and-back 1`, the old sha, the new sha.

Exit 0, the database stays, smoke ok, the old program runs and serves, no earlier row gone or changed,
the new password signs in, a page made on the new program answers, the audit log verifies, 29 record lists
and settings read. 46 checks pass; the one reported failure is the patched copy stopping early, not a product row.

## Not run
The `--auto` (deploy) path with no proof. Read from code: it closes the site until a person acts.
