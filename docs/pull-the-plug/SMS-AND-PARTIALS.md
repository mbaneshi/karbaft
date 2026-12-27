# Two questions, settled (2026-12-27). Nothing repaired. dev b812767b only.

## A. Can what a killed backup leaves be taken for a good one?

**By name: the partial file, no. A half-made set, yes.**

Show both: `scripts/pull-the-plug leftovers --new KDEV -n 40`.

### The partial file (`.karb-STAMP.db.partial`)
- Known, from the code: everything that picks a backup asks for `karb-*.db` (`rotate`, `latest` in
  `crates/core/src/backup.rs`; `newest_backup`, `checked_since`, `cmd_backup_files` in `karb-ctl`; `karb-care`;
  `karb-offsite`). The leading dot and the `.partial` ending keep it out of all of them.
- Seen: with only partials left, `karb status --backup-dir` says "no backup found". No later backup removes
  them, with `--keep-days 0` either (first run: 60 files left by 40 kills, 3.7 GB with the live database 200 MB).
- Seen: `karb-ctl restore` given a partial BY HAND refuses an empty one and one with no SQLite header
  (exit 1), and **accepts one that has a header** (exit 0).
- Seen: the header partials of the first run (5) had every table's row count equal to the live database, with a
  `-journal` file beside them.
- Suspected, not shown: a header partial that is not complete can exist. None was seen.

### The half set (the backup unit dies between the database copy and the files archive)
- How: `backup-files` cut (`kill -9`) as it starts `tar -c`.
- Left: `karb-STAMP.db`, its `.sha256`, and `.karb-STAMP.files.tar.list`. No `karb-STAMP.files.tar`.
- Seen: it is the newest backup; **`checked_since` counts it as a checked set**; `karb-ctl restore` takes it,
  restores the database only, exits 0, and says only afterwards that files were not restored.
- What tells the operator: `status --json` has `"backup_has_files": false`. `karb-backup@.service` has
  `OnFailure=karb-backup-alert@`; after a power cut nothing has failed, so (suspected, no real systemd here)
  no alert.
- Seen elsewhere in the code, not run here: `upgrade-release` refuses a backup without its files archive.
- How often: 1 of 1, at one planted moment. v0.18.35: not run.

## B. Does an SMS that goes out twice leave a trace the operator can see?

**No trace in karb was found.**

Show: `scripts/pull-the-plug message --new KDEV -n 4` (tries 0 and 2 send twice).

- Seen after a double send: the outbox row is `sent`, `attempts` 1, `last_error` empty, `provider_id` is the
  second send's only; no outbox event in `event_log`; no WARN or ERROR line; `karb status` says
  "outbox healthy, 0 failed".
- The only hints: `sent_at` is about two minutes after `created_at` (any delayed send looks the same), and the
  provider's own history holds two messages.
- How often: 23 of 40 cuts in the first run (20 before the provider's answer, 3 just after).
