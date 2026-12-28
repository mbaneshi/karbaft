# Which data survives a way back

For session 5. Written by session accounts, 28 December, on karb-ctl of claude/cut-proof-rollback. None of
this is in a release, and none ran under real systemd.

## The short answer

- **An update that fails before the site opens loses nothing.** Nobody could write.
- **After the site has opened**, everything survives only through the plain `karb-ctl rollback`, and that one
  is refused when the new version added a database migration, has no there-and-back proof, or the config
  file has a line the old program does not read.
- **Otherwise the only way back loses what came after the update**, payments and wallet entries included.
  FD-72's rule 2 ("what was done after the update stays") does not hold for such a release.

## By way back

| way back | database rows | uploads, themes, apps, brand | config and keys | what is lost |
|---|---|---|---|---|
| upgrade or `deploy` failing before opening (by itself, also after a power cut) | as before the upgrade, a migration's changes included | left as they are | untouched | nothing anybody did |
| `rollback` (plain) | stay, with everything written since | stay | untouched | nothing; rows the old program has no screen for are not shown until the next update, and it says which |
| `rollback --with-backup` | the backup from before the upgrade | stay as they are now | untouched | every row written since the upgrade |
| `restore <backup>` | that backup | that backup's, unless `--database-only` | untouched | everything newer than that backup |
| by itself, for a program without maintenance mode (went up open) | backup only if nothing was written; otherwise the site is closed for a person | left | untouched | nothing by itself |

The database that is replaced is kept beside the new one as `karb.db.before-<time>`, and replaced file
folders as `<folder>.before-<time>`. Bringing rows back out of them is hand work; there is no tool for it.

## What the loss means

- `--with-backup` names, before it takes them, **every table that holds rows newer than the backup**, money
  first, with a count, and what was removed since and comes back. A table added later is named too.
- A payment **started** after the upgrade and paid stays paid at the gateway, and its row is gone: the site
  never asks about it again, so somebody has to compare with the gateway's list.
- A payment started before the upgrade is open again in the restored database: its return, or the reconcile
  job, settles it.
- Files uploaded after the upgrade stay on disk, with no row that points at them.

## Seen with made-up data (28 December)

v0.18.36, this branch's `karb-ctl`, a made-up gateway on the same machine, stand-in systemd. Two payments
started before the update and left unpaid (1001, 1002); after it one started and paid (1003) and one file
uploaded; then `--with-backup`.

- Named: payments started 1, wallet entries 3, wallet balances 1, wallet holds 1, uploaded files 1, and more.
- The row of 1003 and its wallet entry were gone; the gateway still said paid; the site did not ask about it.
- 1001, paid afterwards, was credited by its return. 1002, paid and aged 20 minutes by hand, was credited by
  the reconcile job.
- The uploaded file was still on disk; no row pointed at it.

## One repair left, not made

A migration only adds, and the old program starts over it. Then the plain way back would exist for releases
that change the database. That is a change to how the kernel judges migrations (`core-change`), the founder's;
the case is handed to the page on change of shape. Until it is decided, session 5's rule stands: no release
carries a new or changed migration, so the plain way back applies (it still needs its proof).

## How it is known

| claim | checked by |
|---|---|
| failing before opening keeps the rows | `test-ctl.sh` "closed," cases; `test-cut.sh` upgrade cuts |
| plain rollback keeps every row | `scripts/there-and-back` step 6, with planted losses |
| refusals (migration, proof, config) | `test-ctl.sh`; the config one also in there-and-back step 5 |
| `--with-backup` names every table | `test-ctl.sh`, with a planted fixed list |
| `--with-backup` and `restore` | `test-ctl.sh`, `test-cut.sh` |
| the payment, wallet and uploads lines | the run above |
