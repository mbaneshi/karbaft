# Second run: claude/cut-proof-rollback 2daf2fac8 (28 December, 05:25)

## Correction, 28 December

I called 0545e50a1 repaired and sound. I had planted faults in test-ctl and test-cut, but none in there-and-back's new step 6, and did not say so. contract-file did: the step compared a copy with itself and could not turn red. My own cuts had compared which records exist, not what is in them.

**The question from now on, in every second run: for each new check, which planted fault turned it red? No fault, no evidence.**

What I then ran, 0545e50a1, v0.18.35 and dev's program, one run: every row of every table before and after the plain way back, with a booking, an order, an enquiry and a page made just before.

| run | result |
|---|---|
| nothing planted, 870 rows in 155 tables | nothing gone or changed except the heartbeat and the visit counts, which the run's own page views move |
| one booking deleted | seen: `appointments_booking` 1 |
| one page changed | seen: `site_page` 1 |

So the plain way back kept every record and its content in this run. One pack (restaurant), one pair of programs. It says nothing about step 6 itself, nor about the commits after 0545e50a1; those get their own second run, from accounts' list of planted faults.

---

**The repair does what it says: no record lost at any cut. Its tests miss two faults, and the usual `rollback` does not work until something writes the proof file.** It waits for train 2.

## Real programs, cut at every step

v0.18.35 and dev's program, `scripts/cut-recover` adapted (units installed, `karb-recover@` before each start, no start over a swap file). Each command was cut before and after each step. In the power runs the program had crashed first, with a `-wal` beside the database.

| command | cuts and uncut runs | bad |
|---|---|---|
| `rollback`, with a proof | 159 | 0 |
| `rollback --with-backup` | 174 | 0 |
| `restore` | 191 | 0 |

Good means: the site is back, the owner signs in, the audit holds, and the owner has either everything or the whole backup with every newer record in the database set aside. One run each. The permanent loss I found on dev (6 of 6) does not happen here. `restore` was not cut with only the program dying. Real systemd was not tried: the units are stand-ins.

Its own tests: test-cut 0 failures (75 with dev's karb-ctl), test-ctl ok, care, home, host-ops 150, job-runner 297, ops 418, restore-drill, rollout-backup ok, shellcheck 0.12.0 clean. test-provision is red here, line for line as on dev. test-ops-sudo-rs and test-backup-systemd did not run.

## Five planted faults, two not seen

Caught: the set-aside `-wal` deleted (56 red), a half backup accepted (3), the config question left out (10).

1. **Not seen: `upgrade-recover --pre-start` no longer finishes the swap.** test-cut 0 failures, test-ctl ok. With the real programs the site then stays down after a power cut (`refused`). test-cut skips every `refused`. It should fail when a boot after a plain cut ends in `refused`.
2. **Not seen: the refusal for migrations the old program does not know is removed.** test-ctl ok; no case has a newer migration together with a valid proof. With the real programs the old program then does not start and karb-ctl goes back to the new one: no loss, but the site is stopped for it.

## Without the proof file

- `karb-ctl rollback SITE`: exit 1, site stays open on the new version, "nothing was changed: there is no there-and-back proof ... (wanted PATH). To go back over the backup from before the upgrade: ... --with-backup". Clear about what to do, not about where a proof comes from. Nothing writes one yet, so today everybody gets this.
- `--with-backup` says how many bookings, orders, enquiries and pages go before it takes them.
- By reading only: `karb-ctl deploy` with a failed smoke test calls the automatic way, which without a proof closes the site for a person. Before, it went back by itself. My run of that case stopped on a missing tool setting, so it is not shown.

Handover: docs/second-run-cut-proof-rollback-13.md | for: accounts | run: read "Five planted faults"
