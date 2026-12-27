# Two follow-ups (2026-12-28). Nothing repaired.

## 1. A script-only cut of `upgrade-release`: who acts, and who is told

### Which unit would act (read in `deploy/` on dev b812767b; no real systemd here)
- **None, on a timer.** `upgrade-recover` is run by `karb-recover@.service` only, and that unit is pulled in
  by a start of `karb@<site>` (`Wants=`/`After=`). The care, backup and off-site timers do not start it, and
  `karb-backup@.service` does not want `karb@`.
- `karb@.service` has `Restart=on-failure`. The upgrade stops it with `systemctl stop`, which is not a failure,
  so it stays stopped: **until a boot, a person's `systemctl start karb@<site>` or `karb-ctl upgrade-recover`**,
  or a later `upgrade-release` of that site. No time limit.
- Suspected: besides a dropped SSH session or an OOM kill, `karb-job-runner.service` reaching
  `TimeoutStartSec=30min` would be such a cut. Not checked that it is the script's parent in that way.

### Would the alarm speak (`karb-watch`, claude/site-alarms c38119f67; not on dev, enabled by hand)
Run against all 101 script-only cuts, three looks a minute apart, then again an hour on:

| what a visitor meets | cuts | within about 3 minutes | after an hour |
|---|---|---|---|
| down | 37 | speaks | speaks |
| down, with the maintenance file there | 19 | **silent** | speaks |
| closed (503) | 23 | **silent** | speaks |
| open | 22 | silent | silent |

- Every cut that leaves visitors out is told, **42 of 79 only after an hour** (`CLOSED_MAX=3600`: a closed site
  counts as planned for that long, also when its program is stopped and nothing holds the upgrade lock).
- It says "<site> is DOWN or closed. First: karb-ctl status, journalctl". It does not say that an upgrade is
  unfinished, nor `upgrade-recover`.
- The 22 open ones are fine for visitors. Where a job file is left, nothing mentions it, and `upgrade` and
  `rollback` refuse until it is recovered (read, not run).
- Stand-ins: systemctl, the alert door; a moved clock (`WATCH_NOW`) for the hour.

Show: `scripts/cut-upgrade upgrade --mode=script --watch=KARB_WATCH --old=K35 --new=KDEV`

## 2. The red tests on every bundle

**All four fit: 64 s here (4 cores), binaries already built.**

| test | time | needs |
|---|---|---|
| 1 a cut rollback keeps the site (one cut) | 25 s | K35, the bundle's karb |
| 2 a cut restore keeps the site (one cut) | 11 s | the bundle's karb |
| 3 a cut restore keeps the files (one cut) | 8 s | the bundle's karb |
| 4 a rollback keeps what came after the update | 20 s | K35, the bundle's karb |

`scripts/update-costs-nothing K35 KNEW`. No root. Needs the tag v0.18.35 fetched (its packs) and its binary
built once and kept. It is a new CI step: the `deploy` job builds no karb.

**Shortest set for the four cases: these four.** 2 and 1 look alike (the same order of renames) but are two
commands that can break separately.

**Left out:** every other cut point (96 of rollback, 42 of restore), the script-only and program-only cuts for
all but what 4 covers, all 303 cuts of `upgrade-release`, full disk, migrations from v0.18.20, v0.18.35 for
`restore`, SMS and backup leftovers.

**One weakness of 1-3 once `accounts` has repaired:** each cuts at a named command. If the repair removes it
(a rollback that keeps the present database may move no database at all), the test FAILS with "no step
matches". It does not pass by mistake, but it has to be rewritten then. The form that survives any repair cuts
at every step: `cut-upgrade rollback --mode=power --expect-nothing-lost` (101 s, replaces 1 and 4) with tests
2 and 3 (19 s): **120 s, at the limit**. All 42 restore cuts take 226 s: not for every bundle.
