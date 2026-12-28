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

- `--with-backup` says what goes before it takes it, but counts **only bookings, orders, enquiries, and pages
  and posts**. Payments, wallet entries, users, CRM records and settings go too and are not named.
- A payment **started** after the upgrade and paid stays paid at the gateway, and its row is gone: the
  reconcile job cannot find it, so somebody has to compare with the gateway's list. One started before the
  upgrade is open again in the restored database, and the job asks the gateway about it.
- Files uploaded after the upgrade stay on disk, with no row that points at them.

## Two cheap repairs, neither made

1. Name payments and wallet entries in the `--with-backup` count. karb-ctl, a few lines.
2. A rule for releases: a migration only adds, and the old program starts over it. Then the plain way back
   would exist for ordinary releases. That is a change to how the kernel judges migrations (`core-change`),
   the founder's to decide.

## How it is known

| claim | checked by |
|---|---|
| failing before opening keeps the rows | `test-ctl.sh` "closed," cases; `test-cut.sh` upgrade cuts |
| plain rollback keeps every row | `scripts/there-and-back` step 6, with planted losses |
| refusals (migration, proof, config) | `test-ctl.sh`; the config one also in there-and-back step 5 |
| `--with-backup` and `restore` | `test-ctl.sh`, `test-cut.sh` |
| the payment, wallet and uploads lines | read in the code, **not run** |
